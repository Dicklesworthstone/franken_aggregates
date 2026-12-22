/** The most a test is worth at each accuracy, against what it costs. */
import { latest } from "../client/engine";
import { CURVE, evidenceRequest, OPEN } from "../client/open";
import type { Evidence } from "../client/ops";
import { $, $$, clamp, failed, finding, INK, judge, mix, onWidth, range, reader, toggle, usd } from "./lib";
import { draw, HALO, line, n, path, text } from "./_svg";

export default function (root: HTMLElement) {
  const view = $(root, ".worth-view");
  const el = $<SVGSVGElement>(view, "svg");
  const title = finding(root);
  const regrets = $$(root, "[data-regrets] li");
  const ceiling = reader(root, "ceiling");
  const value = reader(root, "value");
  const verdict = judge(root);
  let w = 0;
  let last: Evidence | undefined;

  const ask = latest("evidence", (reply, q: { cost: number; late: boolean }) => {
    if (!reply.ok) return failed(root, reply.error);
    last = reply.data;
    const most = Math.max(0, Number(last.ceiling));
    ceiling(usd(most), undefined, most ? "" : "bad");
    value(usd(last.value, 0, true), undefined, last.buy ? "good" : "bad");
    if (last.buy) verdict("yes", "Buy the test", "Open the bench if it passes. Leave it if it fails.");
    else if (q.late) verdict("no", "Don’t buy it", "The answer arrives after you’ve had to decide, so it can’t change anything.");
    else if (!most) verdict("no", "Don’t buy it", "At this accuracy a pass isn’t enough to act on. You’d do the same thing either way.");
    else if (Number(last.value) === 0) verdict("maybe", "It breaks even", "The test costs exactly what it’s worth.");
    else verdict("no", "Don’t buy it", `It would help, but only by ${usd(most)}, and it costs ${usd(q.cost)}.`);
    title(q.late ? "Results that come too late are worth *nothing*" : `At ${accuracy.value}% accuracy the drilling is worth *${usd(most)}* and costs ${usd(q.cost)}`);
    const worst = [last.without.regret, last.with.regret].map(Number);
    regrets.forEach((li, i) => {
      $(li, "s").style.width = `${(worst[i]! / Math.max(...worst, 1)) * 100}%`;
      $(li, "b").textContent = usd(worst[i]!);
    });
    paint();
  });
  const send = () => ask(evidenceRequest({ gain: OPEN.evidence.gain, loss: loss.value * 1000, accuracy: accuracy.value, cost: cost.value * 1000, late: late.on }));
  const accuracy = range(root, "accuracy", (v) => `${v}%`, send);
  const cost = range(root, "cost", (v) => usd(v * 1000), send);
  const loss = range(root, "loss", (v) => usd(v * 1000), send);
  const late = toggle(root, "late", send);

  function paint() {
    if (!w || !last) return;
    const small = w < 520;
    const h = Math.round(clamp(w * 0.56, 250, 400));
    const box = { l: small ? 48 : 58, r: w - 10, t: 22, b: h - 46 };
    const x = (a: number) => mix(box.l, box.r, (a - 50) / 50);
    const y = (v: number) => mix(box.b, box.t, clamp(v, 0, 200000) / 200000);
    const curve = last.curve.map(Number);
    const pts = CURVE.map((a, i) => [x(a), y(curve[i]!)] as [number, number]);
    const price = cost.value * 1000;
    const pays = CURVE.findIndex((_, i) => curve[i]! > price);
    const start = curve.findIndex((v) => v > 0);
    const worth = Math.max(0, Number(last.ceiling));
    const [mx, my] = [x(accuracy.value), y(worth)];
    const tone = last.buy ? INK.go : INK.no;
    const ticks =
      [50, 60, 70, 80, 90, 100].map((a) => text(x(a), box.b + 19, `${a}%`, `text-anchor="${a === 100 ? "end" : "middle"}" class="n"`, INK.muted, 12)).join("") +
      [0, 100000, 200000].map((v) => text(box.l - 9, y(v) + 4, v ? `$${v / 1000}k` : "$0", 'text-anchor="end" class="n"', INK.muted, 12) + line(box.l, y(v), box.r, y(v), INK.line)).join("");
    draw(
      el,
      w,
      h,
      `${ticks}${text(box.l, h - 6, "How often the test is right", "", INK.soft)}
${pays >= 0 ? `<path d="${path([...pts.slice(pays), [x(100), y(price)], [x(CURVE[pays]!), y(price)]], true)}" fill="${INK.go}" opacity=".2"/>` : ""}
<path d="${path(pts)}" fill="none" stroke="#bda8ff" stroke-width="3" stroke-linejoin="round"/>
${start > 8 && !small ? text(x(50) + 10, box.b - 12, `Worth nothing at ${CURVE[start - 1]}% or less`, "", INK.muted) : ""}
${line(box.l, y(price), box.r, y(price), INK.hot, 'stroke-width="2" stroke-dasharray="7 5"')}${text(box.l + 8, y(price) - 9, `Costs ${usd(price)}`, `font-weight="650" ${HALO}`, INK.hot)}
${line(mx, my, mx, box.b, "rgba(255,253,246,.45)")}<circle cx="${n(mx)}" cy="${n(my)}" r="9" fill="${tone}" stroke="#14130f" stroke-width="4"/>
${text(mx - 14, my - 12, `Worth ${usd(worth)}`, `text-anchor="end" font-weight="700" ${HALO}`, "#fffdf6", small ? 13.5 : 15)}`,
    );
  }
  onWidth(view, (width) => {
    w = width;
    paint();
  });
  send();
}
