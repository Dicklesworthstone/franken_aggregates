/** The filing's drawing and words, shared by the build and the figure. Bands are in millions of tons. */
import { grouped } from "../money";
import { FILING } from "./open";
import type { Filing } from "./ops";

const STEPS = [-3, -2, -1, 0, 1, 2, 3] as const;
const ROWS = ["Tons, as printed", ...FILING.lines.map((l) => l.name)];
const whole = (millions: string) => grouped(Math.round(Number(millions) * 1e6));
const rate = (line: number, step: number) => (Number(FILING.lines[line]!.rate) + step / 100).toFixed(2);
const tons = (step: number) => (Number(FILING.tons) + step / 10).toFixed(1);

/** One row of last digits to try. Once the engine has answered, the ones that agree with everything else are lit. */
export const digits = (row: number, step: number, near?: boolean[]) =>
  STEPS.map((s) => {
    const text = row ? `$${rate(row - 1, s)}` : tons(s);
    // The engine tries steps from wherever the row stands now.
    const fits = near?.[s - step + 3];
    return `<button type="button" data-row="${row}" data-step="${s}" aria-pressed="${s === step}"${fits === undefined ? "" : ` class="${fits ? "fits" : "cant"}"`} aria-label="${text}${fits === undefined ? "" : fits ? ", agrees" : ", can’t be true"}">${text}</button>`;
  }).join("");

export function filingFinding(f: Filing): { ok: boolean; head: string; why: string } {
  if (f.joint) {
    const k = 100_000 / Number(f.width_tons);
    return {
      ok: true,
      head: `${whole(f.joint[0])} to ${whole(f.joint[1])}`,
      why: `The report rounds to the nearest 100,000 tons. Read together, its figures leave a window of ${grouped(f.width_tons)}${k >= 2 ? `, ${Math.round(k)} times sharper than the printed number` : ""}.`,
    };
  }
  const who = f.culprits.map((i) => (i ? `${FILING.lines[i - 1]!.name.toLowerCase()} per ton` : "the tonnage"));
  return {
    ok: false,
    head: "No tonnage fits",
    why: who.length === 1 ? `The other figures all agree, so ${who[0]} is the one that’s off.` : who.length ? `The model names the figures that could settle it: ${who.join(", ")}.` : "No single correction makes these figures agree.",
  };
}

const INK = "#1d1a13";
const COLOURS = ["#5a5344", "#1d6fa5", "#b4541b", "#6b4fa8"];
/** Four bands on one scale: the tonnages each printed figure allows, and the sliver they share. */
export function filingChart(f: Filing, w: number, view = domain(f)) {
  const small = w < 620;
  const [rowH, top] = small ? [56, 34] : [52, 36];
  const left = small ? 0 : 210;
  const [lo, hi] = view;
  const x = (v: number) => left + ((v - lo) / (hi - lo)) * (w - left);
  const base = top + ROWS.length * rowH;
  const n = (v: number) => v.toFixed(1);
  let out = "";
  const step = (hi - lo) / (small ? 3 : 5);
  const tick = [0.02, 0.05, 0.1, 0.2, 0.5, 1].find((t) => t >= step * 0.7) ?? 1;
  for (let v = Math.ceil(lo / tick) * tick; v <= hi; v += tick) {
    if (x(v) < left + 20 || x(v) > w - 20) continue;
    out += `<path d="M${n(x(v))} ${top - 8}V${base}" stroke="${INK}" stroke-opacity=".13"/><text x="${n(x(v))}" y="${base + 20}" text-anchor="middle" font-size="12.5" fill="#5f5745" font-family="JetBrains Mono, monospace">${v.toFixed(tick < 0.1 ? 2 : 1)}M</text>`;
  }
  f.bands.forEach(([a, b], i) => {
    const y = top + i * rowH;
    const [x0, x1] = [Math.max(left, x(Number(a))), Math.min(w, x(Number(b)))];
    const bad = f.culprits.includes(i);
    out += `<text x="0" y="${small ? y + 13 : y + 26}" font-size="${small ? 13 : 14.5}" font-weight="650" fill="${INK}">${ROWS[i]!}</text>`;
    const [by, bh] = small ? [y + 21, 24] : [y + 6, 30];
    if (x1 > x0) out += `<rect x="${n(x0)}" y="${by}" width="${n(x1 - x0)}" height="${bh}" rx="5" fill="${bad ? "#c8372b" : COLOURS[i]}" fill-opacity=".85"/>`;
  });
  if (f.joint) {
    const [a, b] = f.joint.map((v) => x(Number(v))) as [number, number];
    const mid = Math.min(w - 78, Math.max(left + 78, (a + b) / 2));
    out += `<rect x="${n(a)}" y="${top - 10}" width="${n(Math.max(3, b - a))}" height="${base - top + 14}" rx="3" fill="#c6f000" fill-opacity=".7" stroke="#3b4a00" stroke-width="1.5"/><text x="${n(mid)}" y="${top - 18}" text-anchor="middle" font-size="13.5" font-weight="750" fill="#3b4a00">${grouped(f.width_tons)} tons wide</text>`;
  }
  out += `<text x="${left}" y="${base + 44}" font-size="13" fill="#5f5745">${small ? "Tonnages that round to each printed figure" : "Tons shipped in the year that would round to each printed figure"}</text>`;
  return { h: base + 54, svg: out };
}
/** Wide enough for every band, with a little air. */
export function domain(f: Filing): [number, number] {
  const all = f.bands.flat().map(Number);
  const [lo, hi] = [Math.min(...all), Math.max(...all)];
  const pad = (hi - lo) * 0.06;
  return [lo - pad, hi + pad];
}
