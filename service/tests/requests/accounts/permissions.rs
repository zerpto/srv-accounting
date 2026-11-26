use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::{
    add::add,
    call::{call, ACCOUNTS},
};
use crate::requests::support::{token_for, token_without_tenant, AuthorizationStub};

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
        let _authorization = AuthorizationStub::start(&[
            (owner, &["zerpto.accounting.accounts.manage"]),
            (reader, &["zerpto.accounting.accounts.read"]),
            (manager, &["zerpto.accounting.accounts.manage"]),
            (other, &["zerpto.accounting.journal.manage"]),
        ]);
        let tenant = Uuid::now_v7();
        let owner_token = token_for(&ctx, owner, tenant);
        let account = add(
            &request,
            &owner_token,
            json!({"code": "1-1100", "name": "Kas", "type": "asset"}),
        )
        .await;
        let path = format!("{ACCOUNTS}/{}", account["id"].as_str().unwrap());

        // `.read` reads but changes nothing.
        let reader_token = token_for(&ctx, reader, tenant);
        let (status, _) = call(&request, "GET", &path, &reader_token, None, None).await;
        assert_eq!(status, 200);
        for (method, target, body) in [
            (
                "POST",
                ACCOUNTS.to_string(),
                Some(json!({"code": "X", "name": "Kas", "type": "asset"})),
            ),
            ("PATCH", path.clone(), Some(json!({"name": "Kas Kecil"}))),
            ("DELETE", path.clone(), None),
        ] {
            let (status, _) = call(&request, method, &target, &reader_token, body, None).await;
            assert_eq!(status, 403, "{method} {target}");
        }

        // `.manage` alone reads and writes, but only in its own tenant.
        let manager_token = token_for(&ctx, manager, Uuid::now_v7());
        let (status, list) = call(&request, "GET", ACCOUNTS, &manager_token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
        for (method, body) in [
            ("GET", None),
            ("PATCH", Some(json!({"name": "Kas Kecil"}))),
            ("DELETE", None),
        ] {
            let (status, _) = call(&request, method, &path, &manager_token, body, None).await;
            assert_eq!(status, 404, "{method}");
        }

        // No account permission at all, and no tenant yet.
        let other_token = token_for(&ctx, other, tenant);
        let (status, _) = call(&request, "GET", ACCOUNTS, &other_token, None, None).await;
        assert_eq!(status, 403);
        let new_token = token_without_tenant(&ctx, Uuid::now_v7());
        let (status, _) = call(&request, "GET", ACCOUNTS, &new_token, None, None).await;
        assert_eq!(status, 403);
    })
    .await;
}
