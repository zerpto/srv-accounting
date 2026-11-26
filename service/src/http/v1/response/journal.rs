use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::{helpers::format_amount, http::ids::ApiIds};

use crate::{
    http::ids::{ACCOUNT, JOURNAL_ENTRY, PERIOD},
    models::{
        _entities::journal_lines,
        journal_entries::Detail,
    },
};

/// One line of a journal entry; exactly one of `debit` and `credit` is above
/// zero (`JournalLine` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct JournalLine {
    pub account_id: String,
    pub description: Option<String>,
    pub debit: String,
    pub credit: String,
}

impl From<&journal_lines::Model> for JournalLine {
    fn from(line: &journal_lines::Model) -> Self {
        Self {
            account_id: ApiIds::new(ACCOUNT).encode(&line.account_id),
            description: line.description.clone(),
            debit: format_amount(&line.debit),
            credit: format_amount(&line.credit),
        }
    }
}

/// A journal entry with its lines (`JournalEntry` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct JournalEntry {
    pub id: String,
    pub number: String,
    pub date: NaiveDate,
    pub description: String,
    pub currency: String,
    pub lines: Vec<JournalLine>,
    pub period_id: String,
    pub source: String,
    /// The document or entry it came from, if any.
    pub source_id: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<&Detail> for JournalEntry {
    fn from(detail: &Detail) -> Self {
        let entry = &detail.entry;
        Self {
            id: ApiIds::new(JOURNAL_ENTRY).encode(&entry.id),
            number: entry.number.clone(),
            date: entry.entry_date,
            description: entry.description.clone(),
            currency: entry.currency.clone(),
            lines: detail.lines.iter().map(JournalLine::from).collect(),
            period_id: ApiIds::new(PERIOD).encode(&entry.period_id),
            source: entry.source.clone(),
            source_id: entry.source_id.clone(),
            status: entry.status.clone(),
            created_at: entry.created_at.with_timezone(&Utc),
        }
    }
}
