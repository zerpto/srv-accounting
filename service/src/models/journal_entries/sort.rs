use super::SortKey;

/// `?sort=`: `date` or `created_at`, with `-` in front for descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub key: SortKey,
    pub descending: bool,
}

impl Default for Sort {
    /// Newest first.
    fn default() -> Self {
        Self {
            key: SortKey::Date,
            descending: true,
        }
    }
}

impl Sort {
    /// The order `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let (descending, name) = value
            .strip_prefix('-')
            .map_or((false, value), |name| (true, name));
        let key = match name {
            "date" => SortKey::Date,
            "created_at" => SortKey::CreatedAt,
            _ => return None,
        };
        Some(Self { key, descending })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_by_default_and_a_dash_means_descending() {
        assert_eq!(Sort::default().key, SortKey::Date);
        assert!(Sort::default().descending);
        assert!(!Sort::parse("date").unwrap().descending);
        assert!(Sort::parse("-created_at").unwrap().descending);
        assert!(Sort::parse("number").is_none());
    }
}
