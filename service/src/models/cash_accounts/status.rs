/// Whether a cash account can take new documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CashAccountStatus {
    Active,
    /// Kept for its history: cash accounts are never deleted.
    Archived,
}

impl CashAccountStatus {
    pub const ALL: [Self; 2] = [Self::Active, Self::Archived];

    /// The value stored in the `status` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    /// The status `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
    }
}
