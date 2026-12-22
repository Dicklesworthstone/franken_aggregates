/** What a rail slot is worth at each level of output, and how much of that range the public record allows. */
import { ask, latest } from "../client/engine";
import { OPEN } from "../client/open";
import { $, clamp, failed, finding, fmt, INK, judge, mix, onWidth, range, reader, usd } from "./lib";
import { draw, HALO, line, n, path, text } from "./_svg";

const [LO, HI] = [20000, 40000];
const STEPS = Array.from({ length: 41 }, (_, i) => LO + i * 500);
export default async function (root: HTMLElement) {
  const view = $(root, ".rail-view");
  const el = $<SVGSVGElement>(view, "svg");
  const title = finding(root);
  const most = reader(root, "most");
  const least = reader(root, "least");
  const verdict = judge(root);
  let w = 0;
  let curve: number[] = [];
  let ends = [27000, -18000];

  const send = latest("rail", (reply) => {
    if (!reply.ok) return failed(root, reply.error);
    ends = reply.data.values.map(Number);
    const [best, worst] = [Math.max(...ends), Math.min(...ends)];
    most(usd(best, 0, true), undefined, best > 0 ? "good" : "bad");
    least(usd(worst, 0, true), undefined, worst < 0 ? "bad" : "good");
    title(best === worst ? `At this output the option is worth *${usd(best, 0, true)}*` : `The same records make the option worth *${usd(best, 0, true)} or ${usd(worst, 0, true)}*`);
    if (worst > 0) verdict("yes", "Buy the slot", "It pays at every level of output the records allow.");
    else if (best <= 0) verdict("no", "Leave it", "It doesn’t pay at any level of output the records allow.");
    else verdict("maybe", "The records can’t decide", "Find out whether it makes more than 29,000 tons.");
    paint();
  });
  const both = () => send({ ...OPEN.rail, outputs: [low.value, high.value] });
  const low = range(root, "low", (v) => `${fmt(v)} tons`, (v) => {
    if (v > high.value) high.set(v);
    both();
  });
  const high = range(root, "high", (v) => `${fmt(v)} tons`, (v) => {
    if (v < low.value) low.set(v);
    both();
  });

  function paint() {
    if (!w || !curve.length) return;
    const small = w < 520;
    const h = Math.round(clamp(w * 0.52, 240, 380));
    const box = { l: small ? 52 : 62, r: w - 14, t: 26, b: h - 46 };
    const x = (tons: number) => mix(box.l, box.r, (tons - LO) / (HI - LO));
    const y = (v: number) => mix(box.b, box.t, (v + 22000) / 52000);
    const zero = y(0);
    const at = (tons: number) => {
      const k = clamp((tons - LO) / 500, 0, STEPS.length - 1);
      const i = Math.min(STEPS.length - 2, Math.floor(k));
      return mix(curve[i]!, curve[i + 1]!, k - i);
    };
    const part = (from: number, to: number) => {
      const inside = STEPS.filter((s) => s > from && s < to);
      return [from, ...inside, to].map((s) => [x(s), y(at(s))] as [number, number]);
    };
    const flip = clamp(29000, low.value, high.value);
    const fill = (a: number, b: number, c: string) => (b > a ? `<path d="${path([[x(a), zero], ...part(a, b), [x(b), zero]], true)}" fill="${c}" opacity=".34"/>` : "");
    const dot = (tons: number, v: number, side: "start" | "end") =>
      `<circle cx="${n(x(tons))}" cy="${n(y(v))}" r="8" fill="${v > 0 ? INK.go : INK.hot}" stroke="#14130f" stroke-width="4"/>${text(x(tons) + (side === "start" ? 14 : -4), y(v) + (v > 0 ? 5 : -16), usd(v, 0, true), `text-anchor="${side}" font-weight="700" ${HALO}`, v > 0 ? INK.go : INK.hot, 15)}`;
    draw(
      el,
      w,
      h,
      `<rect x="${n(x(low.value))}" y="${box.t - 14}" width="${n(Math.max(2, x(high.value) - x(low.value)))}" height="${n(box.b - box.t + 14)}" fill="rgba(154,208,255,.09)" rx="6"/>
${small ? text(box.r - 6, box.t + 4, "what records allow", 'text-anchor="end" font-weight="600"', "#9ad0ff") : text(clamp((x(low.value) + x(high.value)) / 2, box.l + 80, box.r - 80), box.t + 4, "what the public records allow", 'text-anchor="middle" font-weight="600"', "#9ad0ff")}
${[20000, 0, -20000].map((v) => text(box.l - 9, y(v) + 4, v ? `${v > 0 ? "+" : "−"}$${Math.abs(v) / 1000}k` : "$0", 'text-anchor="end" class="n"', INK.muted, 12)).join("")}
${[20000, 25000, 30000, 35000, 40000].map((v) => text(x(v), box.b + 19, small ? `${v / 1000}k` : fmt(v), `text-anchor="${v === HI ? "end" : "middle"}" class="n"`, INK.muted, 12)).join("")}
${text(box.l, h - 6, "Tons the quarry can make", "", INK.soft)}
${line(box.l, zero, box.r, zero, INK.line2, 'stroke-width="1.5"')}
${fill(low.value, flip, INK.go)}${fill(flip, high.value, INK.hot)}
<path d="${path(part(LO, HI))}" fill="none" stroke="#9ad0ff" stroke-width="3" stroke-linejoin="round" opacity=".4"/>
<path d="${path(part(low.value, high.value))}" fill="none" stroke="#fffdf6" stroke-width="3" stroke-linejoin="round"/>
${line(x(29000), zero - 7, x(29000), zero + 7, "#fffdf6", 'stroke-width="2.5"')}${text(x(29000) + 8, zero - 10, "29,000", `class="n" font-weight="650" ${HALO}`, "#fffdf6")}
${high.value > low.value ? dot(high.value, ends[1]!, "end") : ""}${dot(low.value, ends[0]!, "start")}`,
    );
  }
  onWidth(view, (width) => {
    w = width;
    paint();
  });
  const all = await ask("rail", { ...OPEN.rail, outputs: STEPS });
  if (!all.ok) return failed(root, all.error);
  curve = all.data.values.map(Number);
  both();
}
