use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::{
    call::{call, JOURNAL},
    setup::{account, body, post},
};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn reversing_swaps_the_sides_and_marks_the_original() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        let entry = post(&request, token, body("2026-10-05", &kas, &modal, "250")).await;
        let id = entry["id"].as_str().unwrap();
        let path = format!("{JOURNAL}/{id}/reverse");

        let (status, reversal) = call(&request, "POST", &path, token, None, Some("r-1")).await;
        assert_eq!(status, 201, "{reversal}");
        let reversal = &reversal["data"];
        assert_ne!(reversal["id"], entry["id"]);
        assert_eq!(reversal["status"], "posted");
        assert_eq!(reversal["source"], "manual");
        assert_eq!(reversal["source_id"], entry["id"]);
        assert_eq!(reversal["lines"][0]["account_id"], kas);
        assert_eq!(reversal["lines"][0]["debit"], "0.00");
        assert_eq!(reversal["lines"][0]["credit"], "250.00");
        assert_eq!(reversal["lines"][1]["debit"], "250.00");
        assert!(reversal["description"]
            .as_str()
            .unwrap()
            .starts_with("Reversal of JE-"));

        let (_, original) = call(
            &request,
            "GET",
            &format!("{JOURNAL}/{id}"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(original["data"]["status"], "reversed");

        // The same key returns the same reversal; a new one is refused.
        let (status, again) = call(&request, "POST", &path, token, None, Some("r-1")).await;
        assert_eq!(status, 201);
        assert_eq!(again["data"]["id"], reversal["id"]);
        let (status, _) = call(&request, "POST", &path, token, None, None).await;
        assert_eq!(status, 409);

        let missing = format!("{JOURNAL}/jen-00000000-0000-0000-0000-000000000000/reverse");
        let (status, _) = call(&request, "POST", &missing, token, None, None).await;
        assert_eq!(status, 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_entry_cannot_be_reversed_into_a_closed_period() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        // A period today, so the reversal (dated today) lands in it.
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let entry = post(&request, token, body(&today, &kas, &modal, "10")).await;
        let (_, periods) = call(&request, "GET", "/v1/gl/periods", token, None, None).await;
        let period = periods["data"][0]["id"].as_str().unwrap();
        // Earlier periods must be closed first; this is the only one.
        let (status, _) = call(
            &request,
            "POST",
            &format!("/v1/gl/periods/{period}/close"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);

        let id = entry["id"].as_str().unwrap();
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{JOURNAL}/{id}/reverse"),
            token,
            Some(json!({})),
            None,
        )
        .await;
        assert_eq!(status, 422, "{resp}");
    })
    .await;
}
