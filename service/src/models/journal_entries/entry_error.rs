/// Why an entry was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryError {
    /// Total debits differ from total credits.
    Unbalanced,
    UnknownAccount,
    /// A header or archived account cannot be posted to.
    AccountNotPostable,
    PeriodClosed,
    /// The entry is not in the tenant's base currency.
    CurrencyMismatch,
    AlreadyReversed,
    /// It came from a document, which has to be corrected there.
    HasSource,
}
