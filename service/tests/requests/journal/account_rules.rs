use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::{
    call::{call, JOURNAL},
    setup::{account, body, post},
};
use crate::requests::support::Owner;

const ACCOUNTS: &str = "/v1/accounting/accounts";

#[tokio::test]
#[serial]
async fn entries_need_accounts_that_take_postings() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        let (_, header) = call(
            &request,
            "POST",
            ACCOUNTS,
            token,
            Some(json!({"code": "1-0000", "name": "Aset", "type": "asset",
                        "is_postable": false})),
            None,
        )
        .await;
        let header = header["data"]["id"].as_str().unwrap().to_string();
        let unknown = "acc-00000000-0000-0000-0000-000000000000";

        for (name, other) in [("header", header.as_str()), ("unknown", unknown)] {
            let (status, resp) = call(
                &request,
                "POST",
                JOURNAL,
                token,
                Some(body("2026-10-05", &kas, other, "100")),
                None,
            )
            .await;
            assert_eq!(status, 422, "{name}: {resp}");
        }

        // An archived account takes no postings either.
        let (status, _) = call(
            &request,
            "DELETE",
            &format!("{ACCOUNTS}/{modal}"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 204);
        let (status, _) = call(
            &request,
            "POST",
            JOURNAL,
            token,
            Some(body("2026-10-05", &kas, &modal, "100")),
            None,
        )
        .await;
        assert_eq!(status, 422);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_used_account_cannot_become_a_header_or_be_archived_with_a_balance() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        let entry = post(&request, token, body("2026-10-05", &kas, &modal, "100")).await;
        let kas_path = format!("{ACCOUNTS}/{kas}");

        let (status, _) = call(
            &request,
            "PATCH",
            &kas_path,
            token,
            Some(json!({"is_postable": false})),
            None,
        )
        .await;
        assert_eq!(status, 409);
        let (status, _) = call(&request, "DELETE", &kas_path, token, None, None).await;
        assert_eq!(status, 409, "its balance is not zero");

        // Reversing brings the balance back to zero, so it can be archived.
        let id = entry["id"].as_str().unwrap();
        let (status, _) = call(
            &request,
            "POST",
            &format!("{JOURNAL}/{id}/reverse"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 201);
        let (status, _) = call(&request, "DELETE", &kas_path, token, None, None).await;
        assert_eq!(status, 204);
    })
    .await;
}
