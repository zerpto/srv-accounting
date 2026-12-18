use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::{JournalPostingOutcome, JournalSourceType};

use super::ask::{account, post, request, reverse};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn a_reversed_source_cannot_be_posted_again() {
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
    let ask = || request(&tenant, &source, "2026-10-05", &debit, &credit, "10.00");

    let first = post(ctx, ask()).await.unwrap();
    reverse(ctx, &tenant, &source, "2026-10-06").await.unwrap();

    let again = post(ctx, ask()).await.unwrap();
    assert_eq!(again.outcome(), JournalPostingOutcome::SourceReversed);
    assert_eq!(again.journal_entry_id, first.journal_entry_id);
}

#[tokio::test]
#[serial]
async fn the_same_document_id_of_another_type_or_tenant_is_its_own_source() {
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

    let invoice = post(
        ctx,
        request(&tenant, &source, "2026-10-05", &debit, &credit, "10.00"),
    )
    .await
    .unwrap();
    let mut bill = request(&tenant, &source, "2026-10-05", &debit, &credit, "10.00");
    bill.source_type = JournalSourceType::ApInvoice.into();
    let bill = post(ctx, bill).await.unwrap();
    assert_eq!(bill.outcome(), JournalPostingOutcome::Posted);
    assert!(!bill.replayed);
    assert_ne!(bill.journal_entry_id, invoice.journal_entry_id);
}
