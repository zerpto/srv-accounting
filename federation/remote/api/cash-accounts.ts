import { useQuery } from "@tanstack/react-query";
import type { CashAccount, CashAccountInput, CashAccountUpdate } from "@zerpto/sdk";
import { useApiQuery } from "./query";
import { callApi, queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";

export const CASH_ACCOUNTS = "/v1/cash/accounts";

/** The API's largest page. */
const PER_PAGE = 100;

/**
 * GET /v1/cash/accounts, every page, archived ones included: the list adds up, filters, searches
 * and sorts them itself (the API filters by status only).
 */
export function useCashAccounts() {
  return useQuery<CashAccount[], ActionError>({
    queryKey: ["get", CASH_ACCOUNTS, "all"],
    // Balances move with every posted entry.
    staleTime: 0,
    queryFn: async ({ signal }) => {
      const rows: CashAccount[] = [];
      for (let page = 1, pages = 1; page <= pages; page += 1) {
        const result = await queryApi(() =>
          sdk.cashAccounts.listCashAccounts({ perPage: PER_PAGE, page }, { signal }),
        );
        rows.push(...result.data);
        pages = result.pagination?.totalPages ?? 1;
      }
      return rows;
    },
  });
}

/** GET /v1/cash/accounts/{id}; idle without an id. */
export function useCashAccount(id: string | undefined) {
  return useApiQuery(
    `${CASH_ACCOUNTS}/{id}`,
    { id: id ?? "" },
    (request) => sdk.cashAccounts.getCashAccount(request),
    { enabled: Boolean(id), staleTime: 0 },
  );
}

/** POST /v1/cash/accounts */
export function createCashAccount(body: CashAccountInput, key: string) {
  return callApi(() =>
    sdk.cashAccounts.createCashAccount({ idempotencyKey: key, cashAccountInput: body }),
  );
}

/** PATCH /v1/cash/accounts/{id}, archiving and restoring included (`status`). */
export function updateCashAccount(id: string, body: CashAccountUpdate) {
  return callApi(() => sdk.cashAccounts.updateCashAccount({ id, cashAccountUpdate: body }));
}
