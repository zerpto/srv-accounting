use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

use crate::models::periods;

/// A line ready to be stored.
pub struct DraftLine {
    pub account_id: Uuid,
    pub description: Option<String>,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Everything needed to store an entry.
pub struct Draft<'a> {
    pub tenant_id: Uuid,
    pub period: &'a periods::Model,
    pub date: NaiveDate,
    pub description: String,
    pub currency: String,
    pub source: &'a str,
    pub source_id: Option<String>,
    pub reversal_of: Option<Uuid>,
    pub lines: Vec<DraftLine>,
}
