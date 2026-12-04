use loco_rs::{prelude::*, testing::prelude::*};
use sea_orm::sea_query::Expr;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, data::CHART, events::ExtensionEnabledHandler, models::accounts};
use zerpto_core::events::consumer::EventHandler;

use super::support::{enabled, ACCOUNTING};

/// A redelivery, and a later event for the same tenant, seed nothing, even
/// after the tenant archived the seeded accounts.
#[tokio::test]
#[serial]
async fn a_second_event_is_a_no_op_after_archiving() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();

    let first = enabled(tenant, ACCOUNTING);
    ExtensionEnabledHandler
        .handle(ctx, first.clone())
        .await
        .unwrap();
    // The same event delivered again.
    ExtensionEnabledHandler.handle(ctx, first).await.unwrap();

    accounts::Entity::update_many()
        .col_expr(accounts::Column::Status, Expr::value("archived"))
        .filter(accounts::Column::TenantId.eq(tenant))
        .exec(&ctx.db)
        .await
        .unwrap();
    // Disabled and enabled again: a new event id for the same tenant.
    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, ACCOUNTING))
        .await
        .unwrap();

    let rows = accounts::Entity::find()
        .filter(accounts::Column::TenantId.eq(tenant))
        .all(&ctx.db)
        .await
        .unwrap();
    assert_eq!(rows.len(), CHART.len());
    assert!(rows.iter().all(|a| !a.is_active()));
}
