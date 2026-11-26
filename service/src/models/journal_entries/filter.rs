use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    /// Only entries with a line on this account.
    pub account_id: Option<Uuid>,
    pub period_id: Option<Uuid>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    /// One of [`SOURCES`](super::SOURCES).
    pub source: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
