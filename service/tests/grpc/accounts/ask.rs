use loco_rs::prelude::*;
use tonic::Status;
use zerpto_accounting::{
    grpc::accounts::AccountsService,
    models::accounts::{self, AccountType, NewAccount},
};
use zerpto_proto::accounting::v1::{
    accounts_server::Accounts, BatchGetAccountsRequest, BatchGetAccountsResponse,
    ControlAccount, ControlAccountRole, GetControlAccountsRequest, GetControlAccountsResponse,
};

/// `BatchGetAccounts` as a caller sees it, without a network.
pub async fn batch(
    db: &DatabaseConnection,
    tenant: &str,
    ids: &[String],
) -> Result<BatchGetAccountsResponse, Status> {
    AccountsService::new(db.clone())
        .batch_get_accounts(tonic::Request::new(BatchGetAccountsRequest {
            tenant_id: tenant.to_string(),
            account_ids: ids.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}

/// `GetControlAccounts` as a caller sees it, without a network. `roles` are
/// raw enum values, so a test can send an unknown one.
pub async fn control(
    db: &DatabaseConnection,
    tenant: &str,
    roles: &[i32],
) -> Result<GetControlAccountsResponse, Status> {
    AccountsService::new(db.clone())
        .get_control_accounts(tonic::Request::new(GetControlAccountsRequest {
            tenant_id: tenant.to_string(),
            roles: roles.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}

/// The answer for `role`; panics when it is missing.
pub fn answer_for(
    response: &GetControlAccountsResponse,
    role: ControlAccountRole,
) -> &ControlAccount {
    response
        .control_accounts
        .iter()
        .find(|answer| answer.role == i32::from(role))
        .expect("every role asked is answered")
}

/// Adds an asset account to the tenant's chart.
pub async fn account(
    db: &DatabaseConnection,
    tenant: Uuid,
    code: &str,
    is_postable: bool,
) -> accounts::Model {
    accounts::Model::create_in_tenant(
        db,
        tenant,
        NewAccount {
            code: code.to_string(),
            name: format!("Account {code}"),
            description: None,
            account_type: AccountType::Asset,
            parent_id: None,
            is_postable,
        },
    )
    .await
    .unwrap()
    .unwrap()
}
