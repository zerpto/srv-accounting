use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::ask::period_for_date;

#[tokio::test]
#[serial]
async fn a_malformed_tenant_id_or_date_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();

    let status = period_for_date(db, "nonsense", "2026-10-05")
        .await
        .unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    // A prefixed API id is not a plain UUID.
    let status = period_for_date(db, &format!("ten-{tenant}"), "2026-10-05")
        .await
        .unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);

    for date in [
        "",
        "2026-13-01",
        "2026-02-30",
        "05/10/2026",
        "2026-10-05T00:00:00Z",
    ] {
        let status = period_for_date(db, &tenant, date).await.unwrap_err();
        assert_eq!(status.code(), Code::InvalidArgument, "date {date:?}");
    }
}
