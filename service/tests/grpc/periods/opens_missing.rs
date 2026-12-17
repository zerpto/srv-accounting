use chrono::NaiveDate;
use loco_rs::{prelude::*, testing::prelude::*};
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, models::periods};
use zerpto_proto::accounting::v1::PeriodStatus;

use super::ask::period_for_date;

/// A date with no period yet opens its month for that tenant only and is
/// answered open; asking again answers from the same period.
#[tokio::test]
#[serial]
async fn a_missing_month_is_opened_and_answered_open() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();

    let first = period_for_date(db, &tenant.to_string(), "2026-10-05")
        .await
        .unwrap();
    assert_eq!(first.status(), PeriodStatus::Open);

    let again = period_for_date(db, &tenant.to_string(), "2026-10-28")
        .await
        .unwrap();
    assert_eq!(again.status(), PeriodStatus::Open);

    let opened = periods::Model::find_or_open(
        db,
        tenant,
        NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(opened.name, "2026-10");
    assert!(!opened.is_closed());
    let count = periods::Entity::find()
        .filter(periods::Column::TenantId.eq(tenant))
        .count(db)
        .await
        .unwrap();
    assert_eq!(count, 1);
}
