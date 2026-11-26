use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::{
    call::{call, JOURNAL},
    setup::{account, body},
};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn invalid_entries_are_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        let good = body("2026-10-05", &kas, &modal, "100");

        let mut unbalanced = good.clone();
        unbalanced["lines"][1]["credit"] = json!("99.00");
        let mut one_line = good.clone();
        one_line["lines"].as_array_mut().unwrap().pop();
        let mut both_sides = good.clone();
        both_sides["lines"][0]["credit"] = json!("5.00");
        let mut neither = good.clone();
        neither["lines"][0]["debit"] = json!("0");
        let mut float = good.clone();
        float["lines"][0]["debit"] = json!(100.0);
        let mut too_precise = good.clone();
        too_precise["lines"][0]["debit"] = json!("100.005");
        let mut bad_date = good.clone();
        bad_date["date"] = json!("05-10-2026");
        let mut blank = good.clone();
        blank["description"] = json!("  ");
        let mut currency = good.clone();
        currency["currency"] = json!("RUPIAH");
        let mut bad_account = good.clone();
        bad_account["lines"][0]["account_id"] = json!("per-1");

        for (name, entry) in [
            ("unbalanced", unbalanced),
            ("one line", one_line),
            ("both sides", both_sides),
            ("neither side", neither),
            ("float", float),
            ("too precise", too_precise),
            ("bad date", bad_date),
            ("blank description", blank),
            ("bad currency", currency),
            ("bad account id", bad_account),
        ] {
            let (status, resp) =
                call(&request, "POST", JOURNAL, token, Some(entry), None).await;
            assert_eq!(status, 422, "{name}: {resp}");
        }
        let (_, list) = call(&request, "GET", JOURNAL, token, None, None).await;
        assert_eq!(list["data"], json!([]), "nothing was posted");
    })
    .await;
}
