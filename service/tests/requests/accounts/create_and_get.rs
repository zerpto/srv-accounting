use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::call::{call, ACCOUNTS};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn create_and_get_an_account() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let (status, resp) = call(
            &request,
            "POST",
            ACCOUNTS,
            &owner.token,
            Some(json!({"code": " 1-1100 ", "name": "Kas", "type": "asset",
                        "description": "Cash on hand"})),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        let account = &resp["data"];
        assert!(account["id"].as_str().unwrap().starts_with("acc-"));
        assert_eq!(account["code"], "1-1100");
        assert_eq!(account["name"], "Kas");
        assert_eq!(account["type"], "asset");
        assert_eq!(account["normal_balance"], "debit");
        assert_eq!(account["is_postable"], true);
        assert_eq!(account["status"], "active");
        assert_eq!(account["parent_id"], json!(null));
        assert_eq!(account["description"], "Cash on hand");
        assert!(account["created_at"].is_string());

        let id = account["id"].as_str().unwrap();
        let (status, got) = call(
            &request,
            "GET",
            &format!("{ACCOUNTS}/{id}"),
            &owner.token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], *account);

        for bad in ["acc-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("{ACCOUNTS}/{bad}"),
                &owner.token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 404, "{bad}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_liability_has_a_credit_normal_balance() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let (_, resp) = call(
            &request,
            "POST",
            ACCOUNTS,
            &owner.token,
            Some(json!({"code": "2-1000", "name": "Utang usaha", "type": "liability"})),
            None,
        )
        .await;
        assert_eq!(resp["data"]["normal_balance"], "credit");
    })
    .await;
}
