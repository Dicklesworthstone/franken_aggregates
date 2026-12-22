/**
 * Builds the program that moves the site's 3D scenes: the Rust in this folder on frankensim's
 * rigid-body, linkage, contact and gear crates, for the browser.
 *
 *   bun engine/motion/build.ts            compile, shrink, and settle the plant
 *   bun engine/motion/build.ts --settle   only run the plant until it is full again
 *
 * frankensim is never a dependency of the product. Its sources are exported at the commits below into
 * scratch space, beside the runtime it is written on, and a throwaway cargo project there compiles
 * these files. The project sits inside the frankensim export because rch sends a workspace whole only
 * when the build starts from it, and one of its build scripts reads a file at the workspace root.
 */
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const here = import.meta.dir;
const siblings = resolve(here, "../../../..");
const dist = join(here, "../dist");
const base = join(process.env.RCH_TARGET_BASE ?? process.env.TMPDIR ?? tmpdir(), "fquarry_motion");

const SOURCES: Record<string, [commit: string, ...paths: string[]]> = {
  // prettier-ignore
  frankensim: ["8922a0e52085390339368071a2e3ce07b5b1fbee", "Cargo.toml", "Cargo.lock", "constellation.lock", "LICENSE", "rust-toolchain.toml", ".cargo", ".rchignore", "crates", "data/matdb", "xtask", "tools", "examples", "ios"],
  asupersync: ["003a6c33a71333bdd43f2662f9f3f3274907eed5"],
};
/** Parts of asupersync that nothing reads when it is built as a library. */
const UNREAD = ["fuzz", "artifacts", "docs", "refactor", "formal", "packages", "skills", ".claude", "tests/conformance", "tests/fixtures", "tests/artifacts", "tests/snapshots"];
const CRATES = ["fs-mbd", "fs-machine", "fs-contact", "fs-query", "fs-tribo", "fs-ga", "fs-math", "fs-time"];
const MANIFEST = `[package]
name = "motion"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[lib]
path = "src/lib.rs"
crate-type = ["cdylib"]

[dependencies]
${CRATES.map((c) => `${c} = { path = "../../crates/${c}" }`).join("\n")}
wasm-bindgen = "=0.2.128"
asupersync = { path = "../../../asupersync", default-features = false, features = ["wasm-browser-prod"] }
getrandom = { version = "0.4", features = ["wasm_js"] }

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
debug = false

[lints.rust]
unsafe_code = "forbid"
`;

async function run(cmd: string[], cwd = base) {
  // prettier-ignore
  const env = { ...process.env, RCH_QUEUE_WHEN_BUSY: "1", RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS: "7200" };
  const p = Bun.spawn(cmd, { cwd, env, stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text(), p.exited]);
  if (code !== 0) throw Error(`${cmd.slice(0, 4).join(" ")} … exited ${code}\n${err.slice(-6000)}\n${out.slice(-2000)}`);
}

async function compile() {
  mkdirSync(base, { recursive: true });
  await Promise.all(
    Object.entries(SOURCES).map(async ([name, [commit, ...paths]]) => {
      const to = join(base, name);
      const mark = join(base, `${name}.commit`);
      if (existsSync(mark) && readFileSync(mark, "utf8") === commit) return;
      if (existsSync(to)) throw Error(`${to} holds another commit; move it away first`);
      mkdirSync(to);
      const tar = join(base, `${name}.tar`);
      await run(["git", "-C", join(siblings, name), "archive", "-o", tar, commit, ...paths]);
      await run(["tar", "-xf", tar, "-C", to]);
      writeFileSync(mark, commit);
    }),
  );
  const app = join(base, "frankensim/apps/motion");
  mkdirSync(join(app, "src"), { recursive: true });
  writeFileSync(join(app, "Cargo.toml"), MANIFEST);
  copyFileSync(join(here, "motion.lock"), join(app, "Cargo.lock"));
  for (const f of readdirSync(here)) if (f.endsWith(".rs")) copyFileSync(join(here, f), join(app, "src", f));
  // Most of frankensim is not linked, and sending it to a busy worker takes longer than rch waits.
  // rch wants every crate that the ones it sends name by path, so those left out leave the list of
  // members, the test-only dependencies and the optional ones too. None of that is in motion.lock.
  const linked = new Set([...readFileSync(join(here, "motion.lock"), "utf8").matchAll(/^name = "(.+)"$/gm)].map((m) => m[1]!));
  const [ignore, root] = [join(base, "frankensim/.rchignore"), join(base, "frankensim/Cargo.toml")];
  const [mark, given] = ["\n# Not linked by apps/motion\n", existsSync(ignore) ? readFileSync(ignore, "utf8") : ""];
  const all = readdirSync(join(base, "frankensim/crates")).sort();
  writeFileSync(ignore, given.split(mark)[0] + mark + all.filter((c) => !linked.has(c)).map((c) => `/crates/${c}/\n`).join(""));
  const own = join(base, "asupersync/.rchignore");
  writeFileSync(own, readFileSync(own, "utf8").split(mark)[0] + mark + UNREAD.map((d) => `/${d}\n`).join(""));
  const members = `members = [\n${all.filter((c) => linked.has(c)).map((c) => `    "crates/${c}",\n`).join("")}]`;
  writeFileSync(root, readFileSync(root, "utf8").replace(/^members = \[[^\]]*^\]/m, members));
  for (const c of all.filter((name) => linked.has(name))) {
    const file = join(base, "frankensim/crates", c, "Cargo.toml");
    const gone = new Set<string>();
    const lean = `${readFileSync(file, "utf8").trimEnd()}\n`
      .replace(/^\[(?:target\.[^\]]*\.)?dev-dependencies(?:\.[^\]]*)?\][^\n]*\n(?:(?!\[)[^\n]*\n)*/gm, "")
      .replace(/^([\w-]+) = \{ path = [^\n]*optional = true[^\n]*\n/gm, (line, name) => (linked.has(name) || !gone.add(name) ? line : ""))
      .replace(/"dep:([\w-]+)"(?:, )?/g, (use, name) => (gone.has(name) ? "" : use));
    writeFileSync(file, lean);
  }
  const target = join(base, "target");
  // prettier-ignore
  await run(["rch", "exec", "--", "env", "RUSTUP_TOOLCHAIN=nightly-2026-07-06", "FRANKENSIM_DEPGRAPH_SALT=frankensim-workspace-dev-v1",
    "cargo", "build", "-j", "2", "--locked", "--release", "--target", "wasm32-unknown-unknown", "--manifest-path", "apps/motion/Cargo.toml", "--target-dir", target], join(base, "frankensim"));
  const pkg = join(base, "pkg");
  await run(["wasm-bindgen", "--target", "web", "--out-dir", pkg, join(target, "wasm32-unknown-unknown/release/motion.wasm")]);
  await install(pkg);
}

/** Shrinks what wasm-bindgen made and leaves it where the site picks it up. */
async function install(pkg: string) {
  mkdirSync(dist, { recursive: true });
  for (const f of ["motion.js", "motion.d.ts"]) copyFileSync(join(pkg, f), join(dist, f));
  const [raw, out] = [join(pkg, "motion_bg.wasm"), join(dist, "motion_bg.wasm")];
  if (Bun.which("wasm-opt")) {
    // prettier-ignore
    await run(["wasm-opt", "-O3", "--enable-bulk-memory", "--enable-sign-ext", "--enable-nontrapping-float-to-int",
      "--enable-mutable-globals", "--enable-multivalue", "--enable-reference-types", raw, "-o", out], pkg);
  } else copyFileSync(raw, out);
  console.log(`motion_bg.wasm: ${(statSync(out).size / 1024).toFixed(0)} KB`);
}

/** Runs the crushing line from empty until its belts carry a steady load, and keeps every stone in it. */
async function settle() {
  const { init, plant } = await import("../../src/client/motion-worker");
  const { SPLIT } = await import("../../src/figures/_fine");
  const { FULL, KIN } = await import("../../src/figures/_plan");
  const { family } = await import("../../src/figures/_stone");
  await init({ module_or_path: readFileSync(join(dist, "motion_bg.wasm")) });
  const line = plant(family(KIN.seed, KIN.whole, SPLIT));
  const from = performance.now();
  for (let t = 0; t < FULL.seconds; t++) line.run(1, { feed: FULL.feed });
  const all = line.all();
  writeFileSync(join(dist, "plant.bin"), new Uint8Array(all.buffer, all.byteOffset, all.byteLength));
  // How many rows follow, then fifteen numbers for each; a row without a shape is a reading of the belt scales.
  const stones = Array.from({ length: all[0]! }, (_, i) => all[1 + i * 15]!).filter((shape) => shape >= 0).length;
  console.log(`plant.bin: ${stones} stones after ${FULL.seconds} s, worked out in ${((performance.now() - from) / 1000).toFixed(0)} s`);
}

const pkg = process.argv.indexOf("--pkg");
if (pkg > 0) await install(resolve(process.argv[pkg + 1]!));
else if (!process.argv.includes("--settle")) await compile();
await settle();
