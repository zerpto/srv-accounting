# Accounting frontend

The pluggable frontend of the accounting service: an extension for the web app (`web.app`) to load at
run time. The theme and components come from [`@zerpto/ui`](../../web.ui). The backend is in
[`../service`](../service).

It has the journal entry, accounting period, chart of accounts and cash account screens and a
placeholder overview page, in English and Bahasa Indonesia. The manifest declares eight `accounting.*`
permissions and four menu entries in the Accounting group: **Journal entries**, **Cash accounts**,
**Chart of accounts** and **Periods**. Expenses, income, credit cards, bank reconciliation, fixed assets
and reports have no screens yet.

| Path                                  | Screen                                                                                         | Permission to show it                        |
| ------------------------------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `/accounting`                         | Overview (placeholder, links to what the user may open)                                        | none                                         |
| `/accounting/journal`                 | Journal entries, newest first, cursor "load more"; filters (source, account, dates) in the URL | `zerpto.accounting.journal.read`             |
| `/accounting/journal/{id}`            | One entry with its lines; reverse a posted manual entry                                        | `journal.read` (`journal.manage` to reverse) |
| `/accounting/journal/new`             | Post a manual entry: balanced debit and credit lines                                           | `zerpto.accounting.journal.manage`           |
| `/accounting/accounts`                | Chart of accounts as a tree; filter, search, archive                                           | `zerpto.accounting.accounts.read`            |
| `/accounting/accounts/new`            | New account                                                                                    | `zerpto.accounting.accounts.manage`          |
| `/accounting/accounts/{id}/edit`      | Edit an account (code and type are fixed)                                                      | `zerpto.accounting.accounts.manage`          |
| `/accounting/periods`                 | Accounting periods; close an open one after confirming                                         | `periods.read` (`periods.manage` to close)   |
| `/accounting/cash-accounts`           | Cash accounts with totals per kind; search, filter and sort                                    | `cash.read` (`cash.manage` to change)        |
| `/accounting/cash-accounts/new`       | New cash account, linked to an asset account                                                   | `zerpto.accounting.cash.manage`              |
| `/accounting/cash-accounts/{id}`      | One account: balance, this month's movements; archive or restore                               | `cash.read` (`journal.read` for movements)   |
| `/accounting/cash-accounts/{id}/edit` | Name, bank name and number (kind, ledger account and currency fixed)                           | `zerpto.accounting.cash.manage`              |

Behavior worth knowing:

- Amounts are decimal strings. The entry form adds debits and credits as scaled integers
  (`remote/lib/decimal.ts`), shows the difference live and only enables **Post entry** when the entry
  balances and each line has exactly one of debit or credit. The service checks again.
- Reversing is offered only for `source: manual` entries that are `posted`; entries from other
  documents are corrected through that document (the API refuses with `entry_has_source`).
- API failures show the API's own message (it sends no error code); `409` on creating an account is
  shown as "code taken" on the code field.
- `Idempotency-Key` is sent on creating accounts and entries and on reversing; a key is replaced after
  a 4xx answer.
- Closing a period is permanent and must go in order (`previous_period_open`).
- The cash account list loads every page, then adds up, filters, searches and sorts in the browser. The
  cards add the active accounts in the base currency.
- A cash account's movements are this month's journal lines on its ledger account; the running balance
  is worked out backwards from the current balance. Without `journal.read` they are left out.
- The API sends no error code, so a refused new cash account is told apart by status and message
  (`cashAccountRefusal` in `remote/lib/cash-account-form-values.ts`). `currency` is never sent.
- `Idempotency-Key` is also sent on creating a cash account.
- The cash account pages use the document kit (`DocumentPage`, `HeroNameField`, `DocBody`, `RichPicker`...). The
  banks the picker offers are in `remote/lib/banks.ts`; the picked name, or a typed one, is saved as `bank_name`.

## API calls

All through the host's `apiFetch`, with `@zerpto/sdk` (`AccountsApi`, `CashAccountApi`, `JournalApi`, `GeneralLedgerApi`, and IAM's `TenantsApi`).
The spec is `contract.openapi/specs/services/accounting.yaml`.

| Call                                       | Used for                                                                                             |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| `GET /v1/accounting/accounts`              | The tree, the account picker of entry lines and filters, the parent and ledger pickers               |
| `POST /v1/accounting/accounts`             | New account                                                                                          |
| `GET /v1/accounting/accounts/{id}`         | Edit form                                                                                            |
| `PATCH /v1/accounting/accounts/{id}`       | Save an account (only changed fields)                                                                |
| `DELETE /v1/accounting/accounts/{id}`      | Archive                                                                                              |
| `GET /v1/gl/journal-entries`               | The journal (cursor); a cash account's movements (`account_id`, this month)                          |
| `POST /v1/gl/journal-entries`              | Post a manual entry                                                                                  |
| `GET /v1/gl/journal-entries/{id}`          | Entry detail                                                                                         |
| `POST /v1/gl/journal-entries/{id}/reverse` | Reverse an entry                                                                                     |
| `GET /v1/iam/tenant`                       | The tenant's base currency (IAM, `TenantsApi`): the entry form's read-only currency, the cash totals |
| `GET /v1/gl/periods`                       | The periods                                                                                          |
| `POST /v1/gl/periods/{id}/close`           | Close a period                                                                                       |
| `GET /v1/cash/accounts`                    | The list and its totals; which ledger accounts are already linked                                    |
| `POST /v1/cash/accounts`                   | New cash account                                                                                     |
| `GET /v1/cash/accounts/{id}`               | Detail and edit form                                                                                 |
| `PATCH /v1/cash/accounts/{id}`             | Save (only changed fields), archive and restore (`status`)                                           |

Apart from `GET /v1/iam/tenant` (base currency), this extension calls only this service's own API. Entries are posted in the base currency; the service answers `currency_mismatch` (422) otherwise. The form cannot post while the tenant cannot be read.

## Permissions

The OpenAPI spec names no permission keys yet, so the eight keys in `manifest.yaml` are this extension's
proposal: `accounts.read|manage`, `journal.read|manage`, `periods.read|manage`, `cash.read|manage`. They must be matched
by the backend. `.manage` implies read in the UI. Permissions only hide controls; the service
enforces access.

**`web.app` shows it only after the extension is registered and enabled.** The registration steps are
the same as for the other first-party extensions (see
[`srv.inventory/federation/README.md`](../../srv.inventory/federation/README.md#how-the-web-app-finds-it)),
with `manifest_url` `http://localhost:4006/manifest.yaml`.

One **Next.js 16** app serves everything on **one port, 3015** (`port` in `extension.json`):

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3015/>                    | Index page listing these URLs                       |
| <http://localhost:4006/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3015/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3015/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored. The contract between host and extension (props, shared
libraries, CSS scoping) is defined in `web.ui`: read [its README](../../web.ui/README.md).

## Set up and run

Needs Node 22.12 or later and pnpm. `@zerpto/sdk` is downloaded from GitHub by `pnpm install`.
`@zerpto/ui` is linked from the sibling folder (`link:../../web.ui` in `package.json`), because the document kit is
not in a released tag yet, so check `web.ui` out beside this repository and run `pnpm install` there too. The root
[README](../README.md#docker) says how the image gets it.

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3015
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                          |
| --------------------------------------------- | ------------------------------------------------------------- |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev` |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                     |
| `pnpm start`                                  | `next start` on what `pnpm build` made                        |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                         |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`          |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                        |

The remote is always a production build; after a change under `remote/`, reload the page in the web
app (use the standalone run for hot reload). The servers share the port, so run one at a time.

The standalone mock host (`remote/standalone/`) passes every permission and keeps accounts, journal
entries, periods and cash accounts in memory (`mock-api.ts`, `404` for everything else). Never deploy
`dist-standalone/` for the web app.

## Settings

The port is `port` in [`extension.json`](extension.json); override it with `PORT` (not in `.env`). The
rest is in [`.env.example`](.env.example): `EXTENSION_URL` (public address, default
`http://localhost:<port>`) and `WEB_APP_URL` (the origin allowed by CORS, default
`http://localhost:3000`).

## Layout

```
extension.json              key, route, port
app/, lib/, proxy.ts        index page, manifest route, CORS, public URL
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
remote/Routes.tsx           the exposed module: providers and page switch
remote/api/                 SDK clients over apiFetch, queries, errors
remote/components/          parts of the screens (accounts, cash accounts, journal, periods)
remote/lib/                 decimal, format, form-value, cash-movement and tree helpers
remote/router.ts            app paths and path matching
remote/messages.ts          every text, en and id
remote/permissions.ts       the permission keys of the manifest
remote/pages/               one file per page
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`.
- Call the platform API with the `apiFetch` prop only; show failures with `QueryError`. A new endpoint
  also needs a canned answer in `remote/standalone/mock-api.ts` and a row in the table above.
- Every text goes in `messages.ts` in both languages.
