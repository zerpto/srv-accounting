use loco_rs::testing::prelude::*;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::setup::{bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, Owner};

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_creates_one_cash_account() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let gl = ledger(&request, token, "1-1210", "asset").await;
        let (status, first) = call(
            &request,
            "POST",
            CASH_ACCOUNTS,
            token,
            Some(bank_account(&gl)),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201, "{first}");
        let (status, again) = call(
            &request,
            "POST",
            CASH_ACCOUNTS,
            token,
            Some(bank_account(&gl)),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201, "{again}");
        assert_eq!(again["data"]["id"], first["data"]["id"]);
        let (_, list) = call(&request, "GET", CASH_ACCOUNTS, token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
    })
    .await;
}
