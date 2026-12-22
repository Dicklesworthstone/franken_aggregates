/** Rock through a crusher and a screen. Each machine is as tall as its capacity; the stream is as tall as the flow. */
import { latest } from "../client/engine";
import { OPEN } from "../client/open";
import { $, failed, finding, fit, fmt, INK, loop, mix, mono, PRODUCT, range, reader, reduced, rng } from "./lib";

const TODAY = OPEN.bottleneck.line;
const MOST = 900;

export default function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const title = finding(root);
  const gain = reader(root, "gain");
  const naive = reader(root, "naive");
  let [w, h] = [0, 0];
  const now = { crusher: OPEN.bottleneck.new, screen: OPEN.bottleneck.screen, flow: 520 };
  const goal = { ...now };
  let clock = 0;

  const ask = latest("bottleneck", (reply, q: { new: number; screen: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    const r = reply.data;
    goal.flow = TODAY + Number(r.gain_tph);
    title(`A ${q.new}-ton crusher ${q.screen < q.new ? "behind" : "with"} a ${q.screen}-ton screen adds *${r.gain_tph} tons an hour*`);
    gain(`+${fmt(r.gain)}`, `tons a year, or ${r.gain_tph} an hour`, "good");
    naive(`+${fmt(r.naive)}`);
    frame.poke();
  });
  const send = () => {
    goal.crusher = crusher.value;
    goal.screen = screen.value;
    ask({ ...OPEN.bottleneck, new: crusher.value, screen: screen.value });
    frame.poke();
  };
  const crusher = range(root, "crusher", (v) => `${v} tons/h`, send);
  const screen = range(root, "screen", (v) => `${v} tons/h`, send);

  const lots = rng(5);
  const stones = Array.from({ length: 1500 }, () => ({ u: lots(), v: lots() - 0.5, s: 0.6 + lots() * 0.8, spin: lots() * 6, product: 0 }));
  // The screen sorts by size, so each product leaves in its own share of the stream.
  const SHARE = [0.4, 0.2, 0.18, 0.22];
  for (const s of stones) {
    let edge = 0;
    s.product = SHARE.findIndex((share) => (edge += share) >= s.v + 0.5);
    if (s.product < 0) s.product = 3;
  }
  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    frame.poke();
  });
  const frame = loop(root, (dt) => {
    if (!w) return;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 8);
    for (const key of ["crusher", "screen", "flow"] as const) now[key] = mix(now[key], goal[key], k);
    clock += dt * 0.085;
    const small = w < 560;
    const mid = h * 0.53;
    const tall = (tph: number) => (tph / MOST) * h * 0.66;
    const box = { crusher: [0.2, 0.41], screen: [0.56, 0.77] } as const;
    ctx.clearRect(0, 0, w, h);

    // Stream
    const flow = tall(now.flow);
    ctx.fillStyle = "rgba(255,226,180,0.055)";
    ctx.fillRect(0, mid - flow / 2, w * 0.77, flow);

    // Machines
    for (const key of ["crusher", "screen"] as const) {
      const [a, b] = box[key];
      const [left, wide] = [a * w, (b - a) * w];
      const size = tall(now[key]);
      const spare = now[key] - now.flow;
      const tight = spare < 1;
      ctx.save();
      ctx.beginPath();
      ctx.roundRect(left, mid - size / 2, wide, size, 9);
      ctx.fillStyle = "#1f1c16";
      ctx.fill();
      ctx.clip();
      // Capacity nobody can use
      ctx.strokeStyle = "rgba(255,244,214,0.16)";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      for (let x = left - size; x < left + wide; x += 9) {
        ctx.moveTo(x, mid + size / 2);
        ctx.lineTo(x + size, mid - size / 2);
      }
      ctx.stroke();
      ctx.fillStyle = "#262118";
      ctx.fillRect(left, mid - flow / 2, wide, flow);
      ctx.restore();
      ctx.strokeStyle = tight ? INK.hot : INK.line2;
      ctx.lineWidth = tight ? 2.5 : 1.5;
      ctx.beginPath();
      ctx.roundRect(left, mid - size / 2, wide, size, 9);
      ctx.stroke();
      ctx.textAlign = "center";
      ctx.fillStyle = "#fffdf6";
      ctx.font = `650 ${small ? 13 : 15}px Inter, sans-serif`;
      const above = mid - tall(MOST) / 2 - 26;
      ctx.fillText(key === "crusher" ? "Crusher" : "Screen", left + wide / 2, Math.max(14, above));
      ctx.font = mono(small ? 11.5 : 13);
      ctx.fillStyle = tight ? INK.hot : INK.muted;
      ctx.fillText(tight ? "running full" : `${fmt(Math.round(spare / 10) * 10)} t/h idle`, left + wide / 2, Math.max(14, above) + 18);
    }

    // Stones
    const count = Math.round(stones.length * (small ? 0.5 : 1));
    for (let i = 0; i < count; i++) {
      const s = stones[i]!;
      const u = (s.u + clock) % 1;
      const x = u * (w + 20) - 10;
      const at = x / w;
      const crushed = at > 0.31;
      // One rock in seven is drawn whole; past the crusher it is many pieces.
      if (!crushed && i % 7) continue;
      const sorted = at > 0.665;
      let y = mid + s.v * (flow - 10);
      if (sorted) {
        // Out of the screen, each product takes its own chute.
        const t = Math.min(1, (at - 0.665) / 0.2);
        const lane = mid + ((s.product + 0.5) / 4 - 0.5) * h * 0.72 + (s.v * 97 - Math.round(s.v * 97)) * h * 0.09;
        y = mix(y, lane, t * t * (3 - 2 * t));
      }
      const r = (crushed ? (sorted ? [4.4, 3.4, 1.8, 2.6][s.product]! : 3.2) : 7) * s.s * (small ? 0.72 : 1);
      ctx.fillStyle = sorted ? PRODUCT[s.product]! : crushed ? "#b9a88d" : "#93836d";
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(s.spin + clock * 14 * (i % 2 ? 1 : -1));
      ctx.beginPath();
      ctx.moveTo(r, 0);
      ctx.lineTo(r * 0.35, r * 0.85);
      ctx.lineTo(-r * 0.7, r * 0.62);
      ctx.lineTo(-r * 0.9, -r * 0.35);
      ctx.lineTo(r * 0.15, -r * 0.92);
      ctx.fill();
      ctx.restore();
    }
    ctx.textAlign = "left";
    ctx.font = mono(small ? 12 : 13.5, 650);
    ctx.fillStyle = INK.go;
    ctx.fillText(`${fmt(now.flow)} t/h`, 2, mid - flow / 2 - 10);
  });
  send();
}
