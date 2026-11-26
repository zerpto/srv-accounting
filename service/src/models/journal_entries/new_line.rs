use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A line as the client sends it, already checked for shape: exactly one of
/// `debit` and `credit` is above zero.
#[derive(Debug, Clone)]
pub struct NewLine {
    pub account_id: Uuid,
    pub description: Option<String>,
    pub debit: Decimal,
    pub credit: Decimal,
}
