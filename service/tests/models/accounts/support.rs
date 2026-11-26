use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;
use zerpto_accounting::models::accounts;

/// The tenant's accounts, archived ones included, ordered by code.
pub async fn accounts_of(db: &DatabaseConnection, tenant: Uuid) -> Vec<accounts::Model> {
    accounts::Entity::find()
        .filter(accounts::Column::TenantId.eq(tenant))
        .order_by_asc(accounts::Column::Code)
        .all(db)
        .await
        .unwrap()
}

/// Archives every account of the tenant, as a tenant clearing its chart would.
pub async fn archive_all(db: &DatabaseConnection, tenant: Uuid) {
    accounts::Entity::update_many()
        .col_expr(accounts::Column::Status, Expr::value("archived"))
        .filter(accounts::Column::TenantId.eq(tenant))
        .exec(db)
        .await
        .unwrap();
}
