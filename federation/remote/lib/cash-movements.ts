import type { JournalEntry } from "@zerpto/sdk";
import { fromUnits, toUnits } from "./decimal";

/** One journal line of a cash account's ledger account, with the balance after it. */
export type CashMovement = {
  key: string;
  entry: JournalEntry;
  description: string;
  /** Debit: money in. */
  moneyIn: string;
  /** Credit: money out. */
  moneyOut: string;
  balance: string;
};

/**
 * The movements of the ledger account in `entries`, newest first. The running balance is worked
 * out backwards from `currentBalance`, so `entries` must hold everything from their first day up
 * to today. `broughtForward` is the balance before the oldest of them.
 */
export function cashMovements(
  entries: readonly JournalEntry[],
  glAccountId: string,
  currentBalance: string,
) {
  const newestFirst = [...entries].sort(
    (a, b) =>
      b.date.getTime() - a.date.getTime() ||
      (b.createdAt?.getTime() ?? 0) - (a.createdAt?.getTime() ?? 0),
  );
  let balance = toUnits(currentBalance);
  let totalIn = 0n;
  let totalOut = 0n;
  let countIn = 0;
  let countOut = 0;
  const rows: CashMovement[] = [];
  for (const entry of newestFirst) {
    entry.lines.forEach((line, index) => {
      if (line.accountId !== glAccountId) return;
      const moneyIn = toUnits(line.debit);
      const moneyOut = toUnits(line.credit);
      rows.push({
        key: `${entry.id}:${index}`,
        entry,
        description: line.description || entry.description || "",
        moneyIn: line.debit,
        moneyOut: line.credit,
        balance: fromUnits(balance),
      });
      balance -= moneyIn - moneyOut;
      totalIn += moneyIn;
      totalOut += moneyOut;
      if (moneyIn > 0n) countIn += 1;
      if (moneyOut > 0n) countOut += 1;
    });
  }
  return {
    rows,
    totalIn: fromUnits(totalIn),
    totalOut: fromUnits(totalOut),
    countIn,
    countOut,
    broughtForward: fromUnits(balance),
  };
}
