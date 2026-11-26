use crate::models::accounts::AccountType;

/// One account of the standard chart.
#[derive(Debug, Clone, Copy)]
pub struct ChartEntry {
    pub code: &'static str,
    pub name: &'static str,
    /// What the account is for, in a few plain words.
    pub description: &'static str,
    pub account_type: AccountType,
    /// Code of the header this account sits under.
    pub parent: Option<&'static str>,
    /// `false` for a header, which only groups the accounts below it.
    pub postable: bool,
}

impl ChartEntry {
    /// A top-level header: groups accounts and accepts no postings.
    #[must_use]
    pub const fn header(
        code: &'static str,
        name: &'static str,
        description: &'static str,
        account_type: AccountType,
    ) -> Self {
        Self {
            code,
            name,
            description,
            account_type,
            parent: None,
            postable: false,
        }
    }

    /// A postable account under the header with code `parent`.
    #[must_use]
    pub const fn account(
        code: &'static str,
        name: &'static str,
        description: &'static str,
        account_type: AccountType,
        parent: &'static str,
    ) -> Self {
        Self {
            code,
            name,
            description,
            account_type,
            parent: Some(parent),
            postable: true,
        }
    }
}
