/** Asks the project's own Rust, compiled to WebAssembly and running in a worker. */
import type { Op, Reply } from "./ops";

declare const ENGINE_WASM: string;
declare const BENCH_WASM: string;
declare const ENGINE_WORKER: string;

let worker: Worker | undefined;
let next = 1;
const waiting = new Map<number, (reply: any) => void>();
function start() {
  if (worker) return worker;
  worker = new Worker(ENGINE_WORKER, { type: "module" });
  worker.onmessage = (event: MessageEvent<{ id: number; reply: any }>) => {
    waiting.get(event.data.id)?.(event.data.reply);
    waiting.delete(event.data.id);
  };
  worker.onerror = () => {
    for (const done of waiting.values()) done({ ok: false, error: "The engine did not load." });
    waiting.clear();
    worker?.terminate();
    worker = undefined;
  };
  return worker;
}
/** The test bench is a program of its own, fetched the first time someone runs it. */
const url = (op?: Op) => new URL(op === "bench" ? BENCH_WASM : ENGINE_WASM, location.href).href;

/** Fetches and compiles the engine before the first request needs it. */
export const warm = () => start().postMessage({ id: 0, url: url() });

export function ask<K extends Op>(op: K, request: object = {}): Promise<Reply<K>> {
  return new Promise((done) => {
    const id = next++;
    waiting.set(id, done);
    start().postMessage({ id, url: url(op), request: JSON.stringify({ op, ...request }) });
  });
}

/**
 * For controls that change faster than answers come back: one request at a time, and only the
 * newest one waits. `show` sees each reply with the request it answers.
 */
export function latest<K extends Op, Q extends object>(op: K, show: (reply: Reply<K>, request: Q) => void) {
  let busy = false;
  let queued: Q | undefined;
  const send = async (request: Q) => {
    if (busy) {
      queued = request;
      return;
    }
    busy = true;
    const reply = await ask(op, request);
    busy = false;
    show(reply, request);
    if (queued) {
      const again = queued;
      queued = undefined;
      void send(again);
    }
  };
  return (request: Q) => void send(request);
}
