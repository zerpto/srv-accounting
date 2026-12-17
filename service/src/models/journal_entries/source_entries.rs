//! The entry of one source document (an invoice, a payment ...) booked by
//! another service: safe to retry, at most one entry per source.

use chrono::NaiveDate;
use loco_rs::prelude::*;

use super::{model::is_unique_violation, EntryError, EntryStatus, Posting};
use crate::models::{
    _entities::{
        journal_entries::{Column, Entity, Model},
        journal_lines,
    },
    accounts,
};

/// Losing the race for the entry number or for the source is retried: the
/// retry then finds what the winner booked.
const ATTEMPTS: usize = 6;

/// What happened to a posting for a source.
#[derive(Debug)]
pub enum SourcePost {
    /// Booked now (`replayed` false) or by an earlier identical call.
    Posted { entry: Model, replayed: bool },
    /// Nothing booked: `PeriodClosed`, `CurrencyMismatch` or `Unbalanced`.
    Refused(EntryError),
    /// Nothing booked: `UnknownAccount` or `AccountNotPostable`, with the
    /// accounts that caused it.
    RejectedAccounts {
        error: EntryError,
        account_ids: Vec<Uuid>,
    },
    /// The source already has an entry that differs from the request.
    Conflict(Model),
    /// The source's entry was reversed (this is that entry).
    Reversed(Model),
}

/// What happened to a reversal for a source.
#[derive(Debug)]
pub enum SourceReversal {
    /// Reversed now (`replayed` false) or by an earlier call.
    Reversed {
        original: Model,
        /// Boxed: two entries side by side would make every variant that large.
        reversal: Box<Model>,
        replayed: bool,
    },
    /// Nothing booked: the period of the date is closed.
    PeriodClosed(Model),
    /// The source has no entry.
    NotFound,
}

impl Model {
    /// The original entry (not a reversal) the source holds in the tenant.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_by_source<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        source: &str,
        source_id: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Source.eq(source))
            .filter(Column::SourceId.eq(source_id))
            .filter(Column::ReversalOfId.is_null())
            .one(db)
            .await?)
    }

    /// Books the entry of the document `posting.source` / `posting.source_id`
    /// (required). Repeating the same entry books nothing new; a different
    /// one for a source that has an entry is a conflict; a reversed source
    /// cannot be posted again. The rules of the entry itself are those of
    /// [`Model::post_in`].
    ///
    /// # Errors
    ///
    /// A failed query, or when the race for the source kept being lost.
    pub async fn post_for_source(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        base_currency: &str,
        posting: Posting<'_>,
    ) -> ModelResult<SourcePost> {
        let mut attempt = 1;
        loop {
            match Self::try_post_for_source(db, tenant_id, base_currency, &posting).await {
                Err(err) if is_unique_violation(&err) && attempt < ATTEMPTS => attempt += 1,
                result => return result,
            }
        }
    }

    async fn try_post_for_source(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        base_currency: &str,
        posting: &Posting<'_>,
    ) -> ModelResult<SourcePost> {
        let source_id = posting
            .source_id
            .as_deref()
            .ok_or_else(|| ModelError::msg("a source posting needs a source id"))?;
        if let Some(existing) =
            Self::find_by_source(db, tenant_id, posting.source, source_id).await?
        {
            if existing.status == EntryStatus::Reversed.as_str() {
                return Ok(SourcePost::Reversed(existing));
            }
            return Ok(if existing.is_same_as(db, posting).await? {
                SourcePost::Posted {
                    entry: existing,
                    replayed: true,
                }
            } else {
                SourcePost::Conflict(existing)
            });
        }
        if posting.currency != base_currency {
            return Ok(SourcePost::Refused(EntryError::CurrencyMismatch));
        }
        if let Some(rejected) = Self::rejected_accounts(db, tenant_id, posting).await? {
            return Ok(rejected);
        }

        let txn = db.begin().await?;
        let again = Posting {
            date: posting.date,
            description: posting.description,
            currency: posting.currency,
            source: posting.source,
            source_id: posting.source_id.clone(),
            lines: posting.lines,
        };
        let entry = match Self::post_in(&txn, tenant_id, base_currency, again).await? {
            Ok(entry) => entry,
            Err(err) => return Ok(SourcePost::Refused(err)),
        };
        txn.commit().await?;
        Ok(SourcePost::Posted {
            entry,
            replayed: false,
        })
    }

    /// The accounts of the lines the tenant does not have, or else those that
    /// do not accept postings. `None` when every account is fine.
    async fn rejected_accounts(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        posting: &Posting<'_>,
    ) -> ModelResult<Option<SourcePost>> {
        let mut ids: Vec<Uuid> = Vec::new();
        for line in posting.lines {
            if !ids.contains(&line.account_id) {
                ids.push(line.account_id);
            }
        }
        let found = accounts::Model::find_many_in_tenant(db, tenant_id, ids.clone()).await?;
        let unknown: Vec<Uuid> = ids
            .iter()
            .copied()
            .filter(|id| !found.iter().any(|account| account.id == *id))
            .collect();
        if !unknown.is_empty() {
            return Ok(Some(SourcePost::RejectedAccounts {
                error: EntryError::UnknownAccount,
                account_ids: unknown,
            }));
        }
        let not_postable: Vec<Uuid> = ids
            .iter()
            .copied()
            .filter(|id| {
                found
                    .iter()
                    .any(|account| account.id == *id && !account.accepts_postings())
            })
            .collect();
        Ok(
            (!not_postable.is_empty()).then_some(SourcePost::RejectedAccounts {
                error: EntryError::AccountNotPostable,
                account_ids: not_postable,
            }),
        )
    }

    /// Whether the stored entry has the date, currency and lines (account,
    /// debit and credit, in order) of `posting`. The texts are not compared.
    async fn is_same_as(
        &self,
        db: &DatabaseConnection,
        posting: &Posting<'_>,
    ) -> ModelResult<bool> {
        if self.entry_date != posting.date {
            return Ok(false);
        }
        if self.currency != posting.currency {
            return Ok(false);
        }
        let stored = journal_lines::Entity::find()
            .filter(journal_lines::Column::JournalEntryId.eq(self.id))
            .order_by_asc(journal_lines::Column::Position)
            .all(db)
            .await?;
        Ok(stored.len() == posting.lines.len()
            && stored.iter().zip(posting.lines).all(|(stored, line)| {
                stored.account_id == line.account_id
                    && stored.debit == line.debit
                    && stored.credit == line.credit
            }))
    }

    /// Reverses the entry of the source with a new entry dated `date`. A
    /// source is reversed at most once; repeating answers the first reversal.
    ///
    /// # Errors
    ///
    /// A failed query, or when the race for the entry kept being lost.
    pub async fn reverse_for_source(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        source: &str,
        source_id: &str,
        date: NaiveDate,
    ) -> ModelResult<SourceReversal> {
        let mut attempt = 1;
        loop {
            let result = Self::try_reverse_for_source(db, tenant_id, source, source_id, date).await;
            match result {
                Ok(Some(done)) => return Ok(done),
                // Another call reversed it first: the next round replays it.
                Ok(None) if attempt < ATTEMPTS => attempt += 1,
                Ok(None) => return Err(ModelError::msg("the entry kept being reversed")),
                Err(err) if is_unique_violation(&err) && attempt < ATTEMPTS => attempt += 1,
                Err(err) => return Err(err),
            }
        }
    }

    async fn try_reverse_for_source(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        source: &str,
        source_id: &str,
        date: NaiveDate,
    ) -> ModelResult<Option<SourceReversal>> {
        let Some(original) = Self::find_by_source(db, tenant_id, source, source_id).await? else {
            return Ok(Some(SourceReversal::NotFound));
        };
        if original.status == EntryStatus::Reversed.as_str() {
            let reversal = Entity::find()
                .filter(Column::TenantId.eq(tenant_id))
                .filter(Column::ReversalOfId.eq(original.id))
                .one(db)
                .await?
                .ok_or_else(|| ModelError::msg("the reversing entry was not found"))?;
            return Ok(Some(SourceReversal::Reversed {
                original,
                reversal: Box::new(reversal),
                replayed: true,
            }));
        }
        let txn = db.begin().await?;
        match original.reverse_in(&txn, date).await? {
            Ok(reversal) => {
                txn.commit().await?;
                Ok(Some(SourceReversal::Reversed {
                    original,
                    reversal: Box::new(reversal),
                    replayed: false,
                }))
            }
            Err(EntryError::PeriodClosed) => Ok(Some(SourceReversal::PeriodClosed(original))),
            Err(EntryError::AlreadyReversed) => Ok(None),
            Err(_) => Err(ModelError::msg("the entry could not be reversed")),
        }
    }
}
