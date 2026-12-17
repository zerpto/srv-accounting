use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A source document (`tenant_id`, `source`, `source_id`) gets at most one
/// entry, also under concurrent calls: the `Journal Entries` gRPC service
/// relies on it. Reversing entries carry the same source and the id of the
/// entry they reverse, so they are left out, as are manual entries (no
/// `source_id`).
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared(
                "CREATE UNIQUE INDEX IF NOT EXISTS idx_journal_entries_tenant_id_source \
                 ON journal_entries (tenant_id, source, source_id) \
                 WHERE reversal_of_id IS NULL AND source_id IS NOT NULL",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP INDEX IF EXISTS idx_journal_entries_tenant_id_source")
            .await?;
        Ok(())
    }
}
