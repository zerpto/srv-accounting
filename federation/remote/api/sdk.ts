/**
 * The SDK clients of these screens. Every request goes through the host's `apiFetch`, which adds
 * and renews the access token; this code never sees it.
 */
import {
  AccountsApi,
  CashAccountApi,
  Configuration,
  GeneralLedgerApi,
  JournalApi,
  TenantsApi,
} from "@zerpto/sdk";
import type { ExtensionApiFetch } from "@zerpto/ui/extension";

let apiFetch: ExtensionApiFetch | undefined;

/** Called by `Routes` with the host's prop before anything is requested. */
export function setApiFetch(next: ExtensionApiFetch) {
  apiFetch = next;
}

const configuration = new Configuration({
  // The SDK then builds `/v1/...` paths, which is what `apiFetch` takes.
  basePath: "",
  fetchApi: (input, init) => {
    if (!apiFetch) throw new TypeError("The host's apiFetch is not set.");
    return apiFetch(String(input), init);
  },
});

export const sdk = {
  accounts: new AccountsApi(configuration),
  journal: new JournalApi(configuration),
  cashAccounts: new CashAccountApi(configuration),
  // The SDK groups the accounting periods under "General Ledger".
  periods: new GeneralLedgerApi(configuration),
  // The tenant belongs to IAM; only its base currency is read.
  tenants: new TenantsApi(configuration),
};
