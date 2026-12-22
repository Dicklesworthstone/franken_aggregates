/** A map of who delivers the cheapest ton, with quarries and a job to drag. The engine prices each mile. */
import { latest } from "../client/engine";
import { OPEN } from "../client/open";
import { $, $$, clamp, failed, finding, fit, fmt, INK, judge, loop, range, reduced, smooth, usd } from "./lib";

/** Miles across the map, on every screen, so a phone and a desktop open on the same answer. */
const WIDE = 88;
const COLOURS = ["#6fc8ff", "#ffb35c", "#b9a2ff"];
const RGB = [[111, 200, 255], [255, 179, 92], [185, 162, 255]] as const;
const BASE = [16, 15, 11] as const;
const FAR = 120;
const MARKS = Array.from({ length: FAR / 10 + 1 }, (_, i) => i * 10);

export default function (root: HTMLElement) {
  const view = $(root, ".reach-view");
  const canvas = $<HTMLCanvasElement>(view, "canvas");
  const offers = $(root, "[data-offers]");
  const verdict = judge(root);
  const title = finding(root);
  const nodes = $$<HTMLButtonElement>(view, ".node");
  /** Miles east and south of the middle of the map. A is 20 miles from the job, B is 32 and C is 26. */
  const place = [
    { x: -7, y: -4 }, // The job
    { x: -21, y: 10.28 },
    { x: 22.24, y: -17 },
    { x: 9, y: 16.494 },
  ];
  const gates = [0, 1, 2].map((i) => range(root, `gate${i}`, (v) => usd(v, 2), () => send()));
  const truck = range(root, "truck", (v) => usd(v), () => send());
  let [w, h] = [0, 0];
  let table: number[][] = []; // Cents a ton at each mark, by quarry
  let land: HTMLCanvasElement | undefined;
  let clock = 0;

  const px = (p: { x: number; y: number }) => [w / 2 + (p.x / WIDE) * w, h / 2 + (p.y / WIDE) * w] as const;
  const miles = (a: { x: number; y: number }, b: { x: number; y: number }) => Math.hypot(a.x - b.x, a.y - b.y);
  /** Between two priced marks the cost of a mile is constant, so a straight line is exact. */
  const cents = (q: number, d: number) => {
    const row = table[q]!;
    const k = Math.min(MARKS.length - 2, Math.floor(d / 10));
    return row[k]! + (row[k + 1]! - row[k]!) * (d / 10 - k);
  };
  const ask = latest("reach", (reply, q: { sources: { gate: number; miles: number[] }[] }) => {
    if (!reply.ok) return failed(root, reply.error);
    table = reply.data.sources.map((s) => s.cents.slice(0, MARKS.length));
    const list = reply.data.sources
      .map((s, i) => ({ i, gate: q.sources[i]!.gate, away: q.sources[i]!.miles.at(-1)! / 1000, cost: s.cents.at(-1)! }))
      .sort((a, b) => a.cost - b.cost);
    offers.innerHTML = list
      .map((o) => `<li style="--k:${COLOURS[o.i]}"><i>${"ABC"[o.i]}</i><span>${usd(o.gate, 2)} at the gate, ${usd(o.cost / 100 - o.gate, 2)} to haul ${fmt(o.away)} mi</span><b>${usd(o.cost / 100, 2)}</b></li>`)
      .join("");
    const [first, second] = list as [(typeof list)[0], (typeof list)[0]];
    const cheap = [...list].sort((a, b) => a.gate - b.gate)[0]!;
    const name = (o: { i: number }) => "ABC"[o.i]!;
    title(cheap.gate < first.gate ? `Quarry ${name(first)} wins at *${usd(first.cost / 100, 2)}*, though ${name(cheap)} is ${usd(first.gate - cheap.gate, (first.gate - cheap.gate) % 1 ? 2 : 0)} cheaper at the gate` : `Quarry ${name(first)} wins at *${usd(first.cost / 100, 2)}* a ton`);
    const by = usd((second.cost - first.cost) / 100, 2);
    if (first.cost === second.cost) verdict("maybe", "A dead heat", "Two quarries can land a ton here for the same price.");
    else if (cheap.gate < first.gate) verdict("maybe", `Quarry ${"ABC"[first.i]} wins by ${by} a ton`, `Quarry ${"ABC"[cheap.i]} has the lowest price at the gate, and loses it on the road.`);
    else verdict("yes", `Quarry ${"ABC"[first.i]} wins by ${by} a ton`, "It has the lowest price at the gate, and it’s close enough to keep that edge.");
    shade();
    frame.poke();
  });
  const send = () => {
    if (!w) return;
    ask({
      ...OPEN.reach,
      truck_rate: truck.value,
      sources: gates.map((g, i) => ({ gate: g.value, miles: [...MARKS.map((m) => m * 1000), Math.round(miles(place[0]!, place[i + 1]!) * 1000)] })),
    } as never);
  };

  /** Colors the ground by winner, stepping darker with every $2 of delivered price. */
  function shade() {
    const scale = Math.max(1, w / 760) * 1.35;
    const [cw, ch] = [Math.ceil(w / scale), Math.ceil(h / scale)];
    land ??= document.createElement("canvas");
    land.width = cw;
    land.height = ch;
    const ctx = land.getContext("2d")!;
    const image = ctx.createImageData(cw, ch);
    const out = image.data;
    const least = Math.min(...table.map((r) => r[0]!));
    const step = WIDE / cw; // Miles in a pixel
    const slope = Math.max(1, (table[0]![1]! - table[0]![0]!) / 10); // Cents a mile
    const soft = slope * step; // Cents in a pixel
    const top = (-ch / 2) * step;
    for (let i = 0; i < cw * ch; i++) {
      const [x, y] = [((i % cw) + 0.5 - cw / 2) * step, top + (Math.floor(i / cw) + 0.5) * step];
      let [win, low, next] = [0, Infinity, Infinity];
      for (let q = 0; q < 3; q++) {
        const p = place[q + 1]!;
        const c = cents(q, Math.min(FAR - 0.01, Math.hypot(x - p.x, y - p.y)));
        if (c < low) [win, next, low] = [q, low, c];
        else if (c < next) next = c;
      }
      const over = (low - least) / 200;
      const ring = Math.floor(over);
      // The edge of each ring is eased over a pixel and a half, so it stays smooth.
      const edge = clamp(((over - ring) * 200) / (soft * 1.5), 0, 1);
      const light = clamp(0.66 - (ring - 1 + edge) * 0.072, 0.1, 0.72) + (1 - Math.abs(edge * 2 - 1)) * 0.12;
      const border = 1 - smooth(((next - low) / soft - 1.4) / 1.6);
      const c = RGB[win]!;
      for (let k = 0; k < 3; k++) {
        const land = BASE[k]! + (c[k]! - BASE[k]!) * light;
        out[i * 4 + k] = land + (250 - land) * border;
      }
      out[i * 4 + 3] = 255;
    }
    ctx.putImageData(image, 0, 0);
  }

  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    for (const p of place) keep(p);
    seat();
    send();
  });
  /** Holds a marker inside the map. */
  function keep(p: { x: number; y: number }) {
    const m = (26 / w) * WIDE;
    p.x = clamp(p.x, -WIDE / 2 + m, WIDE / 2 - m);
    const tall = ((h / w) * WIDE) / 2 - m;
    p.y = clamp(p.y, -tall, tall);
  }
  const of = (el: HTMLElement) => place[el.dataset.node === "job" ? 0 : Number(el.dataset.node) + 1]!;
  function seat() {
    for (const el of nodes) {
      const [x, y] = px(of(el));
      el.style.transform = `translate(${x}px, ${y}px)`;
    }
  }
  const frame = loop(root, (dt) => {
    if (!w || !land || !table.length) return;
    clock += dt;
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(land, 0, 0, w, h);
    const job = place[0]!;
    const [jx, jy] = px(job);
    const costs = [0, 1, 2].map((q) => cents(q, Math.min(FAR - 0.01, miles(job, place[q + 1]!))));
    const win = costs.indexOf(Math.min(...costs));
    for (let q = 0; q < 3; q++) {
      const p = place[q + 1]!;
      const [x, y] = px(p);
      ctx.strokeStyle = q === win ? "#fffdf6" : "rgba(10,10,8,0.6)";
      ctx.lineWidth = q === win ? 3 : 2;
      ctx.setLineDash(q === win ? [] : [3, 6]);
      ctx.beginPath();
      ctx.moveTo(x, y);
      ctx.lineTo(jx, jy);
      ctx.stroke();
      ctx.setLineDash([]);
      if (q !== win || reduced) continue;
      // Loaded on the way out, empty on the way back.
      const away = Math.max(4, miles(job, p));
      const turn = Math.atan2(jy - y, jx - x);
      for (let k = 0; k < 3; k++) {
        const t = (clock * (2.4 / away) + k / 3) % 1;
        const full = t < 0.5;
        const u = full ? t * 2 : 2 - t * 2;
        ctx.save();
        ctx.translate(x + (jx - x) * u, y + (jy - y) * u);
        ctx.rotate(turn + (full ? 0 : Math.PI));
        ctx.translate(0, 5);
        ctx.fillStyle = "#0d0c08";
        ctx.beginPath();
        ctx.roundRect(-11, -6.5, 23, 13, 3.5);
        ctx.fill();
        ctx.fillStyle = full ? COLOURS[q]! : "#6b6455";
        ctx.fillRect(-9, -4.5, 12, 9);
        ctx.fillStyle = "#fffdf6";
        ctx.fillRect(5, -4.5, 5, 9);
        ctx.restore();
      }
    }
    const ten = (10 / WIDE) * w;
    ctx.fillStyle = "rgba(10,10,8,0.72)";
    ctx.beginPath();
    ctx.roundRect(10, h - 40, ten + 74, 30, 8);
    ctx.fill();
    ctx.fillStyle = "#fffdf6";
    ctx.fillRect(20, h - 26, ten, 2.5);
    ctx.font = '600 12.5px "JetBrains Mono", monospace';
    ctx.textAlign = "left";
    ctx.fillStyle = INK.soft;
    ctx.fillText("10 mi", 28 + ten, h - 20);
  });

  for (const el of nodes) {
    const p = of(el);
    const to = (x: number, y: number) => {
      [p.x, p.y] = [x, y];
      keep(p);
      seat();
      if (table.length) shade();
      frame.poke();
      send();
    };
    let grip: { x: number; y: number } | undefined;
    el.addEventListener("pointerdown", (e) => {
      el.setPointerCapture(e.pointerId);
      grip = { x: p.x - (e.clientX / w) * WIDE, y: p.y - (e.clientY / w) * WIDE };
    });
    el.addEventListener("pointermove", (e) => grip && to((e.clientX / w) * WIDE + grip.x, (e.clientY / w) * WIDE + grip.y));
    for (const kind of ["pointerup", "pointercancel"] as const) el.addEventListener(kind, () => (grip = undefined));
    el.addEventListener("keydown", (e) => {
      const step = e.shiftKey ? 5 : 1;
      const by = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
      if (!by) return;
      e.preventDefault();
      to(p.x + by[0]!, p.y + by[1]!);
    });
  }
}
