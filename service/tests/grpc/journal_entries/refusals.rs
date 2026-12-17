use chrono::NaiveDate;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_accounting::{app::App, models::periods};
use zerpto_proto::accounting::v1::JournalPostingOutcome;

use super::ask::{account, post, request};
use crate::requests::support::Owner;

#[tokio::test]
#[serial]
async fn a_closed_period_books_nothing_and_the_source_can_be_posted_later() {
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
    let period = periods::Model::find_or_open(
        &ctx.db,
        owner.tenant,
        NaiveDate::from_ymd_opt(2026, 9, 10).unwrap(),
    )
    .await
    .unwrap();
    period.close(&ctx.db).await.unwrap().unwrap();
    let source = Uuid::now_v7().to_string();

    let refused = post(
        ctx,
        request(&tenant, &source, "2026-09-30", &debit, &credit, "10.00"),
    )
    .await
    .unwrap();
    assert_eq!(refused.outcome(), JournalPostingOutcome::PeriodClosed);
    assert!(refused.journal_entry_id.is_none());

    let later = post(
        ctx,
        request(&tenant, &source, "2026-10-01", &debit, &credit, "10.00"),
    )
    .await
    .unwrap();
    assert_eq!(later.outcome(), JournalPostingOutcome::Posted);
}

#[tokio::test]
#[serial]
async fn unknown_and_unpostable_accounts_are_named() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let owner = Owner::sign_in(ctx);
    let tenant = owner.tenant.to_string();
    let good = account(&ctx.db, owner.tenant, "1-1300").await;
    let archived = account(&ctx.db, owner.tenant, "4-1000").await;
    archived.clone().archive(&ctx.db).await.unwrap().unwrap();
    let unknown = Uuid::now_v7().to_string();

    let response = post(
        ctx,
        request(
            &tenant,
            &Uuid::now_v7().to_string(),
            "2026-10-05",
            &good.id.to_string(),
            &unknown,
            "10.00",
        ),
    )
    .await
    .unwrap();
    assert_eq!(response.outcome(), JournalPostingOutcome::UnknownAccount);
    assert_eq!(response.rejected_account_ids, vec![unknown]);

    let response = post(
        ctx,
        request(
            &tenant,
            &Uuid::now_v7().to_string(),
            "2026-10-05",
            &good.id.to_string(),
            &archived.id.to_string(),
            "10.00",
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        response.outcome(),
        JournalPostingOutcome::AccountNotPostable
    );
    assert_eq!(response.rejected_account_ids, vec![archived.id.to_string()]);
}

#[tokio::test]
#[serial]
async fn another_currency_than_the_base_currency_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let owner = Owner::sign_in(ctx);
    let debit = account(&ctx.db, owner.tenant, "1-1300")
        .await
        .id
        .to_string();
    let credit = account(&ctx.db, owner.tenant, "4-1000")
        .await
        .id
        .to_string();
    let mut ask = request(
        &owner.tenant.to_string(),
        &Uuid::now_v7().to_string(),
        "2026-10-05",
        &debit,
        &credit,
        "10.00",
    );
    ask.currency = "USD".to_string();
    let response = post(ctx, ask).await.unwrap();
    assert_eq!(response.outcome(), JournalPostingOutcome::CurrencyMismatch);
}
