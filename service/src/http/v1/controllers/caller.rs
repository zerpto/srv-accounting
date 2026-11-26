//! Who is calling, as the plain UUID the models take.

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, problem::Problem, session::CurrentSession};

use crate::http::ids::TENANT;

/// Checks the caller holds ANY of `keys` in their tenant (asking the IAM
/// service, never cached) and returns that tenant's id.
///
/// # Errors
///
/// `403 tenant_required`, `403 permission_denied` and the other authorizer
/// refusals, `503 iam_unavailable`, or `401` when the token carries an id
/// that is not a tenant id.
pub async fn authorize(
    session: &CurrentSession,
    ctx: &AppContext,
    keys: &[&str],
) -> Result<Uuid, Problem> {
    session.require_any(ctx, keys).await?;
    ApiIds::new(TENANT)
        .parse(session.require_tenant()?)
        .ok_or_else(|| {
            Problem::unauthorized("invalid_token", "Missing, invalid or expired access token.")
        })
}
