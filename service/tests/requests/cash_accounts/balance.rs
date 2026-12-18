use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::setup::{add, bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, Owner};

#[tokio::test]
#[serial]
async fn the_balance_is_that_of_the_ledger_up_to_today() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let bank = ledger(&request, token, "1-1210", "asset").await;
        let capital = ledger(&request, token, "3-1100", "equity").await;
        let account = add(&request, token, bank_account(&bank)).await;

        // In, out, and one that has not happened yet.
        for (date, debit, credit, amount) in [
            ("2026-10-05", &bank, &capital, "1500000"),
            ("2026-10-06", &capital, &bank, "250000.50"),
            ("2099-01-01", &bank, &capital, "7"),
        ] {
            let body = json!({
                "date": date,
                "description": "Modal",
                "currency": "IDR",
                "lines": [
                    {"account_id": debit, "debit": amount, "credit": "0.00"},
                    {"account_id": credit, "debit": "0.00", "credit": amount},
                ],
            });
            let (status, resp) = call(
                &request,
                "POST",
                "/v1/gl/journal-entries",
                token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(status, 201, "{resp}");
        }

        let path = format!("{CASH_ACCOUNTS}/{}", account["id"].as_str().unwrap());
        let (_, shown) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(shown["data"]["balance"], "1249999.50");
        let (_, listed) = call(&request, "GET", CASH_ACCOUNTS, token, None, None).await;
        assert_eq!(listed["data"][0]["balance"], "1249999.50");
    })
    .await;
}
