/** The quarry map: where things are drawn, what the file may hold, and who wins a job. */
import { expect, test } from "bun:test";
import { COUNTIES, kindOf, outside, siteName, table } from "../engine/quarries";
import { answer } from "./answers";
import { apart, place, project } from "./client/albers";
import { CITIES, cityName, countyOf, nearest, offers, quarryVerdict, reachRequest, WINDING } from "./client/quarries";
import { demos } from "./demos";
import { quarries as q, slump } from "./quarries";
import { STATES } from "./states";

test("a point on the map goes back to where it came from, in all three pieces", () => {
  for (const [lon, lat] of [[-97.74, 30.27], [-68.0, 46.9], [-124.4, 40.4], [-149.89, 61.21], [-157.85, 21.32]] as const) {
    const back = place(...project(lon, lat));
    expect(back[0]).toBeCloseTo(lon, 6);
    expect(back[1]).toBeCloseTo(lat, 6);
  }
});

test("distances match the published ones", () => {
  // Airport to airport, by great circle: JFK to LAX is 2,475 miles and Austin to Dallas/Fort Worth is 190.
  expect(Math.abs(apart([-73.7789, 40.6398], [-118.4081, 33.9425]) - 2475)).toBeLessThan(8);
  expect(Math.abs(apart([-97.6699, 30.1945], [-97.0372, 32.8959]) - 190)).toBeLessThan(2);
});

test("rows with a stray delimiter are refused, not guessed at", () => {
  const good = "A|B|C\r\n1|2|3\r\n4|5|6\r\n";
  expect(table(good, ["A", "C"]).map((r) => [r.A, r.C])).toEqual([["1", "3"], ["4", "6"]]);
  expect(() => table("A|B|C\r\n1|2|3|4\r\n", ["A"])).toThrow();
  expect(() => table(good, ["D"])).toThrow();
});

test("industry codes sort into stone, sand and cut stone, and nothing else", () => {
  expect(["Crushed, Broken Limestone NEC", "Construction Sand and Gravel", "Dimension Granite", "Gold Ore", "Cement"].map(kindOf)).toEqual(["c", "s", "d", undefined, undefined]);
});

test("a name that could be a person's never leaves the file", () => {
  const named = (name: string, company = "Corporation", staff = 60) => siteName(name, company, staff);
  expect(named("MCCOOK QUARRY")).toBe("Mccook Quarry");
  for (const name of ["John Smith Quarry", "A R Wilson Quarry", "J. T. Hill Pit"]) expect(named(name)).toBeUndefined();
  expect(named("Thornton Quarry", "Sole Proprietor")).toBeUndefined();
  expect(named("Thornton Quarry", "Corporation", 4)).toBeUndefined();
});

test("every column of the file is as long as the others, and every site stands in its own county", () => {
  const n = q.id.length;
  expect([q.lon, q.lat, q.kind, q.rock, q.county, q.flags, q.staff, q.from, q.worked].map((c) => c.length)).toEqual(Array(9).fill(n));
  expect(new Set(q.id).size).toBe(n);
  expect(q.id.every((id) => /^\d{7}$/.test(id))).toBe(true);
  const codes = new Map([...COUNTIES].map(([code, { name }]) => [`${code.slice(0, 2)}|${name}`, [] as string[]]));
  for (const [code, { name }] of COUNTIES) codes.get(`${code.slice(0, 2)}|${name}`)!.push(code);
  let astray = 0;
  for (let i = 0; i < n; i++) {
    const at = project(q.lon[i]! / 1000, q.lat[i]! / 1000);
    // Rounding to a thousandth of a degree moves a site 60 yards.
    if (Math.min(...codes.get(q.counties[q.county[i]!]!)!.map((c) => outside(c, at))) > 5.1) astray++;
  }
  expect(astray).toBe(0);
});

test("the file holds places, sizes and hours, and no other columns", () => {
  expect(Object.keys(q).sort()).toEqual(["as_of", "counties", "county", "flags", "from", "hours", "id", "kind", "lat", "lon", "missing", "names", "rock", "rocks", "sha256", "sites", "staff", "worked", "years"]);
});

test("the sites on the map did nearly all of the work, and never more than all of it", () => {
  q.hours.c.forEach((_, y) => {
    for (const kind of ["c", "s", "d"] as const) {
      let drawn = 0;
      q.worked.forEach((w, i) => q.kind[i] === kind && (drawn += (w[q.years[0] + y - q.from[i]!] ?? 0) * 100));
      // Hours are kept in hundreds, so each site can be off by fifty.
      expect(drawn).toBeLessThan(q.hours[kind][y]! + 50 * q.sites[kind][y]!);
    }
  });
  const last = q.years[1] - q.years[0];
  const drawn = q.worked.reduce((sum, w, i) => sum + (w[q.years[1] - q.from[i]!] ?? 0) * 100, 0);
  expect(drawn / (q.hours.c[last]! + q.hours.s[last]! + q.hours.d[last]!)).toBeGreaterThan(0.9);
  expect([slump.from, slump.to]).toEqual([2006, 2010]);
});

const gates = Object.fromEntries(STATES.flatMap(([code, , , , kt, kusd]) => (kt && kusd ? [[code, ((kusd / kt) * 0.90718474).toFixed(2)]] : [])));
const solve = async (job: [number, number]) => {
  const { close, ...request } = reachRequest(q, job, gates);
  return offers(q, { close, ...request }, await answer("reach", request), gates);
};

test("a delivered price is the gate price plus the truck, worked out by hand", async () => {
  const list = await solve([-90.23, 38.63]);
  const best = list[0]!;
  // $90.89 an hour over 25 tons, for 24 minutes and the drive there and back at 40 miles an hour.
  const truck = (90.89 / 25) * (0.4 + (2 * Math.round(best.line * WINDING * 1000)) / 1000 / 40);
  expect(best.cents).toBe(Math.round((Number(gates[best.state]) + truck) * 100));
  const priced = list.filter((o) => o.gate !== null).map((o) => o.cents);
  expect(priced).toEqual([...priced].sort((a, b) => a - b));
});

test("moving plants, closed quarries, gravel pits and cut stone never bid", () => {
  for (const [, , lon, lat] of CITIES) for (const { i } of nearest(q, [lon, lat], 40)) expect([q.kind[i], q.flags[i]]).toEqual(["c", 1]);
});

test("every city gets an answer, and a state whose price is withheld never wins on it", async () => {
  for (const c of CITIES) {
    const list = await solve([c[2], c[3]]);
    expect(list.length).toBe(40);
    const [kind, head] = quarryVerdict(q, list);
    expect([cityName(c), ["yes", "maybe"].includes(kind), head.length > 0]).toEqual([cityName(c), true, true]);
    expect(list[0]!.gate).not.toBeNull();
  }
});

test("a county name reads as people say it", () => {
  const said = (county: string) => countyOf({ ...q, counties: [county], county: [0] }, 0);
  expect(["TX|Travis", "LA|Orleans", "VA|Virginia Beach City", "VA|Charles City", "AK|Anchorage", "MO|St. Louis City"].map(said)).toEqual(["Travis County, TX", "Orleans Parish, LA", "Virginia Beach City, VA", "Charles City County, VA", "Anchorage, AK", "St. Louis City, MO"]);
});

test("the section opens with the answer it will work out", () => {
  expect(demos[0]!.id).toBe("quarries");
  expect(demos[0]!.body).not.toContain("undefined");
  expect(demos[0]!.body).not.toContain("NaN");
});
