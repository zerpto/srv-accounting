//! This service's models.
//!
//! Every table has a single `id` primary key, a `UUIDv7`
//! generated in `ActiveModelBehavior::before_save`; the pattern is in
//! `zerpto_core::events::outbox` (`entity.rs` and `model.rs`).
//!
//! `_entities` holds the plain `SeaORM` entities; the sibling modules add the
//! domain logic.

// SeaORM entities declare `enum Relation {}` when a table has no relations.
// Allowed here because regenerating the entities overwrites `_entities/`.
#[allow(clippy::empty_enums)]
pub mod _entities;
pub mod accounts;
pub mod cash_accounts;
pub mod chart_seedings;
pub mod journal_entries;
pub mod journal_lines;
pub mod periods;
