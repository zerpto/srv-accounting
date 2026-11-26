use loco_rs::testing::prelude::*;
use serial_test::serial;
use zerpto_accounting::app::App;

use crate::requests::support::{call, Owner};

#[tokio::test]
#[serial]
async fn a_new_tenant_has_no_periods_and_paging_is_checked() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let (status, list) =
            call(&request, "GET", "/v1/gl/periods", &owner.token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(list["data"].as_array().unwrap().len(), 0);
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);

        for query in ["page=0", "per_page=0", "per_page=101"] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("/v1/gl/periods?{query}"),
                &owner.token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
