/** The demo that opens the row: every quarry and pit since 2000, and what stone costs at a job among them. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { answer } from "./answers";
import { CITIES, cityName, KINDS, NEAR, nearby, type Gates, offerRows, offers, type Quarries, quarryVerdict, reachRequest, START, WINDING, yearBars, yearReads } from "./client/quarries";
import { countyLines, MILES, SHAPES } from "./geography";
import { escape } from "./layout";
import { copy, grouped, icon, key, range, read, seg, usd, verdict } from "./parts";

const text = readFileSync(join(import.meta.dir, "../data/quarries.json"), "utf8");
export const quarries = JSON.parse(text) as Quarries;
const lines = JSON.stringify(countyLines());
const named = (name: string, data: string) => `/assets/${name}-${Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10)}.json`;
/** What the map fetches when it's near the screen. The build writes both. */
export const files: [path: string, data: string][] = [
  [named("quarries", text), text],
  [named("counties", lines), lines],
];

const q = quarries;
const open = q.flags.filter((f) => f & 1).length;
const [first, last] = q.years;
const total = (y: number) => q.hours.c[y]! + q.hours.s[y]! + q.hours.d[y]!;
const low = q.hours.c.map((_, y) => total(y)).reduce((at, v, y, all) => (v < all[at]! ? y : at), 0);
const peak = q.hours.c.map((_, y) => total(y)).slice(0, low).reduce((at, v, y, all) => (v > all[at]! ? y : at), 0);
/** What the record says about the crash of 2008, in one line. */
export const slump = { from: first + peak, to: first + low, fall: Math.round((1 - total(low) / total(peak)) * 100), now: Math.round((total(last - first) / total(peak)) * 100) };

const MSHA = "https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp";
const USGS = "https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information";
export { MSHA };

/** The section's words, and the answer it opens with. `gates` has each state's price in dollars a short ton. */
export async function quarryDemo(gates: Gates, head: (d: { id: string; label: string; title: string; lede: string }, tags: string) => string, chips: (links: [string, string][], ms: number) => string, usgs = USGS) {
  const [, , lon, lat] = CITIES.find((c) => cityName(c) === START)!;
  const { close, ...request } = reachRequest(q, [lon, lat], gates);
  const list = offers(q, { close, ...request }, await answer("reach", request), gates);
  const best = list[0]!;
  const near = nearby(q, [lon, lat]);
  const Q = {
    id: "quarries",
    label: "Federal mine records",
    title: "Which quarries can *reach your job*?",
    lede: `Every column is a real quarry or gravel pit, as tall as the hours worked there. Pick a city or tap the map, and the project’s Rust prices a ton of stone from each quarry nearby.`,
  };
  const { missing, as_of } = q;
  const drawn = q.id.length;
  const share = Math.round((q.worked.reduce((sum, w, i) => sum + (w[last - q.from[i]!] ?? 0) * 100, 0) / total(last - first)) * 100);
  const everywhere = drawn + missing.none + missing.shared + missing.astray;
  const day = new Date(`${as_of}T12:00:00Z`).toLocaleDateString("en-US", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  return {
    ...Q,
    colour: "#ffb35c",
    icon: "pin" as const,
    blurb: `${grouped(open)} open quarries and gravel pits on one map, from federal mine records. Put a job anywhere in the country and see which quarries can land a ton there, and for how much.`,
    value: `${grouped(open)} sites`,
    note: "open today, each one on the map",
    body: `<div class="demo-scene" data-scene><canvas aria-hidden="true"></canvas><div class="spot" data-spot hidden></div></div>
<div class="wrap demo-over">${head(Q, `${chips([["MSHA mine records", MSHA], ["USGS prices by state", usgs]], 1)}<div class="map-do"><button type="button" class="btn sm" data-near aria-pressed="false">${icon("pin")}<span>Go to the job</span></button><p class="op-key">${key(Object.values(KINDS))}<small><b data-open>${grouped(open)}</b> open today</small></p></div>`)}</div>
<div class="wrap"><div class="console three"><div><label class="pick"><span class="micro">Where’s the job?</span><select aria-label="City">${CITIES.map((c) => `<option${cityName(c) === START ? " selected" : ""}>${escape(cityName(c))}</option>`).join("")}</select></label>
<button type="button" class="btn sm" data-here>${icon("person")}<span>Use my location</span></button>
<div class="reads">${read("land", "Best delivered price", usd(best.cents / 100, 2), `a ton at the job, ${usd(best.gate!, 2)} of it at the gate`, "good")}${read("near", "Nearby", grouped(near), `stone quarries within ${NEAR} miles`)}</div>${verdict(...quarryVerdict(q, list))}</div>
<div><p class="micro">Who can land a ton for the least</p><ol class="offers-map" data-offers>${offerRows(q, list)}</ol></div>
<div><p class="micro">Every year since ${first}</p>${read("year", "Hours worked", ...yearReads(q, last))}
<div class="years" data-years aria-hidden="true">${yearBars(q, last)}</div>${range("year", "Year", first, last, 1, last, String(last))}
${seg("kind", "What’s dug", [["", "All"], ["c", "Stone"], ["s", "Sand"], ["d", "Cut stone"]], "")}
<button type="button" class="btn sm" data-play aria-pressed="false">${icon("right")}<span>Play the years</span></button></div></div>
<details class="how map-how"><summary>Where the numbers come from</summary><div><p>${copy(`Positions, hours and status are the Mine Safety and Health Administration’s, as published on ${day}. ${grouped(everywhere)} sites in the fifty states have worked since ${first}, and the map draws the ${grouped(drawn)} whose published position falls inside their own county or within five miles of it. Those ${grouped(drawn)} did ${share}% of the work in ${last}. The bars count them all. From ${slump.from} to ${slump.to} the hours fell ${slump.fall}%, and in ${last} they stood at ${slump.now}% of that peak.`)}</p><p>${copy(`Each quarry is priced at its state’s 2025 average for crushed stone. Trucks carry 25 tons at 40 miles an hour, with 24 minutes to load and tip, for $90.89 an hour. Roads are taken as ${WINDING} times the straight line. Plants that move between jobs are drawn but not priced. Names are shown only for larger company sites.`)}</p></div></details></div>
<script type="application/json" data-prices>${JSON.stringify({ gates, file: files[0]![0], counties: files[1]![0], miles: MILES })}</script>
<script type="application/json" data-shapes>${JSON.stringify(SHAPES.map((s) => s.d))}</script>`,
  };
}
