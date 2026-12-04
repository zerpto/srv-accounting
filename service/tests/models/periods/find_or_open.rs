use chrono::NaiveDate;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, models::periods};

/// The first entry of a month opens its period; the same month is not opened
/// twice, and another tenant gets its own.
#[tokio::test]
#[serial]
async fn a_month_is_opened_once_per_tenant() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let date = |d| NaiveDate::from_ymd_opt(2026, 10, d).unwrap();

    let first = periods::Model::find_or_open(db, tenant, date(5))
        .await
        .unwrap();
    let again = periods::Model::find_or_open(db, tenant, date(28))
        .await
        .unwrap();
    assert_eq!(first.id, again.id);
    assert_eq!(first.name, "2026-10");
    assert_eq!(first.start_date, date(1));
    assert_eq!(first.end_date, date(31));
    assert!(!first.is_closed());

    let other = periods::Model::find_or_open(db, Uuid::now_v7(), date(5))
        .await
        .unwrap();
    assert_ne!(other.id, first.id);
}
