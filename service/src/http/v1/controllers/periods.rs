use axum::{
    extract::State,
    http::{StatusCode, Uri},
};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{EmptyMeta, PageListMeta, PagePagination},
        ids::ApiIds,
        paging::Paging,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
};

use super::caller::authorize;
use crate::{
    http::{ids::PERIOD, v1::response::periods::Period},
    models::periods::{self, PeriodError},
};

/// Reading periods needs either permission. The keys are the ones the
/// extension's manifest declares (`../federation/manifest.yaml`).
const READ: [&str; 2] = [
    "zerpto.accounting.periods.read",
    "zerpto.accounting.periods.manage",
];
/// Closing a period needs `zerpto.accounting.periods.manage`.
const MANAGE: [&str; 1] = ["zerpto.accounting.periods.manage"];

fn period_problem(err: PeriodError) -> Problem {
    match err {
        PeriodError::AlreadyClosed => {
            Problem::conflict("period_already_closed", "This period is already closed.")
        }
        PeriodError::PreviousPeriodOpen => Problem::unprocessable(
            "previous_period_open",
            "An earlier period is still open; close periods in order.",
        ),
    }
}

/// `GET /v1/gl/periods`: the tenant's accounting periods, oldest first.
///
/// # Errors
///
/// `403` without the permission to see periods, `400` for a bad page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let pagination = paging.resolve()?;
    let page = periods::Model::list_for_tenant(&ctx.db, tenant_id, &pagination).await?;
    Ok(json(
        StatusCode::OK,
        page.page.iter().map(Period::from).collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}

/// `POST /v1/gl/periods/{id}/close`: close the period, so nothing more can be
/// posted into it. Periods close in order, earliest first.
///
/// # Errors
///
/// `403` without the permission to manage periods, `404` when the tenant has
/// no such period, `409` when it is closed already, `422` while an earlier
/// period is open.
#[debug_handler]
pub async fn close(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    let id = ApiIds::new(PERIOD).require(&id)?;
    let period = periods::Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such period."))?;
    let period = period.close(&ctx.db).await?.map_err(period_problem)?;
    Ok(json(
        StatusCode::OK,
        Period::from(&period),
        EmptyMeta::default(),
    ))
}
