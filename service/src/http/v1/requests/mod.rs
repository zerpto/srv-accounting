//! `/v1` request bodies and queries. A body derives `Validate` (taken as
//! `ValidatedJson`), and `into_domain()` turns it into the value a model takes.

pub mod accounts;
pub mod cash_accounts;
pub mod journal;
