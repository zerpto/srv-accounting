import { BookOpenIcon, PlusIcon } from "@heroicons/react/24/outline";
import type { JournalEntry } from "@zerpto/sdk";
import {
  type Column,
  ComboboxField,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  Section,
  SelectField,
  TextField,
  TextLink,
} from "@zerpto/ui";
import { useMemo } from "react";
import { useAccounts } from "../api/accounts";
import { type JournalFilters, useJournalList } from "../api/journal";
import { usePeriodList } from "../api/periods";
import { EntrySourceBadge, EntryStatusBadge } from "../components/journal/badges";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import { useFormatAmount, useFormatDate } from "../lib/format";
import { accountLabel } from "../lib/format";
import { journalAccess } from "../permissions";
import { paths } from "../router";

const SOURCES = [
  "manual",
  "ar_invoice",
  "ar_payment",
  "ap_invoice",
  "ap_payment",
  "goods_receipt",
  "delivery",
  "stock_adjustment",
  "bank_adjustment",
  "cash_transfer",
  "expense",
  "income",
  "credit_card_payment",
  "purchase_return",
  "ap_credit_note",
  "ap_credit_note_refund",
  "asset_depreciation",
  "asset_disposal",
  "tax_withholding",
] as const satisfies readonly JournalEntry["source"][];

const FILTER_KEYS = ["source", "account", "period", "from", "to"] as const;

/** The filters live in the URL (`?source=&account=&period=&from=&to=`), so a filtered list can be linked. */
function useFilters() {
  const { path, search, navigate } = useHost();
  const params = new URLSearchParams(search);
  const filters: JournalFilters = {
    source: SOURCES.find((source) => source === params.get("source")),
    accountId: params.get("account") || undefined,
    periodId: params.get("period") || undefined,
    dateFrom: params.get("from") || undefined,
    dateTo: params.get("to") || undefined,
  };
  const set = (key: (typeof FILTER_KEYS)[number], value: string) => {
    const next = new URLSearchParams(search);
    if (value) next.set(key, value);
    else next.delete(key);
    const query = next.toString();
    navigate(query ? `${path}?${query}` : path, { replace: true });
  };
  return { filters, set };
}

/** `/accounting/journal`: every entry of the books, newest first, loaded by cursor. */
export function JournalPage() {
  const { t: messages, permissions } = useHost();
  const t = messages.journal;
  const { read, manage } = journalAccess(permissions);
  const { filters, set } = useFilters();
  const list = useJournalList(filters);
  const accounts = useAccounts();
  const periods = usePeriodList();
  const formatDate = useFormatDate();
  const formatAmount = useFormatAmount();

  const accountOptions = useMemo(
    () => accounts.rows.map((account) => ({ value: account.id, label: accountLabel(account) })),
    [accounts.rows],
  );
  const selectedAccount = filters.accountId ? accounts.byId.get(filters.accountId) : undefined;

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;

  const columns: Column<JournalEntry>[] = [
    {
      id: "number",
      header: t.number,
      cell: (entry) => (
        <div className="min-w-0">
          <TextLink href={paths.entry(entry.id)} className="block truncate font-medium">
            {entry.number}
          </TextLink>
          <p className="truncate text-xs text-zinc-500 md:hidden dark:text-zinc-400">
            {entry.description}
          </p>
        </div>
      ),
    },
    { id: "date", header: t.date, cell: (entry) => formatDate(entry.date) },
    {
      id: "description",
      header: t.entryDescription,
      hideBelow: "md",
      cell: (entry) => (
        <span className="block max-w-md truncate text-zinc-600 dark:text-zinc-300">
          {entry.description || "—"}
        </span>
      ),
    },
    {
      id: "source",
      header: t.source,
      hideBelow: "lg",
      cell: (entry) => <EntrySourceBadge source={entry.source} />,
    },
    {
      id: "status",
      header: messages.common.status,
      cell: (entry) => <EntryStatusBadge status={entry.status} />,
    },
    {
      id: "total",
      header: t.total,
      align: "right",
      cell: (entry) => {
        const total = entry.lines.reduce((sum, line) => sum + toUnits(line.debit), 0n);
        return (
          <span className="tabular-nums">{formatAmount(fromUnits(total), entry.currency)}</span>
        );
      },
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newEntry} variant="primary">
      <PlusIcon aria-hidden="true" className="size-5" />
      {t.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader title={t.title} description={t.description} actions={createButton} />
      <Section.Wrapper>
        <Section>
          <DataTable
            list={list}
            columns={columns}
            rowKey={(entry) => entry.id}
            filtered={Object.values(filters).some(Boolean)}
            filters={
              <>
                <div className="w-48">
                  <SelectField<string>
                    label={t.source}
                    size="sm"
                    value={filters.source ?? ""}
                    onChange={(value) => set("source", value)}
                    options={[
                      { value: "", label: t.allSources },
                      ...SOURCES.map((value) => ({ value, label: t.sources[value] })),
                    ]}
                  />
                </div>
                <div className="w-64">
                  <ComboboxField
                    label={t.account}
                    compact
                    value={filters.accountId ?? ""}
                    selected={
                      selectedAccount
                        ? { value: selectedAccount.id, label: accountLabel(selectedAccount) }
                        : null
                    }
                    onChange={(value) => set("account", value)}
                    options={accountOptions}
                    placeholder={t.allAccounts}
                    emptyText={t.lineAccountEmpty}
                    footer={
                      filters.accountId
                        ? { label: t.allAccounts, onClick: () => set("account", "") }
                        : undefined
                    }
                  />
                </div>
                <div className="w-44">
                  <SelectField<string>
                    label={t.period}
                    size="sm"
                    value={filters.periodId ?? ""}
                    onChange={(value) => set("period", value)}
                    options={[
                      { value: "", label: t.allPeriods },
                      ...periods.rows.map((period) => ({ value: period.id, label: period.name })),
                    ]}
                  />
                </div>
                <div className="w-40">
                  <TextField
                    label={t.dateFrom}
                    compact
                    type="date"
                    value={filters.dateFrom ?? ""}
                    max={filters.dateTo}
                    onChange={(event) => set("from", event.target.value)}
                  />
                </div>
                <div className="w-40">
                  <TextField
                    label={t.dateTo}
                    compact
                    type="date"
                    value={filters.dateTo ?? ""}
                    min={filters.dateFrom}
                    onChange={(event) => set("to", event.target.value)}
                  />
                </div>
              </>
            }
            empty={
              <EmptyState
                icon={BookOpenIcon}
                title={t.empty}
                description={t.emptyBody}
                action={createButton}
              />
            }
          />
        </Section>
      </Section.Wrapper>
    </PageContainer>
  );
}
