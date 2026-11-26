use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::call::ACCOUNTS;

#[tokio::test]
#[serial]
async fn every_account_endpoint_needs_a_token() {
    request::<App, _, _>(|request, _ctx| async move {
        let one = format!("{ACCOUNTS}/acc-00000000-0000-0000-0000-000000000000");
        assert_eq!(request.get(ACCOUNTS).await.status_code(), 401);
        assert_eq!(
            request.post(ACCOUNTS).json(&json!({})).await.status_code(),
            401
        );
        assert_eq!(request.get(&one).await.status_code(), 401);
        assert_eq!(
            request.patch(&one).json(&json!({})).await.status_code(),
            401
        );
        assert_eq!(request.delete(&one).await.status_code(), 401);
    })
    .await;
}
