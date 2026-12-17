use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::ask::{account, answer_for, control};

#[tokio::test]
#[serial]
async fn another_tenants_account_is_not_answered() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let owner = Uuid::now_v7();
    account(db, owner, "1-1300", true).await;
    let other = Uuid::now_v7();

    let response = control(
        db,
        &other.to_string(),
        &[ControlAccountRole::AccountsReceivable.into()],
    )
    .await
    .unwrap();

    assert_eq!(response.control_accounts.len(), 1);
    let ar = answer_for(&response, ControlAccountRole::AccountsReceivable);
    assert_eq!(ar.account_id, None);
    assert!(!ar.accepts_postings);
}
