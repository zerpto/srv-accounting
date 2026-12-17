//! The API id prefixes this service reads and writes.
//!
//! `zerpto-core` registers none: a prefix belongs to the owning service, and
//! the list of all prefixes (checked for collisions across services) is kept in
//! the `contract.openapi` project. Encode and parse with
//! `zerpto_core::http::ids::ApiIds::new(PREFIX)`.

/// A tenant, owned by IAM. Accounting only reads it from the token.
pub const TENANT: &str = "ten";
/// An account of the chart of accounts.
pub const ACCOUNT: &str = "acc";
/// A cash account (bank account, e-wallet or cash box).
pub const CASH_ACCOUNT: &str = "cash";
/// An accounting period.
pub const PERIOD: &str = "per";
/// A journal entry (the monolith's prefix; some spec examples still say `je-`).
pub const JOURNAL_ENTRY: &str = "jen";
