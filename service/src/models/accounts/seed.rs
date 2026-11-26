//! Giving a new tenant the standard chart of accounts.

use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::{AccountStatus, SeedOutcome};
use crate::{
    data::CHART,
    models::_entities::{
        accounts::{ActiveModel, Column, Entity, Model},
        chart_seedings,
    },
};

impl Model {
    /// Inserts the standard chart (`data::CHART`) for the tenant, in ONE
    /// transaction together with the tenant's `chart_seedings` marker.
    ///
    /// Safe to repeat and to run concurrently: the marker's unique
    /// `tenant_id` lets exactly one call win, and the others get
    /// `AlreadySeeded` without touching the accounts, even when the tenant
    /// has archived every seeded account since. A tenant that already has
    /// accounts of its own keeps them as they are (`SkippedExistingAccounts`).
    /// `event_id` is the IAM event that asked for it, kept on the marker.
    ///
    /// # Errors
    ///
    /// When a query fails (the transaction is then rolled back, marker
    /// included, so a retry starts clean).
    pub async fn seed_default_chart(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        event_id: &str,
    ) -> ModelResult<SeedOutcome> {
        if chart_seedings::Model::find_for_tenant(db, tenant_id)
            .await?
            .is_some()
        {
            return Ok(SeedOutcome::AlreadySeeded);
        }

        let txn = db.begin().await?;
        // The marker goes in first: a concurrent seed for the same tenant
        // waits here for this transaction and then loses on the unique index.
        let marker = chart_seedings::ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            event_id: ActiveValue::set(event_id.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await;
        match marker {
            Ok(_) => {}
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                txn.rollback().await?;
                return Ok(SeedOutcome::AlreadySeeded);
            }
            Err(err) => return Err(err.into()),
        }

        let has_accounts = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .one(&txn)
            .await?
            .is_some();
        if has_accounts {
            txn.commit().await?;
            return Ok(SeedOutcome::SkippedExistingAccounts);
        }

        // A header precedes its children in the chart, so a parent's id is
        // known by the time a child is inserted.
        let mut ids: HashMap<&str, Uuid> = HashMap::new();
        for entry in CHART {
            let parent_id = match entry.parent {
                Some(code) => Some(*ids.get(code).ok_or_else(|| {
                    ModelError::msg(&format!(
                        "chart account {} names the unknown parent {code}",
                        entry.code
                    ))
                })?),
                None => None,
            };
            let account = ActiveModel {
                tenant_id: ActiveValue::set(tenant_id),
                parent_id: ActiveValue::set(parent_id),
                code: ActiveValue::set(entry.code.to_string()),
                name: ActiveValue::set(entry.name.to_string()),
                description: ActiveValue::set(Some(entry.description.to_string())),
                account_type: ActiveValue::set(entry.account_type.as_str().to_string()),
                is_postable: ActiveValue::set(entry.postable),
                status: ActiveValue::set(AccountStatus::Active.as_str().to_string()),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            ids.insert(entry.code, account.id);
        }
        txn.commit().await?;
        Ok(SeedOutcome::Seeded(CHART.len()))
    }
}
