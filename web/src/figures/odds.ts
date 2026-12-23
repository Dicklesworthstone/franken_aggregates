/** A sealed forecast as twenty stones of equal chance, scored for whatever outcome the reader drags to. */
import { ask, latest } from "../client/engine";
import { FIRST, headline, penalty, sealedRequest, sealVerdict, shown, span, SUBJECTS, type Tape } from "../client/forecasts";
import type { Forecast } from "../client/ops";
import { $, $$, clamp, failed, finding, INK, judge, mix, onWidth, range, reader, rng, seg, toggle, took } from "./lib";
import { HALO, line, n, path, text } from "./_svg";

const RULE = "#f2c14e";
const PAPER = "#fffdf6";
type Point = [x: number, y: number];
/** One crushed stone, 100 units across: its outline, then its faces, lit from the upper left. */
function stone(seed: number) {
  const lot = rng(seed);
  const sides = 6 + Math.floor(lot() * 3);
  const [turn, lean, flat] = [lot() * 6.28, lot() * 3.14, 0.8 + lot() * 0.14];
  const rim = Array.from({ length: sides }, (_, i): Point => {
    const a = turn + ((i + lot() * 0.55) / sides) * 6.283;
    const r = 44 + lot() * 7;
    // Broken stone is longer than it is wide.
    const [u, v] = [Math.cos(a - lean) * r, Math.sin(a - lean) * r * flat];
    return [u * Math.cos(lean) - v * Math.sin(lean), u * Math.sin(lean) + v * Math.cos(lean)];
  });
  const top = rim.map(([x, y]): Point => [x * 0.46 - 5 + lot() * 5, y * 0.46 - 7 + lot() * 5]);
  const face = (points: Point[], light: number) => `<path d="${path(points, true)}" fill="${light > 0 ? "#fff" : "#07070a"}" opacity="${(Math.abs(light) * (light > 0 ? 0.42 : 0.5)).toFixed(2)}"/>`;
  const faces = rim.map((p, i) => {
    const j = (i + 1) % sides;
    const q = rim[j]!;
    const [mx, my] = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
    return face([p, q, top[j]!, top[i]!], clamp((-0.55 * mx - 0.83 * my) / 42 + (lot() - 0.5) * 0.3, -1, 1));
  });
  return `<g data-stone><path class="base" d="${path(rim, true)}"/>${faces.join("")}${face(top, 0.35 + lot() * 0.25)}</g>`;
}
/** Piles for stones `size` wide: each takes the lowest loose value and all that would touch it, then makes room for its neighbours. */
function piles(at: number[], size: number) {
  const out: number[][] = [];
  for (const x of at) {
    const last = out.at(-1);
    if (last && x - last[0]! < size) last.push(x);
    else out.push([x]);
  }
  const middle = out.map((p) => p.reduce((sum, v) => sum + v, 0) / p.length);
  for (let pass = 0; pass < 30; pass++) {
    for (let i = 1; i < middle.length; i++) {
      const short = (size - (middle[i]! - middle[i - 1]!)) / 2;
      if (short <= 0) continue;
      middle[i - 1]! -= short;
      middle[i]! += short;
    }
  }
  return out.map((p, i) => ({ middle: middle[i]!, count: p.length }));
}
/** Round numbers between the ends of the axis, about `most` of them. `unit` is the smallest step that can be named. */
function ticks(lo: number, hi: number, most: number, unit: number) {
  const rough = (hi - lo) / most;
  const ten = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 2.5, 5, 10].map((k) => k * ten).find((s) => s >= rough && s % unit === 0) ?? 10 * ten;
  return Array.from({ length: Math.floor(hi / step) - Math.ceil(lo / step) + 1 }, (_, i) => (Math.ceil(lo / step) + i) * step);
}

export default async function (root: HTMLElement) {
  const view = $(root, ".odds-view");
  const el = $<SVGSVGElement>(view, "svg");
  const file = JSON.parse($(root, "[data-tape]").textContent!) as string;
  const whens = $$(root, "[data-when]");
  const slider = $<HTMLInputElement>(root, '[data-range="outcome"] input');
  const title = finding(root);
  const verdict = judge(root);
  const ours = reader(root, "penalty");
  const theirs = reader(root, "rule");
  const ms = took(root);
  const loaded = await fetch(file);
  if (!loaded.ok) return failed(root, `${file}: ${loaded.status}`);
  const tape = (await loaded.json()) as Tape;

  let subject = SUBJECTS[FIRST.subject]!;
  let time = FIRST.time;
  let odds: Forecast | undefined;
  let turn = 0;
  let [w, h] = [0, 0];

  el.innerHTML = `<g data-back></g><g data-stones>${Array.from({ length: 20 }, (_, i) => stone(i + 41)).join("")}</g><g data-front></g>`;
  const [back, front] = [$<SVGGElement>(el, "[data-back]"), $<SVGGElement>(el, "[data-front]")];
  const stones = $$<SVGGElement>(el, "[data-stone]");

  const send = latest("forecast", (reply, asked: { outcome: number; turn: number }) => {
    if (asked.turn !== turn) return;
    if (!reply.ok && !reply.refusal) return failed(root, reply.error);
    ms(reply.ms);
    verdict(...sealVerdict(reply.ok ? reply.data : reply.refusal!));
    view.classList.toggle("forged", !reply.ok);
    if (reply.ok) {
      const { lead, penalty: mine, baseline_penalty: rule } = reply.data;
      ours(penalty(subject, mine), subject.unit, lead > 0 ? "good" : "");
      theirs(penalty(subject, rule), subject.unit, lead < 0 ? "good" : "");
      title(headline(subject, time, asked.outcome, lead));
    } else {
      ours("Not scored", "");
      theirs("Not scored", "");
      title("With one digit changed, *the forecast is refused*");
    }
  });
  const score = () => send({ ...sealedRequest(tape[subject.id(time)]!, outcome.value, forge.on), turn });
  const outcome = range(root, "outcome", (v) => `${shown(subject, v)} ${subject.unit}`, () => {
    mark();
    score();
  });
  const forge = toggle(root, "forge", score);

  /** Where the drawing runs, in pixels. */
  const box = () => ({ l: 14, r: w - 14, t: 56, b: h - 50 });
  const x = (v: number) => mix(box().l, box().r, (v - Number(slider.min)) / (Number(slider.max) - Number(slider.min)));
  /** A label beside its line: on the side asked for if it fits there, else on the other, else from the edge. */
  const beside = (v: number, y: number, s: string, fill: string, left: boolean) => {
    const at = x(v);
    const long = s.length * 7.3 + 9;
    const fits = [at - long > 0, at + long < w];
    if (!fits[0] && !fits[1]) return text(0, y, s, `font-weight="650" ${HALO}`, fill, 13.5);
    const side = left ? fits[0] : !fits[1];
    return text(at + (side ? -9 : 9), y, s, `text-anchor="${side ? "end" : "start"}" font-weight="650" ${HALO}`, fill, 13.5);
  };

  /** What a dragged outcome moves. The two labels keep to the outer sides of the two lines. */
  function mark() {
    if (!w || !odds) return;
    const { b } = box();
    const at = x(outcome.value);
    const rule = Number(odds.baseline);
    const below = outcome.value < rule;
    front.innerHTML = `${line(at, 8, at, b, PAPER, 'stroke-width="2"')}<circle cx="${n(at)}" cy="${n(b)}" r="8" fill="${PAPER}" stroke="#14130f" stroke-width="3"/>${beside(outcome.value, 19, `If it’s ${shown(subject, outcome.value)}`, PAPER, below)}${beside(rule, 41, `${subject.rule}: ${shown(subject, rule)}`, RULE, !below)}`;
  }
  /** What a newly picked forecast moves. */
  function paint() {
    if (!w || !odds) return;
    const { l, r, t, b } = box();
    el.setAttribute("viewBox", `0 0 ${w} ${h}`);
    const at = odds.stones.map((v) => x(Number(v)));
    // The largest stones whose tallest pile still fits under the labels.
    let size = Math.min(58, w / 11);
    while (size > 12 && Math.max(...piles(at, size).map((p) => p.count)) * size * 0.88 > b - t - 4) size -= 1;
    let i = 0;
    for (const { middle, count } of piles(at, size)) {
      for (let up = 0; up < count; up++) {
        stones[i++]!.style.transform = `translate(${n(clamp(middle, l + size / 2, r - size / 2))}px, ${n(b - 2 - size * (0.46 + up * 0.88))}px) scale(${(size / 100).toFixed(4)})`;
      }
    }
    const small = w < 520;
    const named = ticks(Number(slider.min), Number(slider.max), small ? 4 : 6, 1000 / 10 ** subject.digits);
    const whole = named.every((v) => v % 1000 === 0);
    back.innerHTML = `${line(l, b, r, b, INK.line2, 'stroke-width="1.5"')}${named
      .map((v) => `${line(x(v), b, x(v), b + 5)}${text(clamp(x(v), 16, w - 16), b + 21, whole ? (v / 1000).toString() : shown(subject, v), 'text-anchor="middle" class="n"', INK.muted, 12)}`)
      .join("")}${text(l, h - 6, subject.axis, "", INK.soft, small ? 11.5 : 13)}${line(x(Number(odds.baseline)), 30, x(Number(odds.baseline)), b, RULE, 'stroke-width="2" stroke-dasharray="5 4"')}`;
    mark();
  }

  async function pick() {
    const mine = ++turn;
    const reply = await ask("forecast", sealedRequest(tape[subject.id(time)]!, 0));
    if (mine !== turn) return;
    if (!reply.ok) return failed(root, reply.error ?? reply.refusal?.why);
    odds = reply.data;
    const { lo, hi, start } = span(subject, odds);
    [slider.min, slider.max, slider.step] = [String(lo), String(hi), String(subject.step)];
    outcome.set(start);
    paint();
    score();
  }
  const times = { month: seg(root, "month", (v) => ((time = v), void pick())), quarter: seg(root, "quarter", (v) => ((time = v), void pick())) };
  seg(root, "subject", (v) => {
    subject = SUBJECTS[v]!;
    const when = v === "price" ? "month" : "quarter";
    for (const row of whens) row.hidden = row.dataset.when !== when;
    time = times[when].value;
    void pick();
  });

  // The outcome can be dragged on the picture as well as on its slider.
  const drag = (event: PointerEvent) => {
    const { l, r } = box();
    const [lo, hi] = [Number(slider.min), Number(slider.max)];
    const v = mix(lo, hi, clamp((event.clientX - el.getBoundingClientRect().left - l) / (r - l), 0, 1));
    const to = clamp(lo + Math.round((v - lo) / subject.step) * subject.step, lo, hi);
    if (to === outcome.value) return;
    outcome.set(to);
    mark();
    score();
  };
  // A finger may only be scrolling past, so it counts once it moves sideways or lifts where it came down.
  let resting: number | undefined;
  el.addEventListener("pointerdown", (event) => {
    el.setPointerCapture(event.pointerId);
    resting = event.pointerType === "touch" ? event.clientX : undefined;
    if (resting === undefined) drag(event);
  });
  el.addEventListener("pointermove", (event) => {
    if (!el.hasPointerCapture(event.pointerId)) return;
    if (resting !== undefined && Math.abs(event.clientX - resting) < 6) return;
    resting = undefined;
    drag(event);
  });
  el.addEventListener("pointerup", drag);

  // The style sheet sets the height, so nothing on the page moves when this loads. On a phone the box has padding.
  onWidth(view, () => {
    const at = el.getBoundingClientRect();
    [w, h] = [Math.round(at.width), Math.round(at.height)];
    paint();
  });
  await pick();
}
