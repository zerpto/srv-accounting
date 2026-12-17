//! Serves `zerpto.accounting.v1.CashAccounts`: `BatchGetCashAccounts`.

use std::collections::{HashMap, HashSet};

use loco_rs::model::ModelResult;
use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_proto::accounting::v1::{
    cash_accounts_server::CashAccounts, BatchGetCashAccountsRequest, BatchGetCashAccountsResponse,
    CashAccount, CashAccountStatus,
};

use super::parse_uuid::parse_uuid;
use crate::models::{accounts, cash_accounts};

/// The most ids one `BatchGetCashAccounts` request may ask about (the
/// contract).
pub const MAX_BATCH_IDS: usize = 500;

/// The `CashAccounts` gRPC service.
///
/// An id the tenant does not have is left out of the answer. Only a malformed
/// id, an empty or too long list or a failed query is a gRPC error status.
/// Everything is scoped by `tenant_id`.
pub struct CashAccountsService {
    db: DatabaseConnection,
}

impl CashAccountsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn find(&self, tenant_id: Uuid, ids: Vec<Uuid>) -> ModelResult<Vec<CashAccount>> {
        let found = cash_accounts::Model::find_many_in_tenant(&self.db, tenant_id, ids).await?;
        let ledger_ids = found.iter().map(|a| a.gl_account_id).collect();
        let ledger: HashMap<Uuid, bool> =
            accounts::Model::find_many_in_tenant(&self.db, tenant_id, ledger_ids)
                .await?
                .iter()
                .map(|account| (account.id, account.accepts_postings()))
                .collect();
        Ok(found
            .into_iter()
            .map(|cash_account| {
                let status = if cash_account.is_active() {
                    CashAccountStatus::Active
                } else {
                    CashAccountStatus::Archived
                };
                CashAccount {
                    cash_account_id: cash_account.id.to_string(),
                    status: status.into(),
                    accepts_postings: ledger
                        .get(&cash_account.gl_account_id)
                        .copied()
                        .unwrap_or(false),
                    gl_account_id: cash_account.gl_account_id.to_string(),
                    currency: cash_account.currency,
                    name: cash_account.name,
                    bank_name: cash_account.bank_name,
                    account_number: cash_account.account_number,
                }
            })
            .collect())
    }
}

#[tonic::async_trait]
impl CashAccounts for CashAccountsService {
    async fn batch_get_cash_accounts(
        &self,
        request: Request<BatchGetCashAccountsRequest>,
    ) -> Result<Response<BatchGetCashAccountsResponse>, Status> {
        let request = request.into_inner();
        if request.cash_account_ids.is_empty() || request.cash_account_ids.len() > MAX_BATCH_IDS {
            return Err(Status::invalid_argument(
                "between 1 and 500 cash account ids can be asked at once",
            ));
        }
        let tenant_id = parse_uuid("tenant_id", &request.tenant_id)?;
        let mut seen = HashSet::new();
        let mut ids = Vec::with_capacity(request.cash_account_ids.len());
        for text in &request.cash_account_ids {
            let id = parse_uuid("cash_account_ids", text)?;
            if seen.insert(id) {
                ids.push(id);
            }
        }
        let cash_accounts = self.find(tenant_id, ids).await.map_err(|err| {
            tracing::error!(error = %err, "batch_get_cash_accounts query failed");
            Status::internal("The cash accounts could not be read.")
        })?;
        Ok(Response::new(BatchGetCashAccountsResponse {
            cash_accounts,
        }))
    }
}
