use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::setup::{add, bank_account, ledger, CASH_ACCOUNTS};
use crate::requests::support::{call, token_for, token_without_tenant, AuthorizationStub};

#[tokio::test]
#[serial]
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let (owner, reader, manager, other) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let (tenant, elsewhere) = (Uuid::now_v7(), Uuid::now_v7());
        let _iam = AuthorizationStub::with_tenants(
            &[
                (
                    owner,
                    &[
                        "zerpto.accounting.accounts.manage",
                        "zerpto.accounting.cash.manage",
                    ],
                ),
                (reader, &["zerpto.accounting.cash.read"]),
                (manager, &["zerpto.accounting.cash.manage"]),
                (other, &["zerpto.accounting.accounts.manage"]),
            ],
            &[(tenant, "IDR"), (elsewhere, "IDR")],
        );
        let owner_token = token_for(&ctx, owner, tenant);
        let gl = ledger(&request, &owner_token, "1-1210", "asset").await;
        let free = ledger(&request, &owner_token, "1-1220", "asset").await;
        let account = add(&request, &owner_token, bank_account(&gl)).await;
        let path = format!("{CASH_ACCOUNTS}/{}", account["id"].as_str().unwrap());

        // `.read` reads but changes nothing.
        let reader_token = token_for(&ctx, reader, tenant);
        let (status, _) = call(&request, "GET", &path, &reader_token, None, None).await;
        assert_eq!(status, 200);
        for (method, target, body) in [
            ("POST", CASH_ACCOUNTS.to_string(), bank_account(&free)),
            ("PATCH", path.clone(), json!({"name": "Baru"})),
        ] {
            let (status, _) =
                call(&request, method, &target, &reader_token, Some(body), None).await;
            assert_eq!(status, 403, "{method}");
        }

        // Another company reaches neither the cash account nor the ledger.
        let manager_token = token_for(&ctx, manager, elsewhere);
        let (status, list) =
            call(&request, "GET", CASH_ACCOUNTS, &manager_token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
        let (status, _) = call(&request, "GET", &path, &manager_token, None, None).await;
        assert_eq!(status, 404);
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            &manager_token,
            Some(json!({"name": "Baru"})),
            None,
        )
        .await;
        assert_eq!(status, 404);
        let (status, _) = call(
            &request,
            "POST",
            CASH_ACCOUNTS,
            &manager_token,
            Some(bank_account(&free)),
            None,
        )
        .await;
        assert_eq!(status, 422);

        // No cash permission, and no company yet.
        let other_token = token_for(&ctx, other, tenant);
        let (status, _) = call(&request, "GET", CASH_ACCOUNTS, &other_token, None, None).await;
        assert_eq!(status, 403);
        let new_token = token_without_tenant(&ctx, Uuid::now_v7());
        let (status, _) = call(&request, "GET", CASH_ACCOUNTS, &new_token, None, None).await;
        assert_eq!(status, 403);
    })
    .await;
}
