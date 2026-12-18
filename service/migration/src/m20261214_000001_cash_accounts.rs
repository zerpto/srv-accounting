use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith (`cash_accounts`): a bank account, an e-wallet or
/// physical cash, told apart by `kind`. `tenant_id` is IAM's record, so it is a
/// plain UUID without a foreign key; `gl_account_id` stays inside this database.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "cash_accounts",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("name", ColType::String),
                ("kind", ColType::String),
                ("bank_name", ColType::StringNull),
                ("account_number", ColType::StringNull),
                ("currency", ColType::String),
                ("status", ColType::String),
                ("gl_account_id", ColType::Uuid),
            ],
            &[],
        )
        .await?;
        m.create_foreign_key(
            ForeignKey::create()
                .name("fk-cash_accounts-gl_account_id-to-accounts")
                .from(Alias::new("cash_accounts"), Alias::new("gl_account_id"))
                .to(Alias::new("accounts"), Alias::new("id"))
                .on_update(ForeignKeyAction::Cascade)
                .on_delete(ForeignKeyAction::Cascade)
                .to_owned(),
        )
        .await?;
        // A ledger account is linked to one cash account only.
        m.create_index(
            Index::create()
                .name("idx_cash_accounts_gl_account_id")
                .table(Alias::new("cash_accounts"))
                .col(Alias::new("gl_account_id"))
                .unique()
                .to_owned(),
        )
        .await?;
        // A tenant's cash accounts are listed by name.
        m.create_index(
            Index::create()
                .name("idx_cash_accounts_tenant_id_name")
                .table(Alias::new("cash_accounts"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("name"))
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "cash_accounts").await
    }
}
