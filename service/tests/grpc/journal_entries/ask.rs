use loco_rs::prelude::*;
use tonic::Status;
use zerpto_accounting::{
    grpc::journal_entries::JournalEntriesService,
    models::accounts::{self, AccountType, NewAccount},
};
use zerpto_proto::accounting::v1::{
    journal_entries_server::JournalEntries, JournalLine, JournalSourceType,
    PostJournalEntryRequest, PostJournalEntryResponse, ReverseJournalEntryRequest,
    ReverseJournalEntryResponse,
};

/// An account of the tenant that accepts postings.
pub async fn account(db: &DatabaseConnection, tenant: Uuid, code: &str) -> accounts::Model {
    accounts::Model::create_in_tenant(
        db,
        tenant,
        NewAccount {
            code: code.to_string(),
            name: format!("Akun {code}"),
            description: None,
            account_type: AccountType::Asset,
            parent_id: None,
            is_postable: true,
        },
    )
    .await
    .unwrap()
    .unwrap()
}

/// A line debiting or crediting `amount` ("0.00" on the other side).
pub fn line(account_id: &str, debit: &str, credit: &str) -> JournalLine {
    JournalLine {
        account_id: account_id.to_string(),
        description: None,
        debit: debit.to_string(),
        credit: credit.to_string(),
    }
}

/// A balanced request for an AR invoice moving `amount` from `credit` to `debit`.
pub fn request(
    tenant: &str,
    source_id: &str,
    date: &str,
    debit: &str,
    credit: &str,
    amount: &str,
) -> PostJournalEntryRequest {
    PostJournalEntryRequest {
        tenant_id: tenant.to_string(),
        source_type: JournalSourceType::ArInvoice.into(),
        source_id: source_id.to_string(),
        date: date.to_string(),
        description: "Customer invoice INV-1".to_string(),
        currency: "IDR".to_string(),
        lines: vec![
            line(debit, amount, "0.00"),
            line(credit, "0.00", amount),
        ],
    }
}

/// `PostJournalEntry` as a caller sees it, without a network (IAM's `Tenants`
/// is the stand-in the test started).
pub async fn post(
    ctx: &AppContext,
    request: PostJournalEntryRequest,
) -> Result<PostJournalEntryResponse, Status> {
    JournalEntriesService::new(ctx.clone())
        .post_journal_entry(tonic::Request::new(request))
        .await
        .map(tonic::Response::into_inner)
}

/// `ReverseJournalEntry` as a caller sees it, without a network.
pub async fn reverse(
    ctx: &AppContext,
    tenant: &str,
    source_id: &str,
    date: &str,
) -> Result<ReverseJournalEntryResponse, Status> {
    JournalEntriesService::new(ctx.clone())
        .reverse_journal_entry(tonic::Request::new(ReverseJournalEntryRequest {
            tenant_id: tenant.to_string(),
            source_type: JournalSourceType::ArInvoice.into(),
            source_id: source_id.to_string(),
            date: date.to_string(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
