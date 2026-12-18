use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::ask::batch;

#[tokio::test]
#[serial]
async fn a_malformed_or_oversized_request_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();
    let id = Uuid::now_v7().to_string();
    let many: Vec<String> = (0..501).map(|_| Uuid::now_v7().to_string()).collect();
    let prefixed = format!("cash-{id}");

    for (tenant, ids) in [
        ("nonsense", vec![id.clone()]),
        (tenant.as_str(), vec![id.clone(), prefixed]),
        (tenant.as_str(), Vec::new()),
        (tenant.as_str(), many),
    ] {
        let status = batch(db, tenant, &ids).await.unwrap_err();
        assert_eq!(status.code(), Code::InvalidArgument);
    }
}
