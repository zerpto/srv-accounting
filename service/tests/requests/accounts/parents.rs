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
async fn a_parent_is_a_header_of_the_same_type() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let header = add(
            &request,
            token,
            json!({"code": "1-0000", "name": "Aset", "type": "asset", "is_postable": false}),
        )
        .await;
        let postable = add(
            &request,
            token,
            json!({"code": "1-1000", "name": "Kas", "type": "asset"}),
        )
        .await;
        let liability_header = add(
            &request,
            token,
            json!({"code": "2-0000", "name": "Liabilitas", "type": "liability",
                   "is_postable": false}),
        )
        .await;

        let child = |code: &str, parent: &serde_json::Value| {
            json!({"code": code, "name": "Anak", "type": "asset", "parent_id": parent["id"]})
        };
        // Under a header of the same type.
        let (status, ok) = call(
            &request,
            "POST",
            ACCOUNTS,
            token,
            Some(child("1-1100", &header)),
            None,
        )
        .await;
        assert_eq!(status, 201, "{ok}");
        assert_eq!(ok["data"]["parent_id"], header["id"]);
        // Under an account that takes postings, of another type, or unknown.
        for (code, parent) in [
            ("1-1200", &postable),
            ("1-1300", &liability_header),
            ("1-1400", &json!({"id": "acc-00000000-0000-0000-0000-000000000000"})),
        ] {
            let (status, resp) =
                call(&request, "POST", ACCOUNTS, token, Some(child(code, parent)), None).await;
            assert_eq!(status, 422, "{code}: {resp}");
        }

        // A header cannot move under its own child.
        let path = format!("{ACCOUNTS}/{}", header["id"].as_str().unwrap());
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"parent_id": ok["data"]["id"]})),
            None,
        )
        .await;
        assert_eq!(status, 422);
    })
    .await;
}

