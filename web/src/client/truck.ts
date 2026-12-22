/** Words and bars for the truck, shared by the build and the figure. */
import { grouped } from "../money";
import type { Truck } from "./ops";

const tons = (v: string) => Number(v).toFixed(2);
/** Neighbouring axles, the way a scale house would name them. */
const named = (from: number, to: number) => (to - from === 1 ? `Axles ${from + 1} and ${to + 1}` : `Axles ${from + 1} to ${to + 1}`);
type Group = Truck["groups"][number];
const tightest = (t: Truck): Group => t.groups.reduce((a, b) => (b.load / b.limit > a.load / a.limit + 1e-9 ? b : a));

export const groupBars = (t: Truck, most = 5) =>
  [...t.groups]
    .sort((a, b) => b.load / b.limit - a.load / a.limit)
    .slice(0, most)
    .map((g) => {
      const share = g.load / g.limit;
      return `<li class="${share > 1 ? "over" : share > 0.985 ? "tight" : ""}"><span>${named(g.from, g.to)}<small>${Number(g.span)} ft</small></span><i><s style="width:${Math.min(100, share * 100).toFixed(1)}%"></s></i><b>${grouped(g.load)}<small>of ${grouped(g.limit)}</small></b></li>`;
    })
    .join("");

export function truckVerdict(t: Truck): [kind: "yes" | "no", head: string, why: string] {
  const g = tightest(t);
  if (!t.legal) return ["no", "Refused", `${named(g.from, g.to)} stand ${Number(g.span)} ft apart and carry ${grouped(g.load)} lb. The limit for that group is ${grouped(g.limit)}.`];
  const room = g.limit - g.load;
  return ["yes", "Legal, to the pound", room ? `The tightest group, ${named(g.from, g.to).toLowerCase()}, has ${grouped(room)} lb to spare.` : `${named(g.from, g.to)} are exactly at their limit of ${grouped(g.limit)} lb.`];
}
export const truckReads = (t: Truck) => ({
  load: [`${tons(t.wet)} tons`, `${tons(t.dry)} of stone, ${tons(t.water)} of water`],
  gross: [`${grouped(t.gross)} lb`, "truck and load together"],
  trips: [String(t.loads), "for one lane-mile of road base"],
}) satisfies Record<string, [string, string]>;
