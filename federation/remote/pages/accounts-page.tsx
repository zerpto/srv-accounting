import {
  ArchiveBoxIcon,
  BuildingLibraryIcon,
  PencilSquareIcon,
  PlusIcon,
} from "@heroicons/react/24/outline";
import type { Account } from "@zerpto/sdk";
import {
  type Column,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
  SegmentedControl,
  SelectField,
  TextLink,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import { useAccounts } from "../api/accounts";
import { AccountKindBadge, AccountStatusBadge } from "../components/accounts/status-badges";
import { ArchiveAccountDialog } from "../components/accounts/archive-account-dialog";
import { useHost } from "../host";
import { buildAccountRows, type AccountRow } from "../lib/account-tree";
import { useDebouncedValue } from "../lib/use-debounced-value";
import { useUrlParam } from "../lib/use-url-param";
import { accountAccess } from "../permissions";
import { paths } from "../router";

const TYPES: Account["type"][] = ["asset", "liability", "equity", "revenue", "expense"];

/** `/accounting/accounts`: the chart of accounts as a tree, headers above what they group. */
export function AccountsPage() {
  const { t: messages, permissions, navigate } = useHost();
  const t = messages.accounts;
  const tc = messages.common;
  const { read, manage } = accountAccess(permissions);
  const [status, setStatus] = useUrlParam<"active" | "archived" | "all">("status", "active", [
    "active",
    "archived",
    "all",
  ]);
  const [type, setType] = useState<Account["type"] | "all">("all");
  const [search, setSearch] = useState("");
  const query = useDebouncedValue(search.trim().toLowerCase());
  const [archiving, setArchiving] = useState<Account | null>(null);
  const accounts = useAccounts();

  const rows = useMemo(
    () =>
      buildAccountRows(
        accounts.rows.filter(
          (account) =>
            (status === "all" || account.status === status) &&
            (type === "all" || account.type === type) &&
            (!query ||
              account.code.toLowerCase().includes(query) ||
              account.name.toLowerCase().includes(query)),
        ),
      ),
    [accounts.rows, status, type, query],
  );

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;

  const columns: Column<AccountRow>[] = [
    {
      id: "code",
      header: t.code,
      cell: ({ account, depth }) => (
        <span
          className="flex items-center gap-2"
          // Indent by depth; the paddings are inline because depth is data.
          style={{ paddingInlineStart: `${depth * 1.25}rem` }}
        >
          <span className={account.isPostable ? undefined : "font-semibold"}>{account.code}</span>
        </span>
      ),
    },
    {
      id: "name",
      header: t.name,
      cell: ({ account }) => (
        <div className="min-w-0">
          <p className={account.isPostable ? "truncate" : "truncate font-semibold"}>
            {account.name}
          </p>
          {account.description && (
            <p className="max-w-md truncate text-xs text-zinc-500 dark:text-zinc-400">
              {account.description}
            </p>
          )}
        </div>
      ),
    },
    {
      id: "type",
      header: t.type,
      hideBelow: "md",
      cell: ({ account }) => (
        <span className="text-zinc-600 dark:text-zinc-300">{t.types[account.type]}</span>
      ),
    },
    {
      id: "normal",
      header: t.normalBalance,
      hideBelow: "lg",
      cell: ({ account }) => (
        <span className="text-zinc-600 dark:text-zinc-300">{t[account.normalBalance]}</span>
      ),
    },
    {
      id: "kind",
      header: t.kind,
      hideBelow: "sm",
      cell: ({ account }) => <AccountKindBadge isPostable={account.isPostable} />,
    },
    {
      id: "status",
      header: tc.status,
      cell: ({ account }) => <AccountStatusBadge status={account.status} />,
    },
    {
      id: "actions",
      header: tc.actions,
      srOnly: true,
      align: "right",
      cell: ({ account }) => (
        <RowMenu
          items={[
            {
              label: tc.edit,
              icon: PencilSquareIcon,
              hidden: !manage,
              onClick: () => navigate(paths.editAccount(account.id)),
            },
            {
              label: tc.archive,
              icon: ArchiveBoxIcon,
              tone: "danger",
              hidden: !manage || account.status === "archived",
              onClick: () => setArchiving(account),
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newAccount} variant="primary">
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
            list={{
              rows,
              isPending: accounts.isPending,
              isError: accounts.isError,
              error: accounts.error,
              refetch: accounts.refetch,
              hasNextPage: false,
              isFetchingNextPage: false,
              fetchNextPage: () => {},
            }}
            columns={columns}
            rowKey={({ account }) => account.id}
            isSearchable
            searchValue={search}
            onSearchChange={setSearch}
            searchPlaceholder={t.searchPlaceholder}
            filtered={status !== "active" || type !== "all" || query !== ""}
            filters={
              <>
                <SegmentedControl
                  label={tc.status}
                  size="sm"
                  value={status}
                  onChange={setStatus}
                  options={[
                    { value: "active", label: t.active },
                    { value: "archived", label: t.archived },
                    { value: "all", label: tc.all },
                  ]}
                />
                <div className="w-44">
                  <SelectField<string>
                    label={t.type}
                    size="sm"
                    value={type}
                    onChange={(value) => setType(value as Account["type"] | "all")}
                    options={[
                      { value: "all", label: t.allTypes },
                      ...TYPES.map((value) => ({ value, label: t.types[value] })),
                    ]}
                  />
                </div>
              </>
            }
            empty={
              <EmptyState
                icon={BuildingLibraryIcon}
                title={t.empty}
                description={t.emptyBody}
                action={createButton}
              />
            }
          />
        </Section>
      </Section.Wrapper>
      <ArchiveAccountDialog account={archiving} onClose={() => setArchiving(null)} />
    </PageContainer>
  );
}
