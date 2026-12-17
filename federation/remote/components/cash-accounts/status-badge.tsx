import type { CashAccount } from "@zerpto/sdk";
import { Badge } from "@zerpto/ui";
import { useHost } from "../../host";

export function CashStatusBadge({ status }: { status: CashAccount["status"] }) {
  const t = useHost().t.cash;
  return (
    <Badge tone={status === "active" ? "success" : "neutral"} dot>
      {status === "active" ? t.active : t.archived}
    </Badge>
  );
}
