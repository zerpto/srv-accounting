import type { JournalEntryInput } from "@zerpto/sdk";
import { z } from "zod";
import { dayFromString } from "../api/journal";
import type { Messages } from "../messages";
import { isAmount, toApiAmount, toUnits } from "./decimal";
import { today } from "./format";

const text = z.string().trim();
const amount = z.string().refine((value) => value.trim() === "" || isAmount(value));

/** Debits and credits as typed: blank, or a decimal. Exactly one side of a line is above zero. */
export function createJournalEntrySchema(t: Messages["validation"]) {
  return z
    .object({
      date: z.string().min(1, t.dateRequired),
      description: text.min(1, t.descriptionRequired),
      lines: z.array(
        z.object({
          accountId: z.string().min(1, t.accountRequired),
          description: text,
          debit: amount,
          credit: amount,
        }),
      ),
    })
    .superRefine((entry, ctx) => {
      if (entry.lines.length < 2) {
        ctx.addIssue({ code: "custom", path: ["lines"], message: t.minLines });
      }
      let debit = 0n;
      let credit = 0n;
      entry.lines.forEach((line, index) => {
        const bad = (field: "debit" | "credit") =>
          ctx.addIssue({
            code: "custom",
            path: ["lines", index, field],
            message: t.amountInvalid,
          });
        if (!amount.safeParse(line.debit).success) return bad("debit");
        if (!amount.safeParse(line.credit).success) return bad("credit");
        const d = toUnits(line.debit);
        const c = toUnits(line.credit);
        if (d > 0n === c > 0n) {
          ctx.addIssue({ code: "custom", path: ["lines", index, "debit"], message: t.lineOneSide });
        }
        debit += d;
        credit += c;
      });
      if (debit !== credit) {
        ctx.addIssue({ code: "custom", path: ["lines"], message: t.unbalanced });
      } else if (debit === 0n) {
        ctx.addIssue({ code: "custom", path: ["lines"], message: t.zeroTotal });
      }
    });
}
export type JournalEntryValues = z.infer<ReturnType<typeof createJournalEntrySchema>>;

const emptyLine = { accountId: "", description: "", debit: "", credit: "" };

export function emptyJournalEntry(): JournalEntryValues {
  return {
    date: today(),
    description: "",
    lines: [{ ...emptyLine }, { ...emptyLine }],
  };
}

export function newJournalLine() {
  return { ...emptyLine };
}

/** `currency` is the tenant's base currency, which the form shows read-only. */
export function journalEntryToBody(v: JournalEntryValues, currency: string): JournalEntryInput {
  return {
    date: dayFromString(v.date),
    description: v.description,
    currency,
    lines: v.lines.map((line) => ({
      accountId: line.accountId,
      description: line.description || null,
      debit: toApiAmount(line.debit),
      credit: toApiAmount(line.credit),
    })),
  };
}

/** The running totals under the lines. Lines with an invalid amount count as zero. */
export function journalTotals(lines: readonly { debit: string; credit: string }[]) {
  const sum = (field: "debit" | "credit") =>
    lines.reduce((total, line) => total + (isAmount(line[field]) ? toUnits(line[field]) : 0n), 0n);
  const debit = sum("debit");
  const credit = sum("credit");
  return { debit, credit, difference: debit - credit };
}
