use sea_orm::prelude::Decimal;

use super::Model;

/// A cash account with the balance of its ledger account.
#[derive(Debug)]
pub struct Detail {
    pub cash_account: Model,
    /// Debits less credits of the ledger account, up to the date asked for.
    pub balance: Decimal,
}
