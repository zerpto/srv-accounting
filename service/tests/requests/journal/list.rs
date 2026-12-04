use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::{
    call::{call, JOURNAL},
    setup::{account, body, post},
};
use crate::requests::support::Owner;

fn numbers(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["number"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn the_journal_is_newest_first_filterable_and_cursor_paged() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let bank = account(&request, token, "1-1100", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        post(&request, token, body("2026-09-10", &kas, &modal, "1")).await; // 000001
        post(&request, token, body("2026-10-05", &bank, &modal, "2")).await; // 000002
        post(&request, token, body("2026-10-20", &kas, &modal, "3")).await; // 000003

        let (status, list) = call(&request, "GET", JOURNAL, token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(
            numbers(&list),
            ["JE-2026-000003", "JE-2026-000002", "JE-2026-000001"]
        );
        assert_eq!(list["meta"]["pagination"]["has_more"], false);
        assert_eq!(list["meta"]["pagination"]["next_cursor"], Value::Null);

        for (query, expected) in [
            (
                "sort=date",
                vec!["JE-2026-000001", "JE-2026-000002", "JE-2026-000003"],
            ),
            (
                "date_from=2026-10-01",
                vec!["JE-2026-000003", "JE-2026-000002"],
            ),
            ("date_to=2026-09-30", vec!["JE-2026-000001"]),
            ("source=manual&date_from=2026-10-06", vec!["JE-2026-000003"]),
            ("source=expense", vec![]),
            (&format!("account_id={bank}"), vec!["JE-2026-000002"]),
            ("account_id=nonsense", vec![]),
        ] {
            let (status, list) = call(
                &request,
                "GET",
                &format!("{JOURNAL}?{query}"),
                token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 200, "{query}");
            assert_eq!(numbers(&list), expected, "{query}");
        }

        // Page by cursor, two at a time.
        let (_, first) = call(
            &request,
            "GET",
            &format!("{JOURNAL}?limit=2"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(numbers(&first), ["JE-2026-000003", "JE-2026-000002"]);
        assert_eq!(first["meta"]["pagination"]["has_more"], true);
        let cursor = first["meta"]["pagination"]["next_cursor"].as_str().unwrap();
        let (_, second) = call(
            &request,
            "GET",
            &format!("{JOURNAL}?limit=2&cursor={cursor}"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(numbers(&second), ["JE-2026-000001"]);
        assert_eq!(second["meta"]["pagination"]["next"], Value::Null);

        for query in [
            "limit=0",
            "limit=101",
            "cursor=garbage",
            "sort=number",
            "source=nope",
            "date_from=yesterday",
        ] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("{JOURNAL}?{query}"),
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
