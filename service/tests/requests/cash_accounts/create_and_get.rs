use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::setup::{add, bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, Owner};

#[tokio::test]
#[serial]
async fn create_and_get_a_cash_account() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let bca = ledger(&request, token, "1-1210", "asset").await;
        let account = add(&request, token, bank_account(&bca)).await;
        assert!(account["id"].as_str().unwrap().starts_with("cash-"));
        assert_eq!(account["kind"], "bank");
        assert_eq!(account["name"], "BCA Operasional");
        assert_eq!(account["bank_name"], "Bank Central Asia");
        assert_eq!(account["account_number"], "1234567890");
        assert_eq!(account["currency"], "IDR");
        assert_eq!(account["gl_account_id"], bca);
        assert_eq!(account["status"], "active");
        assert_eq!(account["balance"], "0.00");
        assert!(account["created_at"].is_string());

        let path = format!("{CASH_ACCOUNTS}/{}", account["id"].as_str().unwrap());
        let (status, shown) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(status, 200, "{shown}");
        assert_eq!(shown["data"], account);
        for bad in ["cash-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("{CASH_ACCOUNTS}/{bad}"),
                token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 404, "{bad}");
        }

        // A cash box has no bank; what is sent is left out.
        let kas = ledger(&request, token, "1-1110", "asset").await;
        let mut body = bank_account(&kas);
        body["kind"] = json!("cash");
        let cash = add(&request, token, body).await;
        assert_eq!(cash["bank_name"], json!(null));
        assert_eq!(cash["account_number"], json!(null));
    })
    .await;
}
