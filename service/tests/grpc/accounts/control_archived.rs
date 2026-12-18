use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::ask::{account, answer_for, control};

#[tokio::test]
#[serial]
async fn an_archived_or_header_account_is_answered_but_refuses_postings() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let advances = account(db, tenant, "1-1800", true).await;
    advances.clone().archive(db).await.unwrap().unwrap();
    let payable = account(db, tenant, "2-1100", false).await;

    let response = control(
        db,
        &tenant.to_string(),
        &[
            ControlAccountRole::VendorAdvances.into(),
            ControlAccountRole::AccountsPayable.into(),
        ],
    )
    .await
    .unwrap();

    let archived = answer_for(&response, ControlAccountRole::VendorAdvances);
    assert_eq!(archived.account_id, Some(advances.id.to_string()));
    assert!(!archived.accepts_postings);
    let header = answer_for(&response, ControlAccountRole::AccountsPayable);
    assert_eq!(header.account_id, Some(payable.id.to_string()));
    assert!(!header.accepts_postings);
}
