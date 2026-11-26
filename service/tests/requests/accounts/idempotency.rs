use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::call::{call, ACCOUNTS};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_creates_one_account() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let body = json!({"code": "1-1100", "name": "Kas", "type": "asset"});
        let (_, first) = call(
            &request,
            "POST",
            ACCOUNTS,
            &owner.token,
            Some(body.clone()),
            Some("k-1"),
        )
        .await;
        let (status, again) = call(
            &request,
            "POST",
            ACCOUNTS,
            &owner.token,
            Some(body),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201, "{again}");
        assert_eq!(again["data"]["id"], first["data"]["id"]);
        let (_, list) = call(&request, "GET", ACCOUNTS, &owner.token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
    })
    .await;
}
