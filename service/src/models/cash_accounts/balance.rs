//! Balances come from the journal; a cash account stores none.

use std::collections::HashMap;

use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, sea_query::Query};

use super::{ledger_totals::LedgerTotals, Detail, Model};
use crate::models::_entities::{journal_entries, journal_lines};

impl Model {
    /// Adds to each cash account the debits less the credits of its ledger
    /// account up to and including `as_of`, in the order given. All of them
    /// belong to `tenant_id`.
    ///
    /// A reversed entry still counts: its reversal is posted beside it.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        cash_accounts: Vec<Self>,
        as_of: NaiveDate,
    ) -> ModelResult<Vec<Detail>> {
        if cash_accounts.is_empty() {
            return Ok(Vec::new());
        }
        let ledger: Vec<Uuid> = cash_accounts.iter().map(|a| a.gl_account_id).collect();
        let sums: HashMap<Uuid, Decimal> = journal_lines::Entity::find()
            .select_only()
            .column(journal_lines::Column::AccountId)
            .column_as(journal_lines::Column::Debit.sum(), "debit")
            .column_as(journal_lines::Column::Credit.sum(), "credit")
            .filter(journal_lines::Column::AccountId.is_in(ledger))
            .filter(
                journal_lines::Column::JournalEntryId.in_subquery(
                    Query::select()
                        .column(journal_entries::Column::Id)
                        .from(journal_entries::Entity)
                        .and_where(journal_entries::Column::TenantId.eq(tenant_id))
                        .and_where(journal_entries::Column::EntryDate.lte(as_of))
                        .to_owned(),
                ),
            )
            .group_by(journal_lines::Column::AccountId)
            .into_model::<LedgerTotals>()
            .all(db)
            .await?
            .into_iter()
            .map(|totals| {
                let balance =
                    totals.debit.unwrap_or_default() - totals.credit.unwrap_or_default();
                (totals.account_id, balance)
            })
            .collect();
        Ok(cash_accounts
            .into_iter()
            .map(|cash_account| Detail {
                balance: sums
                    .get(&cash_account.gl_account_id)
                    .copied()
                    .unwrap_or(Decimal::ZERO),
                cash_account,
            })
            .collect())
    }

    /// [`Model::details`] of one cash account.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn detail<C: ConnectionTrait>(self, db: &C, as_of: NaiveDate) -> ModelResult<Detail> {
        Self::details(db, self.tenant_id, vec![self], as_of)
            .await?
            .pop()
            .ok_or_else(|| ModelError::msg("the cash account was not stored"))
    }
}
