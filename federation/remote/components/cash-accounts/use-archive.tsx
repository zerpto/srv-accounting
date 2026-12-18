/**
 * Archiving and restoring a cash account: one handler for the "…" menu on the account's page, its
 * edit page and the list's row menu, so all three behave the same. Money still in the account does
 * not block archiving, but the confirmation names it.
 */
import { ArchiveBoxIcon, ArrowUturnLeftIcon } from "@heroicons/react/16/solid";
import { useQueryClient } from "@tanstack/react-query";
import type { CashAccount } from "@zerpto/sdk";
import { ConfirmDialog, type RowMenuItem } from "@zerpto/ui";
import { useState } from "react";
import { toast } from "sonner";
import { CASH_ACCOUNTS, updateCashAccount } from "../../api/cash-accounts";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { isZero } from "../../lib/decimal";
import { useFormatAmount } from "../../lib/format";
import { cashAccess } from "../../permissions";

export function useArchiveCashAccount() {
  const { t: messages, permissions } = useHost();
  const t = messages.cash;
  const { manage } = cashAccess(permissions);
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const formatAmount = useFormatAmount();
  const [asked, setAsked] = useState<CashAccount | null>(null);

  async function restore(account: CashAccount) {
    const result = await updateCashAccount(account.id, { status: "active" });
    if (!result.ok) {
      toast.error(errorMessage(result));
      return;
    }
    await invalidateResource(queryClient, CASH_ACCOUNTS);
    toast.success(t.restoredToast(account.name));
  }

  async function archive() {
    if (!asked) return true;
    const result = await updateCashAccount(asked.id, { status: "archived" });
    if (!result.ok) {
      // bank_account_has_open_reconciliation, the only conflict of this call: nothing to retry
      // until the reconciliation is completed, so the dialog closes.
      const open = result.status === 409;
      toast.error(open ? t.openReconciliation(asked.name) : errorMessage(result));
      return open;
    }
    await invalidateResource(queryClient, CASH_ACCOUNTS);
    toast.success(t.archivedToast(asked.name));
    return true;
  }

  /** Archive for an active account, Restore for an archived one; hidden without `cash.manage`. */
  const menuFor = (account: CashAccount): RowMenuItem[] => [
    account.status === "active"
      ? {
          label: messages.common.archive,
          icon: ArchiveBoxIcon,
          hidden: !manage,
          onClick: () => setAsked(account),
        }
      : {
          label: t.restore,
          icon: ArrowUturnLeftIcon,
          hidden: !manage,
          onClick: () => void restore(account),
        },
  ];

  const dialog = (
    <ConfirmDialog
      open={asked !== null}
      onClose={() => setAsked(null)}
      title={t.archiveTitle}
      description={[
        t.archiveBody(asked?.name ?? ""),
        asked && !isZero(asked.balance)
          ? t.archiveHolds(formatAmount(asked.balance, asked.currency))
          : "",
      ].join(" ")}
      confirmLabel={t.archiveSubmit}
      onConfirm={archive}
    />
  );

  return { menuFor, dialog };
}
