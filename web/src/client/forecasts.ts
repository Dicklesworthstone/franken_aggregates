/** The fourteen forecasts the project has sealed, as the page names, asks for and describes them. */
import type { Forecast, Refusal } from "./ops";

/** The four files of one commitment, byte for byte as text. */
export interface Sealed {
  commitment: string;
  distribution: string;
  baseline: string;
  inputs: string;
}
export type Tape = Record<string, Sealed>;

/** The rows of times to pick from. A subject uses one of them. */
export const WHEN = {
  quarter: [["2026q4", "Q4 2026"], ["2027q1", "Q1 2027"]],
  month: [["2026-12", "December"], ["2027-01", "January"], ["2027-02", "February"], ["2027-03", "March"]],
  once: [["2027q1", "Q1 2027"]],
} satisfies Record<string, [time: string, name: string][]>;
export type When = keyof typeof WHEN;

export interface Subject {
  /** On its button. */
  name: string;
  id: (time: string) => string;
  when: When;
  /** In a sentence, between "If" and "comes out at", with the name of the time. */
  says: (time: string) => string;
  axis: string;
  unit: string;
  /** The committed values are whole numbers, `per` of them to the unit shown. The slider moves by `step` of them. */
  per: number;
  digits: number;
  step: number;
  rule: string;
}
const nameOf = (s: Subject, time: string) => WHEN[s.when].find(([t]) => t === time)![1]!;
const tons = (name: string, series: string, what: string, where: string, digits: number): Subject => ({
  name,
  id: (time) => `rl-agg-02.${series}.${time}`,
  when: "quarter",
  says: (time) => `${where} ${what.toLowerCase()} for ${time}`,
  axis: `${what} sold or used, million t`,
  unit: "million t",
  per: 1000,
  digits,
  step: digits ? 100 : 1000,
  rule: "Same as last year",
});
export const SUBJECTS: Record<string, Subject> = {
  stone: tons("Stone, U.S.", "stone.us", "Crushed stone", "U.S.", 0),
  stone_tx: tons("Stone, Texas", "stone.tx", "Crushed stone", "Texas", 1),
  sand: tons("Sand, U.S.", "sand-gravel.us", "Sand and gravel", "U.S.", 0),
  sand_tx: tons("Sand, Texas", "sand-gravel.tx", "Sand and gravel", "Texas", 1),
  price: {
    name: "Price index",
    id: (time) => `rl-agg-03.wpu1321.${time}`,
    when: "month",
    says: (time) => `${time}’s index`,
    axis: "Price index for sand, gravel and stone",
    unit: "points",
    per: 1000,
    digits: 1,
    step: 100,
    rule: "Same change as last year",
  },
  vulcan: {
    name: "Vulcan’s tons",
    id: (time) => `rl-agg-01.vmc.shipments.${time}`,
    when: "once",
    says: (time) => `Vulcan’s tonnage for ${time}`,
    axis: "Shipped by Vulcan, million short tons",
    unit: "million tons",
    per: 10,
    digits: 1,
    step: 1,
    rule: "Same as last year",
  },
  hours: {
    name: "Hours worked",
    id: (time) => `rl-agg-05.msha.hours.${time}`,
    when: "once",
    says: (time) => `the time worked at stone quarries in ${time}`,
    axis: "Hours at U.S. stone quarries, million",
    unit: "million hours",
    per: 1_000_000,
    digits: 1,
    step: 100_000,
    rule: "Same as last year",
  },
};
export const FIRST = { subject: "stone", time: "2026q4" };

const plain = (v: number, digits: number) => v.toLocaleString("en-US", { minimumFractionDigits: digits, maximumFractionDigits: digits });
export const shown = (s: Subject, scaled: number) => plain(scaled / s.per, s.digits);
/** A penalty is much smaller than the value it is a penalty for, so it keeps one digit more where the values have one. */
export const penalty = (s: Subject, scaled: string) => plain(Number(scaled) / s.per, Math.min(s.digits + 1, Math.log10(s.per)));

/** The outcomes the slider offers: all the stones and the rule of thumb with room beside them, opening at the middle stone. */
export function span(s: Subject, f: Forecast) {
  const all = [...f.stones, f.baseline].map(Number);
  const [lo, hi] = [Math.min(...all), Math.max(...all)];
  const room = Math.max(2 * s.step, (hi - lo) * 0.2);
  const snap = (v: number) => Math.round(v / s.step) * s.step;
  return { lo: snap(lo - room), hi: snap(hi + room), start: snap(Number(f.stones[10])) };
}

/** The request the engine answers. `forge` moves the last digit of one value, as someone might after the fact. */
export function sealedRequest(f: Sealed, outcome: number, forge = false) {
  if (!forge) return { ...f, outcome };
  const values = [...f.distribution.matchAll(/"value_scaled":"(\d+)(\d)"/g)];
  const one = values[values.length >> 1]!;
  const at = one.index + one[0].length - 2;
  return { ...f, distribution: f.distribution.slice(0, at) + ((Number(one[2]) + 1) % 10) + f.distribution.slice(at + 1), outcome };
}

export const headline = (s: Subject, time: string, outcome: number, lead: number) =>
  `If ${s.says(nameOf(s, time))} comes out at ${shown(s, outcome)}${s.unit === "points" ? "" : ` ${s.unit}`}, *${lead > 0 ? "the forecast wins" : lead < 0 ? "last year’s pattern wins" : "it’s a tie"}*`;

export const sealVerdict = (reply: Forecast | Refusal): ["yes" | "no", string, string] =>
  "seal" in reply
    ? ["yes", "Sealed and unchanged", `All three files match the fingerprints sealed with them. The seal is ${reply.seal.slice(0, 16)}…`]
    : ["no", "Refused: the forecast was changed", `One digit is different, so the file no longer matches its fingerprint. ${reply.code}, exit ${reply.exit}.`];
