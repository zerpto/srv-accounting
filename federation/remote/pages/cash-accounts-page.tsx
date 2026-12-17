import { EyeIcon, PencilSquareIcon } from "@heroicons/react/16/solid";
import { PlusIcon } from "@heroicons/react/20/solid";
import { BuildingLibraryIcon, ListBulletIcon } from "@heroicons/react/24/outline";
import type { CashAccount } from "@zerpto/sdk";
import {
  type Column,
  DataTable,
  DocCard,
  DocFigure,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
  SegmentedControl,
  type SortItem,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { useAccounts } from "../api/accounts";
import { useCashAccounts } from "../api/cash-accounts";
import { useBaseCurrency } from "../api/tenant";
import { IconTile } from "../components/cash-accounts/icon-tile";
import { KIND_ICON, KIND_TONE } from "../components/cash-accounts/kind";
import { CashStatusBadge } from "../components/cash-accounts/status-badge";
import { useArchiveCashAccount } from "../components/cash-accounts/use-archive";
import { useHost } from "../host";
import { CASH_KINDS } from "../lib/cash-account-form-values";
import { fromUnits, toUnits } from "../lib/decimal";
import { accountLabel, useFormatAmount } from "../lib/format";
import { useUrlParam } from "../lib/use-url-param";
import { cashAccess } from "../permissions";
import { paths } from "../router";

const FILTERS = ["all", ...CASH_KINDS, "archived"] as const;
type Filter = (typeof FILTERS)[number];

function inFilter(account: CashAccount, filter: Filter) {
  if (filter === "all") return true;
  if (filter === "archived") return account.status === "archived";
  return account.status === "active" && account.kind === filter;
}

const COMPARE: Record<string, (a: CashAccount, b: CashAccount) => number> = {
  name: (a, b) => a.name.localeCompare(b.name),
  balance: (a, b) => {
    const difference = toUnits(a.balance) - toUnits(b.balance);
    return difference > 0n ? 1 : difference < 0n ? -1 : 0;
  },
};

/** `/accounting/cash-accounts`: where the money is, and what is in each place now. */
export function CashAccountsPage() {
  const { t: messages, permissions, navigate } = useHost();
  const t = messages.cash;
  const tc = messages.common;
  const { read, manage } = cashAccess(permissions);
  const list = useCashAccounts();
  const ledger = useAccounts();
  const baseCurrency = useBaseCurrency().currency;
  const formatAmount = useFormatAmount();
  const { menuFor, dialog } = useArchiveCashAccount();
  const [filter, setFilter] = useUrlParam<Filter>("filter", "all", FILTERS);
  const [search, setSearch] = useState("");
  const [sort, setSort] = useState<SortItem[]>([]);

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;

  const all = list.data ?? [];
  const ledgerLabel = (account: CashAccount) => {
    const found = ledger.byId.get(account.glAccountId);
    return found ? accountLabel(found) : "—";
  };
  const needle = search.trim().toLowerCase();
  const rows = all
    .filter(
      (account) =>
        inFilter(account, filter) &&
        (!needle ||
          [account.name, account.bankName, account.accountNumber, ledgerLabel(account)].some(
            (value) => value?.toLowerCase().includes(needle),
          )),
    )
    .sort((a, b) => {
      for (const { id, direction } of sort) {
        const result = COMPARE[id](a, b);
        if (result !== 0) return direction === "asc" ? result : -result;
      }
      return 0;
    });

  // Every cash account is in the base currency; its own currency stands in while IAM is silent.
  const currency = baseCurrency ?? all[0]?.currency;
  const active = all.filter(
    (account) => account.status === "active" && account.currency === currency,
  );
  const figure = (label: string, accounts: CashAccount[]) => ({
    label,
    value:
      list.data && currency
        ? formatAmount(
            fromUnits(accounts.reduce((sum, account) => sum + toUnits(account.balance), 0n)),
            currency,
          )
        : "—",
    note: list.data ? t.accountCount(accounts.length) : undefined,
  });
  const figures = [
    figure(t.total, active),
    ...CASH_KINDS.map((kind) =>
      figure(
        t.kindTotals[kind],
        active.filter((account) => account.kind === kind),
      ),
    ),
  ];

  const columns: Column<CashAccount>[] = [
    {
      id: "name",
      header: t.name,
      frozen: true,
      sortable: true,
      cell: (account) => (
        <>
          <span className="flex items-center gap-2">
            <IconTile icon={KIND_ICON[account.kind]} tone={KIND_TONE[account.kind]} />
            <TextLink
              href={paths.cashAccount(account.id)}
              className="block max-w-44 truncate font-medium text-zinc-900 sm:max-w-64 dark:text-white"
            >
              {account.name}
            </TextLink>
          </span>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            <span>{[t.kinds[account.kind], account.bankName].filter(Boolean).join(" · ")}</span>
            {account.accountNumber && <span className="font-mono">{account.accountNumber}</span>}
            {account.status === "archived" && <CashStatusBadge status={account.status} />}
          </span>
        </>
      ),
    },
    { id: "kind", header: t.kind, hideBelow: "lg", cell: (account) => t.kinds[account.kind] },
    {
      id: "bank",
      header: t.bank,
      hideBelow: "lg",
      cell: (account) => <span className="block max-w-40 truncate">{account.bankName || "—"}</span>,
    },
    {
      id: "number",
      header: t.accountNumber,
      hideBelow: "lg",
      cell: (account) =>
        account.accountNumber ? (
          <span className="font-mono text-xs">{account.accountNumber}</span>
        ) : (
          "—"
        ),
    },
    { id: "currency", header: t.currency, hideBelow: "xl", cell: (account) => account.currency },
    {
      id: "ledger",
      header: t.ledger,
      hideBelow: "xl",
      cell: (account) => <span className="block max-w-56 truncate">{ledgerLabel(account)}</span>,
    },
    {
      id: "balance",
      header: t.balance,
      align: "right",
      sortable: true,
      cell: (account) => (
        <span
          className={
            toUnits(account.balance) < 0n
              ? "text-danger-700 dark:text-danger-400 font-medium tabular-nums"
              : "font-medium text-zinc-900 tabular-nums dark:text-white"
          }
        >
          {formatAmount(account.balance, account.currency)}
        </span>
      ),
    },
    {
      id: "status",
      header: tc.status,
      hideBelow: "lg",
      cell: (account) => <CashStatusBadge status={account.status} />,
    },
    {
      id: "actions",
      header: tc.actions,
      srOnly: true,
      narrow: true,
      cell: (account) => (
        <RowMenu
          label={tc.actions}
          items={[
            {
              label: t.view,
              icon: EyeIcon,
              onClick: () => navigate(paths.cashAccount(account.id)),
            },
            {
              label: tc.edit,
              icon: PencilSquareIcon,
              hidden: !manage,
              onClick: () => navigate(paths.editCashAccount(account.id)),
            },
            ...menuFor(account),
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newCashAccount} variant="primary">
      <PlusIcon aria-hidden="true" className="size-4" />
      {t.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader icon={BuildingLibraryIcon} title={t.title} actions={createButton} />
      {/* One card per sum above the table; as many across as fit at 14rem or more each. */}
      <div className="my-3 grid grid-cols-[repeat(auto-fit,minmax(14rem,1fr))] gap-3">
        {figures.map((item) => (
          <DocCard key={item.label} bodyClassName="flex flex-col gap-2 px-4 py-3">
            <DocFigure size="md" label={item.label} value={item.value} note={item.note} />
          </DocCard>
        ))}
      </div>
      <Section>
        <DataTable
          list={{
            rows,
            isPending: list.isPending,
            isError: list.isError,
            error: list.error,
            refetch: list.refetch,
            hasNextPage: false,
            isFetchingNextPage: false,
            fetchNextPage: () => {},
          }}
          columns={columns}
          rowKey={(account) => account.id}
          isSearchable
          searchValue={search}
          onSearchChange={setSearch}
          searchPlaceholder={t.searchPlaceholder}
          filtered={filter !== "all" || needle !== ""}
          filters={
            <SegmentedControl
              label={t.filter}
              size="sm"
              value={filter}
              onChange={setFilter}
              options={FILTERS.map((value) => {
                const label =
                  value === "all" ? tc.all : value === "archived" ? t.archived : t.kinds[value];
                return {
                  value,
                  label: `${label} · ${all.filter((account) => inFilter(account, value)).length}`,
                };
              })}
            />
          }
          sort={sort}
          onSortChange={setSort}
          empty={
            <EmptyState
              icon={ListBulletIcon}
              title={t.empty}
              description={t.emptyBody}
              action={createButton}
            />
          }
        />
      </Section>
      {dialog}
    </PageContainer>
  );
}
