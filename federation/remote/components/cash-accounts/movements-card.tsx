import { ListBulletIcon } from "@heroicons/react/24/outline";
import { type Column, DataTable, DocCard, EmptyState, TextLink } from "@zerpto/ui";
import { useState } from "react";
import type { ActionError } from "../../api/result";
import { useHost } from "../../host";
import type { CashMovement } from "../../lib/cash-movements";
import { toUnits } from "../../lib/decimal";
import { useFormatAmount, useFormatDate } from "../../lib/format";
import { paths } from "../../router";

/** A table inside a document card: its own gutter, and nothing running under the sidebar. */
const tableCardBody = "[--gutter:1.25rem] [--row-start:1.25rem] [--shell-rail:0px]";

/** This month's money in and out of one cash account, newest first. */
export function MovementsCard({
  subtitle,
  rows: all,
  currency,
  isPending,
  error,
  refetch,
}: {
  subtitle?: string;
  rows: CashMovement[];
  currency: string;
  isPending: boolean;
  error: ActionError | null;
  refetch: () => unknown;
}) {
  const { t: messages } = useHost();
  const t = messages.cash;
  const tj = messages.journal;
  const formatDate = useFormatDate();
  const formatAmount = useFormatAmount();
  const [search, setSearch] = useState("");
  const needle = search.trim().toLowerCase();
  const rows = all.filter(
    (row) =>
      !needle ||
      [row.entry.number, row.description, tj.sources[row.entry.source]].some((value) =>
        // A source newer than these messages has no label yet.
        value?.toLowerCase().includes(needle),
      ),
  );
  const link = (row: CashMovement) => (
    <TextLink href={paths.entry(row.entry.id)} className="font-mono text-xs">
      {row.entry.number}
    </TextLink>
  );

  const columns: Column<CashMovement>[] = [
    {
      id: "date",
      header: tj.date,
      frozen: true,
      cell: (row) => (
        <>
          <span className="whitespace-nowrap text-zinc-900 dark:text-white">
            {formatDate(row.entry.date)}
          </span>
          <span className="mt-0.5 flex flex-col gap-0.5 text-xs text-zinc-500 lg:hidden dark:text-zinc-400">
            <span>{tj.sources[row.entry.source]}</span>
            {link(row)}
          </span>
        </>
      ),
    },
    {
      id: "source",
      header: tj.source,
      hideBelow: "lg",
      cell: (row) => tj.sources[row.entry.source],
    },
    { id: "number", header: tj.number, hideBelow: "lg", cell: link },
    {
      id: "description",
      header: tj.entryDescription,
      hideBelow: "lg",
      cell: (row) => <span className="block max-w-64 truncate">{row.description || "—"}</span>,
    },
    {
      id: "in",
      header: t.moneyIn,
      align: "right",
      cell: (row) =>
        toUnits(row.moneyIn) > 0n ? (
          <span className="text-accent-700 dark:text-accent-400 font-medium tabular-nums">
            {formatAmount(row.moneyIn, currency)}
          </span>
        ) : (
          ""
        ),
    },
    {
      id: "out",
      header: t.moneyOut,
      align: "right",
      cell: (row) =>
        toUnits(row.moneyOut) > 0n ? (
          <span className="font-medium text-zinc-900 tabular-nums dark:text-white">
            {formatAmount(row.moneyOut, currency)}
          </span>
        ) : (
          ""
        ),
    },
    {
      id: "balance",
      header: t.balance,
      align: "right",
      hideBelow: "sm",
      cell: (row) => <span className="tabular-nums">{formatAmount(row.balance, currency)}</span>,
    },
  ];

  return (
    <DocCard title={t.activity} subtitle={subtitle} bodyClassName={tableCardBody}>
      <DataTable
        list={{
          rows,
          isPending,
          isError: error !== null,
          error,
          refetch,
          hasNextPage: false,
          isFetchingNextPage: false,
          fetchNextPage: () => {},
        }}
        columns={columns}
        rowKey={(row) => row.key}
        isSearchable
        searchValue={search}
        onSearchChange={setSearch}
        searchPlaceholder={t.searchMovements}
        filtered={needle !== ""}
        empty={
          <EmptyState icon={ListBulletIcon} title={t.noMovements} description={t.noMovementsBody} />
        }
      />
    </DocCard>
  );
}
