use loco_rs::{prelude::*, testing::prelude::*};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, events::ExtensionEnabledHandler, models::accounts};
use zerpto_core::events::consumer::EventHandler;

use super::support::{with_data, ACCOUNTING};

/// A payload that can never succeed is acknowledged (`Ok`), not retried, and
/// seeds nothing.
#[tokio::test]
#[serial]
async fn a_bad_payload_is_acknowledged_without_seeding() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7().to_string();

    let bad = [
        with_data(Some(tenant.clone()), json!({})),
        with_data(Some(tenant.clone()), json!("text")),
        with_data(Some(tenant.clone()), json!({ "extension_key": 7 })),
        with_data(None, json!({ "extension_key": ACCOUNTING })),
        with_data(
            Some("not-a-uuid".to_string()),
            json!({ "extension_key": ACCOUNTING }),
        ),
    ];
    for event in bad {
        ExtensionEnabledHandler.handle(ctx, event).await.unwrap();
    }

    let count = accounts::Entity::find().count(&ctx.db).await.unwrap();
    assert_eq!(count, 0);
}
