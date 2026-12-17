# proto/

No `.proto` file lives here. The gRPC contracts are in the `contract.proto` repo
(sibling directory `../../contract.proto`) and are used through the `zerpto-proto`
crate. This service owns `zerpto.accounting.v1`:

- `proto/zerpto/accounting/v1/accounts.proto`: `Accounts/BatchGetAccounts`,
  `Accounts/GetControlAccounts`
- `proto/zerpto/accounting/v1/periods.proto`: `Periods/GetPeriodForDate`
- `proto/zerpto/accounting/v1/cash_accounts.proto`:
  `CashAccounts/BatchGetCashAccounts` (`src/grpc/cash_accounts.rs`)

`Accounts` (`src/grpc/accounts.rs`) and `Periods` (`src/grpc/periods.rs`) are served. The health service comes from `zerpto-core`
(`zerpto_core::grpc`), and IAM's authorization call is used through
`zerpto_core::iam`.

To serve them:

1. In `Cargo.toml`, add `zerpto-proto` to `[workspace.dependencies]`
   (`path = "../../contract.proto/crate"` for local work, a git tag for a release)
   with `features = ["accounting"]`, and `zerpto-proto = { workspace = true }` to
   `[dependencies]`.
2. Implement each service in `src/grpc/<name>.rs` with the generated
   `zerpto_proto::accounting::v1` server traits.
3. Add it in `src/grpc/server.rs` with `.add_service(...)`.

To change a contract, edit it in `contract.proto` (additive only: never reuse or
renumber a field; a breaking change is a new `v2` package) and release a tag.
Never copy a proto into this repo.
