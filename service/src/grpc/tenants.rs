//! The IAM service's tenant settings (`zerpto.iam.v1.Tenants`).

use chrono_tz::Tz;
use loco_rs::app::AppContext;
use tonic::transport::Channel;
use uuid::Uuid;
use zerpto_core::{helpers, http::problem::Problem, iam::IamSettings};
use zerpto_proto::iam::v1::{
    tenants_client::TenantsClient, GetTenantRequest, GetTenantResponse,
};

use super::tenant_settings::TenantSettings;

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

/// Asks IAM about the tenant. Asked every time, never cached here.
///
/// Fails closed: when IAM cannot answer (not configured, down, a gRPC error)
/// the request is refused with `503 iam_unavailable`.
async fn get_tenant(ctx: &AppContext, tenant_id: Uuid) -> Result<GetTenantResponse, Problem> {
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
    Ok(response)
}

/// Asks IAM for the tenant's base currency, the one every price is in.
///
/// # Errors
///
/// `503 iam_unavailable`, `403 unknown_tenant` when IAM does not have the
/// tenant of the caller's token, or `500` when the server breaks the contract.
pub async fn base_currency(ctx: &AppContext, tenant_id: Uuid) -> Result<String, Problem> {
    Ok(get_tenant(ctx, tenant_id).await?.base_currency)
}

/// Asks IAM for the tenant's base currency and timezone.
///
/// # Errors
///
/// As [`base_currency`]; `500` too when the timezone cannot be read.
pub async fn settings(ctx: &AppContext, tenant_id: Uuid) -> Result<TenantSettings, Problem> {
    let response = get_tenant(ctx, tenant_id).await?;
    let timezone: Tz = response.timezone.parse().map_err(|_| {
        Problem::from(loco_rs::Error::string(
            "IAM answered without a valid timezone",
        ))
    })?;
    Ok(TenantSettings {
        base_currency: response.base_currency,
        timezone,
    })
}

/// Like [`base_currency`] for a gRPC handler: `None` when IAM does not know
/// the tenant. Fails closed with `UNAVAILABLE` when IAM cannot answer.
///
/// # Errors
///
/// `UNAVAILABLE` when IAM is not configured or does not answer, `INTERNAL`
/// when it answers without a base currency.
pub async fn find_base_currency(
    ctx: &AppContext,
    tenant_id: Uuid,
) -> Result<Option<String>, tonic::Status> {
    let channel = channel(ctx)
        .map_err(|_| tonic::Status::unavailable("The company's currency could not be checked."))?;
    let response = TenantsClient::new(channel)
        .get_tenant(GetTenantRequest {
            tenant_id: tenant_id.to_string(),
        })
        .await
        .map_err(|status| {
            tracing::error!(%status, "IAM get_tenant call failed");
            tonic::Status::unavailable("The company's currency could not be checked.")
        })?
        .into_inner();
    if !response.found {
        return Ok(None);
    }
    if response.base_currency.is_empty() {
        return Err(tonic::Status::internal(
            "IAM answered without a base currency",
        ));
    }
    Ok(Some(response.base_currency))
}
