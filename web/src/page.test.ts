/** The parts of the page that are not the engine: the registry facts, the state table, money and the search index. */
import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { chapters } from "./chapters";
import { checks, demos } from "./demos";
import { KIND, refusals, RETRY, sources, TOPICS } from "./facts";
import { index } from "./home";
import { short, tidy, usd } from "./money";
import { perTonne, STATES } from "./states";

test("the state table is fifty states on fifty squares, with three withheld", () => {
  expect(STATES.length).toBe(50);
  expect(new Set(STATES.map(([code]) => code)).size).toBe(50);
  expect(new Set(STATES.map(([, , col, row]) => `${col},${row}`)).size).toBe(50);
  expect(STATES.filter(([, , , , kt, kusd]) => perTonne(kt, kusd) === null).map(([code]) => code).sort()).toEqual(["DE", "LA", "NE"]);
  const price = (code: string) => {
    const [, , , , kt, kusd] = STATES.find((s) => s[0] === code)!;
    return perTonne(kt, kusd)!.toFixed(2);
  };
  expect([price("NC"), price("MO")]).toEqual(["28.87", "9.23"]);
});

test("every registered refusal and source has a place on the page", () => {
  expect(refusals.filter((r) => !KIND[r.kind] || !RETRY[r.retry])).toEqual([]);
  const shown = TOPICS.flatMap(([, rows]) => rows.map(([id]) => id));
  expect([...shown].sort()).toEqual(sources.map((s) => s.source_id).sort());
});

test("money keeps its sign and its unit", () => {
  expect([usd(-280000, 0, true), usd("1.08", 2, true), usd(0, 0, true)]).toEqual(["−$280,000", "+$1.08", "$0"]);
  expect([short(1_810_000_000), short(4_607_692), short(-36_000)]).toEqual(["$1.81B", "$4.61M", "−$36k"]);
  expect(tidy("a 750-ton crusher, 8 ms")).toBe("a 750\u2011ton crusher, 8\u00a0ms");
});

test("search finds every chapter, figure, state, source and refusal", () => {
  const { entries } = index();
  const count = (kind: string) => entries.filter(([k]) => k === kind).length;
  expect([count("Chapter"), count("State"), count("Source"), count("Refusal")]).toEqual([chapters.length, 50, sources.length, refusals.length]);
  expect(count("Figure")).toBeGreaterThanOrEqual(17);
  expect(entries.filter(([, name]) => !name.trim())).toEqual([]);
});

test("each demo and chapter has its own link previews", () => {
  const share = join(import.meta.dir, "../media/share");
  for (const id of ["home", checks.id, ...demos.map((d) => d.id), ...chapters.map((c) => c.id)]) for (const tail of ["", "-x"]) expect(existsSync(join(share, `${id}${tail}.jpg`))).toBe(true);
});
