use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, Uri},
};
use loco_rs::prelude::*;
use uuid::Uuid;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{EmptyMeta, PageListMeta, PagePagination},
        idempotency::IdempotencyKey,
        ids::ApiIds,
        paging::Paging,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use super::caller::authorize;
use crate::{
    http::{
        ids::ACCOUNT,
        v1::{
            requests::accounts::{CreateAccountRequest, ListAccountsQuery, UpdateAccountRequest},
            response::accounts::Account,
        },
    },
    models::accounts::{self, AccountError},
};

/// Reading accounts needs either permission. The keys are the ones the
/// extension's manifest declares (`../federation/manifest.yaml`).
const READ: [&str; 2] = [
    "zerpto.accounting.accounts.read",
    "zerpto.accounting.accounts.manage",
];
/// Changing accounts needs `zerpto.accounting.accounts.manage`.
const MANAGE: [&str; 1] = ["zerpto.accounting.accounts.manage"];

fn account_problem(err: &AccountError) -> Problem {
    match err {
        AccountError::CodeTaken => Problem::conflict(
            "code_taken",
            "Another account in this tenant already uses this code.",
        )
        .field("code"),
        AccountError::UnknownParent => {
            Problem::unprocessable("unknown_parent", "This parent account does not exist.")
                .field("parent_id")
        }
        AccountError::ParentTypeMismatch => Problem::unprocessable(
            "parent_type_mismatch",
            "The parent must have the same type as the account.",
        )
        .field("parent_id"),
        AccountError::ParentNotGroup => Problem::unprocessable(
            "parent_not_group",
            "The parent must be a header account that does not accept postings.",
        )
        .field("parent_id"),
        AccountError::ParentCycle => Problem::unprocessable(
            "parent_cycle",
            "An account cannot sit under itself or under one of its own sub-accounts.",
        )
        .field("parent_id"),
        AccountError::HasChildren => Problem::conflict(
            "account_has_children",
            "This account still has active accounts below it.",
        ),
        AccountError::HasPostings => Problem::conflict(
            "account_has_postings",
            "Entries are posted to this account, so it cannot become a header.",
        )
        .field("is_postable"),
        AccountError::HasBalance => Problem::conflict(
            "account_has_balance",
            "This account's balance is not zero, so it cannot be archived.",
        ),
    }
}

/// The tenant's account an API id names, or `404`.
async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<accounts::Model, Problem> {
    let id = ApiIds::new(ACCOUNT).require(id)?;
    accounts::Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such account."))
}

fn render(status: StatusCode, account: &accounts::Model) -> Response {
    json(status, Account::from(account), EmptyMeta::default())
}

/// `GET /v1/accounting/accounts`: the chart of accounts, archived accounts
/// included.
///
/// # Errors
///
/// `403` without the permission to see accounts, `400` for a bad filter, sort
/// or page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListAccountsQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page =
        accounts::Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    Ok(json(
        StatusCode::OK,
        page.page.iter().map(Account::from).collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}

/// `POST /v1/accounting/accounts`: add an account. With an `Idempotency-Key`,
/// a retry returns the same account instead of a second one.
///
/// # Errors
///
/// `403` without the permission to manage accounts, `409` for a taken code,
/// `422` for invalid input or a parent that cannot hold the account.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateAccountRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(&headers, "accounting.accounts", &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(account) =
                    accounts::Model::find_in_tenant(&ctx.db, tenant_id, id).await?
                {
                    return Ok(render(StatusCode::CREATED, &account));
                }
            }
        }
    }

    let account = accounts::Model::create_in_tenant(&ctx.db, tenant_id, body.into_domain())
        .await?
        .map_err(|err| account_problem(&err))?;
    if let Some(key) = &key {
        key.remember(&ctx, &account.id.to_string()).await?;
    }
    Ok(render(StatusCode::CREATED, &account))
}

/// `GET /v1/accounting/accounts/{id}`
///
/// # Errors
///
/// `403` without the permission to see accounts, `404` when the tenant has no
/// such account.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let account = find(&ctx, tenant_id, &id).await?;
    Ok(render(StatusCode::OK, &account))
}

/// `PATCH /v1/accounting/accounts/{id}`: rename, move or turn into a header.
/// The code and the type are fixed.
///
/// # Errors
///
/// `403` without the permission to manage accounts, `404` when the tenant has
/// no such account, `409` when it has postings or active children, `422` for
/// invalid input or a parent that cannot hold the account.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateAccountRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    let account = find(&ctx, tenant_id, &id).await?;
    let account = account
        .apply(&ctx.db, body.into_domain())
        .await?
        .map_err(|err| account_problem(&err))?;
    Ok(render(StatusCode::OK, &account))
}

/// `DELETE /v1/accounting/accounts/{id}`: archive the account. Accounts are
/// never deleted, because posted entries still refer to them.
///
/// # Errors
///
/// `403` without the permission to manage accounts, `404` when the tenant has
/// no such account, `409` while active accounts sit below it or its balance
/// is not zero.
#[debug_handler]
pub async fn archive(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    find(&ctx, tenant_id, &id)
        .await?
        .archive(&ctx.db)
        .await?
        .map_err(|err| account_problem(&err))?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
