/**
 * Turns two public files of the Mine Safety and Health Administration into data/quarries.json, which the map
 * of quarries is drawn from: every crushed stone, sand and gravel, and dimension stone site in the fifty
 * states, with the hours worked there in each year since 2000.
 *
 *   bun engine/quarries.ts <folder with Mines.zip and MinesProdYearly.zip>
 *
 * Both are public domain, from arlweb.msha.gov/OpenGovernmentData. They hold the names of owners, and many
 * small pits are named after the person who runs them. Neither is read here except to decide that a name is a
 * company site's own, so nobody's name reaches the page.
 */
import { readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { feature } from "topojson-client";
import type { GeometryCollection, Topology } from "topojson-specification";
import { project } from "../src/client/albers";
import type { Kind, Quarries } from "../src/client/quarries";
import { MILES } from "../src/geography";
import { STATES } from "../src/states";

type Row = Record<string, string>;
type P = [number, number];

/** MSHA wraps text in quotes and doesn't escape the ones inside, so a row is only read when its bars count out exactly. */
export function table(text: string, keep: string[]): Row[] {
  const lines = text.split("\r\n");
  if (lines.at(-1) === "") lines.pop();
  const bare = (cell: string) => (cell.length > 1 && cell.startsWith('"') && cell.endsWith('"') ? cell.slice(1, -1) : cell);
  const head = lines[0]!.split("|").map(bare);
  const at = keep.map((name) => {
    const i = head.indexOf(name);
    if (i < 0) throw Error(`There is no column ${name}`);
    return i;
  });
  return lines.slice(1).map((line, n) => {
    const cells = line.split("|");
    if (cells.length !== head.length) throw Error(`Line ${n + 2} has ${cells.length} cells, not ${head.length}`);
    return Object.fromEntries(keep.map((name, i) => [name, bare(cells[at[i]!]!)]));
  });
}
export function kindOf(sic: string): Kind | undefined {
  if (sic.startsWith("Crushed, Broken")) return "c";
  if (sic === "Construction Sand and Gravel" || sic === "Sand, Common") return "s";
  if (sic.startsWith("Dimension")) return "d";
}
/** The commodity in plain words. */
export const rockOf = (sic: string) =>
  sic
    .replace(/^Crushed, Broken /, "Crushed ")
    .replace(/^Dimension /, "Cut ")
    .replace("Sand, Common", "Common sand")
    .replace("Construction Sand and Gravel", "Sand and gravel")
    .replace(/ NEC$/, "")
    .replace(/^(Crushed|Cut) (\w)/, (_, a: string, b: string) => `${a} ${b.toLowerCase()}`);

const PLACE = /quarr|\bpit\b|plant|mine|stone|sand|gravel|aggregate|rock|mill|material|facility|operation|granite|marble|slate|works|dredge/i;
const GIVEN = new Set(
  "aaron adam alan albert alex andrew anthony arthur austin barbara ben betty bill billy bob bobby brandon brian bruce bryan carl charles chris clyde dale dan daniel dave david dean dennis don donald doug douglas earl ed eddie edward elizabeth eric eugene frank fred gary gene george gerald glen glenn greg gregory harold harry henry howard jack jacob james jason jeff jeffrey jeremy jerry jesse jim jimmy joe john johnny jon jordan jose joseph josh juan justin karen keith ken kenneth kevin kyle larry lawrence lee leo leon lewis linda lloyd louis marie mark martin marvin mary matt matthew melvin michael mike nathan nick norman patrick paul pete peter phil philip phillip ralph randy ray raymond richard rick robert roger ron ronald ross roy russell ryan sam samuel scott sean stephen steve steven stuart susan ted terry thomas tim timothy todd tom tommy tony travis troy tyler vernon victor vincent walter warren wayne wesley william willie zachary".split(" "),
);
/** A site's own name, when it belongs to a company of some size and reads as a place or a works. */
export function siteName(name: string, company: string, staff: number) {
  if (staff < 25 || (company !== "Corporation" && company !== "Other") || !PLACE.test(name)) return;
  const text = name.trim().replace(/\s+/g, " ");
  // Two initials before a word are a person's too.
  if (text.toLowerCase().split(/[^a-z]+/).some((w) => GIVEN.has(w)) || /^[A-Z]\.? [A-Z]\.? [A-Z]/i.test(text)) return;
  if (text !== text.toUpperCase()) return text;
  return text.replace(/[A-Z]{4,}|\b(?:PIT|INC|CO|AND|THE|OF)\b/g, (w) => (/^(AND|THE|OF)$/.test(w) ? w.toLowerCase() : w[0] + w.slice(1).toLowerCase()));
}

/** The counties at full detail, to test each position against the one it is filed under. */
function counties() {
  type Named = GeometryCollection<{ name: string }>;
  const atlas = JSON.parse(readFileSync(join(import.meta.dir, "../node_modules/us-atlas/counties-albers-10m.json"), "utf8")) as Topology<{ states: Named; counties: Named }>;
  const code = new Map(STATES.map(([code, name]) => [name, code]));
  const number = new Map(atlas.objects.states.geometries.map((g) => [String(g.id), code.get((g.properties as { name: string }).name)]));
  const out = new Map<string, { name: string; rings: P[][] }>();
  for (const shape of atlas.objects.counties.geometries) {
    const state = number.get(String(shape.id).slice(0, 2));
    if (!state) continue;
    const { geometry } = feature(atlas, shape as Parameters<typeof feature>[1]) as { geometry: { type: string; coordinates: any } };
    const polygons = (geometry.type === "Polygon" ? [geometry.coordinates] : geometry.coordinates) as P[][][];
    // Numbers from 510 are cities that belong to no county, and some share their name with one.
    const name = (shape.properties as { name: string }).name;
    const city = Number(String(shape.id).slice(2)) >= 510 && !name.endsWith("City");
    out.set(`${state} ${String(shape.id).slice(2)}`, { name: city ? `${name} City` : name, rings: polygons.flat() });
  }
  return out;
}
/** By state and county number, such as `NY 061`. */
export const COUNTIES = counties();
/** Miles from a drawn point to the county it is filed under: 0 inside it. */
export function outside(county: string, [x, y]: P) {
  let inside = false;
  let near = Infinity;
  for (const ring of COUNTIES.get(county)?.rings ?? []) {
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [[ax, ay], [bx, by]] = [ring[i]!, ring[j]!];
      if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) inside = !inside;
      const [dx, dy] = [bx - ax, by - ay];
      const t = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
      near = Math.min(near, Math.hypot(x - ax - t * dx, y - ay - t * dy));
    }
  }
  return inside ? 0 : (near * MILES) / (county.startsWith("AK") ? 0.35 : 1);
}

export const [FIRST, LAST] = [2000, 2025];
/** A position used by this many sites is an office or the middle of a state, not a pit. */
const SHARED = 5;
/** Pits straddle county lines and positions are rounded, so one may miss its county by this many miles. */
const SLACK = 5;

export function build(mines: Row[], filed: Row[]): Omit<Quarries, "as_of" | "sha256"> {
  const states = new Map(STATES.map(([code, name]) => [code, name]));
  const all = mines.filter((r) => r.COAL_METAL_IND === "M" && kindOf(r.PRIMARY_SIC!) && states.has(r.STATE!));
  const rows = new Map(all.map((r) => [r.MINE_ID!, r]));
  const span = LAST - FIRST + 1;
  const hours = new Map<string, number[]>();
  const staff = new Map<string, number>();
  const later = new Set<string>();
  for (const r of filed) {
    if (!rows.has(r.MINE_ID!)) continue;
    const [year, h] = [Number(r.CALENDAR_YR), Number(r.ANNUAL_HRS || 0)];
    if (year > LAST && h > 0) later.add(r.MINE_ID!);
    if (year < FIRST || year > LAST) continue;
    let own = hours.get(r.MINE_ID!);
    if (!own) hours.set(r.MINE_ID!, (own = Array<number>(span).fill(0)));
    own[year - FIRST]! += h;
    if (year === LAST) staff.set(r.MINE_ID!, (staff.get(r.MINE_ID!) ?? 0) + Number(r.AVG_ANNUAL_EMPL || 0));
  }
  const zero = () => ({ c: Array<number>(span).fill(0), s: Array<number>(span).fill(0), d: Array<number>(span).fill(0) });
  const [sites, total] = [zero(), zero()];
  const crowd = new Map<string, number>();
  const spot = (r: Row) => `${r.LATITUDE} ${r.LONGITUDE}`;
  const worked = [...rows].filter(([id]) => hours.get(id)?.some((h) => h > 0) || later.has(id));
  for (const [id, r] of worked) {
    if (r.LATITUDE && r.LONGITUDE) crowd.set(spot(r), (crowd.get(spot(r)) ?? 0) + 1);
    hours.get(id)?.forEach((h, y) => {
      if (h <= 0) return;
      sites[kindOf(r.PRIMARY_SIC!)!][y]!++;
      total[kindOf(r.PRIMARY_SIC!)!][y]! += h;
    });
  }
  const missing = { none: 0, shared: 0, astray: 0 };
  const out: Omit<Quarries, "as_of" | "sha256"> = {
    years: [FIRST, LAST], sites, hours: total, missing,
    lon: [], lat: [], kind: "", rock: [], rocks: [], county: [], counties: [], id: [], flags: [], staff: [], from: [], worked: [], names: {},
  };
  const number = (list: string[], v: string) => (list.includes(v) ? list.indexOf(v) : list.push(v) - 1);
  const filed_in = (r: Row) => `${r.STATE} ${r.FIPS_CNTY_CD!.padStart(3, "0")}`;
  const order = (r: Row) => `${filed_in(r)} ${r.MINE_ID}`;
  for (const [id, r] of worked.sort(([, a], [, b]) => (order(a) < order(b) ? -1 : 1))) {
    if (!r.LATITUDE || !r.LONGITUDE) { missing.none++; continue; }
    if (crowd.get(spot(r))! >= SHARED) { missing.shared++; continue; }
    const [lon, lat] = [Number(r.LONGITUDE), Number(r.LATITUDE)];
    if (outside(filed_in(r), project(lon, lat)) > SLACK) { missing.astray++; continue; }
    const own = hours.get(id) ?? [];
    const first = Math.max(0, own.findIndex((h) => h > 0));
    const last = own.findLastIndex((h) => h > 0);
    const people = Math.round(staff.get(id) ?? 0);
    const name = siteName(r.CURRENT_MINE_NAME!, r.COMPANY_TYPE!, people);
    if (name) out.names[out.id.length] = name;
    out.lon.push(Math.round(lon * 1000));
    out.lat.push(Math.round(lat * 1000));
    out.kind += kindOf(r.PRIMARY_SIC!)!;
    out.rock.push(number(out.rocks, rockOf(r.PRIMARY_SIC!)));
    out.county.push(number(out.counties, `${r.STATE}|${COUNTIES.get(filed_in(r))!.name}`));
    out.id.push(id);
    out.flags.push((["Active", "Intermittent", "New Mine"].includes(r.CURRENT_MINE_STATUS!) ? 1 : 0) | (r.PORTABLE_OPERATION === "Y" ? 2 : 0));
    out.staff.push(people);
    out.from.push(FIRST + first);
    // A site that worked at all in a year is never rounded away to nothing.
    out.worked.push(own.slice(first, last + 1).map((h) => (h > 0 ? Math.max(1, Math.round(h / 100)) : 0)));
  }
  return out;
}

export const MINES = "MINE_ID COAL_METAL_IND CURRENT_MINE_NAME CURRENT_MINE_STATUS COMPANY_TYPE STATE FIPS_CNTY_CD PRIMARY_SIC PORTABLE_OPERATION LATITUDE LONGITUDE".split(" ");
export const HOURS = "MINE_ID CALENDAR_YR ANNUAL_HRS AVG_ANNUAL_EMPL".split(" ");

if (import.meta.main) {
  const folder = process.argv[2];
  if (!folder) throw Error("Which folder holds Mines.zip and MinesProdYearly.zip?");
  const read = (zip: string, member: string, keep: string[]) => {
    const run = Bun.spawnSync(["unzip", "-p", join(folder, zip), member], { maxBuffer: 1 << 28 });
    if (!run.success) throw Error(`unzip could not read ${zip}: ${run.stderr}`);
    return table(run.stdout.toString("latin1"), keep);
  };
  const sha = (zip: string) => new Bun.CryptoHasher("sha256").update(readFileSync(join(folder, zip))).digest("hex");
  const found: Quarries = {
    as_of: statSync(join(folder, "Mines.zip")).mtime.toISOString().slice(0, 10),
    sha256: { "Mines.zip": sha("Mines.zip"), "MinesProdYearly.zip": sha("MinesProdYearly.zip") },
    ...build(read("Mines.zip", "Mines.txt", MINES), read("MinesProdYearly.zip", "MinesProdYearly.txt", HOURS)),
  };
  const to = resolve(import.meta.dir, "../data/quarries.json");
  writeFileSync(to, `${JSON.stringify(found)}\n`);
  const open = found.flags.filter((f) => f & 1).length;
  console.log(`${found.id.length} sites drawn, ${open} of them open, ${Object.keys(found.names).length} named. Left out: ${JSON.stringify(found.missing)}. ${(statSync(to).size / 1e6).toFixed(2)} MB.`);
}
