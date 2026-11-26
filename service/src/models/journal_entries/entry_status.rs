/// Where an entry stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryStatus {
    Posted,
    /// Cancelled by a later entry; it stays in the books.
    Reversed,
}

impl EntryStatus {
    /// The value stored in the `status` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Posted => "posted",
            Self::Reversed => "reversed",
        }
    }
}
