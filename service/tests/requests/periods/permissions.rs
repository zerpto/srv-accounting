use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;

use crate::requests::support::{call, token_for, AuthorizationStub};

#[tokio::test]
#[serial]
async fn closing_needs_manage_and_reading_needs_read_or_manage() {
    request::<App, _, _>(|request, ctx| async move {
        let (reader, none) = (Uuid::now_v7(), Uuid::now_v7());
        let _iam = AuthorizationStub::start(&[
            (reader, &["zerpto.accounting.periods.read"]),
            (none, &["zerpto.accounting.journal.manage"]),
        ]);
        let tenant = Uuid::now_v7();
        let reader_token = token_for(&ctx, reader, tenant);
        let (status, _) = call(&request, "GET", "/v1/gl/periods", &reader_token, None, None).await;
        assert_eq!(status, 200);
        let close = "/v1/gl/periods/per-00000000-0000-0000-0000-000000000000/close";
        let (status, _) = call(&request, "POST", close, &reader_token, None, None).await;
        assert_eq!(status, 403);

        let none_token = token_for(&ctx, none, tenant);
        let (status, _) = call(&request, "GET", "/v1/gl/periods", &none_token, None, None).await;
        assert_eq!(status, 403);
        assert_eq!(request.get("/v1/gl/periods").await.status_code(), 401);
    })
    .await;
}
