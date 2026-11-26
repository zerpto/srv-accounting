use uuid::Uuid;

/// A change to an account. Every field is optional; the code and the type
/// never change.
#[derive(Debug, Default)]
pub struct AccountChanges {
    pub name: Option<String>,
    /// `Some(None)` clears it.
    pub description: Option<Option<String>>,
    /// `Some(None)` moves the account to the top level.
    pub parent_id: Option<Option<Uuid>>,
    pub is_postable: Option<bool>,
}
