import { BASE_ROUTE } from "./extension";

export type Route =
  | { page: "overview" }
  | { page: "journal" }
  | { page: "new-entry" }
  | { page: "entry"; entryId: string }
  | { page: "accounts" }
  | { page: "new-account" }
  | { page: "edit-account"; accountId: string }
  | { page: "periods" }
  | { page: "cash-accounts" }
  | { page: "new-cash-account" }
  | { page: "cash-account"; cashAccountId: string }
  | { page: "edit-cash-account"; cashAccountId: string }
  | { page: "not-found" };

const JOURNAL = `${BASE_ROUTE}/journal`;
const ACCOUNTS = `${BASE_ROUTE}/accounts`;
const CASH_ACCOUNTS = `${BASE_ROUTE}/cash-accounts`;

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  journal: JOURNAL,
  newEntry: `${JOURNAL}/new`,
  entry: (id: string) => `${JOURNAL}/${encodeURIComponent(id)}`,
  accounts: ACCOUNTS,
  newAccount: `${ACCOUNTS}/new`,
  editAccount: (id: string) => `${ACCOUNTS}/${encodeURIComponent(id)}/edit`,
  periods: `${BASE_ROUTE}/periods`,
  cashAccounts: CASH_ACCOUNTS,
  newCashAccount: `${CASH_ACCOUNTS}/new`,
  cashAccount: (id: string) => `${CASH_ACCOUNTS}/${encodeURIComponent(id)}`,
  editCashAccount: (id: string) => `${CASH_ACCOUNTS}/${encodeURIComponent(id)}/edit`,
};

/** Which page the host's current pathname asks for. */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "overview" };
  if (clean === JOURNAL) return { page: "journal" };
  if (clean === paths.newEntry) return { page: "new-entry" };
  if (clean.startsWith(`${JOURNAL}/`)) {
    const [id, ...rest] = clean.slice(JOURNAL.length + 1).split("/");
    if (id && rest.length === 0) return { page: "entry", entryId: decodeURIComponent(id) };
  }
  if (clean === ACCOUNTS) return { page: "accounts" };
  if (clean === paths.newAccount) return { page: "new-account" };
  if (clean.startsWith(`${ACCOUNTS}/`)) {
    const [id, action, ...rest] = clean.slice(ACCOUNTS.length + 1).split("/");
    if (id && action === "edit" && rest.length === 0) {
      return { page: "edit-account", accountId: decodeURIComponent(id) };
    }
  }
  if (clean === paths.periods) return { page: "periods" };
  if (clean === CASH_ACCOUNTS) return { page: "cash-accounts" };
  if (clean === paths.newCashAccount) return { page: "new-cash-account" };
  if (clean.startsWith(`${CASH_ACCOUNTS}/`)) {
    const [id, action, ...rest] = clean.slice(CASH_ACCOUNTS.length + 1).split("/");
    if (id && rest.length === 0) {
      const cashAccountId = decodeURIComponent(id);
      if (action === undefined) return { page: "cash-account", cashAccountId };
      if (action === "edit") return { page: "edit-cash-account", cashAccountId };
    }
  }
  return { page: "not-found" };
}
