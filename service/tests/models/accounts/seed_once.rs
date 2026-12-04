use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{
    app::App,
    data::CHART,
    models::{
        accounts::{Model, SeedOutcome},
        chart_seedings,
    },
};

use super::support::{accounts_of, archive_all};

/// A second seed does nothing, even when the tenant archived every account,
/// and another tenant is unaffected.
#[tokio::test]
#[serial]
async fn a_second_seed_is_a_no_op_even_after_archiving() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let other = Uuid::now_v7();

    Model::seed_default_chart(db, tenant, "evt-1")
        .await
        .unwrap();
    archive_all(db, tenant).await;

    let again = Model::seed_default_chart(db, tenant, "evt-2")
        .await
        .unwrap();
    assert_eq!(again, SeedOutcome::AlreadySeeded);
    let rows = accounts_of(db, tenant).await;
    assert_eq!(rows.len(), CHART.len());
    assert!(rows.iter().all(|a| !a.is_active()));

    // The marker keeps the event that seeded.
    let marker = chart_seedings::Model::find_for_tenant(db, tenant)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(marker.event_id, "evt-1");

    assert!(accounts_of(db, other).await.is_empty());
    let seeded = Model::seed_default_chart(db, other, "evt-3").await.unwrap();
    assert_eq!(seeded, SeedOutcome::Seeded(CHART.len()));
    assert_eq!(accounts_of(db, other).await.len(), CHART.len());
}

/// Racing seeds for one tenant leave exactly one chart.
#[tokio::test]
#[serial]
async fn concurrent_seeds_leave_one_chart() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();

    let (a, b) = tokio::join!(
        Model::seed_default_chart(db, tenant, "evt-a"),
        Model::seed_default_chart(db, tenant, "evt-b"),
    );
    let outcomes = [a.unwrap(), b.unwrap()];
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| matches!(o, SeedOutcome::Seeded(_)))
            .count(),
        1
    );
    assert_eq!(accounts_of(db, tenant).await.len(), CHART.len());
}
