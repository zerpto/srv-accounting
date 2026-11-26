import { useQueryClient } from "@tanstack/react-query";
import type { JournalEntry } from "@zerpto/sdk";
import { ConfirmDialog } from "@zerpto/ui";
import { useState } from "react";
import { toast } from "sonner";
import { JOURNAL_ENTRIES, reverseJournalEntry } from "../../api/journal";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import { paths } from "../../router";

/** Confirms reversing a posted entry, then opens the reversing entry. */
export function ReverseEntryDialog({
  entry,
  onClose,
}: {
  entry: JournalEntry | null;
  onClose: () => void;
}) {
  const { t: messages, navigate } = useHost();
  const t = messages.journal;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  // One key per dialog: a retry after an unknown outcome must not reverse twice.
  const [key, setKey] = useState(newIdempotencyKey);

  return (
    <ConfirmDialog
      open={entry !== null}
      onClose={onClose}
      title={entry ? t.reverseTitle(entry.number) : ""}
      description={t.reverseBody}
      confirmLabel={t.reverseSubmit}
      onConfirm={async () => {
        if (!entry) return true;
        const result = await reverseJournalEntry(entry.id, key);
        if (!result.ok) {
          if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
          // entry_already_reversed, entry_has_source, period_closed: the API's message says which.
          toast.error(errorMessage(result));
          if (result.status === 409) await invalidateResource(queryClient, JOURNAL_ENTRIES);
          return false;
        }
        setKey(newIdempotencyKey());
        await invalidateResource(queryClient, JOURNAL_ENTRIES);
        toast.success(t.reversedToast(result.data.number));
        navigate(paths.entry(result.data.id));
        return true;
      }}
    />
  );
}
