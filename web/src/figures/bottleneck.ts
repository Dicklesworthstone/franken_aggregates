/** Rock through a jaw crusher and a screen: the machines at work, and what the pair of them can pass. */
import { latest } from "../client/engine";
import { OPEN } from "../client/open";
import type { Line } from "./_line3d";
import { $, download, failed, finding, fmt, range, reader, script, seg, stage } from "./lib";

/** The line as it runs once the first stones have filled it, so that nobody waits for that. */
declare const PLANT_STATE: string;
const TODAY = OPEN.bottleneck.line;

export default function (root: HTMLElement) {
  const box = $(root, "[data-scene]");
  const title = finding(root);
  const gain = reader(root, "gain");
  const naive = reader(root, "naive");
  const scale = $(box, "[data-weighed]");
  const pace = $(box, "[data-weighed] + span");
  let flow = 520;
  let line: Line | undefined;

  const show = () => line?.set(flow, crusher.value, screen.value);
  const ask = latest("bottleneck", (reply, q: { new: number; screen: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    const r = reply.data;
    flow = TODAY + Number(r.gain_tph);
    title(`A ${q.new}-ton crusher ${q.screen < q.new ? "behind" : "with"} a ${q.screen}-ton screen adds *${r.gain_tph} tons an hour*`);
    gain(`+${fmt(r.gain)}`, `tons a year, or ${r.gain_tph} an hour`, "good");
    naive(`+${fmt(r.naive)}`);
    show();
  });
  const send = () => {
    show();
    ask({ ...OPEN.bottleneck, new: crusher.value, screen: screen.value });
  };
  const crusher = range(root, "crusher", (v) => `${v} tons/h`, send);
  const screen = range(root, "screen", (v) => `${v} tons/h`, send);
  const look = seg(root, "look", (v) => line?.look(v));
  // The whole line is too long for a phone to start on.
  if (innerWidth < 700) look.set("jaw");

  void stage(box, async () => {
    const [{ line: build }, settled] = await Promise.all([
      script(() => import("./_line3d")),
      // Without it the plant starts empty and fills up.
      PLANT_STATE ? download(PLANT_STATE, async (r) => new Float32Array(await r.arrayBuffer())).catch(() => undefined) : undefined,
    ]);
    line = await build(box, $<HTMLCanvasElement>(box, "canvas"), settled, (tph, slow) => {
      pace.textContent = `shown ${slow} times slower`;
      const all = tph.reduce((a, b) => a + b, 0);
      if (all > 1) scale.textContent = `${fmt(Math.round(all / 5) * 5)} tons/h`;
    });
    if (look.value) line.look(look.value);
    show();
    return line;
  });
}
