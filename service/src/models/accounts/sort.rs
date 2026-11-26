use super::SortField;

/// `?sort=`: a field, with `-` in front for descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub field: SortField,
    pub descending: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Self {
            field: SortField::Code,
            descending: false,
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
        let field = match name {
            "code" => SortField::Code,
            "name" => SortField::Name,
            "type" => SortField::Type,
            "created_at" => SortField::CreatedAt,
            _ => return None,
        };
        Some(Self { field, descending })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dash_means_descending() {
        let sort = Sort::parse("-name").unwrap();
        assert_eq!(sort.field, SortField::Name);
        assert!(sort.descending);
        assert!(!Sort::parse("code").unwrap().descending);
        assert!(Sort::parse("balance").is_none());
    }
}
