use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, models::accounts};
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::ask::{answer_for, control};

/// Every role is filled by a postable account of the seeded standard chart.
#[tokio::test]
#[serial]
async fn the_standard_chart_fills_every_role() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    accounts::Model::seed_default_chart(db, tenant, "evt-control")
        .await
        .unwrap();
    let roles = [
        ControlAccountRole::AccountsReceivable,
        ControlAccountRole::AccountsPayable,
        ControlAccountRole::VendorAdvances,
        ControlAccountRole::UnearnedRevenue,
    ];
    let raw: Vec<i32> = roles.iter().map(|&role| role.into()).collect();

    let response = control(db, &tenant.to_string(), &raw).await.unwrap();

    assert_eq!(response.control_accounts.len(), roles.len());
    for role in roles {
        let answer = answer_for(&response, role);
        assert!(answer.account_id.is_some(), "{role:?} is filled");
        assert!(answer.accepts_postings, "{role:?} accepts postings");
    }
}
