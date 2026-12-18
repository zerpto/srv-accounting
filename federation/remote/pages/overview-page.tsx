import { BookOpenIcon } from "@heroicons/react/24/outline";
import { buttonStyles, EmptyState, PageHeader, Section } from "@zerpto/ui";
import { accountAccess, cashAccess, journalAccess, periodAccess } from "../permissions";
import { paths } from "../router";
import type { PageProps } from "./page-props";

/** Placeholder until the reports and the other books screens exist. */
export function OverviewPage({ t, permissions, Link }: PageProps) {
  return (
    <>
      <PageHeader title={t.title} description={t.description} />
      <Section>
        <EmptyState
          icon={BookOpenIcon}
          title={t.emptyTitle}
          description={t.emptyBody}
          action={
            <div className="flex flex-wrap justify-center gap-3">
              {journalAccess(permissions).read && (
                <Link href={paths.journal} className={buttonStyles("secondary")}>
                  {t.openJournal}
                </Link>
              )}
              {cashAccess(permissions).read && (
                <Link href={paths.cashAccounts} className={buttonStyles("secondary")}>
                  {t.openCashAccounts}
                </Link>
              )}
              {accountAccess(permissions).read && (
                <Link href={paths.accounts} className={buttonStyles("secondary")}>
                  {t.openAccounts}
                </Link>
              )}
              {periodAccess(permissions).read && (
                <Link href={paths.periods} className={buttonStyles("secondary")}>
                  {t.openPeriods}
                </Link>
              )}
            </div>
          }
        />
      </Section>
    </>
  );
}
