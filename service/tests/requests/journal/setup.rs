use loco_rs::TestServer;
use serde_json::{json, Value};

use super::call::{call, JOURNAL};

const ACCOUNTS: &str = "/v1/accounting/accounts";

/// Creates an account of `kind` and returns its API id.
pub async fn account(request: &TestServer, token: &str, code: &str, kind: &str) -> String {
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

/// A balanced two-line body moving `amount` from `credit` to `debit`.
pub fn body(date: &str, debit: &str, credit: &str, amount: &str) -> Value {
    json!({
        "date": date,
        "description": "Penyesuaian",
        "currency": "IDR",
        "lines": [
            {"account_id": debit, "debit": amount, "credit": "0.00"},
            {"account_id": credit, "debit": "0.00", "credit": amount},
        ],
    })
}

/// Posts a manual entry and returns its record.
pub async fn post(request: &TestServer, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", JOURNAL, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}
