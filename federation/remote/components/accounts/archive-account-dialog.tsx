import { useQueryClient } from "@tanstack/react-query";
import type { Account } from "@zerpto/sdk";
import { ConfirmDialog } from "@zerpto/ui";
import { toast } from "sonner";
import { ACCOUNTS, archiveAccount } from "../../api/accounts";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";

export function ArchiveAccountDialog({
  account,
  onClose,
}: {
  account: Account | null;
  onClose: () => void;
}) {
  const t = useHost().t.accounts;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();

  return (
    <ConfirmDialog
      open={account !== null}
      onClose={onClose}
      title={account ? t.archiveTitle(account.name) : ""}
      description={t.archiveBody}
      confirmLabel={t.archiveSubmit}
      onConfirm={async () => {
        if (!account) return true;
        const result = await archiveAccount(account.id);
        if (!result.ok) {
          // account_has_balance, account_has_children: the API's message says which.
          toast.error(errorMessage(result));
          return false;
        }
        await invalidateResource(queryClient, ACCOUNTS);
        toast.success(t.archivedToast(account.name));
        return true;
      }}
    />
  );
}
