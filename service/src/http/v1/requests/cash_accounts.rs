use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::{Validate, ValidationError};
use zerpto_core::{
    helpers::non_blank,
    http::{ids::ApiIds, problem::Problem},
    validation::failure,
};

use crate::{
    http::ids::ACCOUNT,
    models::cash_accounts::{
        CashAccountChanges, CashAccountKind, CashAccountStatus, NewCashAccount,
    },
};

/// The longest bank name or account number: it prints in a column.
const TEXT_MAX_LENGTH: usize = 64;

fn parse_gl_account_id(value: &str) -> Option<Uuid> {
    ApiIds::new(ACCOUNT).parse(value)
}

fn check_gl_account_id(value: &str) -> Result<(), ValidationError> {
    parse_gl_account_id(value).map(|_| ()).ok_or_else(|| {
        failure(
            "unknown_account",
            "The ledger account must be an active account that accepts postings.",
        )
    })
}

fn check_kind(value: &str) -> Result<(), ValidationError> {
    CashAccountKind::parse(value).map(|_| ()).ok_or_else(|| {
        failure(
            "invalid_kind",
            "`kind` must be `bank`, `e_wallet` or `cash`.",
        )
    })
}

fn check_status(value: &str) -> Result<(), ValidationError> {
    CashAccountStatus::parse(value)
        .map(|_| ())
        .ok_or_else(|| failure("invalid_status", "`status` must be `active` or `archived`."))
}

fn fits_a_column(value: &str) -> bool {
    let length = value.trim().chars().count();
    length > 0 && length <= TEXT_MAX_LENGTH
}

fn check_bank_name(value: &str) -> Result<(), ValidationError> {
    if fits_a_column(value) {
        Ok(())
    } else {
        Err(failure(
            "invalid_bank_name",
            "`bank_name` must be 1 to 64 characters long.",
        ))
    }
}

fn check_account_number(value: &str) -> Result<(), ValidationError> {
    if fits_a_column(value) {
        Ok(())
    } else {
        Err(failure(
            "invalid_account_number",
            "`account_number` must be 1 to 64 characters long.",
        ))
    }
}

/// A currency code written as three letters. Whether it is the tenant's base
/// currency is checked against IAM.
fn currency_code(value: &str) -> String {
    value.trim().to_uppercase()
}

fn check_currency(value: &str) -> Result<(), ValidationError> {
    let code = currency_code(value);
    if code.is_empty() || (code.len() == 3 && code.chars().all(|c| c.is_ascii_uppercase())) {
        Ok(())
    } else {
        Err(failure(
            "invalid_currency",
            "Currency must be a three-letter ISO 4217 code.",
        ))
    }
}

fn check_bank_fields(body: &CreateCashAccountRequest) -> Result<(), ValidationError> {
    if body.kind == CashAccountKind::Bank.as_str()
        && (body.bank_name.is_none() || body.account_number.is_none())
    {
        return Err(failure(
            "bank_fields_required",
            "`bank_name` and `account_number` are required for `kind: bank`.",
        ));
    }
    Ok(())
}

/// The query of `GET /v1/cash/accounts`, besides paging.
#[derive(Debug, Default, Deserialize)]
pub struct ListCashAccountsQuery {
    pub status: Option<String>,
}

impl ListCashAccountsQuery {
    /// The status to list; `None` lists both.
    ///
    /// # Errors
    ///
    /// `400 invalid_status`.
    pub fn into_domain(self) -> Result<Option<CashAccountStatus>, Problem> {
        self.status
            .as_deref()
            .map(|status| {
                CashAccountStatus::parse(status).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` must be `active` or `archived`.",
                    )
                    .field("status")
                })
            })
            .transpose()
    }
}

/// `POST /v1/cash/accounts` (`CashAccountInput` in the API contract).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
#[validate(schema(function = "check_bank_fields"))]
pub struct CreateCashAccountRequest {
    #[validate(custom(function = "check_kind"))]
    pub kind: String,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
    /// Required for `kind: bank`, ignored otherwise.
    #[validate(custom(function = "check_bank_name"))]
    #[serde(default)]
    pub bank_name: Option<String>,
    /// Required for `kind: bank`, ignored otherwise.
    #[validate(custom(function = "check_account_number"))]
    #[serde(default)]
    pub account_number: Option<String>,
    /// Defaults to the currency of the ledger account.
    #[validate(custom(function = "check_currency"))]
    #[serde(default)]
    pub currency: Option<String>,
    #[validate(custom(function = "check_gl_account_id"))]
    pub gl_account_id: String,
}

impl CreateCashAccountRequest {
    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> NewCashAccount {
        let kind = CashAccountKind::parse(&self.kind).unwrap_or(CashAccountKind::Cash);
        let is_bank = kind == CashAccountKind::Bank;
        NewCashAccount {
            kind,
            name: self.name.trim().to_string(),
            bank_name: non_blank(self.bank_name).filter(|_| is_bank),
            account_number: non_blank(self.account_number).filter(|_| is_bank),
            currency: non_blank(self.currency).map(|code| currency_code(&code)),
            gl_account_id: parse_gl_account_id(&self.gl_account_id).unwrap_or_default(),
        }
    }
}

/// `PATCH /v1/cash/accounts/{id}` (`CashAccountUpdate`): only the fields sent
/// change. The kind, the ledger account and the currency cannot be changed.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateCashAccountRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    #[serde(default)]
    pub name: Option<String>,
    #[validate(custom(function = "check_bank_name"))]
    #[serde(default)]
    pub bank_name: Option<String>,
    #[validate(custom(function = "check_account_number"))]
    #[serde(default)]
    pub account_number: Option<String>,
    /// `active` or `archived`.
    #[validate(custom(function = "check_status"))]
    #[serde(default)]
    pub status: Option<String>,
}

impl UpdateCashAccountRequest {
    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> CashAccountChanges {
        CashAccountChanges {
            name: self.name.map(|name| name.trim().to_string()),
            bank_name: non_blank(self.bank_name),
            account_number: non_blank(self.account_number),
            status: self.status.as_deref().and_then(CashAccountStatus::parse),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_bank_account_needs_its_bank_and_number() {
        let gl = format!("acc-{}", Uuid::now_v7());
        let body: CreateCashAccountRequest = serde_json::from_value(json!({
            "kind": "bank", "name": "BCA", "gl_account_id": gl
        }))
        .unwrap();
        assert!(body.validate().is_err());

        let body: CreateCashAccountRequest = serde_json::from_value(json!({
            "kind": "cash", "name": "Kas", "gl_account_id": gl
        }))
        .unwrap();
        assert!(body.validate().is_ok());
    }
}
