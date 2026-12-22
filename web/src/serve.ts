/** Serves out/ the way the Worker does: index.html for folders, the 404 page otherwise, typed WebAssembly. */
import { existsSync, statSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

export const out = resolve(import.meta.dir, "..", process.env.OUT_DIR ?? "out");
export function serve(port: number) {
  return Bun.serve({
    port,
    fetch(request) {
      const path = normalize(join(out, decodeURIComponent(new URL(request.url).pathname)));
      if (path !== out && !path.startsWith(out + "/")) return new Response("Not found", { status: 404 });
      const file = [path, join(path, "index.html")].find((f) => existsSync(f) && statSync(f).isFile());
      if (!file) return new Response(Bun.file(join(out, "404.html")), { status: 404, headers: { "content-type": "text/html; charset=utf-8" } });
      return new Response(Bun.file(file), { headers: { "cache-control": "no-store", ...(file.endsWith(".wasm") && { "content-type": "application/wasm" }) } });
    },
  });
}
if (import.meta.main) console.log(`Serving ${out} at ${serve(Number(process.env.PORT ?? 8847)).url}`);
