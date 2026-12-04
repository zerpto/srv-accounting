use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::{Validate, ValidationError};
use zerpto_core::{
    helpers::{non_blank, parse_amount},
    http::{filters::QueryParam, ids::ApiIds, problem::Problem},
    validation::failure,
};

use crate::{
    http::ids::{ACCOUNT, PERIOD},
    models::journal_entries::{Filter, NewEntry, NewLine, Sort, SOURCES},
};

fn parse_account_id(value: &str) -> Option<Uuid> {
    ApiIds::new(ACCOUNT).parse(value)
}

fn check_account_id(value: &str) -> Result<(), ValidationError> {
    parse_account_id(value).map(|_| ()).ok_or_else(|| {
        failure(
            "unknown_account",
            "A line uses an account that does not exist.",
        )
    })
}

fn check_description(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        Err(failure(
            "invalid_description",
            "An entry needs a description.",
        ))
    } else {
        Ok(())
    }
}

/// A currency code written as three letters. Whether it is the tenant's base
/// currency is checked against IAM when the entry is posted.
fn currency_code(value: &str) -> String {
    value.trim().to_uppercase()
}

fn check_currency(value: &str) -> Result<(), ValidationError> {
    let code = currency_code(value);
    if code.len() == 3 && code.chars().all(|c| c.is_ascii_uppercase()) {
        Ok(())
    } else {
        Err(failure(
            "invalid_currency",
            "Currency must be a three-letter ISO 4217 code.",
        ))
    }
}

fn amount(text: &str) -> Option<Decimal> {
    parse_amount(text)
}

/// Each line has exactly one of `debit` and `credit` above zero. A value that
/// cannot be read is reported by the field's own rule, not here.
fn check_one_side(line: &JournalLineRequest) -> Result<(), ValidationError> {
    let (Some(debit), Some(credit)) = (amount(&line.debit), amount(&line.credit)) else {
        return Ok(());
    };
    if debit.is_zero() == credit.is_zero() {
        Err(failure(
            "invalid_line",
            "Each line needs exactly one of `debit` or `credit` above zero.",
        ))
    } else {
        Ok(())
    }
}

/// The query of `GET /v1/gl/journal-entries`, besides paging.
#[derive(Debug, Default, Deserialize)]
pub struct ListJournalQuery {
    pub account_id: Option<String>,
    pub period_id: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub source: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListJournalQuery {
    /// What to list, and in which order. An account or period id that names
    /// nothing in the tenant matches no entry (the list is empty).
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
                        "`sort` must be `date` or `created_at`, with `-` in front for descending.",
                    )
                    .field("sort")
                })
            },
        )?;
        if let Some(source) = &self.source {
            if !SOURCES.contains(&source.as_str()) {
                return Err(Problem::bad_request(
                    "invalid_source",
                    "`source` is not a known entry source.",
                )
                .field("source"));
            }
        }
        let filter = Filter {
            // A malformed id cannot name a record: the nil UUID matches none.
            account_id: self
                .account_id
                .as_deref()
                .map(|id| ApiIds::new(ACCOUNT).parse(id).unwrap_or(Uuid::nil())),
            period_id: self
                .period_id
                .as_deref()
                .map(|id| ApiIds::new(PERIOD).parse(id).unwrap_or(Uuid::nil())),
            date_from: QueryParam::new(self.date_from.as_deref(), "date_from", "invalid_date_from")
                .date()?,
            date_to: QueryParam::new(self.date_to.as_deref(), "date_to", "invalid_date_to")
                .date()?,
            source: self.source,
            created_after: QueryParam::new(
                self.created_after.as_deref(),
                "created_after",
                "invalid_created_after",
            )
            .timestamp()?,
            created_before: QueryParam::new(
                self.created_before.as_deref(),
                "created_before",
                "invalid_created_before",
            )
            .timestamp()?,
        };
        Ok((filter, sort))
    }
}

/// One line of a journal entry (`JournalLine` in the API contract).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
#[validate(schema(function = "check_one_side"))]
pub struct JournalLineRequest {
    #[validate(custom(function = "check_account_id"))]
    pub account_id: String,
    #[serde(default)]
    pub description: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::amount"))]
    pub debit: String,
    #[validate(custom(function = "zerpto_core::validation::rules::amount"))]
    pub credit: String,
}

impl JournalLineRequest {
    fn into_domain(self) -> NewLine {
        NewLine {
            account_id: parse_account_id(&self.account_id).unwrap_or_default(),
            description: non_blank(self.description),
            debit: amount(&self.debit).unwrap_or_default(),
            credit: amount(&self.credit).unwrap_or_default(),
        }
    }
}

/// `POST /v1/gl/journal-entries` (`JournalEntryInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateJournalEntryRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub date: String,
    #[validate(custom(function = "check_description"))]
    pub description: String,
    #[validate(custom(function = "check_currency"))]
    pub currency: String,
    #[validate(
        length(min = 2, message = "An entry needs at least two lines."),
        nested
    )]
    pub lines: Vec<JournalLineRequest>,
}

impl CreateJournalEntryRequest {
    /// The currency as it will be compared with the tenant's base currency.
    #[must_use]
    pub fn currency_code(&self) -> String {
        currency_code(&self.currency)
    }

    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> NewEntry {
        NewEntry {
            date: NaiveDate::parse_from_str(&self.date, "%Y-%m-%d").unwrap_or_default(),
            description: self.description.trim().to_string(),
            currency: currency_code(&self.currency),
            lines: self
                .lines
                .into_iter()
                .map(JournalLineRequest::into_domain)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn line(debit: &str, credit: &str) -> JournalLineRequest {
        serde_json::from_value(json!({
            "account_id": format!("acc-{}", Uuid::now_v7()),
            "debit": debit,
            "credit": credit,
        }))
        .unwrap()
    }

    #[test]
    fn a_line_has_exactly_one_side_above_zero() {
        assert!(line("100.00", "0.00").validate().is_ok());
        assert!(line("0.00", "100").validate().is_ok());
        assert!(line("0.00", "0.00").validate().is_err());
        assert!(line("5.00", "5.00").validate().is_err());
    }

    #[test]
    fn an_amount_is_a_decimal_string_with_two_decimals_at_most() {
        assert!(line("-1.00", "0.00").validate().is_err());
        assert!(line("1.005", "0.00").validate().is_err());
        assert!(line("abc", "0.00").validate().is_err());
    }

    #[test]
    fn an_entry_needs_two_lines_and_a_currency() {
        let body = |lines: Vec<JournalLineRequest>, currency: &str| CreateJournalEntryRequest {
            date: "2026-10-05".to_string(),
            description: "Adjustment".to_string(),
            currency: currency.to_string(),
            lines,
        };
        assert!(body(vec![line("1.00", "0")], "IDR").validate().is_err());
        assert!(body(vec![line("1.00", "0"), line("0", "1.00")], "idr")
            .validate()
            .is_ok());
        assert!(body(vec![line("1.00", "0"), line("0", "1.00")], "RUPIAH")
            .validate()
            .is_err());
    }

    #[test]
    fn into_domain_trims_and_uppercases() {
        let body = CreateJournalEntryRequest {
            date: "2026-10-05".to_string(),
            description: "  Adjustment ".to_string(),
            currency: " idr ".to_string(),
            lines: vec![line("1.00", "0"), line("0", "1.00")],
        };
        let entry = body.into_domain();
        assert_eq!(entry.description, "Adjustment");
        assert_eq!(entry.currency, "IDR");
        assert_eq!(entry.date, NaiveDate::from_ymd_opt(2026, 10, 5).unwrap());
    }
}
