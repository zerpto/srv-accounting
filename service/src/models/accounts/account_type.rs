/// The five kinds of account; the normal balance follows from the kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountType {
    Asset,
    Liability,
    Equity,
    Revenue,
    Expense,
}

impl AccountType {
    pub const ALL: [Self; 5] = [
        Self::Asset,
        Self::Liability,
        Self::Equity,
        Self::Revenue,
        Self::Expense,
    ];

    /// The value stored in the `account_type` column and shown as `type`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asset => "asset",
            Self::Liability => "liability",
            Self::Equity => "equity",
            Self::Revenue => "revenue",
            Self::Expense => "expense",
        }
    }

    /// The type `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == value)
    }

    /// Debit for assets and expenses, credit for the rest.
    #[must_use]
    pub const fn normal_balance(self) -> &'static str {
        match self {
            Self::Asset | Self::Expense => "debit",
            Self::Liability | Self::Equity | Self::Revenue => "credit",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_normal_balance_follows_the_type() {
        for (value, balance) in [
            ("asset", "debit"),
            ("expense", "debit"),
            ("liability", "credit"),
            ("equity", "credit"),
            ("revenue", "credit"),
        ] {
            assert_eq!(AccountType::parse(value).unwrap().normal_balance(), balance);
        }
        assert!(AccountType::parse("income").is_none());
    }
}
