import { PageContainer, QueryError, Section } from "@zerpto/ui";
import { useCashAccount } from "../api/cash-accounts";
import { CashAccountForm } from "../components/cash-accounts/cash-account-form";
import { useHost } from "../host";
import { cashAccess } from "../permissions";

/** `/accounting/cash-accounts/new` and `.../{id}/edit`. */
export function CashAccountFormPage({ cashAccountId }: { cashAccountId?: string }) {
  const { permissions } = useHost();
  const { manage } = cashAccess(permissions);
  const existing = useCashAccount(manage ? cashAccountId : undefined);

  if (!manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (cashAccountId && existing.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (cashAccountId && existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  return <CashAccountForm account={existing.data} />;
}
