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
async fn patch_changes_only_what_is_sent() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let account = add(
            &request,
            token,
            json!({"code": "1-1100", "name": "Kas", "type": "asset", "description": "Cash"}),
        )
        .await;
        let path = format!("{ACCOUNTS}/{}", account["id"].as_str().unwrap());

        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"name": "Kas Besar"})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["name"], "Kas Besar");
        assert_eq!(resp["data"]["description"], "Cash", "left alone");

        // `null` clears; the code and the type are not changeable.
        let (_, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"description": null, "code": "9-9999", "type": "expense"})),
            None,
        )
        .await;
        assert_eq!(resp["data"]["description"], json!(null));
        assert_eq!(resp["data"]["code"], "1-1100");
        assert_eq!(resp["data"]["type"], "asset");

        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"name": "K"})),
            None,
        )
        .await;
        assert_eq!(status, 422);
    })
    .await;
}
