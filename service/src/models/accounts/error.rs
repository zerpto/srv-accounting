/// Why an account change was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum AccountError {
    /// Another account of the tenant already uses the code.
    CodeTaken,
    /// The parent does not exist in this tenant, or is archived.
    UnknownParent,
    ParentTypeMismatch,
    /// The parent accepts postings, so it cannot hold other accounts.
    ParentNotGroup,
    /// The parent is the account itself or one of its descendants.
    ParentCycle,
    /// There are active accounts below it.
    HasChildren,
    /// Entries are posted to it, so it cannot become a header.
    HasPostings,
    /// Its balance is not zero, so it cannot be archived.
    HasBalance,
}
