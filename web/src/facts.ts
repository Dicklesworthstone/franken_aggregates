/** What the page says about the repository, counted from its registries and source when the page is built. */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

export const repoDir = resolve(import.meta.dir, "../..");
const toml = (name: string) => Bun.TOML.parse(readFileSync(join(repoDir, "registries", name), "utf8")) as any;

interface Source {
  source_id: string;
  publisher: string;
  cadence: string;
  canonical_url: string;
  licence: { tier: string };
}
interface Lane {
  id: string;
  name: string;
  publisher: string;
  power_status: string;
}
export interface RefusalRow {
  code: string;
  statement: string;
  kind: string;
  retry: string;
  exit: number;
}
export const sources = toml("sources.toml").sources as Source[];
export const lanes = toml("forecast_lanes.toml").lanes as Lane[];
export const refusals = toml("refusals.toml").refusals as RefusalRow[];
const verbs = toml("verbs.toml").verbs as { active: boolean; unlock_milestone: string; command: string }[];
export const commands = verbs.filter((v) => v.active).length;
export const tier = (t: string) => sources.filter((s) => s.licence.tier.startsWith(t)).length;

/** Licence tiers in plain words: full name, colour, and a short name for a button. */
export const LICENCE: Record<string, [name: string, colour: string, short: string]> = {
  T1: ["Public domain", "#6ee7b0", "Public domain"],
  T2: ["Open, with credit", "#6fc8ff", "With credit"],
  T3: ["Facts only", "#f2c14e", "Facts only"],
  T4: ["Off limits", "#ff6f61", "Off limits"],
};
/** The registry's sources in plain words, grouped by what they can tell you. */
export const TOPICS: [name: string, sources: [id: string, name: string][]][] = [
  ["Mines, hours and tonnage", [
    ["msha.mines", "U.S. mines"],
    ["msha.hours", "Hours worked, by mine"],
    ["usgs.mis_conagg", "Quarterly tonnage and value"],
    ["usgs.agg_ts", "Tonnage by end use"],
    ["pa.dep_im", "Pennsylvania mines"],
    ["va.dmm", "Virginia production"],
    ["ok.dom", "Oklahoma production"],
    ["ca.dmr_mines", "California mines"],
    ["ca.cgs", "California aggregate supply"],
    ["on.mnr_ara", "Ontario pits and quarries"],
    ["on.toarc", "Ontario production"],
    ["bc.potential", "B.C. aggregate potential"],
  ]],
  ["Prices, wages and fuel", [
    ["bls.ppi", "Producer prices"],
    ["bls.qcew", "Jobs and wages"],
    ["eia.diesel", "Diesel"],
    ["atri.costs", "Trucking costs"],
  ]],
  ["Highway bids and approved stone", [
    ["txdot.bids", "Texas bid prices"],
    ["or.odot_dogami", "Oregon bid prices"],
    ["wa.wsdot", "Washington pits"],
    ["txdot.crsqc", "Texas concrete stone"],
    ["txdot.brsqc", "Texas asphalt stone"],
    ["nc.deq_dot", "North Carolina permits"],
    ["sc.scdot_qpl2", "South Carolina approvals"],
    ["ia.dot_t203", "Iowa approvals"],
  ]],
  ["Roads, rail, water and trucks", [
    ["dot.ntad", "Rail network"],
    ["usace.water", "Docks"],
    ["dot.faf5_6", "Freight flows"],
    ["fmcsa.census", "Trucking companies"],
  ]],
  ["Company filings and merger cases", [
    ["sec.edgar", "SEC filings"],
    ["sec.edgar.sk1304", "Reserve disclosures"],
    ["sec.edgar.rule_1304", "The reserve rule"],
    ["doj_ftc.doc_1999_2492", "Florida Rock merger"],
    ["doj_ftc.doc_cemex_rinker", "Cemex and Rinker"],
    ["doj_ftc.doc_nj_asphalt", "New Jersey asphalt case"],
  ]],
  ["Land, permits and neighbors", [
    ["tx.stratmap_parcels", "Texas parcels"],
    ["wa.parcels_2026", "Washington parcels"],
    ["wi.parcels_v12", "Wisconsin parcels"],
    ["co.parcels", "Colorado parcels"],
    ["tceq.apo", "Texas aggregate operators"],
    ["epa.ejscreen_pedp", "Neighborhood exposure"],
    ["ca.npri", "Canadian emissions"],
    ["overture.places", "Places"],
    ["osm.landuse_quarry", "OpenStreetMap quarries"],
    ["overture.buildings", "Building outlines"],
    ["dodge.paid_series", "Dodge construction data"],
  ]],
];
const placed = TOPICS.flatMap(([, rows]) => rows.map(([id]) => id));
const lost = sources.filter((s) => !placed.includes(s.source_id)).map((s) => s.source_id);
if (lost.length || placed.length !== sources.length) throw Error(`The source wall is out of step with the registry: ${lost.join(", ") || "a repeated id"}`);

/** Publishers and schedules as a reader would say them; anything not listed is shown as the registry has it. */
const WHO: Record<string, string> = {
  "USDOL MSHA": "Mine Safety and Health Admin.",
  "USGS NMIC": "U.S. Geological Survey",
  "USDOL BLS": "Bureau of Labor Statistics",
  "U.S. EIA": "Energy Information Admin.",
  "USDOT BTS": "Bureau of Transportation Statistics",
  "USACE NDC": "Army Corps of Engineers",
  "FHWA / BTS / ORNL": "Federal Highway Administration",
  "USDOT FMCSA": "Motor Carrier Safety Admin.",
  "Office of the Federal Register (eCFR)": "Federal Register",
  "U.S. DOJ ATR": "Justice Department",
  "CA DOC DMR": "California mine reclamation office",
  "CA CGS": "California Geological Survey",
  "Ontario MNR": "Ontario natural resources ministry",
  ECCC: "Environment Canada",
  "PA DEP": "Pennsylvania environment dept.",
  "VA Energy DMM": "Virginia Energy",
  "OK DOM": "Oklahoma Department of Mines",
  "TxDOT MTD": "Texas DOT",
  TxDOT: "Texas DOT",
  WSDOT: "Washington State DOT",
  ODOT: "Oregon DOT",
  SCDOT: "South Carolina DOT",
  TCEQ: "Texas environment commission",
  "NC DEQ DEMLR": "North Carolina environment dept.",
  "PEDP (EPA 2024 mirror)": "Public mirror of EPA data",
  "SEC / private filers": "SEC",
  "SEC / private filers (Item 1304 / Exhibit 96)": "SEC",
  "NAAG / NJ Attorney General": "New Jersey Attorney General",
  "TxGIO StratMap": "Texas Geographic Information Office",
  "WA OCIO Geospatial": "Washington State",
  "WI State Cartographer's Office": "Wisconsin State Cartographer",
  "CO OIT GIS": "State of Colorado",
  "Overture Maps Foundation (ODbL Buildings Theme)": "Overture Maps Foundation",
};
const WHEN: Record<string, string> = {
  "Weekly Fri": "every Friday",
  "Weekly / qtrly (+~8 wk)": "weekly and quarterly",
  "Quarterly (+~3 mo)": "quarterly, 3 months behind",
  "Weekly (Mon)": "every Monday",
  "Continuous / at award": "as contracts are awarded",
  "Nightly bulk / continuous": "nightly",
  "~6-yr (2026 ed.)": "about every six years",
  "Commercial subscription (Banned)": "by subscription",
};
/** Who publishes a source, how often, and where. */
export const about = (s: Source) =>
  [
    WHO[s.publisher] ?? s.publisher,
    WHEN[s.cadence] ?? s.cadence.replace(/ \(.*\)$/, "").replace(/ \/ .*$/, "").replace("Annual", "yearly").toLowerCase(),
    s.canonical_url,
  ] as const;

/** Refusal kinds in plain words, most common first. */
export const KIND: Record<string, [name: string, colour: string]> = {
  claim_limit: ["The number claims too much", "#f2c14e"],
  plant_and_quality: ["The plant or the stone can’t do it", "#ff8a3d"],
  evidence: ["The evidence is missing or old", "#bda8ff"],
  integration: ["Another system said no", "#9ab4ff"],
  data_lane: ["The data can’t be used that way", "#6fc8ff"],
  authority: ["The mandate doesn’t allow it", "#5ce1d2"],
  domain_law: ["The units or tons don’t add up", "#d7ff3e"],
  gym: ["The practice run doesn’t count", "#6ee7b0"],
  competition_wall: ["It would cross a competitor", "#ff6f61"],
  wire_validation: ["The message is malformed", "#ff9e8a"],
  usage: ["The command is wrong", "#d0c9ba"],
};
export const RETRY: Record<string, string> = {
  never_blind_retry: "Don’t just try again",
  fix_input_and_retry: "Fix the input",
  escalate_to_owner: "Go to the owner",
  reconcile_original_identity: "Look up the first try",
};
for (const r of refusals) if (!KIND[r.kind] || !RETRY[r.retry]) throw Error(`${r.code} has a kind or retry class the page doesn't name`);
/** The registry's own words, without the exit number that opens or closes them. */
export const statement = (r: RefusalRow) => {
  const s = r.statement.replace(/^Exit \d,? */, "").replace(/, exit \d(?:\b.*)?$/, "").trim();
  return s[0]!.toUpperCase() + s.slice(1);
};

/** Lines of Rust in a crate, counted when the page is built. */
export function lines(crate: string): number {
  let sum = 0;
  const walk = (dir: string) => {
    for (const name of readdirSync(dir)) {
      if (name === "target" || name.startsWith(".")) continue;
      const path = join(dir, name);
      if (statSync(path).isDirectory()) walk(path);
      else if (name.endsWith(".rs")) sum += readFileSync(path, "utf8").split("\n").length - 1;
    }
  };
  const dir = join(repoDir, crate);
  if (!existsSync(dir)) throw Error(`No crate at ${crate}`);
  walk(dir);
  return sum;
}

const usgsStone = "https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf";
const usgsSand = "https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf";
const usgsSurvey =
  "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf";
const census = "https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx";
/** Every outside figure on the page, by the row of MOR_CASE.md that independently re-checked it. */
export const cited = { usgsStone, usgsSand, usgsSurvey, census };
