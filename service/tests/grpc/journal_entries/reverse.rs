use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::{JournalPostingOutcome, JournalReversalOutcome};

use super::ask::{account, post, request, reverse};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn reversing_books_the_swapped_entry_once_and_repeating_replays_it() {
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
    let posted = post(
        ctx,
        request(&tenant, &source, "2026-10-05", &debit, &credit, "10.00"),
    )
    .await
    .unwrap();
    assert_eq!(posted.outcome(), JournalPostingOutcome::Posted);

    let first = reverse(ctx, &tenant, &source, "2026-10-06").await.unwrap();
    assert_eq!(first.outcome(), JournalReversalOutcome::Reversed);
    assert!(!first.replayed);
    assert_eq!(first.journal_entry_id, posted.journal_entry_id);
    assert!(first.reversal_entry_id.is_some());
    assert!(first.reversal_entry_number.is_some());

    // Whatever date the repeat carries, it answers the first reversal.
    let again = reverse(ctx, &tenant, &source, "2026-11-20").await.unwrap();
    assert_eq!(again.outcome(), JournalReversalOutcome::Reversed);
    assert!(again.replayed);
    assert_eq!(again.reversal_entry_id, first.reversal_entry_id);
    assert_eq!(again.reversal_entry_number, first.reversal_entry_number);
}

#[tokio::test]
#[serial]
async fn a_source_without_an_entry_is_not_found() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let owner = Owner::sign_in(ctx);
    let response = reverse(
        ctx,
        &owner.tenant.to_string(),
        &Uuid::now_v7().to_string(),
        "2026-10-06",
    )
    .await
    .unwrap();
    assert_eq!(response.outcome(), JournalReversalOutcome::NotFound);
    assert!(response.journal_entry_id.is_none());
}
