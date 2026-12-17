use super::CashAccountStatus;

/// A change to a cash account. Every field is optional; the kind, the ledger
/// account and the currency never change.
#[derive(Debug, Default)]
pub struct CashAccountChanges {
    pub name: Option<String>,
    /// Ignored unless the cash account is a bank account.
    pub bank_name: Option<String>,
    /// Ignored unless the cash account is a bank account.
    pub account_number: Option<String>,
    pub status: Option<CashAccountStatus>,
}
