#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261202_000001_accounts;
mod m20261202_000002_periods;
mod m20261202_000003_journal_entries;
mod m20261202_000004_journal_lines;
mod m20261202_000005_chart_seedings;
mod m20261212_000001_journal_entries_source_unique;
mod m20261214_000001_cash_accounts;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261202_000001_accounts::Migration),
            Box::new(m20261202_000002_periods::Migration),
            Box::new(m20261202_000003_journal_entries::Migration),
            Box::new(m20261202_000004_journal_lines::Migration),
            Box::new(m20261202_000005_chart_seedings::Migration),
            Box::new(m20261212_000001_journal_entries_source_unique::Migration),
            Box::new(m20261214_000001_cash_accounts::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
