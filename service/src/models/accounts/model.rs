//! Reading and changing accounts. Every query is scoped by tenant.

use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::SqlErr;

use super::{
    balance, AccountChanges, AccountError, AccountStatus, AccountType, Filter, NewAccount, Sort,
    SortField,
};
use crate::models::_entities::accounts::{ActiveModel, Column, Entity, Model};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.id.is_not_set() {
            self.id = ActiveValue::Set(Uuid::now_v7());
        }
        if !insert && self.updated_at.is_unchanged() {
            self.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(self)
    }
}

impl Model {
    /// The account's type; an unknown stored value reads as an asset.
    #[must_use]
    pub fn kind(&self) -> AccountType {
        AccountType::parse(&self.account_type).unwrap_or(AccountType::Asset)
    }

    /// Debit for assets and expenses, credit for the rest; follows the type.
    #[must_use]
    pub fn normal_balance(&self) -> &'static str {
        self.kind().normal_balance()
    }

    /// Whether the account is active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.status == AccountStatus::Active.as_str()
    }

    /// Whether journal lines can be booked to the account: it is active and
    /// not a grouping (header) account. The one rule posting and the gRPC
    /// `Accounts` service share.
    #[must_use]
    pub fn accepts_postings(&self) -> bool {
        self.is_postable && self.is_active()
    }

    /// The tenant's accounts among `ids`, archived ones included; ids the
    /// tenant does not have are left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        ids: Vec<Uuid>,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(ids))
            .all(db)
            .await?)
    }

    /// The tenant's accounts whose code is among `codes`, archived ones
    /// included; codes the tenant does not use are left out. A code is unique
    /// within a tenant, so each code matches at most one account.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_by_codes_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        codes: &[&str],
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Code.is_in(codes.iter().copied()))
            .all(db)
            .await?)
    }

    /// The tenant's account with this `id`, archived or not.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }

    /// A page of the tenant's accounts, archived ones included.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        filter: &Filter,
        sort: Sort,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(account_type) = filter.account_type {
            condition = condition.add(Column::AccountType.eq(account_type.as_str()));
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }
        let column = match sort.field {
            SortField::Code => Column::Code,
            SortField::Name => Column::Name,
            SortField::Type => Column::AccountType,
            SortField::CreatedAt => Column::CreatedAt,
        };
        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(column, order.clone())
            .order_by(Column::Id, order);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }

    /// Adds an account to the tenant's chart. The unique index on
    /// `(tenant_id, code)` decides between requests that race for a code.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the input was refused; the outer error is a
    /// failed query.
    pub async fn create_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        new: NewAccount,
    ) -> ModelResult<std::result::Result<Self, AccountError>> {
        let txn = db.begin().await?;
        if Self::code_taken(&txn, tenant_id, &new.code).await? {
            return Ok(Err(AccountError::CodeTaken));
        }
        let parent = match new.parent_id {
            Some(id) => {
                match Self::resolve_parent(&txn, tenant_id, id, new.account_type, None).await? {
                    Ok(parent) => Some(parent.id),
                    Err(err) => return Ok(Err(err)),
                }
            }
            None => None,
        };
        let inserted = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            parent_id: ActiveValue::set(parent),
            code: ActiveValue::set(new.code),
            name: ActiveValue::set(new.name),
            description: ActiveValue::set(new.description),
            account_type: ActiveValue::set(new.account_type.as_str().to_string()),
            is_postable: ActiveValue::set(new.is_postable),
            status: ActiveValue::set(AccountStatus::Active.as_str().to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await;
        match inserted {
            Ok(account) => {
                txn.commit().await?;
                Ok(Ok(account))
            }
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(Err(AccountError::CodeTaken))
            }
            Err(err) => Err(err.into()),
        }
    }

    /// Whether an account of the tenant, archived ones included, uses `code`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn code_taken<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        code: &str,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Code.eq(code))
            .one(db)
            .await?
            .is_some())
    }

    /// Checks `id` can be the parent of an account of `account_type`:
    /// `except` is that account when it already exists.
    async fn resolve_parent<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
        account_type: AccountType,
        except: Option<Uuid>,
    ) -> ModelResult<std::result::Result<Self, AccountError>> {
        let Some(parent) = Self::find_in_tenant(db, tenant_id, id)
            .await?
            .filter(Self::is_active)
        else {
            return Ok(Err(AccountError::UnknownParent));
        };
        if parent.is_postable {
            return Ok(Err(AccountError::ParentNotGroup));
        }
        if parent.account_type != account_type.as_str() {
            return Ok(Err(AccountError::ParentTypeMismatch));
        }
        // Walking up from the new parent must never reach the account itself.
        if let Some(account_id) = except {
            let mut current = Some(parent.clone());
            while let Some(node) = current {
                if node.id == account_id {
                    return Ok(Err(AccountError::ParentCycle));
                }
                current = match node.parent_id {
                    Some(id) => Entity::find_by_id(id).one(db).await?,
                    None => None,
                };
            }
        }
        Ok(Ok(parent))
    }

    async fn has_active_children<C: ConnectionTrait>(&self, db: &C) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::ParentId.eq(self.id))
            .filter(Column::Status.eq(AccountStatus::Active.as_str()))
            .one(db)
            .await?
            .is_some())
    }

    /// Applies `changes`. The code and type never change.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: AccountChanges,
    ) -> ModelResult<std::result::Result<Self, AccountError>> {
        let txn = db.begin().await?;
        let account_type = self.kind();
        let mut account = self.clone().into_active_model();

        if let Some(parent) = changes.parent_id {
            let parent = match parent {
                Some(id) => {
                    match Self::resolve_parent(
                        &txn,
                        self.tenant_id,
                        id,
                        account_type,
                        Some(self.id),
                    )
                    .await?
                    {
                        Ok(parent) => Some(parent.id),
                        Err(err) => return Ok(Err(err)),
                    }
                }
                None => None,
            };
            account.parent_id = ActiveValue::set(parent);
        }
        if let Some(is_postable) = changes.is_postable {
            if is_postable && self.has_active_children(&txn).await? {
                return Ok(Err(AccountError::HasChildren));
            }
            if !is_postable && self.is_postable && balance::has_postings(&txn, self.id).await? {
                return Ok(Err(AccountError::HasPostings));
            }
            account.is_postable = ActiveValue::set(is_postable);
        }
        if let Some(name) = changes.name {
            account.name = ActiveValue::set(name);
        }
        if let Some(description) = changes.description {
            account.description = ActiveValue::set(description);
        }
        let account = account.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(account))
    }

    /// Archives the account; archiving twice changes nothing. It stays on
    /// record, because posted entries still refer to it.
    ///
    /// # Errors
    ///
    /// `Ok(Err(HasChildren))` while active accounts sit below it,
    /// `Ok(Err(HasBalance))` while its balance is not zero; the outer error is
    /// a failed query.
    pub async fn archive(
        self,
        db: &DatabaseConnection,
    ) -> ModelResult<std::result::Result<Self, AccountError>> {
        if !self.is_active() {
            return Ok(Ok(self));
        }
        if self.has_active_children(db).await? {
            return Ok(Err(AccountError::HasChildren));
        }
        if !balance::net_debit(db, self.id).await?.is_zero() {
            return Ok(Err(AccountError::HasBalance));
        }
        let mut account = self.into_active_model();
        account.status = ActiveValue::set(AccountStatus::Archived.as_str().to_string());
        Ok(Ok(account.update(db).await?))
    }
}
