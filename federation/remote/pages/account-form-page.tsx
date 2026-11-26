import { PageContainer, QueryError, Section } from "@zerpto/ui";
import { useAccount } from "../api/accounts";
import { AccountForm } from "../components/accounts/account-form";
import { useHost } from "../host";
import { accountToValues, emptyAccount } from "../lib/account-form-values";
import { accountAccess } from "../permissions";

/** Create (no id) or edit an account on its own page. */
export function AccountFormPage({ accountId }: { accountId?: string }) {
  const { permissions } = useHost();
  const { manage } = accountAccess(permissions);
  const existing = useAccount(manage ? accountId : undefined);

  if (!manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (accountId && existing.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (accountId && existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  return (
    <AccountForm
      accountId={accountId}
      initial={existing.data ? accountToValues(existing.data) : emptyAccount}
    />
  );
}
