/** Eight holes on a clock. Each could fire anywhere in its band; blocks stack where two could share 8 ms. */
import { latest } from "../client/engine";
import { OPEN } from "../client/open";
import type { Shot } from "../client/ops";
import { $, clamp, failed, fit, fmt, INK, judge, loop, mix, mono, range, reader, reduced, rng } from "./lib";

const TIMES = OPEN.shot.times;
const SPAN = [-11, 126] as const;
const WINDOW = 8;

export default function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const worst = reader(root, "worst");
  const limit = reader(root, "limit");
  const verdict = judge(root);
  let shot: Shot | undefined;
  let [w, h] = [0, 0];
  const now = { scatter: OPEN.shot.scatter, charge: OPEN.shot.charge, limit: 82.6 };
  const goal = { ...now };
  let clock = 0;

  const ask = latest("shot", (reply, q: { charge: number; scatter: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    shot = reply.data;
    goal.limit = Number(shot.limit);
    const over = shot.refusal !== null;
    worst(`${fmt(shot.worst)} lb`, undefined, over ? "bad" : "");
    limit(`${shot.limit} lb`);
    const share = `${fmt(Number(shot.share) * 100)}%`;
    if (!over) verdict("yes", "Within the limit", `The worst window uses ${share} of what’s allowed.`);
    else {
      const holes = Math.round(Number(shot.worst) / q.charge);
      verdict("no", `Refused, ${shot.refusal!.code}`, holes > 1 ? `${holes} holes could fire in the same 8 milliseconds. That’s ${share} of what’s allowed.` : `One hole alone is ${share} of what’s allowed.`);
    }
    frame.poke();
  });
  const send = () => {
    goal.scatter = scatter.value;
    goal.charge = charge.value;
    ask({ ...OPEN.shot, distance: distance.value, charge: charge.value, scatter: scatter.value } as never);
  };
  const scatter = range(root, "scatter", (v) => `±${v} ms`, send);
  const charge = range(root, "charge", (v) => `${v} lb`, send);
  const distance = range(root, "distance", (v) => `${fmt(v)} ft`, send);

  const lots = rng(3);
  const grit = Array.from({ length: 420 }, () => [lots(), lots(), lots()] as const);
  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    frame.poke();
  });
  const frame = loop(root, (dt) => {
    if (!w) return;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 10);
    for (const key of ["scatter", "charge", "limit"] as const) now[key] = mix(now[key], goal[key], k);
    clock = (clock + dt / 9) % 1;
    paint();
  });

  function paint() {
    const small = w < 560;
    const x = (ms: number) => ((ms - SPAN[0]) / (SPAN[1] - SPAN[0])) * w;
    const px = w / (SPAN[1] - SPAN[0]);
    const ground = Math.max(46, h * 0.14);
    const toe = h * 0.5;
    const axis = h - 26;
    const top = toe + 46;
    const sweep = reduced ? -99 : mix(-9, 124, clock);
    ctx.clearRect(0, 0, w, h);

    // Rock
    const rock = ctx.createLinearGradient(0, ground, 0, toe + 14);
    rock.addColorStop(0, "#3a2f25");
    rock.addColorStop(1, "#1d1813");
    ctx.fillStyle = rock;
    ctx.beginPath();
    ctx.roundRect(0, ground, w, toe + 14 - ground, 10);
    ctx.fill();
    for (const [a, b, c] of grit) {
      ctx.fillStyle = `rgba(255,226,180,${0.03 + c * 0.07})`;
      ctx.fillRect(a * w, ground + 4 + b * (toe - ground), 1 + c * 2.4, 1 + c * 1.6);
    }

    // The moving window, and where its middle falls on the chart below
    if (!reduced) {
      ctx.fillStyle = "rgba(255,253,246,0.09)";
      ctx.fillRect(x(sweep - WINDOW / 2), ground, WINDOW * px, toe + 14 - ground);
      ctx.fillStyle = "rgba(255,253,246,0.5)";
      ctx.fillRect(x(sweep) - 0.75, toe + 14, 1.5, axis - toe - 14);
    }

    // Holes, with the band each could fire in
    const bore = clamp(w * 0.009, 5, 9);
    TIMES.forEach((t, i) => {
      const lit = reduced ? 0 : Math.max(0, 1 - Math.abs(sweep - t) / 5);
      const band = Math.max(now.scatter * 2 * px, 1.5);
      ctx.fillStyle = "rgba(255,138,61,0.2)";
      ctx.fillRect(x(t) - band / 2, ground, band, toe + 14 - ground);
      ctx.fillStyle = "#0d0b09";
      ctx.beginPath();
      ctx.roundRect(x(t) - bore / 2 - 1.5, ground, bore + 3, toe - ground, 3);
      ctx.fill();
      const column = (toe - ground - 4) * clamp(0.16 + (now.charge / 120) * 0.62, 0, 0.8);
      if (lit > 0) {
        const glow = ctx.createRadialGradient(x(t), toe - column / 2, 0, x(t), toe - column / 2, 70);
        glow.addColorStop(0, `rgba(255,190,90,${0.75 * lit})`);
        glow.addColorStop(1, "rgba(255,120,40,0)");
        ctx.fillStyle = glow;
        ctx.fillRect(x(t) - 70, toe - column / 2 - 70, 140, 140);
      }
      ctx.fillStyle = lit > 0.05 ? "#ffe2a8" : INK.hot;
      ctx.beginPath();
      ctx.roundRect(x(t) - bore / 2, toe - column, bore, column - 2, 2.5);
      ctx.fill();
      ctx.fillStyle = INK.soft;
      ctx.font = mono(small ? 11 : 12.5, 600);
      ctx.textAlign = "center";
      ctx.fillText(String(i + 1), x(t), ground - 9);
    });

    // How much could fire in the 8 ms around each moment
    const half = WINDOW / 2 + now.scatter;
    const cuts = TIMES.flatMap((t) => [t - half, t + half]).sort((a, b) => a - b);
    const most = Math.max(now.limit * 1.18, now.charge * 2.15, 60);
    const y = (lb: number) => mix(axis, top, lb / most);
    for (let i = 0; i + 1 < cuts.length; i++) {
      const [a, b] = [cuts[i]!, cuts[i + 1]!];
      if (b - a < 1e-6) continue;
      const count = TIMES.filter((t) => Math.abs((a + b) / 2 - t) <= half).length;
      if (!count) continue;
      const lb = count * now.charge;
      const legal = Math.min(lb, now.limit);
      ctx.fillStyle = "rgba(255,138,61,0.82)";
      ctx.fillRect(x(a), y(legal), (b - a) * px + 0.5, axis - y(legal));
      if (lb > now.limit + 0.05) {
        ctx.fillStyle = INK.no;
        ctx.fillRect(x(a), y(lb), (b - a) * px + 0.5, y(legal) - y(lb));
      }
    }
    ctx.strokeStyle = "#fffdf6";
    ctx.lineWidth = 2;
    ctx.setLineDash([7, 5]);
    ctx.beginPath();
    ctx.moveTo(0, y(now.limit));
    ctx.lineTo(w, y(now.limit));
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.font = `600 ${small ? 12 : 13}px Inter, sans-serif`;
    ctx.textAlign = "right";
    ctx.lineWidth = 4;
    ctx.strokeStyle = "#14130f";
    ctx.lineJoin = "round";
    ctx.strokeText(`Limit ${now.limit.toFixed(1)} lb`, w - 4, y(now.limit) - 8);
    ctx.fillStyle = "#fffdf6";
    ctx.fillText(`Limit ${now.limit.toFixed(1)} lb`, w - 4, y(now.limit) - 8);

    ctx.font = `500 ${small ? 11.5 : 13}px Inter, sans-serif`;
    ctx.fillStyle = INK.muted;
    ctx.textAlign = "left";
    ctx.fillText(small ? "Pounds in the 8 ms around each moment" : "Pounds that could fire in the 8 ms around each moment", 0, toe + 34);

    // Clock
    ctx.fillStyle = INK.line2;
    ctx.fillRect(0, axis, w, 1);
    ctx.fillStyle = INK.muted;
    ctx.font = mono(12);
    for (const t of [0, 25, 50, 75, 100]) {
      ctx.textAlign = "center";
      ctx.fillText(t === 0 ? "0 ms" : String(t), x(t), h - 7);
      ctx.fillRect(x(t), axis, 1, 5);
    }

    // The worst window, from the engine
    if (shot) {
      const [a, b] = shot.window.map(Number) as [number, number];
      ctx.strokeStyle = shot.refusal ? INK.no : INK.go;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.roundRect(x(a), ground, (b - a) * px, toe + 14 - ground, 5);
      ctx.stroke();
      ctx.font = `650 ${small ? 12 : 13}px Inter, sans-serif`;
      ctx.fillStyle = ctx.strokeStyle;
      ctx.textAlign = "left";
      ctx.fillText("Worst 8 ms", x(a), ground - 28);
    }
  }
  send();
}
