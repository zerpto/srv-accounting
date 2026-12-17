use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{accounts, cash_accounts, journal, periods};

/// Every `/v1` route group of this service.
///
/// Mounted in `App::routes` with `AppRoutes::add_routes`. A group has one
/// prefix, so each controller gets its own `Routes`, with the request-id layer
/// so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
#[must_use]
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/accounting/accounts")
            .add("/", get(accounts::list))
            .add("/", post(accounts::create))
            .add("/{id}", get(accounts::show))
            .add("/{id}", patch(accounts::update))
            .add("/{id}", delete(accounts::archive))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/cash/accounts")
            .add("/", get(cash_accounts::list))
            .add("/", post(cash_accounts::create))
            .add("/{id}", get(cash_accounts::show))
            .add("/{id}", patch(cash_accounts::update))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/gl/journal-entries")
            .add("/", get(journal::list))
            .add("/", post(journal::create))
            .add("/{id}", get(journal::show))
            .add("/{id}/reverse", post(journal::reverse))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/gl/periods")
            .add("/", get(periods::list))
            .add("/{id}/close", post(periods::close))
            .layer(from_fn(with_request_id)),
    ]
}
