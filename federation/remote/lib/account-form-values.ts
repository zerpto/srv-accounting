import type { Account, AccountInput, AccountUpdate } from "@zerpto/sdk";
import { z } from "zod";
import type { Messages } from "../messages";

const text = z.string().trim();

export function createAccountSchema(t: Messages["validation"]) {
  return z.object({
    code: text.min(1, t.codeRequired),
    name: text.min(1, t.nameRequired),
    description: text,
    type: z.enum(["asset", "liability", "equity", "revenue", "expense"], t.typeRequired),
    /** "" is a top-level account. */
    parentId: z.string(),
    isPostable: z.boolean(),
  });
}
export type AccountValues = z.infer<ReturnType<typeof createAccountSchema>>;

export const emptyAccount = {
  code: "",
  name: "",
  description: "",
  type: undefined,
  parentId: "",
  isPostable: true,
} as unknown as AccountValues;

export function accountToValues(account: Account): AccountValues {
  return {
    code: account.code,
    name: account.name,
    description: account.description ?? "",
    type: account.type,
    parentId: account.parentId ?? "",
    isPostable: account.isPostable,
  };
}

export function accountToBody(v: AccountValues): AccountInput {
  return {
    code: v.code,
    name: v.name,
    type: v.type,
    description: v.description || null,
    parentId: v.parentId || null,
    isPostable: v.isPostable,
  };
}

/** Only what the user changed (`dirty` is react-hook-form's `dirtyFields`). The code and type never change. */
export function accountToUpdate(
  v: AccountValues,
  dirty: Partial<Record<keyof AccountValues, unknown>>,
): AccountUpdate {
  return {
    ...(dirty.name ? { name: v.name } : {}),
    ...(dirty.description ? { description: v.description || null } : {}),
    ...(dirty.parentId ? { parentId: v.parentId || null } : {}),
    ...(dirty.isPostable ? { isPostable: v.isPostable } : {}),
  };
}
