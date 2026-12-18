use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::setup::{add, bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, Owner};

#[tokio::test]
#[serial]
async fn update_changes_only_what_is_sent() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let bca = ledger(&request, token, "1-1210", "asset").await;
        let other = ledger(&request, token, "1-1220", "asset").await;
        let account = add(&request, token, bank_account(&bca)).await;
        let path = format!("{CASH_ACCOUNTS}/{}", account["id"].as_str().unwrap());

        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"name": "BCA Utama", "status": "archived"})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["name"], "BCA Utama");
        assert_eq!(resp["data"]["status"], "archived");
        assert_eq!(resp["data"]["account_number"], "1234567890");

        // Restore. The ledger account and the currency are fixed.
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"status": "active", "gl_account_id": other, "currency": "USD"})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "active");
        assert_eq!(resp["data"]["gl_account_id"], bca);
        assert_eq!(resp["data"]["currency"], "IDR");

        for body in [
            json!({"name": " "}),
            json!({"bank_name": ""}),
            json!({"account_number": ""}),
            json!({"status": "closed"}),
        ] {
            let (status, resp) =
                call(&request, "PATCH", &path, token, Some(body.clone()), None).await;
            assert_eq!(status, 422, "{body}: {resp}");
        }
    })
    .await;
}
