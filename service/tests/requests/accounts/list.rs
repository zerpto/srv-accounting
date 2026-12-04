use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_accounting::app::App;

use super::{
    add::add,
    call::{call, ACCOUNTS},
};
use crate::requests::support::Owner;

fn codes(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|account| account["code"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn list_filters_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for (code, name, kind) in [
            ("4-1000", "Penjualan", "revenue"),
            ("1-1000", "Kas", "asset"),
            ("1-1100", "Bank", "asset"),
        ] {
            add(
                &request,
                token,
                json!({"code": code, "name": name, "type": kind}),
            )
            .await;
        }

        let (status, list) = call(&request, "GET", ACCOUNTS, token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(codes(&list), ["1-1000", "1-1100", "4-1000"]);
        assert_eq!(list["meta"]["pagination"]["total_items"], 3);

        for (query, expected) in [
            ("type=asset", vec!["1-1000", "1-1100"]),
            ("sort=-code", vec!["4-1000", "1-1100", "1-1000"]),
            ("sort=name", vec!["1-1100", "1-1000", "4-1000"]),
            ("per_page=1&page=2", vec!["1-1100"]),
        ] {
            let (status, list) = call(
                &request,
                "GET",
                &format!("{ACCOUNTS}?{query}"),
                token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 200, "{query}");
            assert_eq!(codes(&list), expected, "{query}");
        }

        for query in [
            "type=income",
            "sort=balance",
            "per_page=0",
            "created_after=yesterday",
        ] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("{ACCOUNTS}?{query}"),
                token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
