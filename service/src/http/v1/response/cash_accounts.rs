use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::{helpers::format_amount, http::ids::ApiIds};

use crate::{
    http::ids::{ACCOUNT, CASH_ACCOUNT},
    models::cash_accounts::Detail,
};

/// A bank account, e-wallet or cash box (`CashAccount` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct CashAccount {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub currency: String,
    /// The ledger account its balance is kept in.
    pub gl_account_id: String,
    pub status: String,
    /// Balance of the ledger account as of the tenant's today.
    pub balance: String,
    pub created_at: DateTime<Utc>,
}

impl From<&Detail> for CashAccount {
    fn from(detail: &Detail) -> Self {
        let cash_account = &detail.cash_account;
        Self {
            id: ApiIds::new(CASH_ACCOUNT).encode(&cash_account.id),
            kind: cash_account.kind.clone(),
            name: cash_account.name.clone(),
            bank_name: cash_account.bank_name.clone(),
            account_number: cash_account.account_number.clone(),
            currency: cash_account.currency.clone(),
            gl_account_id: ApiIds::new(ACCOUNT).encode(&cash_account.gl_account_id),
            status: cash_account.status.clone(),
            balance: format_amount(&detail.balance),
            created_at: cash_account.created_at.with_timezone(&Utc),
        }
    }
}
