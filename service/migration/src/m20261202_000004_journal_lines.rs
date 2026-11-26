use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith. Both references stay inside this database.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "journal_lines",
            &[
                ("id", ColType::PkUuid),
                ("description", ColType::StringNull),
                ("debit", ColType::DecimalLen(19, 2)),
                ("credit", ColType::DecimalLen(19, 2)),
                // Order of the line within its entry.
                ("position", ColType::BigInteger),
                ("journal_entry_id", ColType::Uuid),
                ("account_id", ColType::Uuid),
            ],
            &[],
        )
        .await?;
        for (col, reftable) in [
            ("journal_entry_id", "journal_entries"),
            ("account_id", "accounts"),
        ] {
            m.create_foreign_key(
                ForeignKey::create()
                    .name(format!("fk-journal_lines-{col}-to-{reftable}"))
                    .from(Alias::new("journal_lines"), Alias::new(col))
                    .to(Alias::new(reftable), Alias::new("id"))
                    .on_update(ForeignKeyAction::Cascade)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;
        }
        // "Everything that touched one account".
        m.create_index(
            Index::create()
                .name("idx_journal_lines_account_id")
                .table(Alias::new("journal_lines"))
                .col(Alias::new("account_id"))
                .to_owned(),
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx_journal_lines_journal_entry_id")
                .table(Alias::new("journal_lines"))
                .col(Alias::new("journal_entry_id"))
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "journal_lines").await
    }
}
