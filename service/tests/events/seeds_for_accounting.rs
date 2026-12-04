use loco_rs::{prelude::*, testing::prelude::*};
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{
    app::App,
    data::CHART,
    events::{subscriptions::subscriptions, ExtensionEnabledHandler},
    models::accounts,
};
use zerpto_core::events::consumer::EventHandler;

use super::support::{enabled, ACCOUNTING};

async fn count(db: &DatabaseConnection, tenant: Uuid) -> u64 {
    accounts::Entity::find()
        .filter(accounts::Column::TenantId.eq(tenant))
        .count(db)
        .await
        .unwrap()
}

/// Accounting being enabled gives the tenant the standard chart, and only
/// that tenant.
#[tokio::test]
#[serial]
async fn enabling_accounting_seeds_the_tenants_chart() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();
    let bystander = Uuid::now_v7();

    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, ACCOUNTING))
        .await
        .unwrap();

    assert_eq!(count(&ctx.db, tenant).await, CHART.len() as u64);
    assert_eq!(count(&ctx.db, bystander).await, 0);
}

/// The subscription listens to IAM's stream and subject.
#[test]
fn the_subscription_names_iams_stream_and_subject() {
    let subs = subscriptions();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].stream, "IAM");
    assert_eq!(subs[0].durable, "accounting-extension-enabled");
    assert_eq!(subs[0].filter_subject, "zerpto.iam.extension.enabled");
}
