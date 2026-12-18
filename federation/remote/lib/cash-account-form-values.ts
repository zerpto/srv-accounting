import type { CashAccount, CashAccountInput, CashAccountUpdate } from "@zerpto/sdk";
import { z } from "zod";
import type { ActionError } from "../api/result";
import type { Messages } from "../messages";

export const CASH_KINDS = ["bank", "e_wallet", "cash"] as const;
export type CashKind = (typeof CASH_KINDS)[number];

/** The service's limit on a bank name and an account number. */
export const TEXT_MAX_LENGTH = 64;

const text = z.string().trim();

/**
 * `linked` names the cash account that already follows a ledger account: each may be followed by
 * one only. Empty when editing, where the ledger account is fixed.
 */
export function createCashAccountSchema(t: Messages, linked: ReadonlyMap<string, string>) {
  return z
    .object({
      kind: z.enum(CASH_KINDS),
      name: text.min(1, t.validation.nameRequired),
      bankName: text.max(TEXT_MAX_LENGTH, t.validation.textTooLong(TEXT_MAX_LENGTH)),
      accountNumber: text.max(TEXT_MAX_LENGTH, t.validation.textTooLong(TEXT_MAX_LENGTH)),
      glAccountId: z.string().min(1, t.validation.accountRequired),
    })
    .superRefine((value, ctx) => {
      const issue = (path: keyof CashAccountValues, message: string) =>
        ctx.addIssue({ code: "custom", path: [path], message });
      if (value.kind === "bank") {
        if (!value.bankName) issue("bankName", t.validation.bankNameRequired);
        if (!value.accountNumber) issue("accountNumber", t.validation.accountNumberRequired);
      }
      const other = linked.get(value.glAccountId);
      if (other) issue("glAccountId", t.cash.ledgerLinkedTo(other));
    });
}
export type CashAccountValues = z.infer<ReturnType<typeof createCashAccountSchema>>;

export const emptyCashAccount: CashAccountValues = {
  kind: "bank",
  name: "",
  bankName: "",
  accountNumber: "",
  glAccountId: "",
};

export function cashAccountToValues(account: CashAccount): CashAccountValues {
  return {
    kind: account.kind,
    name: account.name,
    bankName: account.bankName ?? "",
    accountNumber: account.accountNumber ?? "",
    glAccountId: account.glAccountId,
  };
}

/** No currency: the service gives the account the tenant's base currency. */
export function cashAccountToBody(v: CashAccountValues): CashAccountInput {
  return {
    kind: v.kind,
    name: v.name,
    glAccountId: v.glAccountId,
    ...(v.kind === "bank" ? { bankName: v.bankName, accountNumber: v.accountNumber } : {}),
  };
}

/** Only what the user changed (`dirty` is react-hook-form's `dirtyFields`). */
export function cashAccountToUpdate(
  v: CashAccountValues,
  dirty: Partial<Record<keyof CashAccountValues, unknown>>,
): CashAccountUpdate {
  return {
    ...(dirty.name ? { name: v.name } : {}),
    ...(v.kind === "bank" && dirty.bankName ? { bankName: v.bankName } : {}),
    ...(v.kind === "bank" && dirty.accountNumber ? { accountNumber: v.accountNumber } : {}),
  };
}

/**
 * Which refusal of `POST /v1/cash/accounts` this is, by the field it is about. The API sends no
 * error code, so this goes by the status and, for the 422s, the service's message. Anything not
 * recognised returns `null` and the API's own message is shown.
 */
export function cashAccountRefusal(
  error: ActionError,
): { field: "glAccountId" | null; reason: keyof Messages["cash"]["refusals"] } | null {
  // gl_account_already_linked, the only conflict of this call.
  if (error.status === 409) return { field: "glAccountId", reason: "linked" };
  if (error.status !== 422) return null;
  const message = [error.message, ...(error.details ?? []).map((detail) => detail.message)].join(
    " ",
  );
  // account_not_asset
  if (/asset account/i.test(message)) return { field: "glAccountId", reason: "notAsset" };
  // unknown_account
  if (/accepts postings/i.test(message)) return { field: "glAccountId", reason: "unknownAccount" };
  // currency_mismatch
  if (/base currency/i.test(message)) return { field: null, reason: "currency" };
  // bank_fields_required
  if (/required for `kind: bank`/i.test(message)) return { field: null, reason: "bankFields" };
  return null;
}
