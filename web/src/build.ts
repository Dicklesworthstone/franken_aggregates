/** Builds the site into out/: the engine, the scripts, one page for the whole and one for each chapter. */
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { benchPath, enginePath } from "./answers";
import { checks, demos } from "./demos";
import { file as forecastFile } from "./forecasts";
import { chapters, foot, home, index, nav } from "./home";
import { origin, shell, type Shell } from "./layout";
import { machines } from "./machines";
import { icon, plain, title } from "./parts";
import { files as quarryFiles } from "./quarries";

const root = resolve(import.meta.dir, "..");
const out = resolve(root, process.env.OUT_DIR ?? "out");
const emitted = new Set<string>();
function emit(path: string, data: string | Uint8Array) {
  const name = path.replace(/^\//, "");
  const dest = join(out, name);
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, data);
  emitted.add(name);
}
const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);
const walk = (dir: string): string[] =>
  existsSync(dir) ? readdirSync(dir).flatMap((n) => (statSync(join(dir, n)).isDirectory() ? walk(join(dir, n)) : [join(dir, n)])) : [];

/* ---------- Engine and scripts ---------- */
// Everything here is content-hashed, so a deploy never mixes two versions.
const engine = readFileSync(enginePath);
const wasm = `/wasm/engine.${hash(engine)}.wasm`;
emit(wasm, engine);
const bench = readFileSync(benchPath);
const benchWasm = `/wasm/bench.${hash(bench)}.wasm`;
emit(benchWasm, bench);

async function bundle(entry: string, options: Partial<Parameters<typeof Bun.build>[0]>) {
  const built = await Bun.build({
    target: "browser",
    format: "esm",
    minify: !process.env.READABLE,
    naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
    ...options,
    entrypoints: [join(root, entry)],
  });
  if (!built.success) throw new AggregateError(built.logs, `${entry} did not bundle`);
  let main = "";
  for (const file of built.outputs) {
    const path = `/assets/${file.path.replace(/^\.?\//, "")}`;
    if (file.kind === "entry-point") main = path;
    emit(path, new Uint8Array(await file.arrayBuffer()));
  }
  return main;
}
const worker = await bundle("src/client/engine-worker.ts", {});
// What moves the pictures. `--still` builds without it, and then nothing in them moves.
const still = process.argv.includes("--still");
let [motionWasm, motionWorker, plantState, groundWaves, loaderRound] = ["", "", "", "", ""];
if (!still) {
  const motion = readFileSync(join(root, "engine/dist/motion_bg.wasm"));
  motionWasm = `/wasm/motion.${hash(motion)}.wasm`;
  emit(motionWasm, motion);
  motionWorker = await bundle("src/client/motion-worker.ts", {});
  const settled = readFileSync(join(root, "engine/dist/plant.bin"));
  plantState = `/data/plant.${hash(settled)}.bin`;
  emit(plantState, settled);
  const ground = readFileSync(join(root, "engine/dist/ground.bin"));
  groundWaves = `/data/ground.${hash(ground)}.bin`;
  emit(groundWaves, ground);
  const dug = readFileSync(join(root, "engine/dist/dig.bin"));
  loaderRound = `/data/dig.${hash(dug)}.bin`;
  emit(loaderRound, dug);
}
// Each module in src/figures/ draws the figure of the same name; lib.ts and _*.ts are shared.
const figureDir = join(root, "src/figures");
const names = readdirSync(figureDir).filter((f) => f.endsWith(".ts") && !f.startsWith("_") && f !== "lib.ts");
const client = await bundle("src/client/home.ts", {
  splitting: true,
  define: { ENGINE_WASM: JSON.stringify(wasm), BENCH_WASM: JSON.stringify(benchWasm), ENGINE_WORKER: JSON.stringify(worker), MOTION_WASM: JSON.stringify(motionWasm), MOTION_WORKER: JSON.stringify(motionWorker), PLANT_STATE: JSON.stringify(plantState), GROUND_WAVES: JSON.stringify(groundWaves), LOADER_ROUND: JSON.stringify(loaderRound) },
  plugins: [
    {
      name: "figures",
      setup(b) {
        b.onResolve({ filter: /^virtual:figures$/ }, () => ({ path: "virtual:figures", namespace: "figures" }));
        b.onLoad({ filter: /.*/, namespace: "figures" }, () => ({
          loader: "js",
          contents: `export const figures = {${names.map((n) => `${JSON.stringify(n.slice(0, -3))}: () => import(${JSON.stringify(join(figureDir, n))})`).join(",")}};`,
        }));
      },
    },
  ],
});

/* ---------- Files ---------- */
for (const dir of ["static", "media"]) {
  for (const file of walk(join(root, dir))) {
    if (file.endsWith(".DS_Store")) continue;
    emit(dir === "static" ? relative(join(root, dir), file) : relative(root, file), readFileSync(file));
  }
}
for (const [name, pkg, file] of [
  ["inter", "inter", "inter-latin-opsz-normal"],
  ["mono", "jetbrains-mono", "jetbrains-mono-latin-wght-normal"],
] as const) {
  const dir = join(root, "node_modules/@fontsource-variable", pkg);
  emit(`fonts/${name}.woff2`, readFileSync(join(dir, "files", `${file}.woff2`)));
  emit(`fonts/${pkg}-license.txt`, readFileSync(join(dir, "LICENSE")));
}
// The state outlines in the page are drawn from us-atlas.
emit("data/us-atlas-license.txt", readFileSync(join(root, "node_modules/us-atlas/LICENSE")));
for (const [path, data] of [...quarryFiles, forecastFile]) emit(path, data);

/* ---------- Pages ---------- */
const version = (file: string) => `${file}?v=${hash(readFileSync(join(out, file)))}`;
/** Link previews are pictured by share.ts: <id>.jpg at 1200x630, and <id>-x.jpg at 1200x600 for X. */
const share = (id: string, alt: string): Shell["share"] => {
  const at = (tail: string) => {
    const file = [id, "home"].map((n) => `/media/share/${n}${tail}.jpg`).find((f) => existsSync(join(out, f)));
    return file ? version(file) : `/media/share/home${tail}.jpg`;
  };
  return { og: at(""), x: at("-x"), alt };
};
const found = JSON.stringify(index());
const indexed = `/assets/index-${hash(found)}.json`;
emit(indexed, found);
const js = `<script>document.documentElement.classList.add("js")</script>`;
const head = `${js}<link rel="modulepreload" href="${client}"><script type="module" src="${client}" onerror="document.documentElement.classList.remove('js')"></script>`;
const page = (o: Omit<Shell, "version">) => emit(o.path === "/404/" ? "404.html" : `${o.path}index.html`, shell({ ...o, version }));
const body = home();
page({
  path: "/",
  title: "FrankenAggregates · Know what the next ton is worth",
  share: share("home", "A quarry yard at dusk with four stockpiles, each marked with what one more ton of it would add."),
  body,
  nav,
  foot,
  head,
  index: indexed,
});
for (const c of chapters) {
  page({ path: `/${c.id}/`, title: plain(c.title).replace(/\.$/, ""), description: c.blurb, share: share(c.id, `${plain(c.title)} ${c.tiles.map((t) => `${t.label}: ${t.value}`).join(". ")}.`), body, nav, foot, head, index: indexed, start: c.id });
}
for (const d of [...demos.map((d) => ({ ...d, alt: `${plain(d.title)} ${d.value} ${d.note}.` })), { ...machines, alt: plain(machines.title) }, { ...checks, alt: plain(checks.title) }]) {
  page({ path: `/${d.id}/`, title: plain(d.title).replace(/\.$/, ""), description: d.blurb, share: share(d.id, d.alt), body, nav, foot, head, index: indexed, start: d.id });
}
page({
  path: "/404/",
  title: "Page not found",
  share: share("home", "FrankenAggregates"),
  foot,
  head: js,
  body: `<section class="missing"><div class="wrap"><h1 class="d1">${title("Nothing in *this pile*.")}</h1><p class="lede">There’s no page at this address. It may have moved, or the link may have lost a letter.</p><div class="cta"><a class="btn go" href="/">Back to the yard${icon("right")}</a></div></div></section>`,
});

const urls = ["/", ...demos.map((d) => `/${d.id}/`), `/${machines.id}/`, `/${checks.id}/`, ...chapters.map((c) => `/${c.id}/`)].map((p) => `<url><loc>${origin}${p}</loc></url>`).join("");
emit("sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${urls}</urlset>`);
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
emit(
  "_headers",
  `/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n${["/assets/*", "/fonts/*", "/wasm/*"]
    .map((p) => `${p}\n  Cache-Control: public, max-age=31536000, immutable\n`)
    .join("")}`,
);

// Nothing here deletes. A file left by an earlier build is listed instead, and never uploaded. The exception is for
// readers who have the page open while a new version goes up: it still asks for its own scripts and data, whose names
// carry a digest. Those of the last builds before this one, over three days, stay where they are.
const old = walk(out)
  .map((f) => ({ f: relative(out, f), at: statSync(f).mtimeMs }))
  .filter(({ f }) => !emitted.has(f) && f !== ".assetsignore");
const parts = old.filter(({ f }) => /^(assets|data|wasm)\/.+[-.][0-9a-z]{8,10}\.\w+$/.test(f));
const since = parts.reduce((last, { at }) => Math.max(last, at), 0) - 3 * 24 * 3600e3;
const kept = new Set(parts.filter(({ at }) => at > since));
const stale = old.filter((o) => !kept.has(o)).map(({ f }) => f);
writeFileSync(join(out, ".assetsignore"), [".assetsignore", ...stale].join("\n") + "\n");
console.log(`Built ${emitted.size} files into ${relative(root, out)}/ (from earlier builds, ${kept.size} are kept for open pages and ${stale.length} ignored).`);
