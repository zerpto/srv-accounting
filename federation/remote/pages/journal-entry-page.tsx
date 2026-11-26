import { ArrowLeftIcon, ArrowUturnLeftIcon } from "@heroicons/react/20/solid";
import {
  Alert,
  Button,
  DetailMeta,
  detailStyles,
  PageContainer,
  QueryError,
  Section,
  tableStyles,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { useAccounts } from "../api/accounts";
import { useJournalEntry } from "../api/journal";
import { EntrySourceBadge, EntryStatusBadge } from "../components/journal/badges";
import { ReverseEntryDialog } from "../components/journal/reverse-entry-dialog";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import { accountLabel, useFormatAmount, useFormatDate, useFormatDateTime } from "../lib/format";
import { journalAccess } from "../permissions";
import { paths } from "../router";

/** `/accounting/journal/{id}`: one entry with its lines, and the action to reverse it. */
export function JournalEntryPage({ entryId }: { entryId: string }) {
  const { t: messages, permissions } = useHost();
  const t = messages.journal;
  const { read, manage } = journalAccess(permissions);
  const query = useJournalEntry(read ? entryId : undefined);
  const accounts = useAccounts();
  const [reversing, setReversing] = useState(false);
  const formatDate = useFormatDate();
  const formatDateTime = useFormatDateTime();
  const formatAmount = useFormatAmount();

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

  const entry = query.data;
  const debit = entry.lines.reduce((sum, line) => sum + toUnits(line.debit), 0n);
  const credit = entry.lines.reduce((sum, line) => sum + toUnits(line.credit), 0n);
  // Only a hand-typed entry is reversed here; the others are corrected through their document.
  const reversible = manage && entry.status === "posted" && entry.source === "manual";

  return (
    <PageContainer>
      <Section.Wrapper>
        <Section>
          <Section.Content className="space-y-3">
            <TextLink href={paths.journal} variant="secondary">
              <ArrowLeftIcon aria-hidden="true" className="size-5" />
              {t.title}
            </TextLink>
            <h1 className={detailStyles.title}>{entry.number}</h1>
            <div className="flex flex-wrap items-center gap-3">
              <EntryStatusBadge status={entry.status} />
              <EntrySourceBadge source={entry.source} />
              {reversible && (
                <Button variant="secondary" onClick={() => setReversing(true)}>
                  <ArrowUturnLeftIcon aria-hidden="true" className="size-5" />
                  {t.reverse}
                </Button>
              )}
            </div>
            {entry.status === "reversed" && <Alert>{t.reversedNote}</Alert>}
            {manage && entry.status === "posted" && entry.source !== "manual" && (
              <p className="text-sm text-zinc-600 dark:text-zinc-400">{t.reverseOnlyManual}</p>
            )}
          </Section.Content>
        </Section>

        <Section>
          <dl className={`${detailStyles.grid} grid-cols-1 sm:grid-cols-3`}>
            <DetailMeta label={t.date}>{formatDate(entry.date)}</DetailMeta>
            <DetailMeta label={t.currency}>{entry.currency}</DetailMeta>
            <DetailMeta label={t.createdAt}>
              {entry.createdAt ? formatDateTime(entry.createdAt) : "—"}
            </DetailMeta>
            <DetailMeta label={t.entryDescription}>{entry.description || "—"}</DetailMeta>
            {entry.sourceId && <DetailMeta label={t.sourceId}>{entry.sourceId}</DetailMeta>}
          </dl>
        </Section>

        <Section title={t.lines}>
          <div className="overflow-x-auto">
            <table className={tableStyles.table}>
              <thead className={tableStyles.thead}>
                <tr>
                  <th scope="col" className={tableStyles.th}>
                    {t.lineAccount}
                  </th>
                  <th scope="col" className={`${tableStyles.th} hidden sm:table-cell`}>
                    {t.lineDescription}
                  </th>
                  <th scope="col" className={`${tableStyles.th} text-right`}>
                    {t.debit}
                  </th>
                  <th scope="col" className={`${tableStyles.th} text-right`}>
                    {t.credit}
                  </th>
                </tr>
              </thead>
              <tbody className={tableStyles.tbody}>
                {entry.lines.map((line, index) => {
                  const account = accounts.byId.get(line.accountId);
                  return (
                    <tr key={index} className={tableStyles.row}>
                      <td className={tableStyles.td}>
                        {account ? accountLabel(account) : line.accountId}
                      </td>
                      <td
                        className={`${tableStyles.td} hidden text-zinc-600 sm:table-cell dark:text-zinc-300`}
                      >
                        {line.description || "—"}
                      </td>
                      <td className={`${tableStyles.td} text-right tabular-nums`}>
                        {toUnits(line.debit) > 0n ? formatAmount(line.debit, entry.currency) : "—"}
                      </td>
                      <td className={`${tableStyles.td} text-right tabular-nums`}>
                        {toUnits(line.credit) > 0n
                          ? formatAmount(line.credit, entry.currency)
                          : "—"}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
              <tfoot>
                <tr className="font-semibold">
                  <th scope="row" colSpan={2} className={`${tableStyles.th} text-right`}>
                    {t.total}
                  </th>
                  <td className={`${tableStyles.td} text-right tabular-nums`}>
                    {formatAmount(fromUnits(debit), entry.currency)}
                  </td>
                  <td className={`${tableStyles.td} text-right tabular-nums`}>
                    {formatAmount(fromUnits(credit), entry.currency)}
                  </td>
                </tr>
              </tfoot>
            </table>
          </div>
        </Section>
      </Section.Wrapper>
      <ReverseEntryDialog entry={reversing ? entry : null} onClose={() => setReversing(false)} />
    </PageContainer>
  );
}
