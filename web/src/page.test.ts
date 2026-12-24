/** The parts of the page that are not the engine: the registry facts, the state table, money and the search index. */
import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
// @ts-expect-error Cloudflare runs this file as it stands: plain JavaScript without types.
import worker from "../worker.js";
import { chapters } from "./chapters";
import { again, download, helper } from "./client/again";
import { checks, demos } from "./demos";
import { KIND, refusals, RETRY, sources, TOPICS } from "./facts";
import { COAST } from "./figures/_country3d";
import { RIM } from "./figures/_map3d";
import { area, block, crossings, type Point, ringsOf } from "./figures/_outline";
import { SHAPES } from "./geography";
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

test("no state on either 3D map folds over itself: each lid covers its ground once and faces up", () => {
  for (const [{ code, d }, edge] of SHAPES.flatMap((s) => [RIM, COAST].map((edge) => [s, edge] as const))) {
    for (const ring of ringsOf(d)) {
      expect([code, crossings(ring)]).toEqual([code, []]);
      const g = block([ring], 40, 0, edge);
      const at = g.getAttribute("position");
      const lid = g.groups[0]!.count;
      let [covered, down] = [0, 0];
      for (let i = 0; i < lid; i += 3) {
        const [[ax, az], [bx, bz], [cx, cz]] = [0, 1, 2].map((k) => [at.getX(i + k), at.getZ(i + k)]) as [Point, Point, Point];
        const up = ((bz - az) * (cx - ax) - (bx - ax) * (cz - az)) / 2;
        covered += Math.abs(up);
        if (up < -1e-4) down++;
      }
      // The top step of the rim, whose upper corners go round the lid in order.
      const n = ring.length;
      const rim = Array.from({ length: n }, (_, k): Point => [at.getX(at.count - 6 * (n - k) + 1), at.getZ(at.count - 6 * (n - k) + 1)]);
      expect([code, down, crossings(rim)]).toEqual([code, 0, []]);
      expect(Math.abs(covered - area(rim))).toBeLessThan(0.01);
      expect(area(rim)).toBeLessThan(Math.abs(area(ring)));
    }
  }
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

test("a script that doesn't arrive is asked for again, three times in all", async () => {
  let asked = 0;
  const after = (missing: number) => () => (++asked > missing ? Promise.resolve("here") : Promise.reject(Error("missing")));
  expect([await again(after(0), [0, 0]), asked]).toEqual(["here", 1]);
  asked = 0;
  expect([await again(after(2), [0, 0]), asked]).toEqual(["here", 3]);
  asked = 0;
  expect(await again(after(3), [0, 0]).catch((error) => error.message)).toBe("missing");
  expect(asked).toBe(3);
});

test("a data file that is missing at first is read once it is there", async () => {
  let asked = 0;
  const server = Bun.serve({ port: 0, fetch: () => (++asked > 2 ? Response.json([1, 2]) : new Response("missing", { status: 404 })) });
  const url = `${server.url}data/a.json`;
  expect(await download(url, (r) => r.json(), [0, 0])).toEqual([1, 2]);
  expect(asked).toBe(3);
  asked = -9;
  expect(await download(url, (r) => r.json(), [0, 0]).catch((error) => error.message)).toBe(`${url} answered 404`);
  await server.stop(true);
});

test("a worker whose script is missing at first hears everything that was said to it, once", async () => {
  type Stand = { onmessage?: (event: object) => void; onerror?: () => void; said: string[]; ended: boolean };
  const real = globalThis.Worker;
  const made: Stand[] = [];
  globalThis.Worker = class {
    said: string[] = [];
    ended = false;
    constructor() {
      made.push(this);
    }
    postMessage(message: string) {
      this.said.push(message);
    }
    terminate() {
      this.ended = true;
    }
  } as never;
  const pause = () => new Promise((go) => setTimeout(go, 5));
  try {
    const heard: string[] = [];
    let lost = 0;
    const listen = () => helper<string>("worker.js", (reply) => heard.push(reply), () => lost++, [0, 0]);
    const tell = listen();
    tell("a");
    made[0]!.onerror!();
    // Said while no worker is there.
    tell("b");
    await pause();
    made[1]!.onerror!();
    await pause();
    tell("c");
    expect(made.map((w) => [w.said.join(""), w.ended])).toEqual([["a", true], ["ab", true], ["abc", false]]);
    made[2]!.onmessage!({ data: "yes" });
    tell("d");
    expect([made[2]!.said.join(""), heard, lost]).toEqual(["abcd", ["yes"], 0]);
    // One that breaks down after an answer is not started again: its scenes are gone.
    made[2]!.onerror!();
    await pause();
    expect([made.length, lost]).toEqual([3, 1]);

    listen()("e");
    for (const n of [3, 4, 5]) {
      made[n]!.onerror!();
      await pause();
    }
    expect([made.length, lost]).toEqual([6, 2]);
  } finally {
    globalThis.Worker = real;
  }
});

test("the server lets a browser keep a script for a year, and a missing one not at all", async () => {
  const year = "public, max-age=31536000, immutable";
  const answer = async (path: string, status: number) => {
    const ASSETS = { fetch: async () => new Response(status === 304 ? null : "x", { status, headers: { "Cache-Control": year, "Content-Type": "text/html" } }) };
    const r = await worker.fetch(new Request(`https://franken-aggregates.com/${path}`), { ASSETS });
    return [r.status, r.headers.get("Cache-Control"), r.headers.get("Content-Type")];
  };
  expect(await answer("assets/a.js", 404)).toEqual([404, "no-store", "text/html"]);
  expect(await answer("wasm/a.wasm", 404)).toEqual([404, "no-store", "text/html"]);
  expect(await answer("assets/a.js", 200)).toEqual([200, year, "text/html"]);
  expect(await answer("assets/a.js", 304)).toEqual([304, year, "text/html"]);
  expect(await answer("wasm/a.wasm", 200)).toEqual([200, year, "application/wasm"]);
});

test("each demo and chapter has its own link previews", () => {
  const share = join(import.meta.dir, "../media/share");
  for (const id of ["home", checks.id, ...demos.map((d) => d.id), ...chapters.map((c) => c.id)]) for (const tail of ["", "-x"]) expect(existsSync(join(share, `${id}${tail}.jpg`))).toBe(true);
});
