use loco_rs::prelude::*;
use tonic::Status;
use zerpto_accounting::grpc::periods::PeriodsService;
use zerpto_proto::accounting::v1::{
    periods_server::Periods, GetPeriodForDateRequest, GetPeriodForDateResponse,
};

/// `GetPeriodForDate` as a caller sees it, without a network.
pub async fn period_for_date(
    db: &DatabaseConnection,
    tenant: &str,
    date: &str,
) -> Result<GetPeriodForDateResponse, Status> {
    PeriodsService::new(db.clone())
        .get_period_for_date(tonic::Request::new(GetPeriodForDateRequest {
            tenant_id: tenant.to_string(),
            date: date.to_string(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
