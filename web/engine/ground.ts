/**
 * How the ground moves around one blast hole, worked out by the motion program (frankensim) and written down
 * for the page, which adds up a shot from it. It takes minutes, so it is done here once.
 *
 *   bun engine/ground.ts           every section of the hole, side by side, then writes dist/ground.bin
 *   bun engine/ground.ts <section>  one of them, to standard output
 *
 * MOTION names another folder that holds motion.js and motion_bg.wasm, and OUT another file to write.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { type Ground, KEPT, pack, SECTIONS, waves } from "../src/figures/_shake";

const dist = join(import.meta.dir, "dist");
const folder = resolve(process.env.MOTION ?? dist);
/** Depth of the hole's foot below the soil: 6 ft of soil stripped, 26 ft of bench, 3 ft below the floor. */
const FOOT_DOWN = (6 + 26 + 3) * 0.3048;
const only = process.argv[2];

if (only !== undefined) {
  const { default: init, Quake } = await import(join(folder, "motion.js"));
  await init({ module_or_path: readFileSync(join(folder, "motion_bg.wasm")) });
  const make = (r: Float64Array, z: Float64Array, layers: Float64Array, fade: number): Ground => new Quake(r, z, layers, fade);
  for (const { out, up } of waves(make, FOOT_DOWN, [Number(only)])) {
    const both = new Float32Array(out.length * 2);
    both.set(out, 0);
    both.set(up, out.length);
    process.stdout.write(new Uint8Array(both.buffer));
  }
} else {
  const from = performance.now();
  const n = KEPT.places * KEPT.moments;
  const all = await Promise.all(
    Array.from({ length: SECTIONS }, async (_, section) => {
      const p = Bun.spawn([process.execPath, import.meta.path, String(section)], { stdout: "pipe", stderr: "inherit" });
      const said = await new Response(p.stdout).arrayBuffer();
      if ((await p.exited) !== 0) throw Error(`section ${section} did not finish`);
      const both = new Float32Array(said);
      if (both.length !== 2 * n) throw Error(`section ${section} gave ${both.length} numbers, not ${2 * n}`);
      return { out: both.slice(0, n), up: both.slice(n) };
    }),
  );
  const file = pack(all);
  writeFileSync(process.env.OUT ?? join(dist, "ground.bin"), file);
  console.log(`ground.bin: ${SECTIONS} sections, ${(file.length / 1024).toFixed(0)} KB, in ${((performance.now() - from) / 1000).toFixed(0)} s`);
}
