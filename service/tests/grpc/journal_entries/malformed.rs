use loco_rs::{app::AppContext, testing::prelude::*};
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::{JournalSourceType, PostJournalEntryRequest};

use super::ask::{account, line, post, request, reverse};
use crate::requests::support::Owner;

async fn refused(ctx: &AppContext, ask: PostJournalEntryRequest, what: &str) {
    let status = post(ctx, ask).await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument, "{what}");
}

#[tokio::test]
#[serial]
async fn a_request_that_breaks_the_contract_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let owner = Owner::sign_in(ctx);
    let tenant = owner.tenant.to_string();
    let debit = account(&ctx.db, owner.tenant, "1-1300")
        .await
        .id
        .to_string();
    let credit = account(&ctx.db, owner.tenant, "4-1000")
        .await
        .id
        .to_string();
    let source = Uuid::now_v7().to_string();
    let good = || request(&tenant, &source, "2026-10-05", &debit, &credit, "10.00");

    let mut ask = good();
    ask.tenant_id = format!("ten-{tenant}");
    refused(ctx, ask, "prefixed tenant").await;

    let mut ask = good();
    ask.source_id = "nonsense".to_string();
    refused(ctx, ask, "source id").await;

    let mut ask = good();
    ask.source_type = JournalSourceType::Unspecified.into();
    refused(ctx, ask, "unspecified source type").await;

    for date in ["", "2026-02-30", "05/10/2026"] {
        let mut ask = good();
        ask.date = date.to_string();
        refused(ctx, ask, date).await;
    }

    let mut ask = good();
    ask.description = "  ".to_string();
    refused(ctx, ask, "empty description").await;
    let mut ask = good();
    ask.description = "x".repeat(501);
    refused(ctx, ask, "long description").await;

    let mut ask = good();
    ask.lines.truncate(1);
    refused(ctx, ask, "one line").await;

    let mut ask = good();
    ask.lines[0].debit = "10.001".to_string();
    refused(ctx, ask, "three decimals").await;
    for amount in ["-5.00", "1e3", "abc", "", "5."] {
        let mut ask = good();
        ask.lines[0].debit = amount.to_string();
        refused(ctx, ask, amount).await;
    }

    // Unbalanced.
    let mut ask = good();
    ask.lines[1] = line(&credit, "0.00", "9.00");
    refused(ctx, ask, "unbalanced").await;
    // Both sides above zero on a line.
    let mut ask = good();
    ask.lines[0] = line(&debit, "10.00", "10.00");
    refused(ctx, ask, "both sides").await;
    // Neither side above zero.
    let mut ask = good();
    ask.lines[0] = line(&debit, "0.00", "0.00");
    refused(ctx, ask, "no side").await;

    let status = reverse(ctx, &tenant, "nonsense", "2026-10-05")
        .await
        .unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    let status = reverse(ctx, &tenant, &source, "2026-13-01")
        .await
        .unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
}
