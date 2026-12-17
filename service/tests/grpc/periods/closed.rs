use chrono::NaiveDate;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, models::periods};
use zerpto_proto::accounting::v1::PeriodStatus;

use super::ask::period_for_date;

/// A closed month is answered closed for its tenant; another tenant's same
/// month is its own, still open.
#[tokio::test]
#[serial]
async fn a_closed_month_is_answered_closed_for_its_tenant_only() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let period = periods::Model::find_or_open(
        db,
        tenant,
        NaiveDate::from_ymd_opt(2026, 9, 10).unwrap(),
    )
    .await
    .unwrap();
    period.close(db).await.unwrap().unwrap();

    let closed = period_for_date(db, &tenant.to_string(), "2026-09-30")
        .await
        .unwrap();
    assert_eq!(closed.status(), PeriodStatus::Closed);

    // The next month is still open.
    let next = period_for_date(db, &tenant.to_string(), "2026-10-01")
        .await
        .unwrap();
    assert_eq!(next.status(), PeriodStatus::Open);

    // Another tenant does not share the closed period.
    let other = period_for_date(db, &Uuid::now_v7().to_string(), "2026-09-30")
        .await
        .unwrap();
    assert_eq!(other.status(), PeriodStatus::Open);
}
