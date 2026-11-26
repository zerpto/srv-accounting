use uuid::Uuid;

use super::AccountType;

/// What a person types to add an account, already checked for shape.
#[derive(Debug)]
pub struct NewAccount {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub account_type: AccountType,
    pub parent_id: Option<Uuid>,
    pub is_postable: bool,
}
