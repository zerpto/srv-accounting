/// Whether an account can be picked for new entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStatus {
    Active,
    /// Kept for its history: accounts are never deleted.
    Archived,
}

impl AccountStatus {
    /// The value stored in the `status` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }
}
