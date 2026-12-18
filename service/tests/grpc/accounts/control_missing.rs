use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::ask::{account, answer_for, control};

#[tokio::test]
#[serial]
async fn a_role_without_an_account_is_answered_without_one() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let receivable = account(db, tenant, "1-1300", true).await;

    let response = control(
        db,
        &tenant.to_string(),
        &[
            ControlAccountRole::AccountsReceivable.into(),
            ControlAccountRole::UnearnedRevenue.into(),
        ],
    )
    .await
    .unwrap();

    assert_eq!(response.control_accounts.len(), 2);
    let ar = answer_for(&response, ControlAccountRole::AccountsReceivable);
    assert_eq!(ar.account_id, Some(receivable.id.to_string()));
    let unearned = answer_for(&response, ControlAccountRole::UnearnedRevenue);
    assert_eq!(unearned.account_id, None);
    assert!(!unearned.accepts_postings);
}
