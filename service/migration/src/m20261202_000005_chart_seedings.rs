use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One row per tenant whose standard chart of accounts was seeded.
///
/// It is written in the same transaction as the seed, and its unique `tenant_id`
/// makes a replayed or concurrent `extension.enabled` event a no-op, even
/// after the tenant archived the seeded accounts. `tenant_id` is IAM's
/// record: a plain UUID. `event_id` is the IAM event that seeded it.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "chart_seedings",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("event_id", ColType::String),
            ],
            &[],
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx_chart_seedings_tenant_id")
                .table(Alias::new("chart_seedings"))
                .col(Alias::new("tenant_id"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "chart_seedings").await
    }
}
