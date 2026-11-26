//! `SeaORM` entity for the `journal_entries` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "journal_entries")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique_key = "idx_journal_entries_tenant_id_number")]
    pub tenant_id: Uuid,
    #[sea_orm(unique_key = "idx_journal_entries_tenant_id_number")]
    pub number: String,
    pub entry_date: Date,
    pub description: String,
    pub currency: String,
    pub source: String,
    pub source_id: Option<String>,
    pub status: String,
    pub reversal_of_id: Option<Uuid>,
    pub period_id: Uuid,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
