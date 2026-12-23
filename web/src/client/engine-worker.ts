/** Runs the engine off the main thread, so a figure's arithmetic never drops a frame of another. */
import { again } from "./again";
import { run } from "./wasi";

const modules = new Map<string, Promise<WebAssembly.Module>>();
async function load(url: string) {
  try {
    return await WebAssembly.compileStreaming(fetch(url));
  } catch {
    // A server that sends the wrong type: compile from the bytes instead.
    return WebAssembly.compile(await (await fetch(url)).arrayBuffer());
  }
}
self.onmessage = async (event: MessageEvent<{ id: number; url: string; request?: string }>) => {
  const { id, url, request } = event.data;
  try {
    if (!modules.has(url)) modules.set(url, again(() => load(url)));
    const compiled = await modules.get(url)!;
    if (request === undefined) return;
    const t = performance.now();
    const reply = JSON.parse(await run(compiled, request));
    reply.ms = performance.now() - t;
    postMessage({ id, reply });
  } catch (error) {
    modules.delete(url);
    postMessage({ id, reply: { ok: false, error: String(error) } });
  }
};
