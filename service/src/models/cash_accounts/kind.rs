/// What holds the money.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CashAccountKind {
    /// A bank account: the only kind with a bank name and an account number.
    Bank,
    /// A digital wallet such as OVO or `GoPay`.
    EWallet,
    /// Physical cash held by someone.
    Cash,
}

impl CashAccountKind {
    pub const ALL: [Self; 3] = [Self::Bank, Self::EWallet, Self::Cash];

    /// The value stored in the `kind` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bank => "bank",
            Self::EWallet => "e_wallet",
            Self::Cash => "cash",
        }
    }

    /// The kind `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }
}
