//! Serves `zerpto.accounting.v1.Periods`.

use chrono::NaiveDate;
use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::accounting::v1::{
    periods_server::Periods, GetPeriodForDateRequest, GetPeriodForDateResponse, PeriodStatus,
};

use super::parse_uuid::parse_uuid;
use crate::models::periods;

/// The `Periods` gRPC service.
///
/// A date whose period does not exist yet is not refused: its calendar-month
/// period is opened (`periods::Model::find_or_open`, the same call journal
/// entries post through) and answered as open. Only a malformed tenant id or
/// date, or a failed query, is a gRPC error status. Everything is scoped by
/// `tenant_id`.
pub struct PeriodsService {
    db: DatabaseConnection,
}

impl PeriodsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Periods for PeriodsService {
    async fn get_period_for_date(
        &self,
        request: Request<GetPeriodForDateRequest>,
    ) -> Result<Response<GetPeriodForDateResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = parse_uuid("tenant_id", &request.tenant_id)?;
        let date = NaiveDate::parse_from_str(request.date.trim(), "%Y-%m-%d")
            .map_err(|_| Status::invalid_argument("date must be a YYYY-MM-DD date"))?;
        let period = periods::Model::find_or_open(&self.db, tenant_id, date)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "get_period_for_date query failed");
                Status::internal("The period could not be read.")
            })?;
        let status = if period.is_closed() {
            PeriodStatus::Closed
        } else {
            PeriodStatus::Open
        };
        Ok(Response::new(GetPeriodForDateResponse {
            status: status.into(),
        }))
    }
}
