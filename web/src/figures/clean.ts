/** Clean runs on one side; on the other, how many of the next hundred could still go wrong. */
import { latest } from "../client/engine";
import { $, failed, finding, fit, INK, loop, range, reader } from "./lib";

export default function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const title = finding(root);
  const bound = reader(root, "bound");
  let [w, h] = [0, 0];
  let rate = 0.0487;
  const ask = latest("clean", (reply, q: { runs: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    rate = Number(reply.data.bound);
    bound(`${(rate * 100).toFixed(1)}%`, "of the time, at 95% confidence", rate > 0.05 ? "bad" : "");
    title(`${q.runs} clean ${q.runs === 1 ? "run" : "runs"} can still hide a *${(rate * 100).toFixed(1)}%* failure rate`);
    frame.poke();
  });
  const runs = range(root, "runs", String, (v) => {
    ask({ runs: v });
    frame.poke();
  });
  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    frame.poke();
  });
  const frame = loop(
    root,
    () => {
      if (!w) return;
      ctx.clearRect(0, 0, w, h);
      ctx.font = "600 13px Inter, sans-serif";
      ctx.textBaseline = "top";
      ctx.fillStyle = INK.soft;
      ctx.fillText("Runs so far", 0, 0);
      const split = Math.round(w * 0.6);
      ctx.fillText(w < 420 ? "Next 100" : "Of the next 100, this many could fail", split, 0);
      const grid = (x0: number, wide: number, cols: number, count: number, colour: (i: number) => string) => {
        const rows = Math.ceil(count / cols);
        const cell = Math.min(wide / cols, (h - 26) / rows);
        for (let i = 0; i < count; i++) {
          ctx.fillStyle = colour(i);
          ctx.beginPath();
          ctx.roundRect(x0 + (i % cols) * cell, 26 + Math.floor(i / cols) * cell, cell * 0.74, cell * 0.74, cell * 0.2);
          ctx.fill();
        }
      };
      grid(0, split - 24, w < 420 ? 24 : 40, 600, (i) => (i < runs.value ? "#6ee7b0" : "rgba(255,244,214,0.08)"));
      const fail = rate * 100;
      grid(split, w - split, w < 420 ? 10 : 20, 100, (i) => (i < Math.floor(fail) ? INK.hot : i < fail ? "rgba(255,138,61,0.5)" : "rgba(255,244,214,0.14)"));
    },
    false,
  );
  ask({ runs: runs.value });
}
