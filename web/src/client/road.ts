/** What a mile of road costs, in words, shared by the build and the figure. */
import { grouped, usd } from "../money";
import type { Road } from "./ops";

/** The states with a published price, in the order the engine is asked about them. */
export interface Priced {
  code: string;
  name: string;
  /** Dollars a metric ton at the plant, and millions of metric tons sold. */
  per_tonne: number;
  mt: number;
}
export function roadReads(r: Road, i: number, miles: number) {
  const s = r.states[i]!;
  const haul = Number(s.delivered) - Number(s.stone);
  return {
    total: [usd(s.delivered), `delivered, for ${miles === 1 ? "one lane-mile" : `${miles} lane-miles`} of base`],
    stone: [usd(s.stone), `at ${usd(s.gate, 2)} a ton`],
    haul: [usd(haul), `${grouped(r.loads)} loads, ${usd(r.haul, 2)} a ton`],
    reach: [`${Math.round(Number(s.reach))} miles`, "out, the truck has cost as much as the stone"],
  } satisfies Record<string, [string, string]>;
}
/** Every state in order of price, as a strip of thin bars. */
export function ladder(states: Priced[], r: Road, picked: string) {
  const most = Math.max(...r.states.map((s) => Number(s.gate)));
  return states
    .map((s, i) => ({ s, gate: Number(r.states[i]!.gate) }))
    .sort((a, b) => a.gate - b.gate)
    .map(({ s, gate }) => `<button type="button" tabindex="-1" data-state="${s.code}" aria-pressed="${s.code === picked}" style="--h:${((gate / most) * 100).toFixed(1)}%;--t:${heatOf(s.per_tonne).toFixed(3)}" title="${s.name}, ${usd(gate, 2)}"></button>`)
    .join("");
}
/** Where a price falls between the cheapest and the dearest, stretched so that the middle of the pack spreads out. */
export const heatOf = (per_tonne: number) => Math.min(1, Math.max(0, (per_tonne - 7) / 27));
