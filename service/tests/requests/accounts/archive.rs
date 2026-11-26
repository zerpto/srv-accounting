use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use super::{
    add::add,
    call::{call, ACCOUNTS},
};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn an_account_is_archived_not_deleted() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let header = add(
            &request,
            token,
            json!({"code": "1-0000", "name": "Aset", "type": "asset", "is_postable": false}),
        )
        .await;
        let child = add(
            &request,
            token,
            json!({"code": "1-1000", "name": "Kas", "type": "asset",
                   "parent_id": header["id"]}),
        )
        .await;
        let header_path = format!("{ACCOUNTS}/{}", header["id"].as_str().unwrap());
        let child_path = format!("{ACCOUNTS}/{}", child["id"].as_str().unwrap());

        // Not while an active account sits below it.
        let (status, _) = call(&request, "DELETE", &header_path, token, None, None).await;
        assert_eq!(status, 409);

        let (status, _) = call(&request, "DELETE", &child_path, token, None, None).await;
        assert_eq!(status, 204);
        let (status, _) = call(&request, "DELETE", &header_path, token, None, None).await;
        assert_eq!(status, 204);

        // Still readable, and listed, with the status archived.
        let (status, got) = call(&request, "GET", &child_path, token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"]["status"], "archived");
        let (_, list) = call(&request, "GET", ACCOUNTS, token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 2);

        // Archiving twice changes nothing.
        let (status, _) = call(&request, "DELETE", &child_path, token, None, None).await;
        assert_eq!(status, 204);
    })
    .await;
}
