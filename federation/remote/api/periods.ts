import { useInfiniteQuery } from "@tanstack/react-query";
import type { Period } from "@zerpto/sdk";
import { useMemo } from "react";
import { callApi, queryApi } from "./result";
import { sdk } from "./sdk";

export const PERIODS = "/v1/gl/periods";

const PER_PAGE = 50;

/** GET /v1/gl/periods, one page at a time ("load more"). `rows` is every loaded page. */
export function usePeriodList() {
  const query = useInfiniteQuery({
    queryKey: ["get", PERIODS, { perPage: PER_PAGE }, "infinite"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      queryApi(() => sdk.periods.listPeriods({ perPage: PER_PAGE, page: pageParam }, { signal })),
    getNextPageParam: ({ pagination }) =>
      pagination && pagination.page < pagination.totalPages ? pagination.page + 1 : null,
  });
  const pages = query.data?.pages;
  const rows = useMemo<Period[]>(() => pages?.flatMap((page) => page.data) ?? [], [pages]);
  return { ...query, rows };
}

/** POST /v1/gl/periods/{id}/close */
export function closePeriod(id: string) {
  return callApi(() => sdk.periods.closePeriod({ id }));
}
