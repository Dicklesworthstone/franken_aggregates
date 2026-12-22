/**
 * Puts what the jaw crusher makes through the square openings of a published size chart, on the page's own
 * modules. `motion.test.ts` checks the sizes against the chart and `measure.ts` writes them down for the page.
 */
import { f64, FINE, HAND, mill, TPH } from "../src/client/motion-worker";
import { passes } from "../src/figures/_fine";
import { FEED, FULL, JAW, KIN } from "../src/figures/_plan";
import { corners, type P3, type Solid } from "../src/figures/_stone";
import { JAW_PRODUCT, ROCK_FACTS } from "../src/measured";

/** The narrowest square hole that a solid goes through, found by looking along it four hundred ways. */
export function hole(solid: Solid) {
  const points = corners(solid);
  const dot = (a: P3, b: P3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  let best = Infinity;
  for (let i = 0; i < 400; i++) {
    const z = 1 - (i + 0.5) / 400;
    const [a, r] = [i * 2.39996323, Math.sqrt(1 - z * z)];
    const n: P3 = [Math.cos(a) * r, Math.sin(a) * r, z];
    const side: P3 = Math.abs(n[0]) < 0.8 ? [0, -n[2], n[1]] : [-n[2], 0, n[0]];
    const long = Math.hypot(...side);
    const u: P3 = [side[0] / long, side[1] / long, side[2] / long];
    const v: P3 = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]];
    const flat = points.map((p) => [dot(p, u), dot(p, v)] as const);
    for (let k = 0; k < 18; k++) {
      const [c, s] = [Math.cos((k * Math.PI) / 36), Math.sin((k * Math.PI) / 36)];
      const [e, f] = [flat.map(([x, y]) => x * c + y * s), flat.map(([x, y]) => y * c - x * s)];
      best = Math.min(best, Math.max(Math.max(...e) - Math.min(...e), Math.max(...f) - Math.min(...f)));
    }
  }
  return best;
}

/** For each opening of the chart, in: percent of the chart's product that goes through it, and of the twin's. */
export type Sieved = [open: number, chart: number, here: number][];
/**
 * Runs the crusher for `lead` seconds and then for `secs` that count. `full`: rock falls in whenever the heap drops
 * below the tops of the jaws. Otherwise it comes over the feeder at the plant's rate, as on the page. `rate` is what
 * went through, in metric tons an hour.
 */
export function crushed(kin: Parameters<typeof mill>[0] & { solids: Solid[]; fine: number[] }, full: boolean, lead: number, secs: number): { sizes: Sieved; rate: number } {
  const { front, feed, out } = mill(kin);
  const top = JAW.shaft[1] + 0.25;
  const drop = full ? front.pour(0, f64([-1.15, top + 0.75, -0.35], [-0.72, top + 1.05, 0.35], [0, -1, 0]), FEED.small, FEED.large, 0, KIN.whole - 1) : feed;
  if (!full) front.rate(drop, FULL.feed * TPH);
  const holes = kin.solids.map(hole);
  const weight = (size: number) => ROCK_FACTS.density.value * size ** 3;
  const through = JAW_PRODUCT.map(([over]) => ({ over, kg: 0 }));
  const count = (kg: (open: number) => number) => through.forEach((row) => (row.kg += kg(row.over * 0.0254)));
  let passed = 0;
  const step = 5 * HAND;
  for (let i = 0; i < Math.round((lead + secs) / step); i++) {
    if (full) {
      const s = front.stones();
      let high = -9;
      for (let k = 0; k < s.length; k += 11) if (s[k + 3]! > -1.3 && s[k + 4]! < top + 0.55) high = Math.max(high, s[k + 4]!);
      front.rate(drop, high < top ? 420 : 0);
    }
    front.run(Math.round(step / FINE));
    const [gone, broken] = [out(), front.breaks()];
    if (i * step < lead) continue;
    for (let k = 0; k < gone.length; k += 15) {
      const [shape, size] = [gone[k]!, gone[k + 1]!];
      passed += weight(size);
      count((open) => (holes[shape]! * size <= open ? weight(size) : 0));
    }
    // Of each stone that broke, the part too fine to follow is spread over the sizes that the crushing tests gave.
    for (let k = 0; k < broken.length; k += 5) {
      const [size, crumbs] = [broken[k + 3]!, kin.fine[broken[k + 4]!]!];
      passed += weight(size) * crumbs;
      count((open) => weight(size) * Math.min(crumbs, passes(open / size)));
    }
  }
  let chart = 100;
  const sizes = through.map(({ over, kg }, i) => {
    const row: Sieved[number] = [over, chart, Number(((100 * kg) / passed).toFixed(1))];
    chart -= JAW_PRODUCT[i]![2].value;
    return row;
  });
  return { sizes, rate: Math.round((passed / secs) * 3.6) };
}
