use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith.
///
/// `tenant_id` is IAM's record: a plain UUID. `source_id` names the document of another service that made the entry (or
/// the entry a reversal reverses), so it is text without a foreign key.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "journal_entries",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("number", ColType::String),
                ("entry_date", ColType::Date),
                ("description", ColType::String),
                ("currency", ColType::String),
                ("source", ColType::String),
                ("source_id", ColType::StringNull),
                ("status", ColType::String),
                ("reversal_of_id", ColType::UuidNull),
                ("period_id", ColType::Uuid),
            ],
            &[],
        )
        .await?;
        m.create_foreign_key(
            ForeignKey::create()
                .name("fk-journal_entries-period_id-to-periods")
                .from(Alias::new("journal_entries"), Alias::new("period_id"))
                .to(Alias::new("periods"), Alias::new("id"))
                .on_update(ForeignKeyAction::Cascade)
                .on_delete(ForeignKeyAction::Cascade)
                .to_owned(),
        )
        .await?;
        // Numbers run in sequence within a tenant.
        m.create_index(
            Index::create()
                .name("idx_journal_entries_tenant_id_number")
                .table(Alias::new("journal_entries"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("number"))
                .unique()
                .to_owned(),
        )
        .await?;
        // The journal is listed newest first, by date or by creation.
        m.create_index(
            Index::create()
                .name("idx_journal_entries_tenant_id_entry_date")
                .table(Alias::new("journal_entries"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("entry_date"))
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "journal_entries").await
    }
}
