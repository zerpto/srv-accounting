import { PencilSquareIcon } from "@heroicons/react/20/solid";
import {
  Alert,
  CopyButton,
  DocAside,
  DocAsideSection,
  DocFigure,
  DocumentPage,
  FactRows,
  PageContainer,
  QueryError,
  Section,
  TextLink,
} from "@zerpto/ui";
import type { CashAccount } from "@zerpto/sdk";
import { useAccounts } from "../api/accounts";
import { useCashAccount } from "../api/cash-accounts";
import { useAccountEntries } from "../api/journal";
import { IconTile } from "../components/cash-accounts/icon-tile";
import { KIND_ICON, KIND_PAGE_ICON, KIND_TONE } from "../components/cash-accounts/kind";
import { MovementsCard } from "../components/cash-accounts/movements-card";
import { CashStatusBadge } from "../components/cash-accounts/status-badge";
import { useArchiveCashAccount } from "../components/cash-accounts/use-archive";
import { useHost } from "../host";
import { cashMovements } from "../lib/cash-movements";
import { toUnits } from "../lib/decimal";
import { accountLabel, today, useFormatAmount, useFormatDate } from "../lib/format";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { cashAccess, journalAccess } from "../permissions";
import { paths } from "../router";

/**
 * `/accounting/cash-accounts/{id}`: one cash account, read only. Changes are made on the edit page;
 * archive and restore are in the "…" menu beside Edit.
 */
export function CashAccountPage({ cashAccountId }: { cashAccountId: string }) {
  const { permissions } = useHost();
  const { read } = cashAccess(permissions);
  const query = useCashAccount(read ? cashAccountId : undefined);

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (query.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (query.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={query.error} onRetry={() => query.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  return <CashAccountView account={query.data} />;
}

function CashAccountView({ account }: { account: CashAccount }) {
  const { t: messages, permissions, locale } = useHost();
  const t = messages.cash;
  const tc = messages.common;
  const { manage } = cashAccess(permissions);
  const showMovements = journalAccess(permissions).read;
  const ledger = useAccounts();
  const day = today();
  const entries = useAccountEntries(
    showMovements ? account.glAccountId : undefined,
    `${day.slice(0, 7)}-01`,
    day,
  );
  const formatAmount = useFormatAmount();
  const formatDate = useFormatDate();
  const { menuFor, dialog } = useArchiveCashAccount();
  useBreadcrumbs([{ label: t.title, href: paths.cashAccounts }, { label: account.name }]);

  const found = ledger.byId.get(account.glAccountId);
  const ledgerLabel = found ? accountLabel(found) : "—";
  const movements = cashMovements(entries.data ?? [], account.glAccountId, account.balance);
  const month = new Intl.DateTimeFormat(locale, { month: "long", year: "numeric" }).format(
    new Date(),
  );
  const money = (value: string) => formatAmount(value, account.currency);
  const loaded = entries.data !== undefined;

  const about = (
    <DocAside title={t.about}>
      <DocAsideSection title={t.account}>
        <FactRows
          rows={[
            [t.kind, t.kindNames[account.kind]],
            ...(account.kind === "bank"
              ? ([
                  [t.bank, account.bankName || "—"],
                  [
                    t.accountNumber,
                    <span key="number" className="font-mono">
                      {account.accountNumber || "—"}
                    </span>,
                  ],
                ] satisfies [string, React.ReactNode][])
              : []),
            [t.currency, account.currency],
          ]}
        />
      </DocAsideSection>
      <DocAsideSection title={t.ledger}>
        <FactRows
          rows={[
            [t.ledger, ledgerLabel],
            [t.createdAt, account.createdAt ? formatDate(account.createdAt) : "—"],
          ]}
        />
      </DocAsideSection>
    </DocAside>
  );

  return (
    <DocumentPage
      icon={KIND_PAGE_ICON[account.kind]}
      kind={t.kindNames[account.kind]}
      title={account.name}
      pills={<CashStatusBadge status={account.status} />}
      action={
        manage ? (
          <TextLink href={`${paths.editCashAccount(account.id)}?from=detail`} variant="primary">
            <PencilSquareIcon aria-hidden="true" className="size-4" />
            {tc.edit}
          </TextLink>
        ) : undefined
      }
      menu={menuFor(account)}
      party={
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm">
          <span className="flex items-center gap-2">
            <IconTile icon={KIND_ICON[account.kind]} tone={KIND_TONE[account.kind]} />
            <span className="text-zinc-600 dark:text-zinc-300">
              {account.bankName || t.kindNames[account.kind]}
            </span>
          </span>
          {account.accountNumber && (
            <span className="flex items-center gap-1">
              <span className="font-mono text-zinc-900 dark:text-white">
                {account.accountNumber}
              </span>
              <CopyButton value={account.accountNumber} />
            </span>
          )}
          <span className="text-xs text-zinc-500 dark:text-zinc-400">{ledgerLabel}</span>
        </div>
      }
      flow={account.status === "archived" && <Alert tone="info">{t.archivedNote}</Alert>}
      figures={
        <>
          <DocFigure
            label={t.balance}
            value={money(account.balance)}
            tone={toUnits(account.balance) < 0n ? "danger" : undefined}
            note={t.asOf(formatDate(new Date()))}
          />
          {showMovements && (
            <DocFigure
              label={t.moneyInMonth(month)}
              value={loaded ? money(movements.totalIn) : "—"}
              note={loaded ? t.movementCount(movements.countIn) : undefined}
            />
          )}
          {showMovements && (
            <DocFigure
              label={t.moneyOutMonth(month)}
              value={loaded ? money(movements.totalOut) : "—"}
              note={loaded ? t.movementCount(movements.countOut) : undefined}
            />
          )}
        </>
      }
      main={
        showMovements ? (
          <MovementsCard
            subtitle={loaded ? t.activityNote(month, money(movements.broughtForward)) : undefined}
            rows={movements.rows}
            currency={account.currency}
            isPending={entries.isPending}
            error={entries.error}
            refetch={entries.refetch}
          />
        ) : (
          about
        )
      }
      aside={showMovements ? about : undefined}
      overlay={dialog}
    />
  );
}
