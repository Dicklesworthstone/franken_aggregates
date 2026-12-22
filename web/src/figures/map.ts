/** A season as a map: hours on one crusher setting across, hours on the other up, and height is what it earns. */
import { ask, latest } from "../client/engine";
import { MARGIN, OPEN, PRODUCTS, SETTINGS } from "../client/open";
import { $, $$, clamp, failed, finding, fmt, INK, mix, onWidth, PRODUCT, reader, reduced, smooth, usd } from "./lib";
import { draw, HALO, line, n, path, text } from "./_svg";

const HOURS = OPEN.slate.hours;
const CAPS = OPEN.slate.caps;
const WASTE = [0.5, 0.5, 2, 1];
/** Used only to color the ground. Every number shown comes from the engine. */
function earns(a: number, b: number) {
  let sum = -3 * (SETTINGS[0].feed * a + SETTINGS[1].feed * b);
  for (let i = 0; i < 4; i++) {
    const made = SETTINGS[0].makes[i]! * a + SETTINGS[1].makes[i]! * b;
    sum += MARGIN[i]! * Math.min(made, CAPS[i]!) - WASTE[i]! * Math.max(0, made - CAPS[i]!);
  }
  return sum;
}

export default function (root: HTMLElement) {
  const view = $(root, ".map-view");
  const el = $<SVGSVGElement>(view, "svg");
  const title = finding(root);
  const mine = reader(root, "mine");
  const spills = $$(root, "[data-spill]");
  const at = { a: OPEN.plan.t1, b: OPEN.plan.t2 };
  let best: { a: number; b: number; profit: number } | undefined;
  let shown = false;
  let ground = "";
  let [w, h] = [0, 0];
  let box = { l: 0, r: 0, t: 0, b: 0 };
  const X = (a: number) => mix(box.l, box.r, a / HOURS);
  const Y = (b: number) => mix(box.b, box.t, b / HOURS);

  const send = latest("plan", (reply, q: { t1: number; t2: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    const profit = Number(reply.data.profit);
    const there = best && best.profit - profit < 2;
    if (there) shown = true;
    if (best) title(there ? `You found it: *${usd(best.profit)}* is the most this season can earn` : `This plan is *${usd(best.profit - profit)}* short of the best one`);
    mine(usd(profit), there ? "You found it." : `${fmt(q.t1)} h on A, ${fmt(q.t2)} h on B`, there ? "good" : "");
    reply.data.overflow.forEach((tons, i) => {
      const over = Number(tons) >= 1;
      spills[i]!.classList.toggle("over", over);
      $(spills[i]!, "b").textContent = over ? `${fmt(tons)} unsold` : "all sold";
    });
    if (there) paint();
  });
  void ask("slate", OPEN.slate).then((r) => {
    if (!r.ok) return;
    best = { a: Number(r.data.hours[0]), b: Number(r.data.hours[1]), profit: Number(r.data.profit) };
  });

  function land() {
    const size = 560;
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = size;
    const ctx = canvas.getContext("2d")!;
    const image = ctx.createImageData(size, size);
    const top = 4_607_692;
    const stops = [
      [22, 19, 15],
      [52, 41, 30],
      [98, 70, 42],
      [150, 116, 52],
      [186, 172, 56],
      [215, 255, 62],
    ];
    for (let i = 0; i < size * size; i++) {
      const [a, b] = [((i % size) / size) * HOURS, (1 - Math.floor(i / size) / size) * HOURS];
      const p = clamp(earns(a, b) / top, 0, 1);
      // Flat steps, so the slope reads like a contour map.
      const step = Math.floor(Math.pow(p, 2.2) * 15) / 15;
      const s = step * (stops.length - 1);
      const k = Math.min(stops.length - 2, Math.floor(s));
      const c = stops[k]!.map((v, j) => mix(v, stops[k + 1]![j]!, s - k));
      image.data.set([c[0]!, c[1]!, c[2]!, 255], i * 4);
    }
    ctx.putImageData(image, 0, 0);
    return canvas.toDataURL();
  }

  function paint() {
    const small = w < 520;
    box = { l: small ? 44 : 58, r: w - 8, t: 30, b: h - 44 };
    ground ||= land();
    const tri = path([[X(0), Y(0)], [X(HOURS), Y(0)], [X(0), Y(HOURS)]], true);
    const full = PRODUCTS.map((name, i) => {
      const [ra, rb] = [SETTINGS[0].makes[i]!, SETTINGS[1].makes[i]!];
      // Where this product's market fills up, clipped to the hours there are.
      const pts: [number, number][] = [];
      const cap = CAPS[i]!;
      if (cap / ra <= HOURS) pts.push([cap / ra, 0]);
      if (cap / rb <= HOURS) pts.push([0, cap / rb]);
      const a = (cap - rb * HOURS) / (ra - rb);
      if (a >= 0 && a <= HOURS && pts.length < 2) pts.push([a, HOURS - a]);
      if (pts.length < 2) return "";
      const [p, q] = pts as [[number, number], [number, number]];
      const [x1, y1, x2, y2] = [X(p[0]), Y(p[1]), X(q[0]), Y(q[1])];
      const label = i === 0 ? text(x1 - 28, y1 - 12, `${name} sells out`, `text-anchor="end" font-weight="650" ${HALO}`, PRODUCT[i]!) : text(X(0) + 10, Y(q[1]) - 10, `${name} sells out`, `font-weight="650" ${HALO}`, PRODUCT[i]!);
      return line(x1, y1, x2, y2, "#14130f", 'stroke-width="5"') + line(x1, y1, x2, y2, PRODUCT[i]!, 'stroke-width="2.25" stroke-dasharray="7 5"') + label;
    }).join("");
    const ticks = [0, 500, 1000, 1500, 2000]
      .map(
        (v) =>
          text(X(v), box.b + 19, v === 0 && small ? "" : fmt(v), `text-anchor="${v === HOURS ? "end" : "middle"}" class="n"`, INK.muted, 12) +
          (v ? text(box.l - 9, Y(v) + 4, fmt(v), 'text-anchor="end" class="n"', INK.muted, 12) : ""),
      )
      .join("");
    const [mx, my] = [X(at.a), Y(at.b)];
    const star =
      shown && best
        ? `<g transform="translate(${n(X(best.a))} ${n(Y(best.b))})"><circle r="17" fill="none" stroke="#14130f" stroke-width="6"/><circle r="17" fill="none" stroke="${INK.go}" stroke-width="2.5"/></g>${text(X(best.a) + 26, Y(best.b) + 5, "Best plan", `font-weight="700" ${HALO}`, INK.go, 14)}`
        : "";
    draw(
      el,
      w,
      h,
      `<defs><clipPath id="season-clip"><path d="${tri}"/></clipPath></defs>
<image href="${ground}" x="${n(box.l)}" y="${n(box.t)}" width="${n(box.r - box.l)}" height="${n(box.b - box.t)}" preserveAspectRatio="none" clip-path="url(#season-clip)"/>
<path d="${tri}" fill="none" stroke="${INK.line2}" stroke-width="1.5"/>
${small ? "" : text(mix(X(0), X(HOURS), 0.63), Y(HOURS * 0.72), "More hours than the season has", "", INK.faint)}
${ticks}${text(box.r, h - 6, `Hours on setting A`, 'text-anchor="end"', INK.soft)}${text(0, 12, "Hours on setting B", "", INK.soft)}
<g clip-path="url(#season-clip)">${line(mx, my, mx, box.b, "rgba(255,253,246,.55)")}${line(box.l, my, mx, my, "rgba(255,253,246,.55)")}</g>
${full}${star}
<g transform="translate(${n(mx)} ${n(my)})" style="touch-action:none;cursor:grab"><circle r="30" fill="transparent"/><circle r="11" fill="#fffdf6" stroke="#14130f" stroke-width="4"/></g>`,
    );
  }
  const go = (a: number, b: number) => {
    at.a = Math.round(clamp(a, 0, HOURS));
    at.b = Math.round(clamp(b, 0, HOURS - at.a));
    paint();
    send({ ...OPEN.slate, t1: at.a, t2: at.b });
  };
  onWidth(view, (width) => {
    w = width;
    h = Math.round(clamp(w * 0.66, 260, 500));
    paint();
  });

  // Drag anywhere on the map; past the diagonal, the marker slides along it.
  let held = false;
  const from = (e: PointerEvent) => {
    const r = el.getBoundingClientRect();
    let a = ((e.clientX - r.left - box.l) / (box.r - box.l)) * HOURS;
    let b = ((box.b - (e.clientY - r.top)) / (box.b - box.t)) * HOURS;
    const over = a + b - HOURS;
    if (over > 0) [a, b] = [a - over / 2, b - over / 2];
    go(a, b);
  };
  el.addEventListener("pointerdown", (e) => {
    held = true;
    el.setPointerCapture(e.pointerId);
    from(e);
  });
  el.addEventListener("pointermove", (e) => held && from(e));
  for (const kind of ["pointerup", "pointercancel"] as const) el.addEventListener(kind, () => (held = false));
  view.addEventListener("keydown", (e) => {
    const step = e.shiftKey ? 100 : 20;
    const by = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, step], ArrowDown: [0, -step] }[e.key];
    if (!by) return;
    e.preventDefault();
    go(at.a + by[0]!, at.b + by[1]!);
  });
  $(root, "[data-solve]").addEventListener("click", () => {
    if (!best) return;
    shown = true;
    const from = { ...at };
    const to = best;
    if (reduced) return go(to.a, to.b);
    const start = performance.now();
    const move = (now: number) => {
      const t = smooth((now - start) / 700);
      go(mix(from.a, to.a, t), mix(from.b, to.b, t));
      if (t < 1) requestAnimationFrame(move);
      // The exact optimum has a fraction of an hour in it.
      else send({ ...OPEN.slate, t1: to.a, t2: to.b });
    };
    requestAnimationFrame(move);
  });
}
