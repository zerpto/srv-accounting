import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { PageContainer } from "@zerpto/ui";
import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { useEffect, useState } from "react";
import { Toaster } from "sonner";
import { setApiFetch } from "./api/sdk";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { AccountFormPage } from "./pages/account-form-page";
import { AccountsPage } from "./pages/accounts-page";
import { CashAccountFormPage } from "./pages/cash-account-form-page";
import { CashAccountPage } from "./pages/cash-account-page";
import { CashAccountsPage } from "./pages/cash-accounts-page";
import { JournalEntryFormPage } from "./pages/journal-entry-form-page";
import { JournalEntryPage } from "./pages/journal-entry-page";
import { JournalPage } from "./pages/journal-page";
import { NotFoundPage } from "./pages/not-found-page";
import { OverviewPage } from "./pages/overview-page";
import type { PageProps } from "./pages/page-props";
import { PeriodsPage } from "./pages/periods-page";
import { matchRoute } from "./router";
import "./styles.css";

/** One client per mount: the host remounts the extension when the workspace changes. */
function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        staleTime: 60_000,
        // Network and 5xx errors get one retry; a 4xx answer is final.
        retry: (failureCount, error) => {
          const status = (error as { status?: number } | null)?.status;
          return failureCount < 1 && (status === undefined || status >= 500);
        },
      },
    },
  });
}

/** Follows the host's `dark` class. */
function useDarkMode() {
  const [dark, setDark] = useState(() => document.documentElement.classList.contains("dark"));
  useEffect(() => {
    const root = document.documentElement;
    const observer = new MutationObserver(() => setDark(root.classList.contains("dark")));
    observer.observe(root, { attributes: true, attributeFilter: ["class"] });
    return () => observer.disconnect();
  }, []);
  return dark;
}

function Screen(props: PageProps) {
  const route = matchRoute(props.path);
  switch (route.page) {
    case "overview":
      return (
        <PageContainer>
          <OverviewPage {...props} />
        </PageContainer>
      );
    case "journal":
      return <JournalPage />;
    case "new-entry":
      return <JournalEntryFormPage />;
    case "entry":
      return <JournalEntryPage key={route.entryId} entryId={route.entryId} />;
    case "accounts":
      return <AccountsPage />;
    case "new-account":
      return <AccountFormPage key="new-account" />;
    case "edit-account":
      return <AccountFormPage key={route.accountId} accountId={route.accountId} />;
    case "periods":
      return <PeriodsPage />;
    case "cash-accounts":
      return <CashAccountsPage />;
    case "new-cash-account":
      return <CashAccountFormPage key="new-cash-account" />;
    case "cash-account":
      return <CashAccountPage key={route.cashAccountId} cashAccountId={route.cashAccountId} />;
    case "edit-cash-account":
      return <CashAccountFormPage key={route.cashAccountId} cashAccountId={route.cashAccountId} />;
    default:
      return (
        <PageContainer>
          <NotFoundPage {...props} />
        </PageContainer>
      );
  }
}

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  setApiFetch(props.apiFetch);
  const [queryClient] = useState(createQueryClient);
  const dark = useDarkMode();
  const t = messages[props.locale];
  const { path, search, locale, permissions, navigate, Link, setBreadcrumbs } = props;

  return (
    <HostProvider value={{ path, search, locale, permissions, navigate, Link, setBreadcrumbs, t }}>
      <QueryClientProvider client={queryClient}>
        <Screen {...props} t={t} />
        <Toaster position="top-center" richColors closeButton theme={dark ? "dark" : "light"} />
      </QueryClientProvider>
    </HostProvider>
  );
}
