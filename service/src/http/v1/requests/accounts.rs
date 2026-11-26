use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::{Validate, ValidationError};
use zerpto_core::{
    helpers::non_blank,
    http::{filters::QueryParam, ids::ApiIds, nullable::Nullable, problem::Problem},
    validation::failure,
};

use crate::{
    http::ids::ACCOUNT,
    models::accounts::{AccountChanges, AccountType, Filter, NewAccount, Sort},
};

fn parse_parent_id(value: &str) -> Option<Uuid> {
    ApiIds::new(ACCOUNT).parse(value)
}

fn check_type(value: &str) -> Result<(), ValidationError> {
    AccountType::parse(value).map(|_| ()).ok_or_else(|| {
        failure(
            "invalid_type",
            "Type must be `asset`, `liability`, `equity`, `revenue` or `expense`.",
        )
    })
}

fn check_parent_id(value: &str) -> Result<(), ValidationError> {
    parse_parent_id(value)
        .map(|_| ())
        .ok_or_else(|| failure("unknown_parent", "This parent account does not exist."))
}

fn check_nullable_parent_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(id) => check_parent_id(id),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}

/// The query of `GET /v1/accounting/accounts`, besides paging.
#[derive(Debug, Default, Deserialize)]
pub struct ListAccountsQuery {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListAccountsQuery {
    /// What to list, and in which order.
    ///
    /// # Errors
    ///
    /// `400` for a filter or sort order that cannot be read.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = self.sort.as_deref().map_or_else(
            || Ok(Sort::default()),
            |value| {
                Sort::parse(value).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_sort",
                        "`sort` must be `code`, `name`, `type` or `created_at`, with `-` in front for descending.",
                    )
                    .field("sort")
                })
            },
        )?;
        let account_type = self
            .kind
            .as_deref()
            .map(|kind| {
                AccountType::parse(kind).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_type",
                        "`type` must be `asset`, `liability`, `equity`, `revenue` or `expense`.",
                    )
                    .field("type")
                })
            })
            .transpose()?;
        let created_after: Option<DateTime<Utc>> = QueryParam::new(
            self.created_after.as_deref(),
            "created_after",
            "invalid_created_after",
        )
        .timestamp()?;
        let created_before: Option<DateTime<Utc>> = QueryParam::new(
            self.created_before.as_deref(),
            "created_before",
            "invalid_created_before",
        )
        .timestamp()?;
        Ok((
            Filter {
                account_type,
                created_after,
                created_before,
            },
            sort,
        ))
    }
}

/// `POST /v1/accounting/accounts` (`AccountInput` in the API contract).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateAccountRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::code"))]
    pub code: String,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
    /// What the account is for. Example: `Physical cash on hand at the main office.`
    #[serde(default)]
    pub description: Option<String>,
    #[validate(custom(function = "check_type"))]
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub account_type: String,
    #[validate(custom(function = "check_parent_id"))]
    #[serde(default)]
    pub parent_id: Option<String>,
    /// Defaults to true; false makes a header that only groups other accounts.
    #[serde(default)]
    pub is_postable: Option<bool>,
}

impl CreateAccountRequest {
    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> NewAccount {
        NewAccount {
            code: self.code.trim().to_string(),
            name: self.name.trim().to_string(),
            description: non_blank(self.description),
            account_type: AccountType::parse(&self.account_type).unwrap_or(AccountType::Asset),
            parent_id: self.parent_id.as_deref().and_then(parse_parent_id),
            is_postable: self.is_postable.unwrap_or(true),
        }
    }
}

/// `PATCH /v1/accounting/accounts/{id}` (`AccountUpdate`): only the fields
/// sent change. The code and the type cannot be changed.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateAccountRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    #[serde(default)]
    pub name: Option<String>,
    /// `null` clears it.
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub description: Nullable<String>,
    /// `null` moves the account to the top level.
    #[validate(custom(function = "check_nullable_parent_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub parent_id: Nullable<String>,
    #[serde(default)]
    pub is_postable: Option<bool>,
}

impl UpdateAccountRequest {
    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> AccountChanges {
        AccountChanges {
            name: self.name.map(|name| name.trim().to_string()),
            description: self.description.into_change().map(non_blank),
            parent_id: self
                .parent_id
                .into_change()
                .map(|parent| parent.as_deref().and_then(parse_parent_id)),
            is_postable: self.is_postable,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_update_tells_a_missing_parent_from_a_null_one() {
        let missing: UpdateAccountRequest = serde_json::from_value(json!({})).unwrap();
        assert!(missing.into_domain().parent_id.is_none());

        let null: UpdateAccountRequest =
            serde_json::from_value(json!({"parent_id": null})).unwrap();
        assert_eq!(null.into_domain().parent_id, Some(None));

        let id = Uuid::now_v7();
        let set: UpdateAccountRequest =
            serde_json::from_value(json!({"parent_id": format!("acc-{id}")})).unwrap();
        assert_eq!(set.into_domain().parent_id, Some(Some(id)));
    }

    #[test]
    fn a_description_of_blanks_clears_it() {
        let body: UpdateAccountRequest =
            serde_json::from_value(json!({"description": "   "})).unwrap();
        assert_eq!(body.into_domain().description, Some(None));
    }

    #[test]
    fn a_wrong_type_or_parent_is_refused() {
        let body: CreateAccountRequest = serde_json::from_value(json!({
            "code": "1-1", "name": "Kas", "type": "income", "parent_id": "per-1"
        }))
        .unwrap();
        let errors = body.validate().unwrap_err();
        let fields = errors.field_errors();
        assert!(fields.contains_key("type") || fields.contains_key("account_type"));
        assert!(fields.contains_key("parent_id"));
    }
}
