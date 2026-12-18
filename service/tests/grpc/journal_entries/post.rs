use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::JournalPostingOutcome;

use super::ask::{account, post, request};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn posting_books_the_entry_and_repeating_answers_the_same_one() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let owner = Owner::sign_in(ctx);
    let tenant = owner.tenant;
    let receivable = account(&ctx.db, tenant, "1-1300").await;
    let revenue = account(&ctx.db, tenant, "4-1000").await;
    let source = Uuid::now_v7().to_string();
    let ask = || {
        request(
            &tenant.to_string(),
            &source,
            "2026-10-05",
            &receivable.id.to_string(),
            &revenue.id.to_string(),
            "1250000.00",
        )
    };

    let first = post(ctx, ask()).await.unwrap();
    assert_eq!(first.outcome(), JournalPostingOutcome::Posted);
    assert!(!first.replayed);
    assert!(first.journal_entry_id.is_some());
    assert!(first
        .journal_entry_number
        .as_deref()
        .unwrap()
        .starts_with("JE-2026-"));

    let again = post(ctx, ask()).await.unwrap();
    assert_eq!(again.outcome(), JournalPostingOutcome::Posted);
    assert!(again.replayed);
    assert_eq!(again.journal_entry_id, first.journal_entry_id);
    assert_eq!(again.journal_entry_number, first.journal_entry_number);
}

#[tokio::test]
#[serial]
async fn a_different_request_for_the_same_source_is_a_conflict() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let owner = Owner::sign_in(ctx);
    let tenant = owner.tenant.to_string();
    let receivable = account(&ctx.db, owner.tenant, "1-1300").await;
    let revenue = account(&ctx.db, owner.tenant, "4-1000").await;
    let (debit, credit) = (receivable.id.to_string(), revenue.id.to_string());
    let source = Uuid::now_v7().to_string();

    let first = post(
        ctx,
        request(&tenant, &source, "2026-10-05", &debit, &credit, "100.00"),
    )
    .await
    .unwrap();
    let changed = post(
        ctx,
        request(&tenant, &source, "2026-10-05", &debit, &credit, "200.00"),
    )
    .await
    .unwrap();
    assert_eq!(changed.outcome(), JournalPostingOutcome::SourceConflict);
    assert_eq!(changed.journal_entry_id, first.journal_entry_id);
    assert!(!changed.replayed);
}
