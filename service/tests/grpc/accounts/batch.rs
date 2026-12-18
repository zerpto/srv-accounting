use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::ask::{account, batch};

#[tokio::test]
#[serial]
async fn answers_postable_header_and_archived_and_leaves_out_the_rest() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let postable = account(db, tenant, "1-100", true).await;
    let header = account(db, tenant, "1-000", false).await;
    let archived = account(db, tenant, "1-200", true).await;
    archived.clone().archive(db).await.unwrap().unwrap();
    let unknown = Uuid::now_v7().to_string();

    let ids = vec![
        postable.id.to_string(),
        postable.id.to_string(), // a duplicate is answered once
        header.id.to_string(),
        archived.id.to_string(),
        unknown.clone(),
    ];
    let response = batch(db, &tenant.to_string(), &ids).await.unwrap();

    assert_eq!(response.accounts.len(), 3);
    let accepts = |id: Uuid| {
        response
            .accounts
            .iter()
            .find(|found| found.account_id == id.to_string())
            .expect("the account is answered")
            .accepts_postings
    };
    assert!(accepts(postable.id));
    assert!(!accepts(header.id));
    assert!(!accepts(archived.id));
    assert!(response
        .accounts
        .iter()
        .all(|found| found.account_id != unknown));

    // Another tenant does not have these accounts.
    let other = batch(db, &Uuid::now_v7().to_string(), &ids).await.unwrap();
    assert!(other.accounts.is_empty());

    // No ids, no accounts.
    let none = batch(db, &tenant.to_string(), &[]).await.unwrap();
    assert!(none.accounts.is_empty());
}
