use uuid::Uuid;

use super::CashAccountKind;

/// What a person types to register a cash account, already checked for shape.
#[derive(Debug)]
pub struct NewCashAccount {
    pub kind: CashAccountKind,
    pub name: String,
    /// Required for a bank account, `None` otherwise.
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    /// Defaults to the tenant's base currency.
    pub currency: Option<String>,
    pub gl_account_id: Uuid,
}
