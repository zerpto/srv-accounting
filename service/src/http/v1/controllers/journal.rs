use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, Uri},
};
use loco_rs::prelude::*;
use uuid::Uuid;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{CursorListMeta, CursorPagination, EmptyMeta},
        idempotency::IdempotencyKey,
        ids::ApiIds,
        paging::CursorPaging,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use super::caller::authorize;
use crate::{
    grpc::tenants,
    http::{
        ids::JOURNAL_ENTRY,
        v1::{
            requests::journal::{CreateJournalEntryRequest, ListJournalQuery},
            response::journal::JournalEntry,
        },
    },
    models::journal_entries::{self, EntryError},
};

/// Reading the journal needs either permission. The keys are the ones the
/// extension's manifest declares (`../federation/manifest.yaml`).
const READ: [&str; 2] = [
    "zerpto.accounting.journal.read",
    "zerpto.accounting.journal.manage",
];
/// Posting and reversing entries needs `zerpto.accounting.journal.manage`.
const MANAGE: [&str; 1] = ["zerpto.accounting.journal.manage"];

fn entry_problem(err: EntryError) -> Problem {
    match err {
        EntryError::Unbalanced => {
            Problem::unprocessable("entry_unbalanced", "Total debits must equal total credits.")
                .field("lines")
        }
        EntryError::UnknownAccount => Problem::unprocessable(
            "unknown_account",
            "A line uses an account that does not exist.",
        )
        .field("lines"),
        EntryError::AccountNotPostable => Problem::unprocessable(
            "account_not_postable",
            "A line uses an account that does not accept postings.",
        )
        .field("lines"),
        EntryError::PeriodClosed => Problem::unprocessable(
            "period_closed",
            "The accounting period of this date is closed.",
        ),
        EntryError::CurrencyMismatch => Problem::unprocessable(
            "currency_mismatch",
            "Entries must be in the tenant's base currency.",
        )
        .field("currency"),
        EntryError::AlreadyReversed => {
            Problem::conflict("entry_already_reversed", "This entry was already reversed.")
        }
        EntryError::HasSource => Problem::unprocessable(
            "entry_has_source",
            "This entry came from another document; correct it there.",
        ),
    }
}

/// The tenant's entry an API id names, or `404`.
async fn find(
    ctx: &AppContext,
    tenant_id: Uuid,
    id: &str,
) -> Result<journal_entries::Model, Problem> {
    let id = ApiIds::new(JOURNAL_ENTRY).require(id)?;
    journal_entries::Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such journal entry."))
}

/// The stored entry, with its lines, as the API shows it.
async fn render(ctx: &AppContext, status: StatusCode, entry: journal_entries::Model) -> ApiResult {
    let detail = journal_entries::Model::details(&ctx.db, vec![entry])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| Problem::not_found("No such journal entry."))?;
    Ok(json(
        status,
        JournalEntry::from(&detail),
        EmptyMeta::default(),
    ))
}

/// `GET /v1/gl/journal-entries`: the journal, newest first, with lines.
///
/// # Errors
///
/// `403` without the permission to see the journal, `400` for a bad filter,
/// sort, limit or cursor.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListJournalQuery>,
    Query(paging): Query<CursorPaging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let limit = paging.limit()?;
    let (filter, sort) = query.into_domain()?;
    let page = journal_entries::Model::list_for_tenant(
        &ctx.db,
        tenant_id,
        &filter,
        sort,
        paging.cursor.as_deref(),
        limit,
    )
    .await?
    .map_err(|_| {
        Problem::bad_request("invalid_cursor", "This cursor is not valid.").field("cursor")
    })?;
    let details = journal_entries::Model::details(&ctx.db, page.items).await?;
    Ok(json(
        StatusCode::OK,
        details.iter().map(JournalEntry::from).collect::<Vec<_>>(),
        CursorListMeta {
            pagination: CursorPagination::new(page.next_cursor, limit, &uri),
        },
    ))
}

/// `POST /v1/gl/journal-entries`: post a manual entry. With an
/// `Idempotency-Key`, a retry returns the same entry instead of posting twice.
///
/// # Errors
///
/// `403` without the permission to manage the journal, `422` for invalid
/// input, an unbalanced entry, an account that is unknown or does not accept
/// postings, a closed period or a currency that is not the tenant's, `503`
/// when the permission or the tenant's currency cannot be checked.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateJournalEntryRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(&headers, "accounting.journal", &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(entry) =
                    journal_entries::Model::find_in_tenant(&ctx.db, tenant_id, id).await?
                {
                    return render(&ctx, StatusCode::CREATED, entry).await;
                }
            }
        }
    }

    // Asked outside any database transaction, and every time.
    let base_currency = tenants::base_currency(&ctx, tenant_id).await?;
    let posted =
        journal_entries::Model::post_manual(&ctx.db, tenant_id, &base_currency, body.into_domain())
            .await?
            .map_err(entry_problem)?;
    if let Some(key) = &key {
        key.remember(&ctx, &posted.entry.id.to_string()).await?;
    }
    Ok(json(
        StatusCode::CREATED,
        JournalEntry::from(&posted),
        EmptyMeta::default(),
    ))
}

/// `GET /v1/gl/journal-entries/{id}`
///
/// # Errors
///
/// `403` without the permission to see the journal, `404` when the tenant has
/// no such entry.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let entry = find(&ctx, tenant_id, &id).await?;
    render(&ctx, StatusCode::OK, entry).await
}

/// `POST /v1/gl/journal-entries/{id}/reverse`: cancel an entry with a new one
/// dated today (UTC). With an `Idempotency-Key`, a retry returns the same
/// reversal.
///
/// # Errors
///
/// `403` without the permission to manage the journal, `404` when the tenant
/// has no such entry, `409` when it was reversed already, `422` when it came
/// from another document or today's period is closed.
#[debug_handler]
pub async fn reverse(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    let entry = find(&ctx, tenant_id, &id).await?;

    let caller = tenant_id.to_string();
    let operation = format!("accounting.journal.reverse:{}", entry.id);
    let key = IdempotencyKey::from_headers(&headers, &operation, &caller)?;
    if let Some(key) = &key {
        if let Some(reversal) = key.recall(&ctx).await? {
            if let Ok(reversal) = Uuid::parse_str(&reversal) {
                if let Some(reversal) =
                    journal_entries::Model::find_in_tenant(&ctx.db, tenant_id, reversal).await?
                {
                    return render(&ctx, StatusCode::CREATED, reversal).await;
                }
            }
        }
    }

    let today = chrono::Utc::now().date_naive();
    let reversal = entry
        .reverse(&ctx.db, today)
        .await?
        .map_err(entry_problem)?;
    if let Some(key) = &key {
        key.remember(&ctx, &reversal.entry.id.to_string()).await?;
    }
    Ok(json(
        StatusCode::CREATED,
        JournalEntry::from(&reversal),
        EmptyMeta::default(),
    ))
}
