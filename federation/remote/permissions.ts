import { EXTENSION_KEY } from "./extension";

/** The permissions `manifest.yaml` declares. */
export const permissionKeys = [
  "accounts.read",
  "accounts.manage",
  "journal.read",
  "journal.manage",
  "periods.read",
  "periods.manage",
  "cash.read",
  "cash.manage",
].map((permission) => `zerpto.${EXTENSION_KEY}.${permission}`);

type Resource = "accounts" | "journal" | "periods" | "cash";

/**
 * What the user may do with a resource, from the `permissions` the host passes. For showing and
 * hiding controls only; the API enforces access. `.manage` also reads.
 */
function resourceAccess(permissions: readonly string[], resource: Resource) {
  const manage = permissions.includes(`zerpto.${EXTENSION_KEY}.${resource}.manage`);
  return {
    manage,
    read: manage || permissions.includes(`zerpto.${EXTENSION_KEY}.${resource}.read`),
  };
}

export const accountAccess = (permissions: readonly string[]) =>
  resourceAccess(permissions, "accounts");
export const journalAccess = (permissions: readonly string[]) =>
  resourceAccess(permissions, "journal");
export const periodAccess = (permissions: readonly string[]) =>
  resourceAccess(permissions, "periods");
export const cashAccess = (permissions: readonly string[]) => resourceAccess(permissions, "cash");
