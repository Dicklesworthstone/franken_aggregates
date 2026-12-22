/** Small helpers for figures drawn as SVG at the size they are shown, so type stays readable on a phone. */
import { INK } from "./lib";

/** Replaces a figure's drawing. Coordinates are CSS pixels. */
export function draw(el: SVGSVGElement, w: number, h: number, inner: string) {
  el.setAttribute("viewBox", `0 0 ${w} ${h}`);
  el.style.height = `${h}px`;
  el.innerHTML = inner;
}
export const n = (v: number) => (Math.round(v * 10) / 10).toString();
export const line = (x1: number, y1: number, x2: number, y2: number, stroke = INK.line2, more = "") =>
  `<line x1="${n(x1)}" y1="${n(y1)}" x2="${n(x2)}" y2="${n(y2)}" stroke="${stroke}" ${more}/>`;
export const text = (x: number, y: number, s: string, more = "", fill: string = INK.soft, size = 13) =>
  `<text x="${n(x)}" y="${n(y)}" fill="${fill}" font-size="${size}" ${more}>${s}</text>`;
export const path = (d: [number, number][], close = false) => d.map(([x, y], i) => `${i ? "L" : "M"}${n(x)} ${n(y)}`).join("") + (close ? "Z" : "");
/** Text with a dark outline, for labels that sit on top of a drawing. */
export const HALO = 'paint-order="stroke" stroke="#14130f" stroke-width="4" stroke-linejoin="round"';
