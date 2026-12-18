//! Reading and changing cash accounts. Every query is scoped by tenant.

use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::SqlErr;

use super::{
    CashAccountChanges, CashAccountError, CashAccountKind, CashAccountStatus, NewCashAccount,
};
use crate::models::{
    _entities::cash_accounts::{ActiveModel, Column, Entity, Model},
    accounts::{self, AccountType},
};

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
    /// Whether the cash account can take new documents.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.status == CashAccountStatus::Active.as_str()
    }

    /// The tenant's cash account with this `id`, archived or not.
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

    /// The tenant's cash accounts among `ids`, archived ones included; ids the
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

    /// A page of the tenant's cash accounts by name, optionally only those
    /// with `status`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        status: Option<CashAccountStatus>,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(status) = status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by_asc(Column::Name)
            .order_by_asc(Column::Id);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }

    /// Registers a cash account that follows one of the tenant's ledger
    /// accounts, in `base_currency`. The unique index on `gl_account_id`
    /// decides between requests that race for a ledger account.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the input was refused; the outer error is a
    /// failed query.
    pub async fn create_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        base_currency: &str,
        new: NewCashAccount,
    ) -> ModelResult<std::result::Result<Self, CashAccountError>> {
        if new
            .currency
            .as_deref()
            .is_some_and(|currency| currency != base_currency)
        {
            return Ok(Err(CashAccountError::CurrencyMismatch));
        }
        let txn = db.begin().await?;
        let Some(ledger) = accounts::Model::find_in_tenant(&txn, tenant_id, new.gl_account_id)
            .await?
            .filter(accounts::Model::accepts_postings)
        else {
            return Ok(Err(CashAccountError::UnknownAccount));
        };
        if ledger.kind() != AccountType::Asset {
            return Ok(Err(CashAccountError::AccountNotAsset));
        }
        let linked = Entity::find()
            .filter(Column::GlAccountId.eq(ledger.id))
            .one(&txn)
            .await?
            .is_some();
        if linked {
            return Ok(Err(CashAccountError::GlAccountAlreadyLinked));
        }
        let is_bank = new.kind == CashAccountKind::Bank;
        let inserted = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            gl_account_id: ActiveValue::set(ledger.id),
            name: ActiveValue::set(new.name),
            kind: ActiveValue::set(new.kind.as_str().to_string()),
            bank_name: ActiveValue::set(new.bank_name.filter(|_| is_bank)),
            account_number: ActiveValue::set(new.account_number.filter(|_| is_bank)),
            currency: ActiveValue::set(base_currency.to_string()),
            status: ActiveValue::set(CashAccountStatus::Active.as_str().to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await;
        match inserted {
            Ok(cash_account) => {
                txn.commit().await?;
                Ok(Ok(cash_account))
            }
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(Err(CashAccountError::GlAccountAlreadyLinked))
            }
            Err(err) => Err(err.into()),
        }
    }

    /// Applies `changes`; archiving and restoring are changes of `status`.
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn apply<C: ConnectionTrait>(
        self,
        db: &C,
        changes: CashAccountChanges,
    ) -> ModelResult<Self> {
        let is_bank = self.kind == CashAccountKind::Bank.as_str();
        let mut cash_account = self.into_active_model();
        if let Some(name) = changes.name {
            cash_account.name = ActiveValue::set(name);
        }
        if let Some(bank_name) = changes.bank_name.filter(|_| is_bank) {
            cash_account.bank_name = ActiveValue::set(Some(bank_name));
        }
        if let Some(number) = changes.account_number.filter(|_| is_bank) {
            cash_account.account_number = ActiveValue::set(Some(number));
        }
        if let Some(status) = changes.status {
            cash_account.status = ActiveValue::set(status.as_str().to_string());
        }
        Ok(cash_account.update(db).await?)
    }
}
