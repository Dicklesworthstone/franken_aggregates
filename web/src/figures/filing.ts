/** A company's printed figures against each other: change a last digit and see what can still be true. */
import { latest } from "../client/engine";
import { digits, domain, filingChart, filingFinding } from "../client/filing";
import { filingRequest } from "../client/open";
import type { Filing } from "../client/ops";
import { $, $$, failed, loop, mix, onWidth, reduced, took } from "./lib";

export default function (root: HTMLElement) {
  const svg = $<SVGSVGElement>(root, "[data-bands]");
  const rows = $$(root, "[data-digits]");
  const answer = $(root, "[data-answer]");
  const ms = took(root);
  const steps = [0, 0, 0, 0];
  let goal: Filing | undefined;
  /** Where each band is drawn now, and how much of the scale is in view, on the way to the goal. */
  let bands: [number, number][] = [];
  let view: [number, number] = [0, 1];
  let wide = 0;
  let still = true;

  const paint = () => {
    if (!goal || !wide) return;
    const drawn: Filing = still ? goal : { ...goal, joint: null, bands: bands.map(([a, b]) => [String(a), String(b)]) };
    const { h, svg: inner } = filingChart(drawn, wide, view);
    svg.setAttribute("viewBox", `0 0 ${wide} ${h}`);
    svg.style.height = `${h}px`;
    svg.innerHTML = inner;
  };
  // The bands slide to their new places, and the sliver they share lights up once they rest.
  const frame = loop(root, (dt) => {
    if (!goal || still) return;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 10);
    const to = domain(goal);
    let off = 0;
    const near = (a: number, b: number) => {
      off = Math.max(off, Math.abs(a - b));
      return mix(a, b, k);
    };
    bands = goal.bands.map((b, i) => [near(bands[i]![0], Number(b[0])), near(bands[i]![1], Number(b[1]))]);
    view = [near(view[0], to[0]), near(view[1], to[1])];
    if (off < 0.0015) {
      still = true;
      bands = goal.bands.map(([a, b]) => [Number(a), Number(b)]);
      view = to;
    }
    paint();
  });
  const ask = latest("filing", (reply, _q: object) => {
    if (!reply.ok) return failed(root, reply.error);
    const first = !goal;
    goal = reply.data;
    ms(reply.ms);
    if (first) {
      bands = goal.bands.map(([a, b]) => [Number(a), Number(b)]);
      view = domain(goal);
      paint();
    } else {
      still = false;
      frame.poke();
    }
    const said = filingFinding(goal);
    answer.classList.toggle("bad", !said.ok);
    $(answer, "b").textContent = said.head;
    $(answer, "span").textContent = said.why;
    rows.forEach((row, i) => {
      const at = row.contains(document.activeElement) ? (document.activeElement as HTMLElement).dataset.step : undefined;
      row.innerHTML = digits(i, steps[i]!, i ? goal!.near[i - 1] : undefined);
      if (at) $<HTMLButtonElement>(row, `[data-step="${at}"]`).focus({ preventScroll: true });
    });
  });
  const send = () => ask(filingRequest(steps));
  root.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLButtonElement>("[data-step]");
    if (!b) return;
    steps[Number(b.dataset.row)] = Number(b.dataset.step);
    send();
  });
  $(root, "[data-reset]").addEventListener("click", () => {
    steps.fill(0);
    send();
  });
  onWidth(svg.parentElement!, (w) => {
    wide = w;
    paint();
  });
  send();
}
