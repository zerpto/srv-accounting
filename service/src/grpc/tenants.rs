//! The IAM service's tenant settings (`zerpto.iam.v1.Tenants`).

use loco_rs::app::AppContext;
use tonic::transport::Channel;
use uuid::Uuid;
use zerpto_core::{helpers, http::problem::Problem, iam::IamSettings};
use zerpto_proto::iam::v1::{tenants_client::TenantsClient, GetTenantRequest};

/// The lazily connected channel, kept in `ctx.shared_store`: one per app.
#[derive(Clone)]
struct IamTenantsChannel(Channel);

fn unavailable() -> Problem {
    Problem::service_unavailable(
        "iam_unavailable",
        "The company's currency could not be checked. Try again shortly.",
    )
}

fn channel(ctx: &AppContext) -> Result<Channel, Problem> {
    if let Some(IamTenantsChannel(channel)) = ctx.shared_store.get::<IamTenantsChannel>() {
        return Ok(channel);
    }
    let url = IamSettings::load(ctx)?.url;
    if url.trim().is_empty() {
        tracing::error!("IAM_GRPC_URL is not set");
        return Err(unavailable());
    }
    let channel = helpers::channel(&url).map_err(|err| {
        tracing::error!(error = %err, "invalid IAM gRPC url");
        unavailable()
    })?;
    ctx.shared_store.insert(IamTenantsChannel(channel.clone()));
    Ok(channel)
}

/// Asks IAM for the tenant's base currency, the one every price is in. Asked
/// every time, never cached here.
///
/// Fails closed: when IAM cannot answer (not configured, down, a gRPC error)
/// the request is refused with `503 iam_unavailable`.
///
/// # Errors
///
/// `503 iam_unavailable`, `403 unknown_tenant` when IAM does not have the
/// tenant of the caller's token, or `500` when the server breaks the contract.
pub async fn base_currency(ctx: &AppContext, tenant_id: Uuid) -> Result<String, Problem> {
    let mut client = TenantsClient::new(channel(ctx)?);
    let response = client
        .get_tenant(GetTenantRequest {
            // The plain UUID: IAM refuses a prefixed id here.
            tenant_id: tenant_id.to_string(),
        })
        .await
        .map_err(|status| {
            tracing::error!(%status, "IAM get_tenant call failed");
            unavailable()
        })?
        .into_inner();

    if !response.found {
        tracing::warn!(%tenant_id, "IAM does not know the caller's tenant");
        return Err(Problem::forbidden(
            "unknown_tenant",
            "This company does not exist.",
        ));
    }
    if response.base_currency.is_empty() {
        return Err(Problem::from(loco_rs::Error::string(
            "IAM answered without a base currency",
        )));
    }
    Ok(response.base_currency)
}
