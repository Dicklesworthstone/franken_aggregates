/** The quarries on the map, and which of them can land a ton at a job. Shared by the build and the figure. */
import { grouped, usd } from "../money";
import { STATES } from "../states";
import { apart } from "./albers";
import { OPEN, ROAD } from "./open";
import type { Reach } from "./ops";

export type Kind = "c" | "s" | "d";
/** data/quarries.json, written by engine/quarries.ts from the Mine Safety and Health Administration's files. */
export interface Quarries {
  /** When MSHA last wrote the files, and what they hash to. */
  as_of: string;
  sha256: Record<string, string>;
  /** The first and last whole year. */
  years: [number, number];
  /** Sites worked and hours worked in each year, by kind, wherever they are. */
  sites: Record<Kind, number[]>;
  hours: Record<Kind, number[]>;
  /** Sites that are counted above but can't be drawn: no position, one shared by many, or one in the wrong state. */
  missing: { none: number; shared: number; astray: number };
  /** Everything below has one entry for each site that is drawn. Positions are thousandths of a degree. */
  lon: number[];
  lat: number[];
  kind: string;
  /** What is dug, as a number into `rocks`. */
  rock: number[];
  rocks: string[];
  county: number[];
  counties: string[];
  id: string[];
  /** Bit 1: open today. Bit 2: a plant that moves from job to job. */
  flags: number[];
  /** People at the site, averaged over the last whole year. */
  staff: number[];
  /** The year each site's record starts, then its hours in each year from there, in hundreds. */
  from: number[];
  worked: number[][];
  names: Record<number, string>;
}
/** Only what these need, so that a page can be built from less than the whole file. */
type Placed = Pick<Quarries, "lon" | "lat" | "kind" | "rock" | "rocks" | "county" | "counties" | "flags" | "names">;

export const KINDS: Record<Kind, [name: string, colour: string]> = {
  c: ["Crushed stone", "#ffb35c"],
  s: ["Sand and gravel", "#5fb8f5"],
  d: ["Cut stone", "#c9a6ff"],
};
/** Places to start from: name, state, longitude, latitude. */
export const CITIES: [name: string, state: string, lon: number, lat: number][] = [
  ["Albuquerque", "NM", -106.65, 35.08], ["Anchorage", "AK", -149.89, 61.21], ["Atlanta", "GA", -84.39, 33.75], ["Austin", "TX", -97.74, 30.27],
  ["Billings", "MT", -108.5, 45.78], ["Birmingham", "AL", -86.8, 33.52], ["Boise", "ID", -116.2, 43.62], ["Boston", "MA", -71.1, 42.34],
  ["Charlotte", "NC", -80.84, 35.23], ["Chicago", "IL", -87.68, 41.86], ["Cincinnati", "OH", -84.51, 39.14], ["Cleveland", "OH", -81.69, 41.47],
  ["Columbus", "OH", -83.0, 39.96], ["Dallas", "TX", -96.8, 32.78], ["Denver", "CO", -104.99, 39.74], ["Des Moines", "IA", -93.62, 41.59],
  ["Detroit", "MI", -83.08, 42.36], ["El Paso", "TX", -106.44, 31.79], ["Fargo", "ND", -96.81, 46.87], ["Honolulu", "HI", -157.85, 21.32],
  ["Houston", "TX", -95.37, 29.76], ["Indianapolis", "IN", -86.16, 39.77], ["Jacksonville", "FL", -81.66, 30.33], ["Kansas City", "MO", -94.57, 39.08],
  ["Las Vegas", "NV", -115.14, 36.17], ["Little Rock", "AR", -92.3, 34.74], ["Los Angeles", "CA", -118.24, 34.05], ["Louisville", "KY", -85.75, 38.24],
  ["Memphis", "TN", -90.0, 35.14], ["Miami", "FL", -80.23, 25.78], ["Milwaukee", "WI", -87.95, 43.04], ["Minneapolis", "MN", -93.27, 44.98],
  ["Nashville", "TN", -86.78, 36.16], ["New Orleans", "LA", -90.08, 29.96], ["New York", "NY", -73.95, 40.74], ["Oklahoma City", "OK", -97.52, 35.47],
  ["Omaha", "NE", -95.98, 41.26], ["Orlando", "FL", -81.38, 28.54], ["Philadelphia", "PA", -75.17, 39.98], ["Phoenix", "AZ", -112.07, 33.45],
  ["Pittsburgh", "PA", -79.99, 40.44], ["Portland", "ME", -70.28, 43.67], ["Portland", "OR", -122.65, 45.52], ["Raleigh", "NC", -78.64, 35.78],
  ["Richmond", "VA", -77.45, 37.54], ["Sacramento", "CA", -121.49, 38.58], ["Salt Lake City", "UT", -111.9, 40.76], ["San Antonio", "TX", -98.49, 29.42],
  ["San Diego", "CA", -117.13, 32.75], ["San Francisco", "CA", -122.44, 37.76], ["Seattle", "WA", -122.32, 47.61], ["Sioux Falls", "SD", -96.73, 43.55],
  ["St. Louis", "MO", -90.23, 38.63], ["Tampa", "FL", -82.46, 27.96], ["Tulsa", "OK", -95.98, 36.14], ["Washington", "MD", -76.95, 38.93],
];
/** Where the map opens. Its nearest quarries stand in two states with different prices. */
export const START = "St. Louis, MO";
export const cityName = ([name, state]: (typeof CITIES)[number]) => (name === "Washington" ? "Washington, DC" : `${name}, ${state}`);

/** Roads between two places run about 1.2 times the straight line, which is Newell's estimate from 1980. */
export const WINDING = 1.2;
/** What counts as nearby, in miles on the ground. */
export const NEAR = 50;

export interface Offer {
  /** The quarry's number in the file. */
  i: number;
  /** Straight-line miles, and miles by road. */
  line: number;
  road: number;
  state: string;
  /** Dollars a short ton at the gate, unless USGS withholds the state's price. */
  gate: number | null;
  /** Cents to land a ton at the job, or to carry it there when the price is withheld. */
  cents: number;
}
/** Open crushed stone quarries that stay in one place, nearest first. The published prices are for crushed stone alone. */
export function nearest(q: Placed, job: readonly [number, number], most: number) {
  const found: { i: number; line: number }[] = [];
  for (let i = 0; i < q.kind.length; i++) {
    if (q.kind[i] === "c" && q.flags[i] === 1) found.push({ i, line: apart(job, [q.lon[i]! / 1000, q.lat[i]! / 1000]) });
  }
  return found.sort((a, b) => a.line - b.line).slice(0, most);
}
export const stateOf = (q: Placed, i: number) => q.counties[q.county[i]!]!.slice(0, 2);

export type Gates = Record<string, string>;
/** The engine prices the forty nearest. `gates` has each state's price, in dollars a short ton. */
export function reachRequest(q: Placed, job: readonly [number, number], gates: Gates) {
  const close = nearest(q, job, 40);
  return {
    close,
    ...OPEN.reach,
    truck_rate: ROAD.truck_rate,
    sources: close.map(({ i, line }) => ({ gate: gates[stateOf(q, i)] ?? "0", miles: [Math.round(line * WINDING * 1000)] })),
  };
}
export function offers(q: Placed, asked: ReturnType<typeof reachRequest>, reply: Reach, gates: Gates): Offer[] {
  const all = asked.close.map(({ i, line }, n): Offer => {
    const state = stateOf(q, i);
    return { i, line, road: line * WINDING, state, gate: gates[state] === undefined ? null : Number(gates[state]), cents: reply.sources[n]!.cents[0]! };
  });
  // A quarry whose price is withheld can't be ranked, so it follows those that can.
  return all.sort((a, b) => Number(a.gate === null) - Number(b.gate === null) || a.cents - b.cents);
}

export function countyOf(q: Placed, i: number) {
  const [state, name] = q.counties[q.county[i]!]!.split("|") as [string, string];
  // Two counties in Virginia are called City all the same.
  const own = state === "AK" || (name.endsWith(" City") && !/^(Charles|James) City$/.test(name));
  return `${name}${own ? "" : state === "LA" ? " Parish" : " County"}, ${state}`;
}
export const nameOf = (q: Placed, i: number) => q.names[i] ?? `${q.rocks[q.rock[i]!]} quarry`;

const tidy = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
export const offerRows = (q: Placed, list: Offer[]) =>
  list
    .slice(0, 5)
    .map((o, n) => {
      const what = q.names[o.i] ? `${q.rocks[q.rock[o.i]!]!.toLowerCase()}, ` : "";
      const cost = o.gate === null ? `<b>${usd(o.cents / 100, 2)}</b><small>to haul</small>` : `<b>${usd(o.cents / 100, 2)}</b><small>${usd(o.gate, 2)} + ${usd(o.cents / 100 - o.gate, 2)}</small>`;
      return `<li data-i="${o.i}"><i>${n + 1}</i><span>${tidy(nameOf(q, o.i))}<small>${tidy(what + countyOf(q, o.i))} · ${Math.round(o.road)} mi</small></span><p>${cost}</p></li>`;
    })
    .join("");

const full = (code: string) => STATES.find((s) => s[0] === code)![1];
export type Said = ["yes" | "no" | "maybe", string, string];
/** What the prices say about the job. A lead is the room the winner has before the runner-up takes the work. */
export function quarryVerdict(q: Placed, list: Offer[]): Said {
  const priced = list.filter((o) => o.gate !== null);
  const [first, second] = priced;
  if (!first || !second) return ["maybe", "The price is withheld here", "USGS keeps this state’s price private, because too few companies report it. The haul is still worked out."];
  const lead = (second.cents - first.cents) / 100;
  const close = [...priced].sort((a, b) => a.line - b.line)[0]!;
  if (close.i !== first.i && first.state !== close.state) {
    const extra = Math.round(first.road - close.road);
    return ["maybe", "The nearest quarry loses", `Stone averages ${usd(first.gate!, 2)} a ton in ${full(first.state)} and ${usd(close.gate!, 2)} in ${full(close.state)}, which more than pays for ${extra <= 1 ? "the longer haul" : `${extra} more miles`}.`];
  }
  if (lead < 0.005) return ["maybe", "A dead heat", "Two quarries can land a ton here for the same money."];
  return ["yes", `The winner has ${usd(lead, 2)} a ton of room`, "It could charge that much more before the runner-up takes the job. Distance is what protects a quarry’s price."];
}
export const nearby = (q: Placed, job: readonly [number, number]) => nearest(q, job, 9999).filter((o) => o.line <= NEAR).length;

const all = (by: Record<Kind, number[]>, y: number, kind: string) => (kind ? by[kind as Kind][y]! : by.c[y]! + by.s[y]! + by.d[y]!);
/** A year in words. `kind` picks one of them, or all when it's empty. */
export function yearReads(q: Pick<Quarries, "years" | "sites" | "hours">, year: number, kind = ""): [string, string] {
  const y = year - q.years[0];
  return [`${(all(q.hours, y, kind) / 1e6).toFixed(1)} million`, `in ${year}, at ${grouped(all(q.sites, y, kind))} sites`];
}
/** Hours in each year as stacked bars, sharing one scale whichever kind is shown. */
export function yearBars(q: Pick<Quarries, "years" | "hours">, year: number, kind = "") {
  const top = Math.max(...q.hours.c.map((_, y) => all(q.hours, y, "")));
  return q.hours.c
    .map((_, y) => {
      const parts = (["c", "s", "d"] as const).filter((k) => !kind || k === kind).map((k) => `<s style="height:${((q.hours[k][y]! / top) * 100).toFixed(2)}%;--k:${KINDS[k][1]}"></s>`);
      return `<i${q.years[0] + y === year ? ' class="on"' : ""}>${parts.reverse().join("")}</i>`;
    })
    .join("");
}
