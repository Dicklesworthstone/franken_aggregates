/**
 * The twin against its papers: every published figure can be looked up, every result is within the bounds that
 * `twin.ts` sets, and the record was made by the motion program that the page loads.
 */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { shapesOf } from "../engine/survey";
import { rocks } from "./figures/_face";
import { facts, MADE, record, round, within } from "./machines";
import { JAW_PRODUCT, PAPERS } from "./measured";
import { holds, ROWS } from "./twin";

const run = record();

test("the record is of the program the page loads", () => {
  const program = readFileSync(join(import.meta.dir, "../engine/dist/motion_bg.wasm"));
  expect(run.program).toBe(new Bun.CryptoHasher("sha256").update(program).digest("hex").slice(0, 16));
});

test("the loader's round was recorded with the stones the page draws", () => {
  expect(round().head.shapes).toBe(shapesOf(rocks()));
});

test("every result is as close to its figure as it has to be", () => {
  expect(Object.keys(run.got).sort()).toEqual(Object.keys(ROWS).sort());
  const off = Object.entries(ROWS).filter(([id, row]) => !holds(row, run.got[id]!));
  expect(off.map(([id, row]) => `${id}: ${run.got[id]} against ${row.fact.value} ${row.fact.unit}`)).toEqual([]);
});

test("the twin gives most of what the gages at Weaver Quarry read", () => {
  expect(run.weaver.length).toBe(214);
  expect(within(run, 2)).toBeGreaterThan(0.8 * run.weaver.length);
});

test("with its chamber full, the jaw makes the sizes on the published chart", () => {
  expect(run.jaw.map(([open]) => open)).toEqual(JAW_PRODUCT.map(([over]) => over));
  for (const [open, chart, full] of run.jaw) if (Math.abs(full - chart) >= 8) throw Error(`${full}% passes ${open} in, against ${chart}%`);
});

test("every figure says where it stands, in a paper that is listed, or that it is an estimate", () => {
  const used = new Set<string>();
  for (const f of [...MADE.flatMap(([, , from]) => facts(from)), ...Object.values(ROWS).map((r) => r.fact)]) {
    expect(Number.isFinite(f.value)).toBe(true);
    expect(f.where.length).toBeGreaterThan(5);
    if (f.paper) used.add(f.paper);
  }
  expect([...used].sort()).toEqual(Object.keys(PAPERS).sort());
  for (const p of Object.values(PAPERS)) {
    expect(p.url).toStartWith("https://");
    // A page is put together anew each time it is asked for; a document is not.
    if ("sha" in p) expect(p.sha).toMatch(/^[0-9a-f]{16}$/);
    else expect(p.url).not.toEndWith(".pdf");
    expect(p.read).toMatch(/^\d{4}-\d\d-\d\d$/);
  }
});
