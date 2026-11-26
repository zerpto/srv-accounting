import { useQueryClient } from "@tanstack/react-query";
import type { Period } from "@zerpto/sdk";
import { ConfirmDialog } from "@zerpto/ui";
import { toast } from "sonner";
import { invalidateResource } from "../../api/query";
import { closePeriod, PERIODS } from "../../api/periods";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";

/** Confirms closing a period, which cannot be undone. */
export function ClosePeriodDialog({
  period,
  onClose,
}: {
  period: Period | null;
  onClose: () => void;
}) {
  const t = useHost().t.periods;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();

  return (
    <ConfirmDialog
      open={period !== null}
      onClose={onClose}
      title={period ? t.closeTitle(period.name) : ""}
      description={t.closeBody}
      confirmLabel={t.closeSubmit}
      onConfirm={async () => {
        if (!period) return true;
        const result = await closePeriod(period.id);
        if (!result.ok) {
          // period_already_closed, previous_period_open: the API's message says which.
          toast.error(errorMessage(result));
          // Someone else closed it meanwhile: the list is stale.
          if (result.status === 409) await invalidateResource(queryClient, PERIODS);
          return false;
        }
        await invalidateResource(queryClient, PERIODS);
        toast.success(t.closedToast(period.name));
        return true;
      }}
    />
  );
}
