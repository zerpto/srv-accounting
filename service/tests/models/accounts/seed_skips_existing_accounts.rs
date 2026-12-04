use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{
    app::App,
    models::accounts::{AccountType, Model, NewAccount, SeedOutcome},
};

use super::support::accounts_of;

/// A tenant that built its own chart keeps it: nothing is added, and the
/// marker stops a replay from adding the standard chart later.
#[tokio::test]
#[serial]
async fn a_tenant_with_accounts_keeps_its_own_chart() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();

    Model::create_in_tenant(
        db,
        tenant,
        NewAccount {
            code: "1-1100".to_string(),
            name: "My cash".to_string(),
            description: None,
            account_type: AccountType::Asset,
            parent_id: None,
            is_postable: true,
        },
    )
    .await
    .unwrap()
    .unwrap();

    let outcome = Model::seed_default_chart(db, tenant, "evt-1")
        .await
        .unwrap();
    assert_eq!(outcome, SeedOutcome::SkippedExistingAccounts);
    assert_eq!(accounts_of(db, tenant).await.len(), 1);

    let replay = Model::seed_default_chart(db, tenant, "evt-2")
        .await
        .unwrap();
    assert_eq!(replay, SeedOutcome::AlreadySeeded);
    assert_eq!(accounts_of(db, tenant).await.len(), 1);
}
