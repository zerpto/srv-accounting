use loco_rs::TestServer;
use serde_json::{json, Value};

use crate::requests::support::call;

pub const CASH_ACCOUNTS: &str = "/v1/cash/accounts";
pub const ACCOUNTS: &str = "/v1/accounting/accounts";

/// Creates a ledger account of `kind` and returns its API id.
pub async fn ledger(request: &TestServer, token: &str, code: &str, kind: &str) -> String {
    let (status, resp) = call(
        request,
        "POST",
        ACCOUNTS,
        token,
        Some(json!({"code": code, "name": format!("Akun {code}"), "type": kind})),
        None,
    )
    .await;
    assert_eq!(status, 201, "{resp}");
    resp["data"]["id"].as_str().unwrap().to_string()
}

/// The body of a bank account following the ledger account `gl`.
pub fn bank_account(gl: &str) -> Value {
    json!({
        "kind": "bank",
        "name": "BCA Operasional",
        "bank_name": "Bank Central Asia",
        "account_number": "1234567890",
        "gl_account_id": gl,
    })
}

/// Creates a cash account and returns its record.
pub async fn add(request: &TestServer, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", CASH_ACCOUNTS, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}
