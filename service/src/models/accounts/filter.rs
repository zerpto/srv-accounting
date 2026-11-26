use chrono::{DateTime, Utc};

use super::AccountType;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub account_type: Option<AccountType>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
