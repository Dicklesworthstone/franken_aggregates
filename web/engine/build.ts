/**
 * Builds the site's two WebAssembly programs, engine.rs and bench.rs, from the repository's own
 * libraries.
 *
 * The product workspace has a closed list of crates, so neither is one: cargo builds
 * `fquarry-core`, `fquarry-ledger` and `fquarry-verify` for wasm32-wasip1 from the workspace's own
 * Cargo.lock, and rustc compiles these files against the libraries cargo reports.
 */
import { copyFileSync, existsSync, mkdirSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { tmpdir } from "node:os";

const here = import.meta.dir;
const repo = resolve(here, "../..");
// The workspace pins `stable`; this is the stable release that has the wasm target here.
const toolchain = process.env.ENGINE_TOOLCHAIN ?? "1.100.0";
const scratch = process.env.TMPDIR ?? tmpdir();
const target = join(process.env.RCH_TARGET_BASE ?? scratch, "fquarry_web_target");
const triple = "wasm32-wasip1";
const env = { ...process.env, RUSTUP_TOOLCHAIN: toolchain };

async function run(cmd: string[], cwd: string) {
  const p = Bun.spawn(cmd, { cwd, env, stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text(), p.exited]);
  if (code !== 0) throw Error(`${cmd.slice(0, 4).join(" ")} … exited ${code}\n${err.slice(-6000)}\n${out.slice(-2000)}`);
  return out;
}

// rch builds a project outside its canonical root on the local lane, where the wasm target is
// installed; so cargo runs from a neutral directory.
const messages = await run(
  // prettier-ignore
  ["rch", "exec", "--", "cargo", "build", "--locked", "--release", "--lib", "--target", triple,
    "--manifest-path", join(repo, "Cargo.toml"), "--target-dir", target,
    "-p", "fquarry-core", "-p", "fquarry-ledger", "-p", "fquarry-verify", "--message-format", "json"],
  scratch,
);
const libs = new Map<string, string>();
const dirs = new Set<string>(); // cargo gives every crate its own output directory
for (const line of messages.split("\n")) {
  if (!line.startsWith("{")) continue;
  const m = JSON.parse(line);
  if (m.reason !== "compiler-artifact") continue;
  for (const f of m.filenames) dirs.add(dirname(f));
  if (!m.target.kind.includes("lib")) continue;
  const lib = m.filenames.find((f: string) => f.endsWith(".rlib") && f.includes(triple));
  if (lib) libs.set(m.target.name.replaceAll("-", "_"), lib);
}
const externs = ["fquarry_core", "fquarry_ledger", "fquarry_verify", "fquarry_wire", "serde_json"].flatMap((name) => {
  const lib = libs.get(name);
  if (!lib) throw Error(`cargo did not report a library for ${name}`);
  return ["--extern", `${name}=${lib}`];
});

const dist = join(here, "dist");
mkdirSync(dist, { recursive: true });
/** One program from one Rust file: compiled, shrunk and left where the site picks it up. */
async function program(name: string) {
  const raw = join(target, `${name}.wasm`);
  await run(
    // prettier-ignore
    ["rustc", "--edition", "2024", "--crate-name", name, "--crate-type", "bin", "--target", triple,
      "-C", "opt-level=s", "-C", "panic=abort", "-C", "strip=symbols", "-C", "overflow-checks=on", "-D", "warnings",
      "-F", "unsafe_code", ...[...dirs].flatMap((d) => ["-L", `dependency=${d}`]), ...externs,
      "-o", raw, join(here, `${name}.rs`)],
    scratch,
  );
  const out = join(dist, `${name}.wasm`);
  if (Bun.which("wasm-opt")) {
    // prettier-ignore
    await run(["wasm-opt", "-Oz", "--enable-bulk-memory", "--enable-sign-ext", "--enable-nontrapping-float-to-int",
      "--enable-mutable-globals", "--enable-multivalue", "--enable-reference-types", raw, "-o", out], scratch);
  } else copyFileSync(raw, out);
  if (!existsSync(out)) throw Error(`${name}.wasm was not written`);
  return `${out.slice(dirname(repo).length + 1)}: ${(statSync(out).size / 1024).toFixed(0)} KB`;
}
// The bench carries every fixture, so it is a program of its own that the page fetches on request.
console.log((await Promise.all(["engine", "bench"].map(program))).join("\n"));
