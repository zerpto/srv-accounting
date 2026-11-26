import { useCallback } from "react";
import { useHost } from "../host";
import { isZero } from "./decimal";

/** `Intl` formats a decimal string exactly; TypeScript's types only know numbers. */
const exact = (value: string) => value as unknown as number;

/** An amount for display, e.g. "Rp 1.500.000,50". Whole amounts drop the decimals. */
export function useFormatAmount() {
  const { locale } = useHost();
  return useCallback(
    (amount: string, currency: string) => {
      const whole = !amount.includes(".") || /\.0*$/.test(amount);
      try {
        return new Intl.NumberFormat(locale, {
          style: "currency",
          currency,
          minimumFractionDigits: whole ? 0 : 2,
          maximumFractionDigits: 4,
        }).format(exact(amount));
      } catch {
        // An unknown currency code: show the number and the code.
        return `${amount} ${currency}`;
      }
    },
    [locale],
  );
}

/** A plain number in the user's format (list cells where the currency is in a column header). */
export function useFormatNumber() {
  const { locale } = useHost();
  return useCallback(
    (value: string) =>
      isZero(value)
        ? "—"
        : new Intl.NumberFormat(locale, { maximumFractionDigits: 4 }).format(exact(value)),
    [locale],
  );
}

/** A date the SDK parsed from `YYYY-MM-DD` (local midnight), in the user's format. */
export function useFormatDate() {
  const { locale } = useHost();
  return useCallback(
    (date: Date) => new Intl.DateTimeFormat(locale, { dateStyle: "medium" }).format(date),
    [locale],
  );
}

/** A timestamp in the user's format. */
export function useFormatDateTime() {
  const { locale } = useHost();
  return useCallback(
    (date: Date) =>
      new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(date),
    [locale],
  );
}

/** Today as `YYYY-MM-DD` in the user's zone, for a date field's default. */
export function today() {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

export function accountLabel(account: { code: string; name: string }) {
  return `${account.code} · ${account.name}`;
}
