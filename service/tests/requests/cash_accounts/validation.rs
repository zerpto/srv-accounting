use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_accounting::app::App;

use super::setup::{add, bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, Owner};

type Change = Box<dyn Fn(&mut Value)>;

#[tokio::test]
#[serial]
async fn create_validates_the_input() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let bca = ledger(&request, token, "1-1210", "asset").await;
        let free = ledger(&request, token, "1-1220", "asset").await;
        let revenue = ledger(&request, token, "4-1100", "revenue").await;
        add(&request, token, bank_account(&bca)).await;

        let cases: Vec<(Change, u16)> = vec![
            (Box::new(|b| b["kind"] = json!("card")), 422),
            (Box::new(|b| b["name"] = json!(" ")), 422),
            (Box::new(|b| b["bank_name"] = json!("")), 422),
            (Box::new(|b| b["bank_name"] = json!(null)), 422),
            (
                Box::new(|b| b["account_number"] = json!("9".repeat(65))),
                422,
            ),
            (Box::new(|b| b["currency"] = json!("us")), 422),
            (Box::new(|b| b["currency"] = json!("USD")), 422),
            (Box::new(|b| b["gl_account_id"] = json!("nonsense")), 422),
            (
                Box::new(|b| {
                    b["gl_account_id"] = json!("acc-00000000-0000-0000-0000-000000000000");
                }),
                422,
            ),
            (Box::new(move |b| b["gl_account_id"] = json!(revenue)), 422),
            (Box::new(move |b| b["gl_account_id"] = json!(bca)), 409),
        ];
        for (index, (change, expected)) in cases.into_iter().enumerate() {
            let mut body = bank_account(&free);
            change(&mut body);
            let (status, resp) =
                call(&request, "POST", CASH_ACCOUNTS, token, Some(body), None).await;
            assert_eq!(status, expected, "case {index}: {resp}");
        }
    })
    .await;
}
