/**
 * Money stays a decimal string: it is reshaped and added as scaled integers (`bigint`), never as
 * floats.
 */

/** Decimals kept when adding amounts. Input with more is refused by `isAmount`. */
const SCALE = 4;
const FACTOR = 10n ** BigInt(SCALE);

/** Trims, and reads a decimal comma as a point. */
export const normalizeDecimal = (value: string) => value.trim().replace(",", ".");

/** A non-negative amount with at most four decimals, e.g. "1500", "1500.5", "0,25". */
export function isAmount(value: string) {
  return new RegExp(`^\\d+(\\.\\d{1,${SCALE}})?$`).test(normalizeDecimal(value));
}

/**
 * The amount as a scaled integer; blank is zero. Call it on values `isAmount` accepted, or on the
 * API's own decimals, which may be negative (an overdrawn balance).
 */
export function toUnits(value: string): bigint {
  const text = normalizeDecimal(value);
  if (!text) return 0n;
  const negative = text.startsWith("-");
  const [whole = "0", fraction = ""] = (negative ? text.slice(1) : text).split(".");
  const units = BigInt(whole) * FACTOR + BigInt(fraction.padEnd(SCALE, "0"));
  return negative ? -units : units;
}

/** A scaled integer as the API takes it: at least two decimals, "1500" is "1500.00". */
export function fromUnits(units: bigint): string {
  const negative = units < 0n;
  const abs = negative ? -units : units;
  const whole = abs / FACTOR;
  const fraction = (abs % FACTOR).toString().padStart(SCALE, "0").replace(/0+$/, "");
  return `${negative ? "-" : ""}${whole}.${fraction.padEnd(2, "0")}`;
}

/** A money amount as the API takes it, with at least two decimals: "1500" is "1500.00". */
export function toApiAmount(value: string) {
  return fromUnits(toUnits(value));
}

/** Whether a decimal string from the API is zero ("0", "0.00"). */
export function isZero(value: string) {
  return /^-?0*(\.0*)?$/.test(value.trim());
}
