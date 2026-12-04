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
async fn post_a_manual_entry_and_read_it_back() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;

        let entry = post(
            &request,
            token,
            body("2026-10-05", &kas, &modal, "1500000.5"),
        )
        .await;
        assert!(entry["id"].as_str().unwrap().starts_with("jen-"));
        assert_eq!(entry["number"], "JE-2026-000001");
        assert_eq!(entry["date"], "2026-10-05");
        assert_eq!(entry["currency"], "IDR");
        assert_eq!(entry["source"], "manual");
        assert_eq!(entry["source_id"], json!(null));
        assert_eq!(entry["status"], "posted");
        assert!(entry["period_id"].as_str().unwrap().starts_with("per-"));
        assert_eq!(entry["lines"][0]["account_id"], kas);
        assert_eq!(entry["lines"][0]["debit"], "1500000.50");
        assert_eq!(entry["lines"][0]["credit"], "0.00");
        assert_eq!(entry["lines"][1]["credit"], "1500000.50");

        let second = post(&request, token, body("2026-10-06", &kas, &modal, "1")).await;
        assert_eq!(second["number"], "JE-2026-000002");
        assert_eq!(second["period_id"], entry["period_id"], "same month");

        let id = entry["id"].as_str().unwrap();
        let (status, got) = call(
            &request,
            "GET",
            &format!("{JOURNAL}/{id}"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], entry);
        assert_eq!(got["meta"], json!({}));

        for bad in [
            "jen-00000000-0000-0000-0000-000000000000",
            "je-1",
            "nonsense",
        ] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("{JOURNAL}/{bad}"),
                token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 404, "{bad}");
        }

        // Posting opened the month's period.
        let (_, periods) = call(&request, "GET", "/v1/gl/periods", token, None, None).await;
        assert_eq!(periods["data"][0]["name"], "2026-10");
        assert_eq!(periods["data"][0]["status"], "open");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_posts_one_entry() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        let entry = body("2026-10-05", &kas, &modal, "100");
        let (_, first) = call(
            &request,
            "POST",
            JOURNAL,
            token,
            Some(entry.clone()),
            Some("k-1"),
        )
        .await;
        let (status, again) =
            call(&request, "POST", JOURNAL, token, Some(entry), Some("k-1")).await;
        assert_eq!(status, 201, "{again}");
        assert_eq!(again["data"]["id"], first["data"]["id"]);
        let (_, list) = call(&request, "GET", JOURNAL, token, None, None).await;
        assert_eq!(list["data"].as_array().unwrap().len(), 1);
    })
    .await;
}
