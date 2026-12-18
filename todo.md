# Accounting: what the Cash Accounts design needs that is not served yet

The design (`web.app/src/components/dummy/cash-account*`, routes `/dummy/accounting/cash-accounts`) shows more than
the contract and this service give. This file lists the difference.

- Scope: Cash Accounts only.
- The file only describes changes. It applies none, and the design stays as it is.
- Contract: `contract.openapi/specs/services/accounting.yaml`.

**Contents:** [1. What matches](#1-what-already-matches) · [2. Fields not in the contract](#2-fields-not-in-the-contract) ·
[3. Missing API](#3-missing-api) · [4. In the contract, not built](#4-in-the-contract-not-built) ·
[5. Worked out by the client](#5-possible-but-the-client-does-the-work) · [6. Decisions](#6-decisions-to-make)

---

## 1. What already matches

- List, read, create and update: `GET/POST /v1/cash/accounts`, `GET/PATCH /v1/cash/accounts/{id}` (served).
- The three kinds, name, bank name and account number, currency, ledger account, status and current balance.
- Archive and restore through `status`.
- Kind, ledger account and currency locked on edit.

`federation/` has the list, create, detail (with this month's movements from journal entries, item 23)
and edit screens, using only what is listed above. Everything in sections 2 and 3 is left out of them.


---

## 2. Fields not in the contract

On `CashAccount`, `CashAccountInput` and `CashAccountUpdate`. A new field also needs a column in this service.

| # | Missing | Where the design uses it |
|---|---|---|
| 1 | `holder` | Bank (required by the form) and e-wallet: form, header, side panel, list search |
| 2 | `branch` | Bank: form, header, side panel |
| 3 | `provider` | E-wallet (required by the form): form, header, list "institution" column |
| 4 | `phone` | E-wallet (required by the form): form, header with copy button, list "number" column |
| 5 | `custodian` | Cash: form, header, list "institution" column |
| 6 | `notes` | All kinds: form and side panel |
| 7 | `opening_balance`, `opening_date` | Create form, side panel, edit page (decision 1) |
| 8 | `default_receiving`, `default_paying` | Switches, header badges, and the account preselected on payment forms. One account holds each default |
| 9 | `archived_at` | The "Archived on ..." notice |

`bank_name` and `account_number` cannot stand in for `provider` and `phone`: they are kept for `kind: bank` only.

---

## 3. Missing API

| # | Missing | Effect | Owner |
|---|---|---|---|
| 10 | List statements of a cash account, with period, file name, balances, line count and matched count | No source for the Statements tab, the "unmatched" column and card, or the unmatched alert. Only the upload call exists | accounting |
| 11 | `currency` on `Account` (or on the ledger account picker's data) | The create form cannot show the currency that follows the chosen ledger account. The contract already says the currency "defaults to the currency of the ledger account" | accounting |
| 12 | Cash account movements with date, kind, document number, party, amount and running balance | Journal entries give only `source` and `source_id`, so the Movements table needs one extra call per row | accounting |
| 13 | `cash_account_id` filter on `GET /v1/ar/payments` and `GET /v1/ap/payments` | The "Not posted yet" card cannot find the draft payments of an account | payment |

---

## 4. In the contract, not built

The service serves accounts, cash accounts, journal entries and periods only (`service/src/http/v1/routing.rs`).

| # | Not served | Design part that needs it |
|---|---|---|
| 14 | Statement upload and lines (`/v1/cash/accounts/{id}/statements`, `/v1/bank/statements/{id}/lines`, match and unmatch) | Statements tab, unmatched counts |
| 15 | Reconciliations (`/v1/bank/reconciliations`) | Reconciliations tab, "last reconciled", the open-reconciliation alert, and the block on archiving while one is open |
| 16 | Cash transfers (`/v1/cash/transfers`) | Transfer rows in the Movements table |
| 17 | Expenses and income | Expense rows in Movements and pending entries |
| 18 | `GET /v1/accounting/reports/cash-balances` | Month-end balance trends |
| 19 | Foreign currency: a cash account is always in the tenant's base currency, and any other `currency` is refused | The USD account and the separate per-currency totals |

---

## 5. Possible, but the client does the work

| # | Design part | How, with today's contract |
|---|---|---|
| 20 | List search, kind filter, sort by name or balance | The list filters by `status` only, so load every page and filter in the client |
| 21 | Total cards per kind and currency | Add up the loaded accounts |
| 22 | Balance trend lines | One `cash-balances` call per month end (needs item 18) |
| 23 | Money in and out per month, and the running balance | Add up `GET /v1/gl/journal-entries?account_id=<gl_account_id>` for the date range |

---

## 6. Decisions to make

1. **Opening balance.** Either the service posts it as a journal entry when the account is created (recommended: one
   step, no half-made account), or the user records it as a manual journal entry and the design's fields have no API.
2. **Movements.** One movements endpoint (item 12, recommended), or the client joins journal entries with each source
   document.
3. **Defaults.** Whether "default for receiving / paying" belongs on the cash account or in a tenant setting.
4. **Foreign currency.** When accounting supports it (item 19), or whether the screens show base currency only for now.
