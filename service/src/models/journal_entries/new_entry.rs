use chrono::NaiveDate;

use super::NewLine;

/// A manual entry as the client sends it, already checked for shape.
#[derive(Debug)]
pub struct NewEntry {
    pub date: NaiveDate,
    pub description: String,
    pub currency: String,
    pub lines: Vec<NewLine>,
}
