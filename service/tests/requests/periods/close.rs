use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_accounting::app::App;

use crate::requests::{
    journal::{
        call::JOURNAL,
        setup::{account, body, post},
    },
    support::{call, Owner},
};

const PERIODS: &str = "/v1/gl/periods";

#[tokio::test]
#[serial]
async fn periods_close_in_order_and_stay_closed() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let kas = account(&request, token, "1-1000", "asset").await;
        let modal = account(&request, token, "3-1000", "equity").await;
        for date in ["2026-09-10", "2026-10-05"] {
            post(&request, token, body(date, &kas, &modal, "10")).await;
        }

        let (_, list) = call(&request, "GET", PERIODS, token, None, None).await;
        let periods = list["data"].as_array().unwrap();
        assert_eq!(periods.len(), 2);
        assert_eq!(periods[0]["name"], "2026-09");
        assert_eq!(periods[0]["start_date"], "2026-09-01");
        assert_eq!(periods[0]["end_date"], "2026-09-30");
        assert_eq!(periods[0]["closed_at"], json!(null));
        let (september, october) = (
            periods[0]["id"].as_str().unwrap(),
            periods[1]["id"].as_str().unwrap(),
        );
        let close = |id: &str| format!("{PERIODS}/{id}/close");

        // October first: September is still open.
        let (status, _) = call(&request, "POST", &close(october), token, None, None).await;
        assert_eq!(status, 422);

        let (status, closed) = call(&request, "POST", &close(september), token, None, None).await;
        assert_eq!(status, 200, "{closed}");
        assert_eq!(closed["data"]["status"], "closed");
        assert!(closed["data"]["closed_at"].is_string());
        assert_eq!(closed["meta"], json!({}));

        let (status, _) = call(&request, "POST", &close(september), token, None, None).await;
        assert_eq!(status, 409, "already closed");

        // Nothing more can be posted into a closed period.
        let (status, _) = call(
            &request,
            "POST",
            JOURNAL,
            token,
            Some(body("2026-09-20", &kas, &modal, "10")),
            None,
        )
        .await;
        assert_eq!(status, 422);

        let (status, _) = call(&request, "POST", &close(october), token, None, None).await;
        assert_eq!(status, 200);

        let missing = close("per-00000000-0000-0000-0000-000000000000");
        let (status, _) = call(&request, "POST", &missing, token, None, None).await;
        assert_eq!(status, 404);
    })
    .await;
}
