/**
 * The strip a seismograph beside the house would write: ground speed toward the shot and up, and the lean of
 * the house's walls, drawn as far as the shot clock has come. It reads the same record that moves the house.
 * There is no line for sideways motion: the ground in `_shake` is the same all round a hole, so it has none,
 * where a real shot has some.
 */
import { HOUSE_FACTS as H } from "../measured";
import { stretch } from "./_shake";
import type { Felt } from "./_shaken3d";
import { clamp, fit, INK, mono } from "./lib";

const INCH = 0.0254;
/** Milliseconds from edge to edge. */
export const LONG = 600;
const ROWS = [
  ["Toward the shot", "#6fc8ff"],
  ["Up and down", "#ffb35c"],
] as const;

/** The record turned to face the shot, in/s, with its peaks and the most the walls stretch. */
export function reading(is: Felt, bearing: number) {
  const [cos, sin] = [Math.cos(bearing), Math.sin(bearing)];
  const [x, up, z] = is.speed as [Float32Array, Float32Array, Float32Array];
  const lines = [x.map((v, i) => (v * cos + z[i]! * sin) / INCH), up.map((v) => v / INCH)];
  let [most, row, when] = [0, 0, 0];
  lines.forEach((l, r) => l.forEach((v, i) => Math.abs(v) > most && ([most, row, when] = [Math.abs(v), r, i])));
  const lean = is.leans[0]!.map((v, i) => (v * cos + is.leans[1]![i]! * sin) * 1000);
  const walls = Math.max(...is.leans.map((l) => l.reduce((m, v) => Math.max(m, Math.abs(v)), 0)));
  return { lines, lean, most, row, when, strain: stretch(walls) };
}
export type Reading = ReturnType<typeof reading>;

/** A round number at least `v`. */
const nice = (v: number) => {
  const ten = 10 ** Math.floor(Math.log10(v));
  return Number((ten * [1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10].find((k) => k * ten >= v * 0.999)!).toPrecision(2));
};

export function strip(canvas: HTMLCanvasElement, poke: () => void) {
  let [w, h] = [0, 0];
  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    poke();
  });
  return (is: Reading | undefined, ms: number) => {
    if (!w) return;
    const small = w < 560;
    ctx.clearRect(0, 0, w, h);
    const left = small ? 0 : 128;
    const wide = w - left - (small ? 0 : 8);
    const axis = h - 22;
    const x = (t: number) => left + (t / LONG) * wide;
    const rows = 3;
    const tall = (axis - 6) / rows;
    const scale = nice(Math.max(0.05, is?.most ?? 0.2));
    const lean = nice(Math.max(0.01, is ? is.lean.reduce((m, v) => Math.max(m, Math.abs(v)), 0) : 0.02));
    ctx.textBaseline = "alphabetic";
    ctx.fillStyle = INK.line2;
    for (let t = 0; t <= LONG; t += 100) ctx.fillRect(x(t), 4, 1, axis - 4);
    ctx.fillStyle = INK.muted;
    ctx.font = mono(12);
    for (let t = 0; t <= LONG; t += small ? 200 : 100) {
      ctx.textAlign = t === 0 ? "left" : t === LONG ? "right" : "center";
      ctx.fillText(t === 0 ? "0 ms" : String(t), x(t), h - 5);
    }
    const upTo = clamp(Math.floor(ms), 0, LONG - 1);
    const draw = (row: number, line: Float32Array | undefined, full: number, name: string, colour: string, unit: string) => {
      // On a phone the name stands over its line; elsewhere beside it.
      const over = small ? 17 : 0;
      const mid = 6 + tall * row + over + (tall - over) / 2;
      const y = (v: number) => mid - (v / full) * (tall - over) * 0.46;
      ctx.fillStyle = INK.line2;
      ctx.fillRect(left, mid, wide, 1);
      if (line && upTo > 0) {
        ctx.strokeStyle = colour;
        ctx.lineWidth = 1.6;
        ctx.lineJoin = "round";
        ctx.beginPath();
        for (let t = 0; t <= upTo; t++) ctx.lineTo(x(t), y(line[t]!));
        ctx.stroke();
        if (upTo < LONG - 1) {
          ctx.fillStyle = "#fffdf6";
          ctx.beginPath();
          ctx.arc(x(upTo), y(line[upTo]!), 3, 0, 7);
          ctx.fill();
        }
      }
      ctx.textAlign = "left";
      ctx.lineWidth = 4;
      ctx.strokeStyle = "#12110d";
      ctx.font = `600 ${small ? 11.5 : 12.5}px Inter, sans-serif`;
      const at = small ? 6 + tall * row + 12 : mid - 1;
      ctx.strokeText(name, 0, at);
      ctx.fillStyle = colour;
      ctx.fillText(name, 0, at);
      const told = `±${full} ${unit}`;
      ctx.font = mono(11.5);
      ctx.textAlign = small ? "right" : "left";
      ctx.strokeText(told, small ? w : 0, small ? at : mid + 14);
      ctx.fillStyle = INK.muted;
      ctx.fillText(told, small ? w : 0, small ? at : mid + 14);
      return y;
    };
    ROWS.forEach(([name, colour], r) => {
      const y = draw(r, is?.lines[r], scale, name, colour, "in/s");
      if (!is || is.row !== r || is.when > upTo) return;
      // The peak, once the pen has passed it.
      const [px, py] = [x(is.when), y(is.lines[r]![is.when]!)];
      ctx.strokeStyle = "#fffdf6";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(px, py, 5, 0, 7);
      ctx.stroke();
      // The words stand clear of the line, out where the ground has nearly come to rest.
      const say = x(Math.max(is.when + 40, 330));
      const base = 6 + tall * r + (small ? 32 : 18);
      ctx.strokeStyle = "rgba(255,253,246,0.4)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(px + 6, py);
      ctx.lineTo(say - 6, base - 4);
      ctx.stroke();
      ctx.textAlign = "left";
      ctx.font = mono(12.5, 700);
      ctx.fillStyle = "#fffdf6";
      ctx.fillText(`${is.most.toFixed(2)} in/s peak`, say, base);
    });
    draw(2, is?.lean, lean, "House walls lean", INK.go, "mm");
  };
}

/** Share of the stretch that cracks plasterboard. */
export const nearing = (is: Reading) => is.strain / H.cracks.value;
