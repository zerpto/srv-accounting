use loco_rs::prelude::*;
use tonic::Status;
use zerpto_accounting::{
    grpc::cash_accounts::CashAccountsService,
    models::cash_accounts::{self, CashAccountKind, NewCashAccount},
};
use zerpto_proto::accounting::v1::{
    cash_accounts_server::CashAccounts, BatchGetCashAccountsRequest,
    BatchGetCashAccountsResponse,
};

/// `BatchGetCashAccounts` as a caller sees it, without a network.
pub async fn batch(
    db: &DatabaseConnection,
    tenant: &str,
    ids: &[String],
) -> Result<BatchGetCashAccountsResponse, Status> {
    CashAccountsService::new(db.clone())
        .batch_get_cash_accounts(tonic::Request::new(BatchGetCashAccountsRequest {
            tenant_id: tenant.to_string(),
            cash_account_ids: ids.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}

/// A cash box following the ledger account `gl_account_id`.
pub async fn cash_account(
    db: &DatabaseConnection,
    tenant: Uuid,
    gl_account_id: Uuid,
) -> cash_accounts::Model {
    cash_accounts::Model::create_in_tenant(
        db,
        tenant,
        "IDR",
        NewCashAccount {
            kind: CashAccountKind::Cash,
            name: "Kas".to_string(),
            bank_name: None,
            account_number: None,
            currency: None,
            gl_account_id,
        },
    )
    .await
    .unwrap()
    .unwrap()
}
