use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::call::JOURNAL;

#[tokio::test]
#[serial]
async fn every_journal_endpoint_needs_a_token() {
    request::<App, _, _>(|request, _ctx| async move {
        let one = format!("{JOURNAL}/jen-00000000-0000-0000-0000-000000000000");
        assert_eq!(request.get(JOURNAL).await.status_code(), 401);
        assert_eq!(
            request.post(JOURNAL).json(&json!({})).await.status_code(),
            401
        );
        assert_eq!(request.get(&one).await.status_code(), 401);
        assert_eq!(
            request.post(&format!("{one}/reverse")).await.status_code(),
            401
        );
    })
    .await;
}
