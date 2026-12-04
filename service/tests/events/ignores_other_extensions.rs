use loco_rs::{prelude::*, testing::prelude::*};
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, events::ExtensionEnabledHandler, models::accounts};
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use super::support::enabled;

/// Another extension being enabled, or another kind of event, seeds nothing.
#[tokio::test]
#[serial]
async fn other_extensions_and_events_are_ignored() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();

    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, "@zerpto/inventory"))
        .await
        .unwrap();
    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, "@acme/accounting"))
        .await
        .unwrap();
    let other_type = EventEnvelope::new(
        "extension.disabled",
        Some(tenant.to_string()),
        serde_json::json!({ "extension_key": "@zerpto/accounting" }),
    );
    ExtensionEnabledHandler
        .handle(ctx, other_type)
        .await
        .unwrap();

    let count = accounts::Entity::find()
        .filter(accounts::Column::TenantId.eq(tenant))
        .count(&ctx.db)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
