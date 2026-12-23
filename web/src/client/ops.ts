/** The engine's requests and replies, as the figures see them. Amounts are decimal strings. */
export interface Slate {
  profit: string;
  hours: [fine: string, coarse: string, idle: string];
  produced: string[];
  sold: string[];
  overflow: string[];
  hour: [gain: string, loss: string];
  ton: string[];
  demand: string[];
  gap: string;
}
export interface Shot {
  limit: string;
  worst: string;
  share: string;
  window: [string, string];
  refusal: null | { code: string; exit: number };
}
export interface Pile {
  dry: string;
  ship_sd: string;
  change: string;
  sd: string;
  p: string;
  agrees: boolean;
  power: string;
  detectable: string;
}
export interface Blend {
  fines: string;
  qualifies: boolean;
  sellable: string;
  average: null | { code: string; exit: number; why: string };
}
export interface Reach {
  sources: { cents: number[]; cycle_h: string }[];
}
export interface Side {
  asp: string;
  revenue: string;
  contribution: string;
}
export interface Mix {
  before: Side;
  after: Side;
  change: string;
  like_for_like: string | null;
}
export interface Evidence {
  buy: boolean;
  without: { action: string; regret: string };
  with: { pass: string; fail: string; regret: string };
  value: string;
  ceiling: string;
  policies: number;
  authority: boolean;
  curve: string[];
}
export interface Probe {
  id: string;
  class: string;
  cheat: string;
  response: string;
  disabled: boolean;
  escaped: boolean;
  honest: string | null;
  scored: string | null;
  refusal: null | { code: string; why: string };
}
export interface Truck {
  /** Pounds: all of it, the load, and the load on each axle. */
  gross: number;
  payload: number;
  carried: number;
  axles: number[];
  legal: boolean;
  why: string | null;
  rule: string;
  /** Why one more pound is refused. */
  next: string | null;
  groups: { from: number; to: number; load: number; limit: number; span: string }[];
  limited_by: "weight" | "cube" | "tied";
  wet: string;
  dry: string;
  water: string;
  loads: number;
}
export interface Filing {
  fits: boolean;
  /** Tons, in millions, that every figure agrees on. */
  joint: [string, string] | null;
  width_tons: string;
  bands: [string, string][];
  /** For each rate, whether it fits with its last digit moved by -3 to +3. */
  near: boolean[][];
  culprits: number[];
  example: { tons: string; rates: string[] } | null;
}
export interface Road {
  tons: string;
  loads: number;
  haul: string;
  mile: string;
  states: { gate: string; stone: string; delivered: string; reach: string }[];
}
export interface Entry {
  outcome: "booked" | "refused" | "same";
  refusal: null | { code: string; exit: number };
  seal: string;
  free: string;
  reserved: string;
  physical: string;
}
export interface Ledger {
  log: Entry[];
  seals: string[];
  checker: { ok: true; free: string; reserved: string; physical: string } | { ok: false; code: string; exit: number; why: string };
  bytes: number;
}
/** A sealed forecast of a published number, held against its seal and scored for one outcome. Whole numbers, as committed. */
export interface Forecast {
  seal: string;
  /** Twenty values of equal chance, from low to high. */
  stones: string[];
  baseline: string;
  penalty: string;
  baseline_penalty: string;
  /** Which penalty is lower: 1 the forecast's, -1 the baseline's, 0 neither. */
  lead: -1 | 0 | 1;
}
export interface Check {
  id: string;
  title: string;
  ok: boolean;
  /** A digest of the result, or what went wrong. */
  seal: string;
}
export interface Ops {
  truck: Truck;
  filing: Filing;
  road: Road;
  ledger: Ledger;
  forecast: Forecast;
  bench: { cases: Check[]; faults: Check[] };
  slate: Slate;
  plan: { profit: string; produced: string[]; overflow: string[] };
  bottleneck: { gain_tph: string; gain: string; naive: string };
  shot: Shot;
  pile: Pile;
  blend: Blend;
  reach: Reach;
  mix: Mix;
  evidence: Evidence;
  exploits: { probes: Probe[] };
  clean: { bound: string };
  desk: { admitted: true; binding: string };
  rail: { values: string[] };
  ticket: { dry: string; water: string; dry_tonnes: string };
}
export type Op = keyof Ops;
export interface Refusal {
  code: string;
  exit: number;
  why: string;
}
export type Reply<K extends Op> =
  | { ok: true; synthetic: boolean; data: Ops[K]; ms?: number }
  | { ok: false; refusal?: Refusal; error?: string; ms?: number };
