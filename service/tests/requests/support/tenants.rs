use std::collections::HashMap;

use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_proto::iam::v1::{tenants_server::Tenants, GetTenantRequest, GetTenantResponse};

/// IAM's `Tenants`: the base currency of the tenants it was given. Like IAM,
/// it takes a plain UUID only.
pub struct Currencies(HashMap<Uuid, &'static str>);

impl Currencies {
    pub fn new(currencies: &[(Uuid, &'static str)]) -> Self {
        Self(currencies.iter().copied().collect())
    }
}

#[tonic::async_trait]
impl Tenants for Currencies {
    async fn get_tenant(
        &self,
        request: Request<GetTenantRequest>,
    ) -> Result<Response<GetTenantResponse>, Status> {
        let tenant_id = Uuid::try_parse(&request.into_inner().tenant_id)
            .map_err(|_| Status::invalid_argument("tenant_id must be a UUID"))?;
        let currency = self.0.get(&tenant_id);
        Ok(Response::new(GetTenantResponse {
            found: currency.is_some(),
            base_currency: currency.map_or_else(String::new, ToString::to_string),
            timezone: currency.map_or_else(String::new, |_| "Asia/Jakarta".to_string()),
        }))
    }
}
