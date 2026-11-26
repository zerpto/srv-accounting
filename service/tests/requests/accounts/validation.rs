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
async fn invalid_input_is_refused_and_a_code_is_unique() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        for body in [
            json!({"code": "", "name": "Kas", "type": "asset"}),
            json!({"code": "1", "name": "K", "type": "asset"}),
            json!({"code": "1", "name": "Kas", "type": "income"}),
            json!({"code": "1", "name": "Kas", "type": "asset", "parent_id": "per-1"}),
            json!({"name": "Kas", "type": "asset"}),
        ] {
            let (status, resp) =
                call(&request, "POST", ACCOUNTS, &owner.token, Some(body), None).await;
            assert_eq!(status, 422, "{resp}");
        }

        add(
            &request,
            &owner.token,
            json!({"code": "1-1100", "name": "Kas", "type": "asset"}),
        )
        .await;
        let (status, _) = call(
            &request,
            "POST",
            ACCOUNTS,
            &owner.token,
            Some(json!({"code": "1-1100", "name": "Bank", "type": "asset"})),
            None,
        )
        .await;
        assert_eq!(status, 409);
    })
    .await;
}
