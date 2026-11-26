import { QueryError } from "@zerpto/ui";
import { JournalEntryForm } from "../components/journal/journal-entry-form";
import { useHost } from "../host";
import { journalAccess } from "../permissions";

/** `/accounting/journal/new`: post a manual entry. */
export function JournalEntryFormPage() {
  const { permissions } = useHost();
  if (!journalAccess(permissions).manage) {
    return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  }
  return <JournalEntryForm />;
}
