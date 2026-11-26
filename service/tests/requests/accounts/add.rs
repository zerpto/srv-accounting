use loco_rs::TestServer;
use serde_json::Value;

use super::call::{call, ACCOUNTS};

/// Creates an account and returns its record.
pub async fn add(request: &TestServer, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", ACCOUNTS, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}
