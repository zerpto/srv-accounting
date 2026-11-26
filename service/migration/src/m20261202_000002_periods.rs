use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith. `tenant_id` is IAM's record: a plain UUID.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "periods",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                // `2026-10`: one accounting period per calendar month.
                ("name", ColType::String),
                ("start_date", ColType::Date),
                ("end_date", ColType::Date),
                ("status", ColType::String),
                ("closed_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[],
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx_periods_tenant_id_name")
                .table(Alias::new("periods"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("name"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "periods").await
    }
}
