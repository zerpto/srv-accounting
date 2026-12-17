use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::ask::batch;

#[tokio::test]
#[serial]
async fn a_malformed_tenant_or_account_id_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();
    let account = Uuid::now_v7().to_string();

    let status = batch(db, "nonsense", &[account.clone()]).await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    // A prefixed API id is not a plain UUID.
    let prefixed = format!("acc-{account}");
    let status = batch(db, &tenant, &[account, prefixed]).await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
}
