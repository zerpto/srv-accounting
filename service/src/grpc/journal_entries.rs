//! Serves `zerpto.accounting.v1.JournalEntries`: `PostJournalEntry` and
//! `ReverseJournalEntry`.

use std::str::FromStr;

use chrono::NaiveDate;
use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_proto::accounting::v1::{
    journal_entries_server::JournalEntries, JournalPostingOutcome, JournalReversalOutcome,
    JournalSourceType, PostJournalEntryRequest, PostJournalEntryResponse,
    ReverseJournalEntryRequest, ReverseJournalEntryResponse,
};

use super::{parse_uuid::parse_uuid, tenants};
use crate::models::journal_entries::{
    self, EntryError, NewLine, Posting, SourcePost, SourceReversal,
};

/// Lines an entry may have (the contract).
const MIN_LINES: usize = 2;
const MAX_LINES: usize = 500;
/// Characters a description may have (the contract).
const MAX_DESCRIPTION: usize = 500;
/// Digits before the decimal point an amount may have (the column is
/// `numeric(19, 2)`).
const MAX_INTEGER_DIGITS: usize = 17;

/// The `JournalEntries` gRPC service.
///
/// A refusal that is a business answer (closed period, unusable account,
/// another currency, a source in conflict) is an outcome in a successful
/// response and books nothing. A request that breaks a rule of the contract is
/// `INVALID_ARGUMENT`; a failed query is `INTERNAL`, and IAM not answering
/// (the base currency is asked every time) is `UNAVAILABLE`; the caller repeats
/// the same request. Everything is scoped by `tenant_id`. Entries are booked
/// by the same code as the REST journal (`journal_entries::Model::post_in`).
pub struct JournalEntriesService {
    ctx: AppContext,
}

impl JournalEntriesService {
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }
}

/// The value stored in `journal_entries.source` for a source type.
fn source_name(source_type: i32) -> Result<&'static str, Status> {
    match JournalSourceType::try_from(source_type) {
        Ok(JournalSourceType::ArInvoice) => Ok("ar_invoice"),
        Ok(JournalSourceType::ApInvoice) => Ok("ap_invoice"),
        Ok(JournalSourceType::ApPaymentAllocation) => Ok("ap_payment_allocation"),
        Ok(JournalSourceType::ArPayment) => Ok("ar_payment"),
        Ok(JournalSourceType::ApPayment) => Ok("ap_payment"),
        Ok(JournalSourceType::Unspecified) | Err(_) => Err(Status::invalid_argument(
            "source_type must be a known source type",
        )),
    }
}

fn parse_date(value: &str) -> Result<NaiveDate, Status> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| Status::invalid_argument("date must be a YYYY-MM-DD date"))
}

/// A non-negative decimal string with at most two decimals, like `1250.50`.
fn parse_amount(field: &str, value: &str) -> Result<Decimal, Status> {
    let invalid = || Status::invalid_argument(format!("{field} must be a decimal string"));
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty()
        || whole.len() > MAX_INTEGER_DIGITS
        || fraction.len() > 2
        || !digits(whole)
        || !digits(fraction)
        || (value.contains('.') && fraction.is_empty())
    {
        return Err(invalid());
    }
    Decimal::from_str(value).map_err(|_| invalid())
}

fn parse_lines(
    lines: &[zerpto_proto::accounting::v1::JournalLine],
) -> Result<Vec<NewLine>, Status> {
    if !(MIN_LINES..=MAX_LINES).contains(&lines.len()) {
        return Err(Status::invalid_argument(
            "lines must have at least 2 and at most 500 entries",
        ));
    }
    let mut parsed = Vec::with_capacity(lines.len());
    for line in lines {
        let debit = parse_amount("debit", &line.debit)?;
        let credit = parse_amount("credit", &line.credit)?;
        if (debit > Decimal::ZERO) == (credit > Decimal::ZERO) {
            return Err(Status::invalid_argument(
                "exactly one of debit and credit must be above zero on a line",
            ));
        }
        parsed.push(NewLine {
            account_id: parse_uuid("lines.account_id", &line.account_id)?,
            description: line.description.clone(),
            debit,
            credit,
        });
    }
    let debits: Decimal = parsed.iter().map(|l| l.debit).sum();
    let credits: Decimal = parsed.iter().map(|l| l.credit).sum();
    if debits != credits {
        return Err(Status::invalid_argument(
            "total debits must equal total credits",
        ));
    }
    Ok(parsed)
}

fn internal(what: &str, err: &impl std::fmt::Display) -> Status {
    tracing::error!(error = %err, "{what} failed");
    Status::internal("The journal entry could not be booked.")
}

fn posting_response(outcome: JournalPostingOutcome) -> PostJournalEntryResponse {
    PostJournalEntryResponse {
        outcome: outcome.into(),
        ..Default::default()
    }
}

fn existing_entry(
    outcome: JournalPostingOutcome,
    entry: &journal_entries::Model,
) -> PostJournalEntryResponse {
    PostJournalEntryResponse {
        outcome: outcome.into(),
        journal_entry_id: Some(entry.id.to_string()),
        journal_entry_number: Some(entry.number.clone()),
        ..Default::default()
    }
}

fn refusal(error: EntryError) -> Result<PostJournalEntryResponse, Status> {
    match error {
        EntryError::PeriodClosed => Ok(posting_response(JournalPostingOutcome::PeriodClosed)),
        EntryError::CurrencyMismatch => {
            Ok(posting_response(JournalPostingOutcome::CurrencyMismatch))
        }
        // Checked before; a ledger that disagrees is a server fault.
        EntryError::UnknownAccount => Ok(posting_response(JournalPostingOutcome::UnknownAccount)),
        EntryError::AccountNotPostable => {
            Ok(posting_response(JournalPostingOutcome::AccountNotPostable))
        }
        EntryError::Unbalanced | EntryError::AlreadyReversed | EntryError::HasSource => {
            Err(Status::internal("The journal entry could not be booked."))
        }
    }
}

#[tonic::async_trait]
impl JournalEntries for JournalEntriesService {
    async fn post_journal_entry(
        &self,
        request: Request<PostJournalEntryRequest>,
    ) -> Result<Response<PostJournalEntryResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = parse_uuid("tenant_id", &request.tenant_id)?;
        let source = source_name(request.source_type)?;
        let source_id = parse_uuid("source_id", &request.source_id)?;
        let date = parse_date(&request.date)?;
        let description = request.description.trim();
        if description.is_empty() || description.chars().count() > MAX_DESCRIPTION {
            return Err(Status::invalid_argument(
                "description must not be empty and at most 500 characters",
            ));
        }
        let currency = request.currency.trim();
        if currency.is_empty() {
            return Err(Status::invalid_argument("currency must not be empty"));
        }
        let lines = parse_lines(&request.lines)?;

        let base_currency = tenants::find_base_currency(&self.ctx, tenant_id)
            .await?
            .ok_or_else(|| Status::failed_precondition("The tenant is not known to IAM."))?;
        let posting = Posting {
            date,
            description,
            currency,
            source,
            source_id: Some(source_id.to_string()),
            lines: &lines,
        };
        let posted = journal_entries::Model::post_for_source(
            &self.ctx.db,
            tenant_id,
            &base_currency,
            posting,
        )
        .await
        .map_err(|err| internal("post_journal_entry", &err))?;

        let response = match posted {
            SourcePost::Posted { entry, replayed } => PostJournalEntryResponse {
                replayed,
                ..existing_entry(JournalPostingOutcome::Posted, &entry)
            },
            SourcePost::Refused(error) => refusal(error)?,
            SourcePost::RejectedAccounts { error, account_ids } => PostJournalEntryResponse {
                rejected_account_ids: account_ids.iter().map(Uuid::to_string).collect(),
                ..refusal(error)?
            },
            SourcePost::Conflict(entry) => {
                existing_entry(JournalPostingOutcome::SourceConflict, &entry)
            }
            SourcePost::Reversed(entry) => {
                existing_entry(JournalPostingOutcome::SourceReversed, &entry)
            }
        };
        Ok(Response::new(response))
    }

    async fn reverse_journal_entry(
        &self,
        request: Request<ReverseJournalEntryRequest>,
    ) -> Result<Response<ReverseJournalEntryResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = parse_uuid("tenant_id", &request.tenant_id)?;
        let source = source_name(request.source_type)?;
        let source_id = parse_uuid("source_id", &request.source_id)?;
        let date = parse_date(&request.date)?;

        let reversed = journal_entries::Model::reverse_for_source(
            &self.ctx.db,
            tenant_id,
            source,
            &source_id.to_string(),
            date,
        )
        .await
        .map_err(|err| internal("reverse_journal_entry", &err))?;

        let response = match reversed {
            SourceReversal::Reversed {
                original,
                reversal,
                replayed,
            } => ReverseJournalEntryResponse {
                outcome: JournalReversalOutcome::Reversed.into(),
                journal_entry_id: Some(original.id.to_string()),
                reversal_entry_id: Some(reversal.id.to_string()),
                reversal_entry_number: Some(reversal.number),
                replayed,
            },
            SourceReversal::PeriodClosed(original) => ReverseJournalEntryResponse {
                outcome: JournalReversalOutcome::PeriodClosed.into(),
                journal_entry_id: Some(original.id.to_string()),
                ..Default::default()
            },
            SourceReversal::NotFound => ReverseJournalEntryResponse {
                outcome: JournalReversalOutcome::NotFound.into(),
                ..Default::default()
            },
        };
        Ok(Response::new(response))
    }
}
