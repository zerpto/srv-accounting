use chrono::NaiveDate;

use super::NewLine;

/// An entry to post: what a manual entry and a document both come down to.
#[derive(Debug)]
pub struct Posting<'a> {
    pub date: NaiveDate,
    pub description: &'a str,
    pub currency: &'a str,
    /// One of [`SOURCES`](super::SOURCES).
    pub source: &'a str,
    /// API id of the document that made the entry.
    pub source_id: Option<String>,
    pub lines: &'a [NewLine],
}
