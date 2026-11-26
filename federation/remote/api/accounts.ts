import { useQuery } from "@tanstack/react-query";
import type { Account, AccountInput, AccountUpdate } from "@zerpto/sdk";
import { useMemo } from "react";
import { useApiQuery } from "./query";
import { callApi, queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";

export const ACCOUNTS = "/v1/accounting/accounts";

/** The API's largest page. */
const PER_PAGE = 100;

/**
 * GET /v1/accounting/accounts, the whole chart (every page, archived ones included). A chart is a
 * few hundred rows at most, and the tree and the account picker need all of it.
 */
export function useAccounts() {
  const query = useQuery<Account[], ActionError>({
    queryKey: ["get", ACCOUNTS, "all"],
    queryFn: async ({ signal }) => {
      const rows: Account[] = [];
      for (let page = 1, pages = 1; page <= pages; page += 1) {
        const result = await queryApi(() =>
          sdk.accounts.listAccounts({ perPage: PER_PAGE, page }, { signal }),
        );
        rows.push(...result.data);
        pages = result.pagination?.totalPages ?? 1;
      }
      return rows;
    },
    staleTime: 60_000,
  });
  const rows = useMemo(() => query.data ?? [], [query.data]);
  const byId = useMemo(() => new Map(rows.map((row) => [row.id, row])), [rows]);
  return { ...query, rows, byId };
}

/** GET /v1/accounting/accounts/{id}; idle without an id. */
export function useAccount(id: string | undefined) {
  return useApiQuery(
    `${ACCOUNTS}/{id}`,
    { id: id ?? "" },
    (request) => sdk.accounts.getAccount(request),
    { enabled: Boolean(id) },
  );
}

/** POST /v1/accounting/accounts */
export function createAccount(body: AccountInput, key: string) {
  return callApi(() => sdk.accounts.createAccount({ idempotencyKey: key, accountInput: body }));
}

/** PATCH /v1/accounting/accounts/{id} */
export function updateAccount(id: string, body: AccountUpdate) {
  return callApi(() => sdk.accounts.updateAccount({ id, accountUpdate: body }));
}

/** DELETE /v1/accounting/accounts/{id} (archives). */
export function archiveAccount(id: string) {
  return callApi(() => sdk.accounts.archiveAccount({ id }));
}
