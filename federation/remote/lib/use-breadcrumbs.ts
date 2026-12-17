import type { ExtensionCrumb } from "@zerpto/ui/extension";
import { useEffect } from "react";
import { useHost } from "../host";

/**
 * Sets the host's breadcrumb trail (after "Dashboard") while the calling page is shown, and hands
 * it back to the host's URL guess when the page goes away. Does nothing on a host without
 * `setBreadcrumbs`.
 */
export function useBreadcrumbs(crumbs: ExtensionCrumb[]) {
  const { setBreadcrumbs } = useHost();
  // The array is new on every render: send it only when a label or link changes.
  const signature = JSON.stringify(crumbs);
  useEffect(() => {
    if (!setBreadcrumbs) return;
    setBreadcrumbs(JSON.parse(signature) as ExtensionCrumb[]);
    return () => setBreadcrumbs(null);
  }, [signature, setBreadcrumbs]);
}
