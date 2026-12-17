/// Why a cash account was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum CashAccountError {
    /// A ledger account that does not exist, is archived, or cannot be
    /// posted to.
    UnknownAccount,
    /// The ledger account is not an asset account.
    AccountNotAsset,
    /// Another cash account already follows the ledger account.
    GlAccountAlreadyLinked,
    /// Cash accounts are in the tenant's base currency.
    CurrencyMismatch,
}
