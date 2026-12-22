/** Two lots on either side of a specification, and the share that brings the mix inside it. */
import { latest } from "../client/engine";
import { blendRequest, OPEN } from "../client/open";
import type { Blend } from "../client/ops";
import { $, failed, finding, fit, fmt, loop, mix, range, reader, reduced, rng } from "./lib";

const CELL = 11;
const LOTS = [
  { name: "Lot A", fines: 0.05, stone: [232, 217, 188] },
  { name: "Lot B", fines: 0.2, stone: [196, 132, 86] },
] as const;

export default function (root: HTMLElement) {
  const title = finding(root);
  const fines = reader(root, "fines");
  const sell = reader(root, "sell");
  const canvas = $<HTMLCanvasElement>(root, ".blend-bar canvas");
  const needle = $(root, "[data-needle]");
  const out = $(root, "[data-average-out]");
  let last: Blend | undefined;
  let [w, h] = [0, 0];
  let split = OPEN.blend.share / 100;

  const ask = latest("blend", (reply) => {
    if (!reply.ok) return failed(root, reply.error);
    last = reply.data;
    const f = Number(last.fines);
    const tone = last.qualifies ? "good" : "bad";
    fines(`${fmt(f * 100, 1)}%`, last.qualifies ? "inside 10 to 15%" : f < 0.1 ? "too clean" : "too dirty", tone);
    sell(fmt(last.sellable), `of ${fmt(OPEN.blend.total)}`, tone);
    title(last.qualifies ? `This blend comes to *${fmt(f * 100, 1)}% fines*, inside the specification` : `At *${fmt(f * 100, 1)}% fines*, this blend can’t ship`);
    needle.style.left = `${(f / 0.25) * 100}%`;
  });
  const share = range(root, "share", (v) => `${v}%`, (v) => {
    ask(blendRequest(v));
    frame.poke();
  });

  // Every cell is a stone or, in its lot's proportion, a pinch of fines.
  const lots = rng(9);
  const cells = Array.from({ length: 4000 }, () => [lots(), lots(), lots(), lots()] as const);
  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    frame.poke();
  });
  const frame = loop(root, (dt) => {
    const goal = share.value / 100;
    if (!w) return;
    split = reduced ? goal : mix(split, goal, 1 - Math.exp(-dt * 12));
    ctx.clearRect(0, 0, w, h);
    const cols = Math.ceil(w / CELL) + 1;
    const rows = Math.ceil(h / CELL) + 1;
    const edge = split * w;
    for (let i = 0; i < cols * rows; i++) {
      const [a, b, c, d] = cells[i % cells.length]!;
      const x = (i % cols) * CELL + (a - 0.5) * 5;
      const y = Math.floor(i / cols) * CELL + (b - 0.5) * 5;
      const lot = LOTS[x < edge ? 0 : 1]!;
      const [r, g, bl] = lot.stone;
      if (c < lot.fines) {
        ctx.fillStyle = `rgb(${r * 0.62},${g * 0.62},${bl * 0.62})`;
        for (let k = 0; k < 11; k++) ctx.fillRect(x + ((k * 5 + a * 9) % 10), y + ((k * 7 + b * 9) % 10), 1.7, 1.7);
        continue;
      }
      const v = 0.72 + d * 0.34;
      ctx.fillStyle = `rgb(${r * v},${g * v},${bl * v})`;
      ctx.beginPath();
      ctx.ellipse(x + 4, y + 4, 4.4 + d * 1.8, 3.4 + a * 1.6, a * 3.1, 0, 7);
      ctx.fill();
    }
    ctx.font = "700 13.5px Inter, sans-serif";
    ctx.textBaseline = "middle";
    LOTS.forEach((lot, i) => {
      const text = `${lot.name}, ${lot.fines * 100}% fines`;
      const wide = ctx.measureText(text).width + 20;
      const room = i ? w - edge : edge;
      if (room < wide + 16) return;
      const x = i ? w - wide - 9 : 9;
      ctx.fillStyle = "rgba(13,12,8,0.86)";
      ctx.beginPath();
      ctx.roundRect(x, 9, wide, 27, 7);
      ctx.fill();
      ctx.fillStyle = "#fffdf6";
      ctx.fillText(text, x + 10, 23);
    });
    ctx.fillStyle = "#14130f";
    if (split > 0.004 && split < 0.996) ctx.fillRect(edge - 2, 0, 4, h);
  }, false);

  $(root, "[data-average]").addEventListener("click", () => {
    const no = last?.average;
    out.innerHTML = no
      ? `<b>Refused, ${no.code}.</b> Lot A tested 60 and lot B 30, but a sand equivalent doesn’t average by weight. Test the blend instead.`
      : "One lot on its own needs no averaging. Mix some of each and ask again.";
  });
  ask(blendRequest(share.value));
}
