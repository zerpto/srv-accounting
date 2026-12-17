//! Serves `zerpto.accounting.v1.Accounts`: `BatchGetAccounts` and
//! `GetControlAccounts`.

use std::collections::HashSet;

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::accounting::v1::{
    accounts_server::Accounts, Account, BatchGetAccountsRequest, BatchGetAccountsResponse,
    ControlAccount, GetControlAccountsRequest, GetControlAccountsResponse,
};

use super::{control_account_roles::control_account_roles, parse_uuid::parse_uuid};
use crate::models::accounts;

/// The most ids one `BatchGetAccounts` request may ask about (the contract).
pub const MAX_BATCH_IDS: usize = 500;

/// The `Accounts` gRPC service.
///
/// An id the tenant does not have is left out of the answer, and a role whose
/// standard chart code the tenant does not use is answered without an account;
/// neither is an error. Only a malformed id, too many ids, a bad role list or a
/// failed query is a gRPC error status. Everything is scoped by `tenant_id`.
pub struct AccountsService {
    db: DatabaseConnection,
}

impl AccountsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Accounts for AccountsService {
    async fn batch_get_accounts(
        &self,
        request: Request<BatchGetAccountsRequest>,
    ) -> Result<Response<BatchGetAccountsResponse>, Status> {
        let request = request.into_inner();
        if request.account_ids.len() > MAX_BATCH_IDS {
            return Err(Status::invalid_argument(
                "at most 500 account ids can be asked at once",
            ));
        }
        let tenant_id = parse_uuid("tenant_id", &request.tenant_id)?;
        let mut seen = HashSet::new();
        let mut ids = Vec::with_capacity(request.account_ids.len());
        for text in &request.account_ids {
            let id = parse_uuid("account_ids", text)?;
            if seen.insert(id) {
                ids.push(id);
            }
        }
        if ids.is_empty() {
            return Ok(Response::new(BatchGetAccountsResponse::default()));
        }
        let found = accounts::Model::find_many_in_tenant(&self.db, tenant_id, ids)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "batch_get_accounts query failed");
                Status::internal("The accounts could not be read.")
            })?;
        Ok(Response::new(BatchGetAccountsResponse {
            accounts: found
                .iter()
                .map(|account| Account {
                    account_id: account.id.to_string(),
                    accepts_postings: account.accepts_postings(),
                    code: account.code.clone(),
                    name: account.name.clone(),
                })
                .collect(),
        }))
    }

    async fn get_control_accounts(
        &self,
        request: Request<GetControlAccountsRequest>,
    ) -> Result<Response<GetControlAccountsResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = parse_uuid("tenant_id", &request.tenant_id)?;
        let roles = control_account_roles(&request.roles)?;
        let codes: Vec<&str> = roles.iter().map(|&(_, code)| code).collect();
        let found = accounts::Model::find_by_codes_in_tenant(&self.db, tenant_id, &codes)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "get_control_accounts query failed");
                Status::internal("The control accounts could not be read.")
            })?;
        Ok(Response::new(GetControlAccountsResponse {
            control_accounts: roles
                .into_iter()
                .map(|(role, code)| {
                    let account = found.iter().find(|account| account.code == code);
                    ControlAccount {
                        role: role.into(),
                        account_id: account.map(|account| account.id.to_string()),
                        accepts_postings: account.is_some_and(accounts::Model::accepts_postings),
                    }
                })
                .collect(),
        }))
    }
}
