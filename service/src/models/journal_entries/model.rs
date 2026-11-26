//! Reading, posting and reversing entries. Every query is scoped by tenant.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::{
    prelude::Decimal,
    sea_query::{Expr, Query},
};
use zerpto_core::http::ids::ApiIds;

use super::{
    cursor::Cursor,
    draft::{Draft, DraftLine},
    Detail, EntryError, EntryStatus, Filter, InvalidCursor, NewEntry, Page, Posting, Sort,
    SortKey, MANUAL,
};
use crate::{
    http::ids::JOURNAL_ENTRY,
    models::{
        _entities::{
            journal_entries::{ActiveModel, Column, Entity, Model},
            journal_lines,
        },
        accounts, periods,
    },
};

/// Posting again after losing a race for the entry number is safe; this many
/// attempts is far more than a race needs.
const ATTEMPTS: usize = 3;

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

fn is_unique_violation(err: &ModelError) -> bool {
    let text = err.to_string().to_lowercase();
    text.contains("unique") || text.contains("duplicate")
}

impl Model {
    /// The tenant's entry with this `id`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }

    /// Loads the lines of each entry, in the order given.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        entries: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if entries.is_empty() {
            return Ok(Vec::new());
        }
        let entry_ids: Vec<Uuid> = entries.iter().map(|e| e.id).collect();
        let stored = journal_lines::Entity::find()
            .filter(journal_lines::Column::JournalEntryId.is_in(entry_ids))
            .order_by_asc(journal_lines::Column::JournalEntryId)
            .order_by_asc(journal_lines::Column::Position)
            .all(db)
            .await?;
        let mut lines: HashMap<Uuid, Vec<journal_lines::Model>> = HashMap::new();
        for line in stored {
            lines.entry(line.journal_entry_id).or_default().push(line);
        }
        Ok(entries
            .into_iter()
            .map(|entry| Detail {
                lines: lines.remove(&entry.id).unwrap_or_default(),
                entry,
            })
            .collect())
    }

    async fn detail<C: ConnectionTrait>(db: &C, entry: Self) -> ModelResult<Detail> {
        Self::details(db, vec![entry])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the entry was not stored"))
    }

    /// One page of the tenant's journal, `limit` entries at most.
    ///
    /// # Errors
    ///
    /// `Ok(Err(InvalidCursor))` for a cursor this list did not hand out; the
    /// outer error is a failed query.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        filter: &Filter,
        sort: Sort,
        cursor: Option<&str>,
        limit: u64,
    ) -> ModelResult<std::result::Result<Page, InvalidCursor>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(account_id) = filter.account_id {
            condition = condition.add(
                Column::Id.in_subquery(
                    Query::select()
                        .column(journal_lines::Column::JournalEntryId)
                        .from(journal_lines::Entity)
                        .and_where(journal_lines::Column::AccountId.eq(account_id))
                        .to_owned(),
                ),
            );
        }
        if let Some(period_id) = filter.period_id {
            condition = condition.add(Column::PeriodId.eq(period_id));
        }
        if let Some(from) = filter.date_from {
            condition = condition.add(Column::EntryDate.gte(from));
        }
        if let Some(to) = filter.date_to {
            condition = condition.add(Column::EntryDate.lte(to));
        }
        if let Some(source) = &filter.source {
            condition = condition.add(Column::Source.eq(source));
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }

        if let Some(cursor) = cursor {
            let Some(after) = Cursor::decode(cursor, sort.key) else {
                return Ok(Err(InvalidCursor));
            };
            let by_id = if sort.descending {
                Column::Id.lt(after.id)
            } else {
                Column::Id.gt(after.id)
            };
            condition = condition.add(match after.date {
                None => Condition::all().add(by_id),
                Some(date) => {
                    let by_date = if sort.descending {
                        Column::EntryDate.lt(date)
                    } else {
                        Column::EntryDate.gt(date)
                    };
                    Condition::any()
                        .add(by_date)
                        .add(Condition::all().add(Column::EntryDate.eq(date)).add(by_id))
                }
            });
        }

        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        let mut select = Entity::find().filter(condition);
        if sort.key == SortKey::Date {
            select = select.order_by(Column::EntryDate, order.clone());
        }
        // One more than asked for says whether another page exists.
        let mut items = select
            .order_by(Column::Id, order)
            .limit(limit + 1)
            .all(db)
            .await?;
        let has_more = items.len() as u64 > limit;
        items.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        let next_cursor = has_more.then(|| items.last()).flatten().map(|last| {
            Cursor {
                date: (sort.key == SortKey::Date).then_some(last.entry_date),
                id: last.id,
            }
            .encode()
        });
        Ok(Ok(Page { items, next_cursor }))
    }

    /// Posts a manual entry: a dated entry whose debits equal its credits,
    /// on accounts that accept postings, in a period that is still open, in
    /// the tenant's `base_currency`.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the entry was refused; the outer error is a
    /// failed query.
    pub async fn post_manual(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        base_currency: &str,
        new: NewEntry,
    ) -> ModelResult<std::result::Result<Detail, EntryError>> {
        let mut attempt = 1;
        loop {
            match Self::try_post(db, tenant_id, base_currency, &new).await {
                Err(err) if is_unique_violation(&err) && attempt < ATTEMPTS => attempt += 1,
                result => return result,
            }
        }
    }

    async fn try_post(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        base_currency: &str,
        new: &NewEntry,
    ) -> ModelResult<std::result::Result<Detail, EntryError>> {
        let txn = db.begin().await?;
        let posting = Posting {
            date: new.date,
            description: &new.description,
            currency: &new.currency,
            source: MANUAL,
            source_id: None,
            lines: &new.lines,
        };
        let entry = match Self::post_in(&txn, tenant_id, base_currency, posting).await? {
            Ok(entry) => entry,
            Err(err) => return Ok(Err(err)),
        };
        txn.commit().await?;
        Ok(Ok(Self::detail(db, entry).await?))
    }

    /// Posts an entry inside the caller's transaction, so a document can be
    /// posted and booked together: the entry is in `base_currency`, debits
    /// equal credits, accounts accept postings and the period is open.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the entry was refused; the outer error is a
    /// failed query.
    pub async fn post_in<C: ConnectionTrait>(
        txn: &C,
        tenant_id: Uuid,
        base_currency: &str,
        posting: Posting<'_>,
    ) -> ModelResult<std::result::Result<Self, EntryError>> {
        if posting.currency != base_currency {
            return Ok(Err(EntryError::CurrencyMismatch));
        }
        let debits: Decimal = posting.lines.iter().map(|l| l.debit).sum();
        let credits: Decimal = posting.lines.iter().map(|l| l.credit).sum();
        if debits != credits {
            return Ok(Err(EntryError::Unbalanced));
        }

        let mut lines = Vec::with_capacity(posting.lines.len());
        let mut checked: HashSet<Uuid> = HashSet::new();
        for line in posting.lines {
            if !checked.contains(&line.account_id) {
                let Some(account) =
                    accounts::Model::find_in_tenant(txn, tenant_id, line.account_id).await?
                else {
                    return Ok(Err(EntryError::UnknownAccount));
                };
                if !account.is_postable || !account.is_active() {
                    return Ok(Err(EntryError::AccountNotPostable));
                }
                checked.insert(line.account_id);
            }
            lines.push(DraftLine {
                account_id: line.account_id,
                description: line.description.clone(),
                debit: line.debit,
                credit: line.credit,
            });
        }
        let period = periods::Model::find_or_open(txn, tenant_id, posting.date).await?;
        if period.is_closed() {
            return Ok(Err(EntryError::PeriodClosed));
        }
        let entry = Self::store(
            txn,
            Draft {
                tenant_id,
                period: &period,
                date: posting.date,
                description: posting.description.to_string(),
                currency: posting.currency.to_string(),
                source: posting.source,
                source_id: posting.source_id,
                reversal_of: None,
                lines,
            },
        )
        .await?;
        Ok(Ok(entry))
    }

    /// Reverses a posted manual entry: a new entry dated `today` with every
    /// debit and credit swapped. The original stays, marked `reversed`.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn reverse(
        self,
        db: &DatabaseConnection,
        today: NaiveDate,
    ) -> ModelResult<std::result::Result<Detail, EntryError>> {
        let mut attempt = 1;
        loop {
            match self.try_reverse(db, today).await {
                Err(err) if is_unique_violation(&err) && attempt < ATTEMPTS => attempt += 1,
                result => return result,
            }
        }
    }

    async fn try_reverse(
        &self,
        db: &DatabaseConnection,
        today: NaiveDate,
    ) -> ModelResult<std::result::Result<Detail, EntryError>> {
        if self.source != MANUAL {
            return Ok(Err(EntryError::HasSource));
        }
        let txn = db.begin().await?;
        let entry = match self.reverse_in(&txn, today).await? {
            Ok(entry) => entry,
            Err(err) => return Ok(Err(err)),
        };
        txn.commit().await?;
        Ok(Ok(Self::detail(db, entry).await?))
    }

    /// Reverses the entry inside the caller's transaction, so the document
    /// that made it can be voided together with it. The new entry has the same
    /// source.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn reverse_in<C: ConnectionTrait>(
        &self,
        txn: &C,
        today: NaiveDate,
    ) -> ModelResult<std::result::Result<Self, EntryError>> {
        let period = periods::Model::find_or_open(txn, self.tenant_id, today).await?;
        if period.is_closed() {
            return Ok(Err(EntryError::PeriodClosed));
        }
        // Only one request can move the entry from posted to reversed.
        let flipped = Entity::update_many()
            .col_expr(Column::Status, Expr::value(EntryStatus::Reversed.as_str()))
            .filter(Column::Id.eq(self.id))
            .filter(Column::Status.eq(EntryStatus::Posted.as_str()))
            .exec(txn)
            .await?;
        if flipped.rows_affected != 1 {
            return Ok(Err(EntryError::AlreadyReversed));
        }
        let lines = journal_lines::Entity::find()
            .filter(journal_lines::Column::JournalEntryId.eq(self.id))
            .order_by_asc(journal_lines::Column::Position)
            .all(txn)
            .await?
            .into_iter()
            .map(|line| DraftLine {
                account_id: line.account_id,
                description: line.description,
                debit: line.credit,
                credit: line.debit,
            })
            .collect();
        let entry = Self::store(
            txn,
            Draft {
                tenant_id: self.tenant_id,
                period: &period,
                date: today,
                description: format!("Reversal of {}: {}", self.number, self.description),
                currency: self.currency.clone(),
                source: &self.source,
                source_id: Some(ApiIds::new(JOURNAL_ENTRY).encode(&self.id)),
                reversal_of: Some(self.id),
                lines,
            },
        )
        .await?;
        Ok(Ok(entry))
    }

    /// The next number in the tenant's sequence for the year of `date`:
    /// `JE-2026-000001`.
    async fn next_number<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        date: NaiveDate,
    ) -> ModelResult<String> {
        let prefix = format!("JE-{}-", date.format("%Y"));
        let last = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Number.starts_with(&prefix))
            .order_by_desc(Column::Number)
            .one(db)
            .await?
            .and_then(|e| e.number[prefix.len()..].parse::<u64>().ok())
            .unwrap_or(0);
        Ok(format!("{prefix}{:06}", last + 1))
    }

    async fn store<C: ConnectionTrait>(db: &C, draft: Draft<'_>) -> ModelResult<Self> {
        let entry = ActiveModel {
            tenant_id: ActiveValue::set(draft.tenant_id),
            period_id: ActiveValue::set(draft.period.id),
            number: ActiveValue::set(Self::next_number(db, draft.tenant_id, draft.date).await?),
            entry_date: ActiveValue::set(draft.date),
            description: ActiveValue::set(draft.description),
            currency: ActiveValue::set(draft.currency),
            source: ActiveValue::set(draft.source.to_string()),
            source_id: ActiveValue::set(draft.source_id),
            status: ActiveValue::set(EntryStatus::Posted.as_str().to_string()),
            reversal_of_id: ActiveValue::set(draft.reversal_of),
            ..Default::default()
        }
        .insert(db)
        .await?;
        for (position, line) in (1_i64..).zip(draft.lines) {
            journal_lines::ActiveModel {
                journal_entry_id: ActiveValue::set(entry.id),
                account_id: ActiveValue::set(line.account_id),
                description: ActiveValue::set(line.description),
                debit: ActiveValue::set(line.debit),
                credit: ActiveValue::set(line.credit),
                position: ActiveValue::set(position),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
        Ok(entry)
    }
}
