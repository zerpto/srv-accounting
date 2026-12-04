use std::collections::HashMap;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{
    app::App,
    data::CHART,
    models::accounts::{AccountType, Model, SeedOutcome},
};

use super::support::accounts_of;

/// The whole chart is inserted for the tenant, with parents resolved, headers
/// not postable, the normal balance following the type, and a description.
#[tokio::test]
#[serial]
async fn seeds_the_whole_chart_for_the_tenant() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();

    let outcome = Model::seed_default_chart(db, tenant, "evt-1")
        .await
        .unwrap();
    assert_eq!(outcome, SeedOutcome::Seeded(CHART.len()));

    let rows = accounts_of(db, tenant).await;
    assert_eq!(rows.len(), CHART.len());
    let by_id: HashMap<Uuid, &Model> = rows.iter().map(|a| (a.id, a)).collect();
    for entry in CHART {
        let row = rows.iter().find(|a| a.code == entry.code).unwrap();
        assert_eq!(row.tenant_id, tenant);
        assert_eq!(row.name, entry.name);
        assert_eq!(row.description.as_deref(), Some(entry.description));
        assert_eq!(row.account_type, entry.account_type.as_str());
        assert_eq!(row.is_postable, entry.postable);
        assert!(row.is_active());
        assert_eq!(row.id.get_version_num(), 7);
        match entry.parent {
            None => assert!(row.parent_id.is_none()),
            Some(code) => {
                let parent = by_id[&row.parent_id.unwrap()];
                assert_eq!(parent.code, code);
                assert!(!parent.is_postable, "a parent is a header");
                assert_eq!(parent.account_type, row.account_type);
            }
        }
    }
    let cash = rows.iter().find(|a| a.code == "1-1100").unwrap();
    assert_eq!(cash.kind(), AccountType::Asset);
    assert_eq!(cash.normal_balance(), "debit");
}
