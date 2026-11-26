import type { Account } from "@zerpto/sdk";
import { Badge } from "@zerpto/ui";
import { useHost } from "../../host";

export function AccountStatusBadge({ status }: { status: Account["status"] }) {
  const t = useHost().t.accounts;
  return status === "archived" ? (
    <Badge>{t.archived}</Badge>
  ) : (
    <Badge tone="success">{t.active}</Badge>
  );
}

export function AccountKindBadge({ isPostable }: { isPostable: boolean }) {
  const t = useHost().t.accounts;
  return isPostable ? <Badge>{t.postable}</Badge> : <Badge tone="brand">{t.header}</Badge>;
}
