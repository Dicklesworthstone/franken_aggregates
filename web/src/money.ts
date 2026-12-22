/** Dollars the way the page sets them; the engine's amounts arrive as decimal strings. */
export function usd(v: string | number, digits = 0, sign = false) {
  const n = Number(v);
  const s = Math.abs(n).toLocaleString("en-US", { minimumFractionDigits: digits, maximumFractionDigits: digits });
  return `${n < 0 ? "−" : sign && n > 0 ? "+" : ""}$${s}`;
}
/** $1.81B, $4.61M and $36k, for places too narrow for every digit. */
export function short(v: string | number, sign = false) {
  const n = Number(v);
  const a = Math.abs(n);
  const s = a >= 999_500_000 ? `$${(a / 1e9).toFixed(2)}B` : a >= 999_500 ? `$${(a / 1e6).toFixed(2)}M` : a >= 1000 ? `$${Math.round(a / 1000)}k` : `$${Math.round(a)}`;
  return `${n < 0 ? "−" : sign && n > 0 ? "+" : ""}${s}`;
}
/** Keeps a number and its unit on one line. */
export const tidy = (s: string) => s.replace(/(\d)-(ton)/g, "$1\u2011$2").replace(/(\d) (lb|ms|t|ft|tons|billion|million)\b/g, "$1\u00a0$2");
export const grouped = (v: string | number) => Number(v).toLocaleString("en-US").replace("-", "−");
