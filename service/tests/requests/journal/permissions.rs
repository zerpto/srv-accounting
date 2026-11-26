use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;

use super::{
    call::{call, JOURNAL},
    setup::body,
};
use crate::requests::support::{token_for, AuthorizationStub};

#[tokio::test]
#[serial]
async fn reading_needs_read_or_manage_and_writing_needs_manage() {
    request::<App, _, _>(|request, ctx| async move {
        let (reader, none) = (Uuid::now_v7(), Uuid::now_v7());
        let _iam = AuthorizationStub::start(&[
            (reader, &["zerpto.accounting.journal.read"]),
            (none, &["zerpto.accounting.accounts.manage"]),
        ]);
        let tenant = Uuid::now_v7();
        let reader_token = token_for(&ctx, reader, tenant);
        let (status, _) = call(&request, "GET", JOURNAL, &reader_token, None, None).await;
        assert_eq!(status, 200);

        let entry = body(
            "2026-10-05",
            "acc-00000000-0000-0000-0000-000000000001",
            "acc-00000000-0000-0000-0000-000000000002",
            "1",
        );
        let (status, _) = call(&request, "POST", JOURNAL, &reader_token, Some(entry), None).await;
        assert_eq!(status, 403);
        let one = format!("{JOURNAL}/jen-00000000-0000-0000-0000-000000000000/reverse");
        let (status, _) = call(&request, "POST", &one, &reader_token, None, None).await;
        assert_eq!(status, 403);

        let none_token = token_for(&ctx, none, tenant);
        let (status, _) = call(&request, "GET", JOURNAL, &none_token, None, None).await;
        assert_eq!(status, 403);
    })
    .await;
}
