use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::{http::ids::ACCOUNT, models::accounts};

/// One account of the chart of accounts (`Account` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Account {
    pub id: String,
    pub code: String,
    pub name: String,
    /// What the account is for; `null` when none was given.
    pub description: Option<String>,
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub account_type: String,
    /// The header this account sits under; `null` at the top level.
    pub parent_id: Option<String>,
    pub is_postable: bool,
    pub normal_balance: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<&accounts::Model> for Account {
    fn from(account: &accounts::Model) -> Self {
        let ids = ApiIds::new(ACCOUNT);
        Self {
            id: ids.encode(&account.id),
            code: account.code.clone(),
            name: account.name.clone(),
            description: account.description.clone(),
            account_type: account.account_type.clone(),
            parent_id: account.parent_id.as_ref().map(|id| ids.encode(id)),
            is_postable: account.is_postable,
            normal_balance: account.normal_balance().to_string(),
            status: account.status.clone(),
            created_at: account.created_at.with_timezone(&Utc),
        }
    }
}
