import { CalendarDaysIcon, LockClosedIcon } from "@heroicons/react/24/outline";
import type { Period } from "@zerpto/sdk";
import {
  Badge,
  type Column,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
} from "@zerpto/ui";
import { useState } from "react";
import { usePeriodList } from "../api/periods";
import { ClosePeriodDialog } from "../components/periods/close-period-dialog";
import { useHost } from "../host";
import { useFormatDate, useFormatDateTime } from "../lib/format";
import { periodAccess } from "../permissions";

/** `/accounting/periods`: the accounting periods, with the action to close an open one. */
export function PeriodsPage() {
  const { t: messages, permissions } = useHost();
  const t = messages.periods;
  const tc = messages.common;
  const { read, manage } = periodAccess(permissions);
  const formatDate = useFormatDate();
  const formatDateTime = useFormatDateTime();
  const [closing, setClosing] = useState<Period | null>(null);
  const list = usePeriodList();

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;

  const columns: Column<Period>[] = [
    {
      id: "name",
      header: t.name,
      cell: (period) => <span className="font-medium">{period.name}</span>,
    },
    { id: "start", header: t.start, cell: (period) => formatDate(period.startDate) },
    { id: "end", header: t.end, hideBelow: "sm", cell: (period) => formatDate(period.endDate) },
    {
      id: "status",
      header: tc.status,
      cell: (period) =>
        period.status === "closed" ? (
          <Badge>{t.closed}</Badge>
        ) : (
          <Badge tone="success">{t.open}</Badge>
        ),
    },
    {
      id: "closedAt",
      header: t.closedAt,
      hideBelow: "md",
      cell: (period) => (period.closedAt ? formatDateTime(period.closedAt) : "—"),
    },
    {
      id: "actions",
      header: tc.actions,
      srOnly: true,
      align: "right",
      cell: (period) => (
        <RowMenu
          items={[
            {
              label: t.close,
              icon: LockClosedIcon,
              tone: "danger",
              hidden: !manage || period.status === "closed",
              onClick: () => setClosing(period),
            },
          ]}
        />
      ),
    },
  ];

  return (
    <PageContainer>
      <PageHeader title={t.title} description={t.description} />
      <Section.Wrapper>
        <Section>
          <DataTable
            list={list}
            columns={columns}
            rowKey={(period) => period.id}
            empty={<EmptyState icon={CalendarDaysIcon} title={t.empty} description={t.emptyBody} />}
          />
        </Section>
      </Section.Wrapper>
      <ClosePeriodDialog period={closing} onClose={() => setClosing(null)} />
    </PageContainer>
  );
}
