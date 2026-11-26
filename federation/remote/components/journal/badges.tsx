import type { JournalEntry } from "@zerpto/sdk";
import { Badge } from "@zerpto/ui";
import { useHost } from "../../host";

export function EntryStatusBadge({ status }: { status: JournalEntry["status"] }) {
  const t = useHost().t.journal;
  return status === "reversed" ? (
    <Badge tone="warning">{t.statusReversed}</Badge>
  ) : (
    <Badge tone="success">{t.statusPosted}</Badge>
  );
}

export function EntrySourceBadge({ source }: { source: JournalEntry["source"] }) {
  const t = useHost().t.journal;
  return <Badge tone={source === "manual" ? "brand" : "neutral"}>{t.sources[source]}</Badge>;
}
