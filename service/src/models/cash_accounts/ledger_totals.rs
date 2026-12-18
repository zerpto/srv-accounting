use sea_orm::{prelude::Decimal, FromQueryResult};
use uuid::Uuid;

/// The summed journal lines of one ledger account.
#[derive(Debug, FromQueryResult)]
pub struct LedgerTotals {
    pub account_id: Uuid,
    pub debit: Option<Decimal>,
    pub credit: Option<Decimal>,
}
