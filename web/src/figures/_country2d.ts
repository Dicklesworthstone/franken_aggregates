/** The same map for a browser without 3D: the states as outlines and a dot for each site, sized by its hours. */
import type { Country, Site, Truck } from "./_country3d";
import { mix } from "./lib";

const COLOURS = ["#ffa94a", "#4fb2f7", "#c9a0ff"];

export function flatCountry(root: HTMLElement, outlines: string[], sites: Site[], onPick: (x: number, z: number) => void): Country {
  // The canvas in the page may already belong to a 3D context that failed.
  const canvas = root.appendChild(document.createElement("canvas"));
  canvas.setAttribute("aria-hidden", "true");
  const ctx = canvas.getContext("2d")!;
  const land = new Path2D(outlines.join(""));
  let tall: Float32Array = new Float32Array(sites.length);
  let shown = [1, 1, 1];
  let [job, radius, trucks, close] = [{ x: 0, z: 0 }, 16, [] as Truck[], false];
  /** Where the drawing sits on the canvas: how many pixels to a unit, and the corner. */
  let at = { k: 1, x: 0, y: 0 };
  function draw() {
    const [w, h] = [root.clientWidth, root.clientHeight];
    if (!w || !h) return;
    const ratio = Math.min(2, devicePixelRatio || 1);
    [canvas.width, canvas.height] = [w * ratio, h * ratio];
    const left = innerWidth >= 1000 ? w * 0.36 : 0;
    const far = Math.max(radius * 1.2, ...trucks.map(({ site }) => Math.hypot(sites[site]!.x - job.x, sites[site]!.z - job.z) * 1.15));
    const k = close ? Math.min(w - left, h) / (2 * far) : Math.min((w - left) / 990, h / 640);
    const centre = close ? job : { x: 487, z: 305 };
    at = { k, x: mix(left, w, 0.5) - centre.x * k, y: h / 2 - centre.z * k };
    ctx.setTransform(k * ratio, 0, 0, k * ratio, at.x * ratio, at.y * ratio);
    ctx.fillStyle = "#16222c";
    ctx.fill(land);
    ctx.lineWidth = 1 / k;
    ctx.strokeStyle = "rgb(111 183 230 / 0.42)";
    ctx.stroke(land);
    sites.forEach(({ x, z, kind }, i) => {
      if (!tall[i] || !shown[kind]) return;
      ctx.fillStyle = COLOURS[kind]!;
      ctx.globalAlpha = 0.35 + 0.65 * tall[i]!;
      ctx.beginPath();
      ctx.arc(x, z, (0.7 + 3.2 * tall[i]!) / (close ? k / 1.6 : 1), 0, 7);
      ctx.fill();
    });
    ctx.globalAlpha = 1;
    ctx.strokeStyle = "#d7ff3e";
    ctx.lineWidth = 2 / k;
    ctx.beginPath();
    if (close) for (const { site } of trucks) ctx.moveTo(job.x, job.z), ctx.lineTo(sites[site]!.x, sites[site]!.z);
    ctx.moveTo(job.x + radius, job.z);
    ctx.arc(job.x, job.z, radius, 0, 7);
    ctx.stroke();
  }
  new ResizeObserver(draw).observe(root);
  canvas.addEventListener("click", (e) => {
    const r = canvas.getBoundingClientRect();
    onPick((e.clientX - r.left - at.x) / at.k, (e.clientY - r.top - at.y) / at.k);
  });
  return {
    year: (heights) => ((tall = heights), draw()),
    kinds: (on) => ((shown = on), draw()),
    job(x, z, _scale, reach, list) {
      [job, radius, trucks] = [{ x, z }, reach, list];
      draw();
    },
    near: (on) => ((close = on), draw()),
    light() {},
  };
}
