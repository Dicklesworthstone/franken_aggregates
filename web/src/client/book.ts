/** The ledger's pages, shared by the build and the figure. */
import { grouped } from "../money";
import type { Sale } from "./open";
import type { Ledger } from "./ops";

const WORDS = { booked: "Booked", refused: "Refused", same: "Already booked" } as const;
/** What someone changed by hand: which page, to what, and how far they went to hide it. */
export interface Forgery {
  page: number;
  to: number;
  effort: 0 | 1 | 2 | 3;
}
/** A picture of a seal, so that a new one is plain to see: five by five, mirrored, coloured from the digest. */
function sealArt(seal: string) {
  const at = (i: number) => Number.parseInt(seal[i]!, 16);
  const hue = Math.round((Number.parseInt(seal.slice(0, 3), 16) / 4096) * 360);
  let d = "";
  for (let y = 0; y < 5; y++) for (let x = 0; x < 3; x++) if (at(3 + y * 3 + x) % 2) for (const c of x === 2 ? [2] : [x, 4 - x]) d += `M${c} ${y}h1v1h-1z`;
  return `<svg class="seal" viewBox="0 0 5 5" shape-rendering="crispEdges" aria-hidden="true"><path d="${d || "M0 0h5v5h-5z"}" fill="hsl(${hue} 85% 68%)"/></svg>`;
}
export function told(events: Sale[], i: number): { what: string; tons: number } {
  const e = events[i]!;
  if (e.kind === "again") {
    const of = told(events, e.of);
    return { what: `${of.what}, clicked twice`, tons: of.tons };
  }
  return { what: e.kind === "promise" ? `Order ${e.order} wants` : `Truck for order ${e.order}`, tons: e.tons };
}
export function pages(events: Sale[], l: Ledger, f: Forgery) {
  return l.log
    .map((entry, i) => {
      const { what, tons } = told(events, i);
      const touched = f.effort > 0 && i === f.page;
      const resealed = l.seals[i] !== entry.seal;
      return `<li class="page ${entry.outcome}${touched ? " touched" : ""}${resealed ? " resealed" : ""}"><button type="button" data-page="${i}"${events[i]!.kind === "again" ? " disabled" : ""} aria-pressed="${touched}" aria-label="Page ${i + 1}. ${what} ${grouped(tons)} tons. ${WORDS[entry.outcome]}."><small>Page ${i + 1}</small><span>${what}</span><b>${touched ? `<s>${grouped(tons)}</s>${grouped(f.to)}` : grouped(tons)}<em>tons</em></b><i>${WORDS[entry.outcome]}${entry.refusal ? `<code>${entry.refusal.code.replace("FQUARRY-", "")}</code>` : ""}</i></button><p>${sealArt(l.seals[i]!)}<code>${l.seals[i]!.slice(0, 6)}</code></p></li>`;
    })
    .join("");
}
export function bookVerdict(l: Ledger, f: Forgery): [kind: "yes" | "no", head: string, why: string] {
  const c = l.checker;
  if (c.ok) return ["yes", "The recount agrees", `Working only from these pages, the second program finds ${grouped(c.reserved)} tons promised, ${grouped(c.free)} free to sell and ${grouped(c.physical)} on the ground.`];
  const how = ["", "The page no longer matches its own seal.", "The page has a fresh seal, but the next page still quotes the old one.", "Every page was sealed again, and the last seal isn’t the one the yard handed over."][f.effort]!;
  return ["no", `Caught: ${c.code}`, how];
}
/** The stone in the yard after the last page: promised, free, and gone out on trucks. */
export function stock(l: Ledger, opening: number) {
  const last = l.log.at(-1)!;
  const w = (v: number) => `${((v / opening) * 100).toFixed(2)}%`;
  const [free, reserved, physical] = [Number(last.free), Number(last.reserved), Number(last.physical)];
  const out = opening - physical;
  return `<p class="stock-line" aria-hidden="true"><i style="width:${w(reserved)};--k:var(--c)"></i><i style="width:${w(free)};--k:rgb(255 244 214 / .26)"></i><i style="width:${w(out)};--k:var(--p2)"></i></p><ul><li style="--k:var(--c)"><b>${grouped(reserved)}</b> promised</li><li style="--k:rgb(255 244 214 / .36)"><b>${grouped(free)}</b> free to sell</li><li style="--k:var(--p2)"><b>${grouped(out)}</b> gone by truck</li></ul>`;
}
