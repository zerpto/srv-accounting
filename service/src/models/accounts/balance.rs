//! What the journal says about one account.

use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, FromQueryResult};

use crate::models::_entities::journal_lines;

#[derive(Debug, FromQueryResult)]
struct Totals {
    debit: Option<Decimal>,
    credit: Option<Decimal>,
}

/// Whether any journal line is posted to the account.
///
/// # Errors
///
/// When the query fails.
pub async fn has_postings<C: ConnectionTrait>(db: &C, account_id: Uuid) -> ModelResult<bool> {
    Ok(journal_lines::Entity::find()
        .filter(journal_lines::Column::AccountId.eq(account_id))
        .one(db)
        .await?
        .is_some())
}

/// Total debits minus total credits posted to the account (zero when nothing
/// is posted).
///
/// # Errors
///
/// When the query fails.
pub async fn net_debit<C: ConnectionTrait>(db: &C, account_id: Uuid) -> ModelResult<Decimal> {
    let totals = journal_lines::Entity::find()
        .select_only()
        .column_as(journal_lines::Column::Debit.sum(), "debit")
        .column_as(journal_lines::Column::Credit.sum(), "credit")
        .filter(journal_lines::Column::AccountId.eq(account_id))
        .into_model::<Totals>()
        .one(db)
        .await?;
    Ok(totals.map_or(Decimal::ZERO, |totals| {
        totals.debit.unwrap_or_default() - totals.credit.unwrap_or_default()
    }))
}
