use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::{
    call::{call, JOURNAL},
    setup::{account, body},
};
use crate::requests::support::{token_for, AuthorizationStub, Owner};

#[tokio::test]
#[serial]
async fn an_entry_must_be_in_the_base_currency() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        let mut entry = body("2026-10-05", &kas, &modal, "100");
        entry["currency"] = json!("usd");
        let (status, resp) = call(&request, "POST", JOURNAL, token, Some(entry), None).await;
        assert_eq!(status, 422, "{resp}");
    })
    .await;
}

fn unposted_entry() -> serde_json::Value {
    body(
        "2026-10-05",
        "acc-00000000-0000-0000-0000-000000000001",
        "acc-00000000-0000-0000-0000-000000000002",
        "100",
    )
}

#[tokio::test]
#[serial]
async fn a_tenant_iam_does_not_know_is_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let _iam =
            AuthorizationStub::with_tenants(&[(user, &["zerpto.accounting.journal.manage"])], &[]);
        let token = token_for(&ctx, user, tenant);
        let (status, _) = call(
            &request,
            "POST",
            JOURNAL,
            &token,
            Some(unposted_entry()),
            None,
        )
        .await;
        assert_eq!(status, 403);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_unreachable_tenants_service_fails_closed() {
    request::<App, _, _>(|request, ctx| async move {
        // `Tenants` is not served at all: fail closed.
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let _iam = AuthorizationStub::start(&[(user, &["zerpto.accounting.journal.manage"])]);
        let token = token_for(&ctx, user, tenant);
        let (status, _) = call(
            &request,
            "POST",
            JOURNAL,
            &token,
            Some(unposted_entry()),
            None,
        )
        .await;
        assert_eq!(status, 503);
    })
    .await;
}
