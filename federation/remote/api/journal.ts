import { useInfiniteQuery, useQuery } from "@tanstack/react-query";
import type { JournalEntry, JournalEntryInput } from "@zerpto/sdk";
import { useMemo } from "react";
import { useApiQuery } from "./query";
import { callApi, queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";

export const JOURNAL_ENTRIES = "/v1/gl/journal-entries";

const LIMIT = 50;
/** The API's largest page. */
const MAX_LIMIT = 100;

export type JournalFilters = {
  source?: JournalEntry["source"];
  accountId?: string;
  periodId?: string;
  /** `YYYY-MM-DD`, as typed in a date field. */
  dateFrom?: string;
  dateTo?: string;
};

/** A `YYYY-MM-DD` string as the day it names in the user's own zone (the SDK sends that day). */
export function dayFromString(value: string) {
  const [year, month, day] = value.split("-").map(Number);
  return new Date(year, month - 1, day);
}

/**
 * GET /v1/gl/journal-entries, newest first, one cursor page at a time ("load more"). `rows` is
 * every loaded page.
 */
export function useJournalList(filters: JournalFilters) {
  const query = useInfiniteQuery({
    queryKey: ["get", JOURNAL_ENTRIES, { ...filters, limit: LIMIT }, "infinite"],
    initialPageParam: undefined as string | undefined,
    queryFn: ({ pageParam, signal }) =>
      queryApi(() =>
        sdk.journal.listJournalEntries(
          {
            limit: LIMIT,
            cursor: pageParam,
            source: filters.source,
            accountId: filters.accountId,
            periodId: filters.periodId,
            dateFrom: filters.dateFrom ? dayFromString(filters.dateFrom) : undefined,
            dateTo: filters.dateTo ? dayFromString(filters.dateTo) : undefined,
          },
          { signal },
        ),
      ),
    getNextPageParam: ({ pagination }) =>
      pagination?.hasMore && pagination.nextCursor ? pagination.nextCursor : undefined,
  });
  const pages = query.data?.pages;
  const rows = useMemo<JournalEntry[]>(() => pages?.flatMap((page) => page.data) ?? [], [pages]);
  return { ...query, rows };
}

/**
 * GET /v1/gl/journal-entries of one ledger account between two days (`YYYY-MM-DD`), every cursor
 * page: the movements of a cash account. Idle without an account.
 */
export function useAccountEntries(accountId: string | undefined, dateFrom: string, dateTo: string) {
  return useQuery<JournalEntry[], ActionError>({
    queryKey: ["get", JOURNAL_ENTRIES, { accountId, dateFrom, dateTo }, "all"],
    enabled: Boolean(accountId),
    // Read beside the account's balance, which the running balance is worked out from.
    staleTime: 0,
    queryFn: async ({ signal }) => {
      const rows: JournalEntry[] = [];
      let cursor: string | undefined;
      do {
        const result = await queryApi(() =>
          sdk.journal.listJournalEntries(
            {
              limit: MAX_LIMIT,
              cursor,
              accountId,
              dateFrom: dayFromString(dateFrom),
              dateTo: dayFromString(dateTo),
            },
            { signal },
          ),
        );
        rows.push(...result.data);
        const { pagination } = result;
        cursor = pagination?.hasMore ? (pagination.nextCursor ?? undefined) : undefined;
      } while (cursor);
      return rows;
    },
  });
}

/** GET /v1/gl/journal-entries/{id}; idle without an id. */
export function useJournalEntry(id: string | undefined) {
  return useApiQuery(
    `${JOURNAL_ENTRIES}/{id}`,
    { id: id ?? "" },
    (request) => sdk.journal.getJournalEntry(request),
    { enabled: Boolean(id) },
  );
}

/** POST /v1/gl/journal-entries */
export function createJournalEntry(body: JournalEntryInput, key: string) {
  return callApi(() =>
    sdk.journal.createJournalEntry({ idempotencyKey: key, journalEntryInput: body }),
  );
}

/** POST /v1/gl/journal-entries/{id}/reverse: returns the reversing entry. */
export function reverseJournalEntry(id: string, key: string) {
  return callApi(() => sdk.journal.reverseJournalEntry({ id, idempotencyKey: key }));
}
