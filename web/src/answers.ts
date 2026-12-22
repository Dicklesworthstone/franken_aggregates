/** The opening state of every figure, worked out by the engine while the page is built. */
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { Op, Ops, Reply } from "./client/ops";
import { run } from "./client/wasi";

export const enginePath = resolve(import.meta.dir, "../engine/dist/engine.wasm");
if (!existsSync(enginePath)) throw Error(`${enginePath} is missing: run \`bun run wasm\` first.`);
export const benchPath = resolve(import.meta.dir, "../engine/dist/bench.wasm");
const module = new WebAssembly.Module(readFileSync(enginePath));
const bench = new WebAssembly.Module(readFileSync(benchPath));

export async function reply<K extends Op>(op: K, request: object = {}) {
  return JSON.parse(await run(op === "bench" ? bench : module, JSON.stringify({ op, ...request }))) as Reply<K>;
}
export async function answer<K extends Op>(op: K, request: object = {}): Promise<Ops[K]> {
  const r = await reply(op, request);
  if (!r.ok) throw Error(`${op}: ${JSON.stringify(r)}`);
  return r.data;
}
