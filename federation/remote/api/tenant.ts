import { useApiQuery } from "./query";
import { sdk } from "./sdk";

/**
 * The tenant's base currency (GET /v1/iam/tenant), the one currency journal entries are posted in
 * (the service answers `currency_mismatch` otherwise). `currency` is `undefined` until it loads.
 */
export function useBaseCurrency() {
  const query = useApiQuery("/v1/iam/tenant", {}, () => sdk.tenants.getTenant(), {
    staleTime: 5 * 60_000,
  });
  return {
    currency: query.data?.baseCurrency,
    isPending: query.isPending,
    isError: query.isError,
    refetch: query.refetch,
  };
}
