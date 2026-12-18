# Zerpto accounting service

The accounting microservice of Zerpto. It owns the books: chart of accounts,
general ledger (journal entries, periods), expenses, income, cash accounts and
transfers, credit cards and their payments, bank statements and reconciliation,
fixed assets and depreciation, and the financial reports (trial balance, balance
sheet, profit and loss, cash balances, bank reconciliation, asset register). Rust
on [Loco](https://loco.rs), with everything shared across services in the
`zerpto-core` crate. Agents and contributors: read [AGENTS.md](AGENTS.md) first.

This is `service/`: run its commands from here. The frontend is in
[`../federation`](../federation); the Docker image is described in the
[root README](../README.md).

## REST contract

The API this service implements is specified in
[`../../contract.openapi/specs/services/accounting.yaml`](../../contract.openapi/specs/services/accounting.yaml).
The spec is the source of truth: change it first, then the code. Implemented so
far: accounts, journal entries, periods and cash accounts (below). Nothing else
of it is.

## Accounts, journal entries and periods

Ported from the monolith (`accounts`, `periods`, `journal_entries`,
`journal_lines`). Reading needs `zerpto.accounting.<resource>.read` or
`.manage`; changing needs `.manage`, with `<resource>` `accounts`, `journal` or
`periods`. Creates and reverse take an `Idempotency-Key` (24 hours, per tenant).

- `GET`/`POST /v1/accounting/accounts`, `GET`/`PATCH`/`DELETE
  /v1/accounting/accounts/{id}`. The list takes `page`, `per_page`, `sort`
  (`code` by default, `name`, `type`, `created_at`; `-` for descending), `type`,
  `created_after` and `created_before`. A code is unique per tenant; a parent
  is an active header (not postable) of the same type. `PATCH` cannot turn an
  account with postings into a header (`account_has_postings`); `DELETE`
  archives and is refused while active children exist or the balance is not
  zero (`account_has_children`, `account_has_balance`).
- `GET`/`POST /v1/gl/journal-entries`, `GET /v1/gl/journal-entries/{id}`, `POST
  /v1/gl/journal-entries/{id}/reverse`. The list pages by cursor (`limit`,
  `cursor`), newest first, and filters by `account_id`, `period_id`,
  `date_from`, `date_to`, `source`, `created_after` and `created_before`. A
  manual entry must balance, use postable active accounts, be in the tenant's
  base currency (asked from IAM on every post, fail closed with `503`) and fall
  in an open period (the month's period is opened on first use). Entry numbers
  run `JE-<year>-<six digits>` per tenant. Only a `manual` entry can be
  reversed (`entry_has_source`); the reversal is dated today in UTC.
- `GET /v1/gl/periods`, `POST /v1/gl/periods/{id}/close`. Periods close in
  order (`previous_period_open`) and never reopen.

## Cash accounts

Ported from the monolith (`cash_accounts`): the bank accounts, e-wallets and
cash boxes money is paid from and into. Reading needs
`zerpto.accounting.cash.read` or `.manage`; changing needs `.manage`.

- `GET`/`POST /v1/cash/accounts`, `GET`/`PATCH /v1/cash/accounts/{id}`. There
  is no `DELETE`: archive and restore are `PATCH` with `status`. The list is by
  name, takes `page`, `per_page` and `status`, and includes archived ones
  unless filtered.
- Each follows one ledger account of the tenant, which must be an active,
  postable asset account that no other cash account follows, archived ones
  included (`unknown_account`, `account_not_asset`,
  `gl_account_already_linked`). The kind, the ledger account and the currency
  never change.
- The currency is the tenant's base currency, asked from IAM; another one is
  `currency_mismatch`. A `bank` account needs `bank_name` and `account_number`
  (`bank_fields_required`); other kinds keep neither. `POST` takes an
  `Idempotency-Key`.
- `balance` is debits less credits of the ledger account up to the tenant's
  today (timezone from IAM). Nothing is stored on the cash account.
- `bank_account_has_open_reconciliation` is not checked yet: reconciliation is
  not built. Add the check to the archive path when it is.
- A new tenant has no cash account. The standard chart gives it `1-1100` Cash on
  Hand and `1-1200` Bank to link one to each; more need more asset accounts.

## The standard chart of accounts

A tenant that activates accounting gets the standard chart (53 accounts, ported
from the monolith's `chart_of_accounts`, in `src/data/standard_chart.rs`) by
reacting to IAM's `extension.enabled` event, so IAM does not know about
accounting. The subscription is `accounting-extension-enabled` on stream `IAM`,
subject `zerpto.iam.extension.enabled` (`src/events/subscriptions.rs`); the
handler is `src/events/extension_enabled_handler.rs`. It ignores every other
event type and any `data.extension_key` other than `@zerpto/accounting` (the
registry's full key, `@{owner}/{key}`), and reads the body tolerantly (unknown
fields and causes are ignored). The event's contract (schema and example) is in
[`contract.event`](../../contract.event/README.md#iamextensionenabled)
([schema](../../contract.event/events/iam/extension.enabled.schema.json)), not here.

`accounts::Model::seed_default_chart` inserts the whole chart and the tenant's
`chart_seedings` row (unique `tenant_id`, plus the `event_id` that seeded) in
one transaction. A replay, a concurrent duplicate or a later re-enable finds
the marker and does nothing, even when the tenant archived or renamed the
accounts since. A tenant that already had accounts of its own keeps them: the
marker is written and nothing is added. A bad payload (no tenant, wrong shape)
is logged and acknowledged; only a database failure returns an error, which
makes the event be redelivered.

## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4006` | `PORT` |
| gRPC (service to service) | `5006` | `GRPC_PORT` |

Every Zerpto service has its own pair, so all of them run side by side: Kong
gateway `4000`, then HTTP `400N` and gRPC `500N` for service number N (see the
table in the monorepo README). Peer services are reached through the
`*_GRPC_URL` variables, which default to the peer's gRPC port.

## Run it

```sh
docker compose up -d                       # Postgres, Redis, NATS
cargo loco start --server-and-worker       # HTTP on :4006, gRPC on :5006
# or the built binary: cargo run -- start --server-and-worker (binary `accounting`)
curl localhost:4006/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | Permission checks against the IAM service |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Service dependencies

The gRPC contracts live in `contract.proto`; peers are reached through the
`*_GRPC_URL` variables (see the Ports table for their defaults). Keep both
tables current when a call is added or removed.

Status: **Wired** means this side makes or serves the call for real, **Stub**
means a placeholder stands in, **Not built** means this service has no code for
it yet (a contract may already exist, as noted). Only the accounts, journal entry, period and
cash account endpoints exist; the gRPC server serves `CashAccounts/BatchGetCashAccounts`, `Accounts/BatchGetAccounts`, `Accounts/GetControlAccounts`, `Periods/GetPeriodForDate`, `JournalEntries/PostJournalEntry` and `JournalEntries/ReverseJournalEntry` (plus health); the only event subscription is IAM's `extension.enabled`. Rows are taken from the
REST specs, `contract.proto` and the other services' READMEs and code; `_TBD_`
stands for what is not known.

### Services that depend on this service

Who calls or listens to this service, and what they need from it.

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| Order | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` | Which of a document's line accounts exist for the tenant and accept postings | Wired: `src/grpc/accounts.rs`. Order's client is wired |
| Fulfillment | gRPC `zerpto.accounting.v1` `Periods/GetPeriodForDate` | Whether the period of the date accepts postings, asked when a goods receipt or delivery is confirmed; opens the month's period if it does not exist | Wired: `src/grpc/periods.rs`. Fulfillment's client is wired |
| Fulfillment | gRPC or event (not decided) | `journal_entry_id` on goods receipt and delivery responses | Not built: no contract |
| Inventory | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` | Items, stock adjustments and inventory settings: the accounts exist and accept postings (`unknown_account`, `account_not_postable`) | Wired on this side (server); the caller's client is its own status |
| Inventory | gRPC `zerpto.accounting.v1` `Periods/GetPeriodForDate` | `period_closed` on stock adjustment confirm | Wired on this side (server); the caller's client is its own status |
| Inventory | _TBD_ (no contract) | Book a stock adjustment's difference and learn `journal_entry_id` | Not built |
| Inventory | _TBD_ | The inventory account's balance, which the spec says the inventory valuation report's `total` equals | Not built: not decided |
| Invoicing | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` | `unknown_account` on invoices, bills and credit notes | Wired on this side (server); the caller's client is its own status |
| Invoicing | gRPC `zerpto.accounting.v1` `Periods/GetPeriodForDate` | `period_closed` on confirm, void and removed credit note allocations | Wired on this side (server); the caller's client is its own status |
| Invoicing | gRPC `zerpto.accounting.v1` `Accounts/GetControlAccounts` | The Accounts Receivable or Payable account a customer invoice or vendor bill books to, on confirm (`receivable_account_missing`, `payable_account_missing`) | Wired: `src/grpc/accounts.rs`. Invoicing's client is wired |
| Invoicing | gRPC `zerpto.accounting.v1` `JournalEntries/PostJournalEntry`, `ReverseJournalEntry` | Book or reverse the journal entry of invoices and bills (and the payment sources of the payment service), and learn `journal_entry_id` | Wired on this side (server): `src/grpc/journal_entries.rs`; the caller's client is its own status. Credit notes and refunds: not built, no source type in the contract |
| Invoicing | gRPC (no contract yet) | The cash account that received a credit note refund (`unknown_cash_account`) | Not built |
| Payment | gRPC `zerpto.accounting.v1` `Accounts/GetControlAccounts` | The receivable, unearned revenue, payable and vendor advance accounts of customer and vendor payments (`*_account_missing`) | Wired: `src/grpc/accounts.rs`. Payment's client is wired |
| Payment | gRPC `zerpto.accounting.v1` `CashAccounts/BatchGetCashAccounts` | The cash account of a payment is active and takes postings (`unknown_cash_account`), its currency and its ledger account | Wired: `src/grpc/cash_accounts.rs`. Payment's client is wired |
| Payment | gRPC `zerpto.accounting.v1` `CreditCards/BatchGetCreditCards` | The card of a vendor payment (`unknown_credit_card`, `credit_card_archived`, `credit_limit_exceeded`) | Not built: the contract is published, credit cards are not built here |
| Payment frontend (`srv.payment/federation`, through the host) | REST `GET /v1/cash/accounts` | The "Deposit to" / "Paid from" picker and account names (the caller needs `zerpto.accounting.cash.read`) | Wired |
| Payment | gRPC `zerpto.accounting.v1` `JournalEntries/PostJournalEntry`, `ReverseJournalEntry`, `Periods/GetPeriodForDate` | Post or reverse a payment's journal entry and refuse a closed period (`period_closed`) | Wired on this side (server). Payment's client is wired |
| Quotation | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` | `unknown_account` on quotation lines | Wired on this side (server); the caller's client is its own status |
| Tax (no service project yet) | gRPC or event (not decided) | Book a tax withholding (journal source `tax_withholding`, `journal_entry_id`) | Not built: no contract |
| Relay | Event or queue job (not decided) | That an accounting period was closed, for the tenant's emails (and webhooks) | Not built: nothing is sent |
| _TBD_ | event `zerpto.accounting.>` | _TBD_ | Not built: nothing is published |

### Services this service depends on

What this service needs from other services.

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| Accounts, journal entries, periods and cash account endpoints (every `/v1` endpoint built so far) | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (through `zerpto-core`, `IAM_GRPC_URL`) | Permission checks, asked on every request (fail closed `503`) | Wired |
| `POST /v1/gl/journal-entries`, gRPC `JournalEntries/PostJournalEntry` | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` (`zerpto-proto`, `src/grpc/tenants.rs`, `IAM_GRPC_URL`) | The tenant's base currency; an entry in another currency is refused (`currency_mismatch`). `403 unknown_tenant` when IAM does not know the tenant | Wired |
| `GET`, `POST`, `PATCH /v1/cash/accounts` (and `/{id}`) | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` (`zerpto-proto`, `src/grpc/tenants.rs`) | The tenant's today for the balance (timezone) and, on create, its base currency (`currency_mismatch`). Fail closed `503` | Wired |
| `POST /v1/gl/journal-entries/{id}/reverse` | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` (it carries the timezone; not used here yet) | The tenant's local date for the reversal; today it is the UTC date | Stub: UTC date used |
| Event consumer (no REST endpoint) | IAM | Event `zerpto.iam.extension.enabled` (stream `IAM`, durable `accounting-extension-enabled`; contract: [`contract.event`](../../contract.event/events/iam/extension.enabled.schema.json)) | Seed the tenant's standard chart when accounting is enabled (`cause` `enabled`, `dependency` or `tenant_created`) | Wired on this side. IAM's publisher was added by the IAM agent (needs `EVENTS_ENABLED=true` and NATS to run) |
| Accounting frontend (`federation/`, not this service) | IAM | REST `GET /v1/iam/tenant` | The tenant's base currency (journal entry form and cash account screens) | Frontend call, not made by the service |
| Event consumer (no REST endpoint) | Fulfillment | Event `zerpto.fulfillment.goods_receipt.posted` (JSON over NATS; contract: [`contract.event`](../../contract.event/events/fulfillment/goods_receipt.posted.schema.json)) | Book the receipt: debit inventory, credit goods received not invoiced (GRNI) | Not built: the contract exists in `contract.event` but this service does not subscribe yet (no entry in `src/events/subscriptions.rs`) |
| Event consumer (no REST endpoint) | Fulfillment | Event `zerpto.fulfillment.delivery.posted` (JSON over NATS; contract: [`contract.event`](../../contract.event/events/fulfillment/delivery.posted.schema.json)) | Book the delivery: debit cost of goods sold (COGS), credit inventory | Not built: the contract exists in `contract.event` but this service does not subscribe yet (no entry in `src/events/subscriptions.rs`) |
| Receipt and delivery journals; stocked expense and income lines | Inventory | _TBD_ | The tenant's inventory and COGS accounts (inventory settings) | Not built: no contract |
| Receipt journals | Order | _TBD_ | The tenant's GRNI account (purchasing settings) | Not built: no contract |
| Purchase return journals (journal source `purchase_return`) | Fulfillment | Event or gRPC (not decided) | Book a posted return: debit GRNI, credit inventory | Not built: no contract |
| Expense and income create, `PATCH`, confirm and void (lines with `item_id` or `warehouse_id`) | Inventory | gRPC `zerpto.inventory.v1` `Items/BatchGetItems`, `Warehouses/GetWarehouse` | `unknown_item`, `unknown_warehouse`, `warehouse_archived`; whether an item is stocked | Not built: contracts published, no client or URL setting here |
| Expense and income confirm and void (stocked lines) | Inventory | _TBD_ (`StockSourceType` of `StockPostings` has no value for them) | Move the stock and value it; `insufficient_stock` | Not built: mechanism not decided |
| Expense create and `PATCH` (`vendor_id`) | Partner | gRPC `zerpto.partner.v1` `Vendors/GetVendor` | `unknown_vendor` | Not built: contract published, no client or URL setting here |
| Income create and `PATCH` (`customer_id`) | Partner | gRPC `zerpto.partner.v1` `Customers/GetCustomer` | `unknown_customer` | Not built: contract published, no client or URL setting here |
| Expense and income lines with `tax_rate_id` | Tax (no service project yet) | gRPC (no contract yet) | `unknown_tax_rate`, line tax and the PPN accounts | Not built |
| `POST /v1/accounting/assets/from-bill` | Invoicing | gRPC (no contract yet) | The posted bill line: its subtotal, description, account and month (`bill_not_posted`, `account_mismatch`) | Not built |
| `POST /v1/bank/statement-lines/{id}/match`; statement upload (auto-match) | Payment | _TBD_ (no contract yet) | The customer or vendor payment being matched | Not built |
| Expense, income and cash transfer attachments | Relay | File storage through relay (no contract yet) | Keep the file and hand out a `download_url` | Not built |
| _TBD_ | _TBD_ | _gRPC / event / queue job_ | _TBD_ | _Not decided yet_ |

## To build

Nothing below exists yet (the endpoints above are built), except the gRPC
server, which serves both of its contracts.

### gRPC server

The contracts are `proto/zerpto/accounting/v1/{accounts,periods,journal_entries}.proto` in
`contract.proto`; their comments are the rules.

- `Accounts/BatchGetAccounts` (`src/grpc/accounts.rs`, served on `GRPC_PORT`):
  at most 500 ids (more is `INVALID_ARGUMENT`, as is a malformed tenant or
  account id, a prefixed id included); duplicates are answered once; ids the
  tenant does not have are left out. `accepts_postings` is
  `accounts::Model::accepts_postings` (active and postable, not a grouping or
  archived account), the same rule journal entries are posted with.
- `Accounts/GetControlAccounts` (`src/grpc/accounts.rs`): each role is filled
  by the tenant's account with the role's standard chart code
  (`src/grpc/control_account_code.rs`, using the code constants of
  `src/data/standard_chart.rs`: receivable `1-1300`, payable `2-1100`, vendor
  advances `1-1800`, unearned revenue `2-1600`), looked up in one query
  (`accounts::Model::find_by_codes_in_tenant`). Exactly one answer per role; no
  `account_id` when the tenant has no account with the code; an archived or
  header account is answered with `accepts_postings` false. An empty role
  list, `CONTROL_ACCOUNT_ROLE_UNSPECIFIED`, an unknown value, a duplicate role
  or a malformed tenant id is `INVALID_ARGUMENT`.
- `Periods/GetPeriodForDate` (`src/grpc/periods.rs`): opens a missing
  calendar-month period through `periods::Model::find_or_open` (safe to
  repeat and to call concurrently) and answers open or closed. A malformed
  tenant id (a prefixed id included) or a value that is not a `YYYY-MM-DD`
  date is `INVALID_ARGUMENT`.

- `JournalEntries/PostJournalEntry` and `ReverseJournalEntry`
  (`src/grpc/journal_entries.rs`, model code in
  `src/models/journal_entries/source_entries.rs`): book and reverse the entry
  of one source document through the same `post_in` / `reverse_in` the REST
  journal uses. A source (`tenant_id`, `source`, `source_id`) has at most one
  entry, enforced by the partial unique index
  `idx_journal_entries_tenant_id_source` (reversing entries and manual entries
  are outside it); a lost race is retried and then replays. Source types map to
  the journal `source` values `ar_invoice`, `ap_invoice`,
  `ap_payment_allocation` (new), `ar_payment`, `ap_payment`; `source_id` is
  stored as the plain UUID. Refusals are outcomes (`PERIOD_CLOSED`,
  `UNKNOWN_ACCOUNT`, `ACCOUNT_NOT_POSTABLE` with `rejected_account_ids`,
  `CURRENCY_MISMATCH`, `SOURCE_CONFLICT`, `SOURCE_REVERSED`, `NOT_FOUND`); a
  malformed field, unbalanced lines, an amount that is not a non-negative
  decimal with at most two decimals, or a line with both or neither side above
  zero is `INVALID_ARGUMENT`. The base currency is asked from IAM on every post
  (`UNAVAILABLE` when IAM does not answer, `FAILED_PRECONDITION` for an unknown
  tenant). "Same request" compares the date, currency and the account, debit
  and credit of each line in order; the texts are not compared.

### Receipt and delivery journals

Consume the two fulfillment events above. Their contracts are in
[`contract.event`](../../contract.event/README.md#fulfillmentgoods_receiptposted-and-fulfillmentdeliveryposted)
(accounting is the planned consumer; nothing is subscribed today).
Delivery is at-least-once, so be idempotent on the event id, recorded in the
same transaction as the journal entry; a unique entry per tenant, `source`
(`goods_receipt`, `delivery`) and `source_id` would also stop a second booking
of one document under a new event id.

The monolith books nothing on these two confirms (it has no inventory
valuation and no GRNI account), so this is new logic, not a port. Entry
posting and period opening can be ported from its `models/journal_entries.rs`
(`post_in`) and `models/periods.rs` (`find_or_open`).

### Open points

- **`journal_entry_id`:** the fulfillment spec says receipts, returns and
  deliveries carry it once posted, but the entry is created here, after the
  post. How fulfillment learns it (an event back from accounting, a lookup by
  source, or a synchronous posting call instead of the event) is not decided.
  Examples in `fulfillment.yaml` and in `accounting.yaml` itself mix `je-` and
  `jen-`.
- **Non-stocked lines:** whether the events include them, and whether they book
  anything (a received non-stocked line might go to the order line's account
  against GRNI), is not decided.
- **Missing unit cost:** inventory can answer a stock posting without
  `unit_cost` and `value`, and the spec says only quantities are updated until
  valuation is enabled. Whether such a line is skipped, held or an error, and
  what happens when a whole document has no value, is not decided.
- **Period check is not atomic with posting:** `GetPeriodForDate` reserves
  nothing, so the period can close between the check and the consumption of the
  event. Whether the entry is then refused and surfaced, dated in the next open
  period, or closing waits for pending events is not decided. Retrying alone
  never succeeds, because a closed period cannot be reopened.
- **Accounts and currency:** where the consumer gets the inventory, COGS and
  GRNI accounts (in the event or over a new gRPC contract) and the entry's
  currency is not decided, nor is what happens when an account is unset or does
  not accept postings.
- **Purchase returns:** the fulfillment spec also books them (debit GRNI,
  credit inventory); no event for that is defined for accounting yet.

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

Adding an endpoint, for example `POST /v1/accounting/accounts` (nothing below
exists yet; take the real fields and rules from `accounting.yaml`):

**1. Response** (`response/accounts.rs`). DTOs derive `TS` for TypeScript
bindings, and ids leave the service in their prefixed form.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::accounts;

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Account {
    pub id: String,
    pub name: String,
    // ... the rest of the spec's `Account`
}

impl From<&accounts::Model> for Account {
    fn from(account: &accounts::Model) -> Self {
        Self { id: ApiIds::new(accounts::PREFIX).encode(&account.id), name: account.name.clone() }
    }
}
```

**2. Request** (`requests/accounts.rs`). Rules go on the fields with the
`validator` crate, and `ValidatedJson` checks them before the handler runs.
Shared rules (`name`, `code`, `amount`, `tax_id`, `date`) are in
`zerpto_core::validation::rules`; a rule that spans fields is one struct-level
`schema` rule (for example `rules::date_range`). `into_domain()` then trims and
parses the checked body into the value the model takes.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateAccountRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
    // ... the rest of the spec's `AccountInput`
}

impl CreateAccountRequest {
    #[must_use]
    pub fn into_domain(self) -> String {
        self.name.trim().to_string()
    }
}
```

A failed rule never reaches the handler. The client gets a `422` with every
problem listed (see "What the client sees"). Rules that need the database, such
as uniqueness, belong on the model and return a `409`.

**3. Controller** (`controllers/accounts.rs`). Keep it thin: check who is calling,
take the checked body, call the model, render with `json(status, data, meta)`.

```rust
use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::EmptyMeta, ids::ApiIds, problem::ApiResult,
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use crate::{http::v1::{requests::accounts::CreateAccountRequest, response::accounts::Account}, models::accounts};

#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    ValidatedJson(body): ValidatedJson<CreateAccountRequest>,
) -> ApiResult {
    // Asks the IAM service, every time; 403 if not allowed.
    session.require_any(&ctx, &["accounts.manage"]).await?;
    let tenant_id = ApiIds::new("ten").require(session.require_tenant()?)?;

    let account = accounts::Model::create(&ctx.db, tenant_id, body.into_domain()).await?;
    Ok(json(StatusCode::CREATED, Account::from(&account), EmptyMeta::default()))
}
```

**4. Route** (`routing.rs`). A route group has one prefix, so add one `Routes`
per controller to the returned list. Keep the `with_request_id` layer so errors
quote the request id.

```rust
Routes::new()
    .prefix("/v1/accounting/accounts")
    .add("/", post(accounts::create))
    .layer(from_fn(with_request_id)),
```

Declare each new file in its folder's `mod.rs`; a handler that is not routed
returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = accounts::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(Account::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`acc-0191a3c2-...`. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
This service defines its own prefixes (the list is in [AGENTS.md](AGENTS.md));
prefixes are unique across all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the database on each run). See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET`, and a stand-in for the IAM service, since permission checks
call it over gRPC.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
