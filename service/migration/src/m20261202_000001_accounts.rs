use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith (`accounts`, with the later `description`
/// column). `tenant_id` is IAM's record, so it is a plain UUID without a
/// foreign key. `parent_id` stays inside this table.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "accounts",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                // The header account this one sits under.
                ("parent_id", ColType::UuidNull),
                ("code", ColType::String),
                ("name", ColType::String),
                ("description", ColType::TextNull),
                ("account_type", ColType::String),
                ("is_postable", ColType::Boolean),
                ("status", ColType::String),
            ],
            &[],
        )
        .await?;
        // A code is unique within a tenant.
        m.create_index(
            Index::create()
                .name("idx_accounts_tenant_id_code")
                .table(Alias::new("accounts"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("code"))
                .unique()
                .to_owned(),
        )
        .await?;
        // Children of an account are listed and counted by parent.
        m.create_index(
            Index::create()
                .name("idx_accounts_parent_id")
                .table(Alias::new("accounts"))
                .col(Alias::new("parent_id"))
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "accounts").await
    }
}
