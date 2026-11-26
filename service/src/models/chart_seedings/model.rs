//! Reading seeding markers. They are written by
//! `accounts::Model::seed_default_chart`, in the seed's own transaction.

use loco_rs::prelude::*;

use crate::models::_entities::chart_seedings::{ActiveModel, Column, Entity, Model};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.id.is_not_set() {
            self.id = ActiveValue::Set(Uuid::now_v7());
        }
        if !insert && self.updated_at.is_unchanged() {
            self.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(self)
    }
}

impl Model {
    /// The tenant's marker, when its chart was seeded.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_for_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .one(db)
            .await?)
    }
}
