/** Two years of sales as blocks: width is tons, height is price, and the solid cap is the margin that's kept. */
import { latest } from "../client/engine";
import { MIX, mixRequest } from "../client/open";
import type { Mix } from "../client/ops";
import { $, clamp, failed, finding, INK, onWidth, PRODUCT, range, reader, usd } from "./lib";
import { draw, line, n, text } from "./_svg";

const TOP = 28.5;
export default function (root: HTMLElement) {
  const view = $(root, ".mix-view");
  const el = $<SVGSVGElement>(view, "svg");
  const title = finding(root);
  const asp = reader(root, "asp");
  const like = reader(root, "like");
  const margin = reader(root, "margin");
  let w = 0;
  let last: Mix | undefined;

  const ask = latest("mix", (reply) => {
    if (!reply.ok) return failed(root, reply.error);
    last = reply.data;
    const { before, after } = last;
    const up = Number(after.asp) - Number(before.asp);
    const cents = Number(after.asp) % 1 ? 2 : 0;
    asp(`${usd(before.asp, cents)} → ${usd(after.asp, cents)}`, `${usd(up, 2, true)} a ton`);
    const same = last.like_for_like;
    like(same === null ? "None" : usd(same, 2, true), same === null ? "no product sold in both years" : "a ton", Number(same) < 0 ? "bad" : "");
    margin(usd(last.change, 0, true), `${usd(before.contribution)} → ${usd(after.contribution)}`, Number(last.change) < 0 ? "bad" : Number(last.change) > 0 ? "good" : "");
    const [price, kept] = [Number(up.toFixed(2)), Number(last.change)];
    const way = (v: number) => (v > 0 ? "rose" : "fell");
    title(price && kept ? `The average ${way(price)} *${usd(Math.abs(price), price % 1 ? 2 : 0)}* and margin ${way(kept)} ${usd(Math.abs(kept))}` : `The average moved *${usd(price, 2)}* and margin moved ${usd(kept)}`);
    paint();
  });
  const send = () => {
    ask(mixRequest(share.value, move.value));
    paint();
  };
  const share = range(root, "share", (v) => `${v}% of tons`, send);
  const move = range(root, "move", (v) => usd(v, 2, true), send);

  function paint() {
    if (!w || !last) return;
    const small = w < 520;
    const h = Math.round(clamp(w * 0.6, 270, 430));
    const [top, base] = [8, h - 34];
    const gap = small ? 26 : 56;
    const wide = (w - gap - 2) / 2;
    const y = (usdTon: number) => base - ((base - top) * usdTon) / TOP;
    const year = (x0: number, dear: number, by: number, average: number, name: string) => {
      let x = x0;
      const blocks = MIX.prices.map((p, i) => {
        const wd = (wide * (i ? dear : 100 - dear)) / 100;
        const [price, cost] = [p + by, MIX.costs[i]!];
        const c = PRODUCT[i ? 2 : 3]!;
        const at = x;
        x += wd;
        if (wd < 1) return "";
        const kept = price - cost;
        const [hi, lo] = [Math.max(price, cost), Math.min(price, cost)];
        return `<rect x="${n(at + 1)}" y="${n(y(lo))}" width="${n(Math.max(0, wd - 2))}" height="${n(base - y(lo))}" fill="${c}" opacity=".22"/><rect x="${n(at + 1)}" y="${n(y(hi))}" width="${n(Math.max(0, wd - 2))}" height="${n(Math.max(0, y(lo) - y(hi)))}" fill="${kept < 0 ? INK.no : c}"/>${
          wd > (small ? 44 : 62) ? text(at + wd / 2, base - 34, `${usd(price, price % 1 ? 2 : 0)}`, 'text-anchor="middle" class="n" font-weight="650"', "#fffdf6", small ? 12.5 : 14) + (wd > 78 ? text(at + wd / 2, base - 14, `keeps ${usd(kept, kept % 1 ? 2 : 0)}`, 'text-anchor="middle"', INK.soft, 12.5) : "") : ""
        }`;
      });
      // The label sits above the line, or under it when the first block is too narrow to clear the second one's cap.
      const under = (wide * (100 - dear)) / 100 < 100 && y(MIX.prices[0]! + by) - y(average) > 40;
      return `${blocks.join("")}${line(x0 - 4, y(average), x0 + wide + 4, y(average), "#fffdf6", 'stroke-width="2.5"')}${text(x0 + 2, y(average) + (under ? 21 : -9), `average ${usd(average, average % 1 ? 2 : 0)}`, 'font-weight="700" paint-order="stroke" stroke="#14130f" stroke-width="6" stroke-linejoin="round"', "#fffdf6", small ? 13 : 14.5)}${text(x0, h - 10, name, 'font-weight="600"', INK.soft)}`;
    };
    draw(
      el,
      w,
      h,
      `${line(0, base, w, base)}${year(1, MIX.share, 0, Number(last.before.asp), "Last year")}${year(1 + wide + gap, share.value, move.value, Number(last.after.asp), "This year")}`,
    );
  }
  onWidth(view, (width) => {
    w = width;
    paint();
  });
  send();
}
