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
export interface Ops {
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
  | { ok: true; synthetic: true; data: Ops[K]; ms?: number }
  | { ok: false; refusal?: Refusal; error?: string; ms?: number };
