//! Reading, opening and closing periods. Every query is scoped by tenant.

use chrono::NaiveDate;
use loco_rs::{model::query::PageResponse, prelude::*};

use super::{month_bounds::month_bounds, PeriodError, PeriodStatus};
use crate::models::_entities::periods::{ActiveModel, Column, Entity, Model};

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
    /// Whether nothing more can be posted into the period.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.status == PeriodStatus::Closed.as_str()
    }

    /// The tenant's period with this `id`.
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

    /// The period (a calendar month, named `2026-10`) that `date` falls in.
    ///
    /// Periods are opened as entries need them, so the first entry of a month
    /// creates its period. Safe to repeat and to call concurrently.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn find_or_open<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        date: NaiveDate,
    ) -> ModelResult<Self> {
        let name = date.format("%Y-%m").to_string();
        let find = || async {
            Entity::find()
                .filter(Column::TenantId.eq(tenant_id))
                .filter(Column::Name.eq(&name))
                .one(db)
                .await
        };
        if let Some(period) = find().await? {
            return Ok(period);
        }
        let (start_date, end_date) = month_bounds(date);
        // Two entries opening the same month at once: one insert wins.
        Entity::insert(ActiveModel {
            id: ActiveValue::set(Uuid::now_v7()),
            tenant_id: ActiveValue::set(tenant_id),
            name: ActiveValue::set(name.clone()),
            start_date: ActiveValue::set(start_date),
            end_date: ActiveValue::set(end_date),
            status: ActiveValue::set(PeriodStatus::Open.as_str().to_string()),
            ..Default::default()
        })
        .on_conflict_do_nothing_on([Column::TenantId, Column::Name])
        .exec(db)
        .await?;
        find()
            .await?
            .ok_or_else(|| ModelError::msg("the period was not created"))
    }

    /// A page of the tenant's periods, oldest first.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        let select = Entity::find()
            .order_by_asc(Column::StartDate)
            .order_by_asc(Column::Id);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }

    /// Closes the period, so nothing more can be posted into it. Periods
    /// close in order: an earlier period that is still open blocks this one.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn close(
        self,
        db: &DatabaseConnection,
    ) -> ModelResult<std::result::Result<Self, PeriodError>> {
        if self.is_closed() {
            return Ok(Err(PeriodError::AlreadyClosed));
        }
        let earlier_open = Entity::find()
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::StartDate.lt(self.start_date))
            .filter(Column::Status.eq(PeriodStatus::Open.as_str()))
            .one(db)
            .await?;
        if earlier_open.is_some() {
            return Ok(Err(PeriodError::PreviousPeriodOpen));
        }
        let mut period = self.into_active_model();
        period.status = ActiveValue::set(PeriodStatus::Closed.as_str().to_string());
        period.closed_at = ActiveValue::set(Some(chrono::Utc::now().into()));
        Ok(Ok(period.update(db).await?))
    }
}
