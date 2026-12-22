/** What the page says about the repository, counted from its registries when the page is built. */
import { readFileSync } from "node:fs";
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
  exit: number;
}
export const sources = toml("sources.toml").sources as Source[];
export const lanes = toml("forecast_lanes.toml").lanes as Lane[];
export const refusals = toml("refusals.toml").refusals as RefusalRow[];
const verbs = toml("verbs.toml").verbs as { active: boolean; unlock_milestone: string; command: string }[];
export const commands = verbs.filter((v) => v.active).length;
export const tier = (t: string) => sources.filter((s) => s.licence.tier.startsWith(t)).length;

const usgsStone = "https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf";
const usgsSand = "https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf";
const usgsSurvey =
  "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf";
const census = "https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx";
/** Every outside figure on the page, by the row of MOR_CASE.md that independently re-checked it. */
export const cited = { usgsStone, usgsSand, usgsSurvey, census };
