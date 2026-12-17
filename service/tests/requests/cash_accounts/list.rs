use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_accounting::app::App;

use super::setup::{add, bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, Owner};

fn ids(resp: &Value) -> Vec<Value> {
    resp["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|account| account["id"].clone())
        .collect()
}

#[tokio::test]
#[serial]
async fn list_is_by_name_and_filters_by_status() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let first = ledger(&request, token, "1-1210", "asset").await;
        let second = ledger(&request, token, "1-1220", "asset").await;
        let mut body = bank_account(&first);
        body["name"] = json!("Mandiri Payroll");
        let mandiri = add(&request, token, body).await;
        let bca = add(&request, token, bank_account(&second)).await;
        let path = format!("{CASH_ACCOUNTS}/{}", mandiri["id"].as_str().unwrap());
        call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"status": "archived"})),
            None,
        )
        .await;

        let mut answers = Vec::new();
        for query in [
            "",
            "?status=active",
            "?status=archived",
            "?per_page=1&page=2",
        ] {
            let path = format!("{CASH_ACCOUNTS}{query}");
            let (status, resp) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 200, "{resp}");
            answers.push(ids(&resp));
        }
        assert_eq!(answers[0], [bca["id"].clone(), mandiri["id"].clone()]);
        assert_eq!(answers[1], [bca["id"].clone()]);
        assert_eq!(answers[2], [mandiri["id"].clone()]);
        assert_eq!(answers[3], [mandiri["id"].clone()]);

        let path = format!("{CASH_ACCOUNTS}?status=closed");
        let (status, _) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(status, 400);
    })
    .await;
}
