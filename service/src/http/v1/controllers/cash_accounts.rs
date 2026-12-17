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
    grpc::tenants,
    http::{
        ids::CASH_ACCOUNT,
        v1::{
            requests::cash_accounts::{
                CreateCashAccountRequest, ListCashAccountsQuery, UpdateCashAccountRequest,
            },
            response::cash_accounts::CashAccount,
        },
    },
    models::cash_accounts::{self, CashAccountError},
};

/// Reading cash accounts needs either permission. The keys are the ones the
/// extension's manifest declares (`../manifest.yaml`).
const READ: [&str; 2] = [
    "zerpto.accounting.cash.read",
    "zerpto.accounting.cash.manage",
];
/// Changing cash accounts needs `zerpto.accounting.cash.manage`.
const MANAGE: [&str; 1] = ["zerpto.accounting.cash.manage"];

fn cash_account_problem(err: &CashAccountError) -> Problem {
    match err {
        CashAccountError::UnknownAccount => Problem::unprocessable(
            "unknown_account",
            "The ledger account must be an active account that accepts postings.",
        )
        .field("gl_account_id"),
        CashAccountError::AccountNotAsset => Problem::unprocessable(
            "account_not_asset",
            "The ledger account must be an asset account.",
        )
        .field("gl_account_id"),
        CashAccountError::GlAccountAlreadyLinked => Problem::conflict(
            "gl_account_already_linked",
            "Another cash account already follows this ledger account.",
        )
        .field("gl_account_id"),
        CashAccountError::CurrencyMismatch => Problem::unprocessable(
            "currency_mismatch",
            "Cash accounts must be in the tenant's base currency.",
        )
        .field("currency"),
    }
}

/// The tenant's cash account an API id names, or `404`.
async fn find(
    ctx: &AppContext,
    tenant_id: Uuid,
    id: &str,
) -> Result<cash_accounts::Model, Problem> {
    let id = ApiIds::new(CASH_ACCOUNT).require(id)?;
    cash_accounts::Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such cash account."))
}

/// The stored cash account with its balance today, as the API shows it.
async fn render(
    ctx: &AppContext,
    status: StatusCode,
    cash_account: cash_accounts::Model,
) -> ApiResult {
    let today = tenants::settings(ctx, cash_account.tenant_id)
        .await?
        .today();
    let detail = cash_account.detail(&ctx.db, today).await?;
    Ok(json(
        status,
        CashAccount::from(&detail),
        EmptyMeta::default(),
    ))
}

/// `GET /v1/cash/accounts`: the cash accounts by name, archived ones included
/// unless filtered out.
///
/// # Errors
///
/// `403` without the permission to see cash accounts, `400` for a bad filter
/// or page, `503` when IAM cannot answer.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListCashAccountsQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let pagination = paging.resolve()?;
    let status = query.into_domain()?;
    let page =
        cash_accounts::Model::list_for_tenant(&ctx.db, tenant_id, status, &pagination).await?;
    let today = tenants::settings(&ctx, tenant_id).await?.today();
    let details = cash_accounts::Model::details(&ctx.db, tenant_id, page.page, today).await?;
    Ok(json(
        StatusCode::OK,
        details.iter().map(CashAccount::from).collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}

/// `POST /v1/cash/accounts`: register a cash account. With an
/// `Idempotency-Key`, a retry returns the same one instead of a second.
///
/// # Errors
///
/// `403` without the permission to manage cash accounts, `409` for a ledger
/// account already linked, `422` for invalid input, `503` when IAM cannot
/// answer.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateCashAccountRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(&headers, "accounting.cash_accounts", &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(cash_account) =
                    cash_accounts::Model::find_in_tenant(&ctx.db, tenant_id, id).await?
                {
                    return render(&ctx, StatusCode::CREATED, cash_account).await;
                }
            }
        }
    }

    let settings = tenants::settings(&ctx, tenant_id).await?;
    let cash_account = cash_accounts::Model::create_in_tenant(
        &ctx.db,
        tenant_id,
        &settings.base_currency,
        body.into_domain(),
    )
    .await?
    .map_err(|err| cash_account_problem(&err))?;
    if let Some(key) = &key {
        key.remember(&ctx, &cash_account.id.to_string()).await?;
    }
    let detail = cash_account.detail(&ctx.db, settings.today()).await?;
    Ok(json(
        StatusCode::CREATED,
        CashAccount::from(&detail),
        EmptyMeta::default(),
    ))
}

/// `GET /v1/cash/accounts/{id}`
///
/// # Errors
///
/// `403` without the permission to see cash accounts, `404` when the tenant
/// has no such cash account, `503` when IAM cannot answer.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let cash_account = find(&ctx, tenant_id, &id).await?;
    render(&ctx, StatusCode::OK, cash_account).await
}

/// `PATCH /v1/cash/accounts/{id}`: change only the fields sent, `status`
/// included (there is no separate archive call).
///
/// # Errors
///
/// `403` without the permission to manage cash accounts, `404` when the tenant
/// has no such cash account, `422` for invalid input, `503` when IAM cannot
/// answer.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateCashAccountRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    let cash_account = find(&ctx, tenant_id, &id)
        .await?
        .apply(&ctx.db, body.into_domain())
        .await?;
    render(&ctx, StatusCode::OK, cash_account).await
}
