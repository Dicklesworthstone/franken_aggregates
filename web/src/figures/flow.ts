/** One season's rock, from the feed to the sale. Every ribbon is as wide as its tons. */
import { latest } from "../client/engine";
import { MARGIN, PRODUCTS, SETTINGS } from "../client/open";
import type { Slate } from "../client/ops";
import { $, clamp, failed, finding, fmt, INK, mix, onWidth, PRODUCT, range, reader, reduced, seg, smooth, usd } from "./lib";
import { draw, HALO, n, text } from "./_svg";

/** Thousands of tons each market takes, in the example seasons. */
const CASES: Record<string, number[]> = { a: [300, 250, 150, 300], b: [300, 250, 300, 300], c: [600, 600, 600, 600], d: [300, 250, 300, 50] };
const SAND = 2;
const BASE = 3;
const ROCK = "#9c8a72";
const big = (tons: number) => (tons >= 1e6 ? `${(tons / 1e6).toFixed(2)}M` : `${fmt(tons / 1000)}k`);
const money = (v: number) => `$${(v / 1e6).toFixed(2)}M`;

export default function (root: HTMLElement) {
  const view = $(root, ".flow-view");
  const el = $<SVGSVGElement>(view, "svg");
  const title = finding(root);
  const profit = reader(root, "profit");
  const hour = reader(root, "hour");
  const unsold = reader(root, "unsold");
  const caps = [...CASES.a!];
  let w = 0;
  /** Hours on each setting and idle, tons made, and tons sold. */
  let shown: number[] | undefined;
  let market = caps.map((c) => c * 1000);
  let raf = 0;

  const ask = latest("slate", (reply, q: { caps: number[]; hours: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    const s: Slate = reply.data;
    const idle = Math.round(Number(s.hours[2]));
    const over = s.overflow.reduce((sum, v) => sum + Number(v), 0);
    title(`*${usd(s.profit)}* is the most this season can earn, ${idle ? `with ${fmt(idle)} plant hours to spare` : "running every hour it has"}`);
    profit(usd(s.profit), undefined, "good");
    hour(usd(s.hour[0]), idle ? "the markets are full" : "the plant is the limit");
    unsold(`${fmt(over)} tons`, undefined, over >= 1 ? "bad" : "");
    market = q.caps;
    tween([...s.hours, ...s.produced, ...s.sold].map(Number));
  });
  function tween(to: number[]) {
    cancelAnimationFrame(raf);
    const from = shown;
    if (!from || reduced || !w) {
      shown = to;
      return paint();
    }
    const start = performance.now();
    const step = (now: number) => {
      const t = smooth((now - start) / 380);
      shown = from.map((v, i) => mix(v, to[i]!, t));
      paint();
      if (t < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  }
  const send = () => ask({ caps: caps.map((c) => c * 1000), hours: hours.value });
  const own = () => {
    [caps[SAND], caps[BASE]] = [sand.value, base.value];
    cases.set("");
    send();
  };
  const hours = range(root, "hours", (v) => `${fmt(v)} h`, send);
  const sand = range(root, "sand", (v) => `${v}k tons`, own);
  const base = range(root, "base", (v) => `${v}k tons`, own);
  const cases = seg(root, "case", (v) => {
    CASES[v]!.forEach((c, i) => (caps[i] = c));
    sand.set(caps[SAND]!);
    base.set(caps[BASE]!);
    send();
  });

  function paint() {
    if (!w || !shown) return;
    const [ha, hb, idle] = shown as [number, number, number];
    const made = shown.slice(3, 7);
    const sold = shown.slice(7, 11);
    const feeds = [ha * SETTINGS[0].feed, hb * SETTINGS[1].feed];
    const feed = feeds[0]! + feeds[1]!;
    const wide = w >= 720;
    // Along the flow and across it: left to right on a wide screen, top to bottom on a phone.
    const across = wide ? 440 : w;
    const [slot, gap] = wide ? [84, 14] : [w / 4 - 6, 6];
    const room = across - (wide ? 20 : 0);
    const tall = (k: number) => made.reduce((s, m) => s + Math.max(slot, m * k + gap), 0);
    let [lo, k] = [0, (room - 60) / Math.max(feed, 700_000)];
    if (tall(k) > room) for (let i = 0, hi = k; i < 24; i++) tall((lo + hi) / 2) > room ? (hi = (lo + hi) / 2) : (lo = k = (lo + hi) / 2);
    const at = wide ? [0, w * 0.235, w * 0.52, w * 0.79] : [30, 158, 322, 480];
    const bar = wide ? 13 : 11;
    const P = (a: number, c: number) => (wide ? `${n(a)} ${n(c)}` : `${n(c)} ${n(a)}`);
    const node = (a: number, c: number, size: number, fill: string, more = "") =>
      wide ? `<rect x="${n(a)}" y="${n(c)}" width="${bar}" height="${n(Math.max(0, size))}" rx="3" fill="${fill}" ${more}/>` : `<rect x="${n(c)}" y="${n(a)}" width="${n(Math.max(0, size))}" height="${bar}" rx="3" fill="${fill}" ${more}/>`;
    const ribbon = (a0: number, c0: number, a1: number, c1: number, size: number, fill: string, alpha: number, run = true) => {
      if (size < 0.4) return "";
      const m = (a0 + a1) / 2;
      const mid = `M${P(a0, c0 + size / 2)}C${P(m, c0 + size / 2)} ${P(m, c1 + size / 2)} ${P(a1, c1 + size / 2)}`;
      return `<path d="M${P(a0, c0)}C${P(m, c0)} ${P(m, c1)} ${P(a1, c1)}L${P(a1, c1 + size)}C${P(m, c1 + size)} ${P(m, c0 + size)} ${P(a0, c0 + size)}Z" fill="${fill}" opacity="${alpha}"/>${run && size > 5 ? `<path class="run" d="${mid}" fill="none" stroke="#fff" stroke-opacity=".34" stroke-width="${n(clamp(size * 0.07, 1.5, 3))}" stroke-linecap="round" stroke-dasharray="1 17"/>` : ""}`;
    };

    // Across positions: products get a slot each; the feed and settings are centred against them.
    const starts: number[] = [];
    let c = (across - Math.min(room, tall(k))) / 2;
    made.forEach((m, i) => {
      const size = Math.max(slot, m * k + gap);
      starts[i] = c + (size - m * k) / 2;
      c += size;
    });
    const total = feed * k;
    const f0 = clamp((across - total) / 2, 0, across);
    const split = wide ? 46 : 26;
    const s0 = clamp((across - total - split) / 2, 0, across);
    const settings = [s0, s0 + feeds[0]! * k + split];
    let out = "";
    // Feed to settings
    let from = f0;
    feeds.forEach((v, i) => {
      out += ribbon(at[0]! + bar, from, at[1]!, settings[i]!, v * k, ROCK, 0.42);
      from += v * k;
    });
    // Settings to products; what is in none of the four falls away
    const filled = made.map(() => 0);
    [ha, hb].forEach((h, i) => {
      let s = settings[i]!;
      SETTINGS[i]!.makes.forEach((rate, p) => {
        const size = rate * h * k;
        out += ribbon(at[1]! + bar, s, at[2]!, starts[p]! + filled[p]!, size, PRODUCT[p]!, 0.4);
        s += size;
        filled[p]! += size;
      });
    });
    // Products to sales and leftovers
    made.forEach((m, p) => {
      const [good, bad] = [sold[p]! * k, Math.max(0, m - sold[p]!) * k];
      out += ribbon(at[2]! + bar, starts[p]!, at[3]!, starts[p]!, good, PRODUCT[p]!, 0.55);
      if (bad > 0.4) {
        const [a0, a1] = [at[2]! + bar, at[3]! - (wide ? w * 0.09 : 50)];
        const from = starts[p]! + good;
        const [x, y, rw, rh] = wide ? [a0, from, a1 - a0, bad] : [from, a0, bad, a1 - a0];
        out += `<rect x="${n(x)}" y="${n(y)}" width="${n(rw)}" height="${n(rh)}" fill="url(#left)"/>`;
      }
      out += node(at[2]!, starts[p]!, m * k, PRODUCT[p]!) + node(at[3]!, starts[p]!, good, PRODUCT[p]!);
    });
    out += node(at[0]!, f0, total, "#c9b698");
    [INK.go, PRODUCT[SAND]!].forEach((colour, i) => (out += node(at[1]!, settings[i]!, feeds[i]! * k, colour)));

    // Words
    const strong = `font-weight="700" ${HALO}`;
    const left = (p: number) => {
      const [cap, over] = [market[p]!, made[p]! - sold[p]!];
      return over >= 1 ? [`${big(over)} unsold`, INK.hot] : cap - sold[p]! < 1 ? ["market full", INK.go] : [`room for ${big(cap - sold[p]!)}`, INK.muted];
    };
    if (wide) {
      out += text(22, f0 + total / 2 - 4, `${fmt(feed / 1000)}k tons`, strong, "#fffdf6", 16) + text(22, f0 + total / 2 + 15, "of rock fed in", HALO, INK.soft);
      [ha, hb].forEach((h, i) => {
        if (h < 1) return;
        const y = settings[i]! + (feeds[i]! * k) / 2;
        out += text(at[1]! + 24, y - 3, SETTINGS[i]!.name, strong, "#fffdf6", 15) + text(at[1]! + 24, y + 15, `${fmt(h)} hours`, `class="n" ${HALO}`, INK.soft);
      });
      if (idle >= 1) out += text(at[1]!, settings[1]! + feeds[1]! * k + 24, `${fmt(idle)} hours idle`, "", INK.muted);
      made.forEach((m, p) => {
        const y = starts[p]! + (m * k) / 2;
        const [word, tone] = left(p);
        out += text(at[2]! + 24, y - 3, PRODUCTS[p]!, strong, "#fffdf6", 15) + text(at[2]! + 24, y + 15, `${big(m)} tons`, `class="n" ${HALO}`, INK.soft);
        const x = at[3]! + 28;
        const full = clamp(sold[p]! / Math.max(1, market[p]!), 0, 1);
        const meter = Math.min(150, w - x);
        out += text(x, y - 9, money(sold[p]! * MARGIN[p]!), 'font-weight="800" letter-spacing="-.03em"', "#fffdf6", 19) + text(x + 74, y - 9, `at $${MARGIN[p]} a ton`, "", INK.muted, 12.5);
        out += `<rect x="${n(x)}" y="${n(y + 1)}" width="${n(meter)}" height="5" rx="2.5" fill="${INK.line2}"/><rect x="${n(x)}" y="${n(y + 1)}" width="${n(meter * full)}" height="5" rx="2.5" fill="${PRODUCT[p]}"/>${text(x, y + 22, word!, 'font-weight="600"', tone, 12.5)}`;
      });
      out += [["Feed", at[0]!], ["Crusher setting", at[1]!], ["Product", at[2]!], ["Sold", at[3]!]].map(([t, x]) => text(x as number, 11, t as string, 'class="n" letter-spacing=".06em"', INK.faint, 11.5)).join("");
    } else {
      out += text(w / 2, 20, `${fmt(feed / 1000)}k tons of rock fed in`, 'text-anchor="middle" font-weight="700"', "#fffdf6", 14);
      [ha, hb].forEach((h, i) => {
        if (h < 1) return;
        const x = clamp(settings[i]! + (feeds[i]! * k) / 2, 52, w - 52);
        out += text(x, at[1]! - 10, `${SETTINGS[i]!.name}, ${fmt(h)} h`, `text-anchor="middle" ${strong}`, "#fffdf6", 13);
      });
      made.forEach((m, p) => {
        const x = starts[p]! + (m * k) / 2;
        const [word, tone] = left(p);
        const mid = 'text-anchor="middle"';
        out += text(x, at[2]! - 10, p === 1 ? "Interm." : PRODUCTS[p]!, `${mid} ${strong}`, "#fffdf6", 12.5) + text(x, at[2]! + 30, big(m), `${mid} class="n" ${HALO}`, INK.soft, 12);
        out += text(x, at[3]! + 34, money(sold[p]! * MARGIN[p]!), `${mid} font-weight="800" letter-spacing="-.03em"`, "#fffdf6", 15.5);
        word!.split(/ (?=\S+$)/).forEach((part, j) => (out += text(x, at[3]! + 53 + j * 14, part, `${mid} font-weight="600"`, tone, 11.5)));
      });
      out += text(w / 2, at[3]! + 92, "margin on what sells", 'text-anchor="middle"', INK.muted, 12.5);
    }
    draw(el, w, wide ? across + 14 : 590, `<defs><pattern id="left" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="9" height="9" fill="${INK.no}" opacity=".16"/><rect width="4" height="9" fill="${INK.no}" opacity=".75"/></pattern></defs>${wide ? `<g transform="translate(0 14)">${out}</g>` : out}`);
  }
  onWidth(view, (width) => {
    w = width;
    paint();
  });
  send();
}
