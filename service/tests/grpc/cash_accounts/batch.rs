use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{
    app::App,
    models::cash_accounts::{CashAccountChanges, CashAccountStatus},
};
use zerpto_proto::accounting::v1::CashAccountStatus as WireStatus;

use super::ask::{batch, cash_account};
use crate::grpc::accounts::ask::account;

#[tokio::test]
#[serial]
async fn answers_active_archived_and_unpostable_and_leaves_out_the_rest() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let first = account(db, tenant, "1-100", true).await;
    let second = account(db, tenant, "1-200", true).await;
    let third = account(db, tenant, "1-300", true).await;
    let usable = cash_account(db, tenant, first.id).await;
    let archived = cash_account(db, tenant, second.id).await;
    let archived = archived
        .apply(
            db,
            CashAccountChanges {
                status: Some(CashAccountStatus::Archived),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let unpostable = cash_account(db, tenant, third.id).await;
    third.archive(db).await.unwrap().unwrap();

    let ids = vec![
        usable.id.to_string(),
        usable.id.to_string(), // a duplicate is answered once
        archived.id.to_string(),
        unpostable.id.to_string(),
        Uuid::now_v7().to_string(),
    ];
    let response = batch(db, &tenant.to_string(), &ids).await.unwrap();
    assert_eq!(response.cash_accounts.len(), 3);
    let answer = |id: Uuid| {
        response
            .cash_accounts
            .iter()
            .find(|found| found.cash_account_id == id.to_string())
            .expect("the cash account is answered")
    };
    let found = answer(usable.id);
    assert_eq!(found.status(), WireStatus::Active);
    assert!(found.accepts_postings);
    assert_eq!(found.currency, "IDR");
    assert_eq!(found.gl_account_id, first.id.to_string());
    assert_eq!(found.name, "Kas");
    assert!(found.bank_name.is_none());
    assert_eq!(answer(archived.id).status(), WireStatus::Archived);
    assert!(!answer(unpostable.id).accepts_postings);

    let other = batch(db, &Uuid::now_v7().to_string(), &ids).await.unwrap();
    assert!(other.cash_accounts.is_empty());
}
