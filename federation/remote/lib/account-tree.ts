import type { Account } from "@zerpto/sdk";

export type AccountRow = { account: Account; depth: number; hasChildren: boolean };

const byCode = (a: Account, b: Account) =>
  a.code.localeCompare(b.code, undefined, { numeric: true });

/**
 * The accounts in tree order (each header followed by what sits under it, siblings by code), with
 * their depth. An account whose parent is not in `accounts` (filtered out) shows at the top.
 */
export function buildAccountRows(accounts: Account[]): AccountRow[] {
  const ids = new Set(accounts.map((account) => account.id));
  const children = new Map<string | null, Account[]>();
  for (const account of accounts) {
    const parent = account.parentId && ids.has(account.parentId) ? account.parentId : null;
    children.set(parent, [...(children.get(parent) ?? []), account]);
  }
  const rows: AccountRow[] = [];
  const visit = (parent: string | null, depth: number) => {
    for (const account of (children.get(parent) ?? []).sort(byCode)) {
      rows.push({ account, depth, hasChildren: children.has(account.id) });
      visit(account.id, depth + 1);
    }
  };
  visit(null, 0);
  return rows;
}

/** Combobox options for the account picker of a journal line: active accounts that take postings. */
export function postableOptions(accounts: Account[]) {
  return accounts
    .filter((account) => account.status === "active" && account.isPostable)
    .sort(byCode)
    .map((account) => ({
      value: account.id,
      label: `${account.code} · ${account.name}`,
      description: account.description ?? undefined,
    }));
}

/**
 * Combobox options for a parent: active header accounts of `type`, never the account itself or
 * anything below it (that would make a loop).
 */
export function parentOptions(accounts: Account[], type: Account["type"], selfId?: string) {
  const below = new Set<string>(selfId ? [selfId] : []);
  // Parents may sit after their children in the list, so repeat until nothing is added.
  for (let grew = true; grew;) {
    grew = false;
    for (const account of accounts) {
      if (account.parentId && below.has(account.parentId) && !below.has(account.id)) {
        below.add(account.id);
        grew = true;
      }
    }
  }
  return accounts
    .filter(
      (account) =>
        account.status === "active" &&
        !account.isPostable &&
        account.type === type &&
        !below.has(account.id),
    )
    .sort(byCode)
    .map((account) => ({
      value: account.id,
      label: `${account.code} · ${account.name}`,
      description: account.description ?? undefined,
    }));
}
