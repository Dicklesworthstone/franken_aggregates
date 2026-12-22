/** The hero: four markets and a season of plant hours, solved again on every change. */
import { latest, warm } from "../client/engine";
import { insight, limit } from "../client/insight";
import { MARGIN, OPEN } from "../client/open";
import type { Slate } from "../client/ops";
import { $, $$, failed, range, reader, seg, took, usd } from "./lib";
import type { Yard } from "./_yard3d";

const CASES: Record<string, number[]> = {
  a: [300, 250, 150, 300],
  b: [300, 250, 300, 300],
  c: [600, 600, 600, 600],
  d: [300, 250, 300, 50],
};

export default async function (root: HTMLElement) {
  warm();
  const pins = $$(root, "[data-pin]");
  const profit = reader(root, "profit");
  const hour = reader(root, "hour");
  const line = $(root, "[data-insight]");
  const ms = took(root);
  let scene: Yard | undefined;
  let shown: { made: number[]; caps: number[] } | undefined;

  const ask = latest("slate", (reply, q: { caps: number[]; hours: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    const s: Slate = reply.data;
    ms(reply.ms);
    profit(usd(s.profit), "the best plan for these markets");
    hour(usd(s.hour[0]), limit(s));
    s.ton.forEach((v, i) => {
      const n = Number(v);
      const pin = pins[i]!;
      $(pin, "b").textContent = usd(v, 2, true);
      pin.classList.toggle("bad", n < 0);
      pin.classList.toggle("low", n >= 0 && n < MARGIN[i]! / 3);
    });
    line.textContent = insight(s);
    shown = { made: s.produced.map(Number), caps: q.caps };
    scene?.set(shown.made, shown.caps);
  });
  const caps = [0, 1, 2, 3].map((i) =>
    range(root, `cap${i}`, (v) => `${v}k`, () => {
      cases.set("");
      send();
    }),
  );
  const send = () => ask({ caps: caps.map((c) => c.value * 1000), hours: OPEN.slate.hours });
  const cases = seg(root, "case", (v) => {
    CASES[v]!.forEach((c, i) => caps[i]!.set(c));
    send();
  });
  send();

  // The poster stays when there is no WebGL or the reader is saving data.
  const saving = (navigator as { connection?: { saveData?: boolean } }).connection?.saveData;
  if (saving) return void root.classList.add("flat");
  try {
    const { yard } = await import("./_yard3d");
    scene = await yard(
      root,
      $<HTMLCanvasElement>(root, "canvas"),
      (i, x, y, stem) => {
        if (innerWidth < 1000) return pins[i]!.style.removeProperty("transform");
        pins[i]!.style.transform = `translate(${x.toFixed(1)}px, ${(y - stem).toFixed(1)}px) translate(-50%, -100%)`;
        pins[i]!.style.setProperty("--stem", `${stem.toFixed(0)}px`);
      },
      () => root.classList.add("lit"),
    );
    const open = shown ?? { made: [300000, 165385, 150000, 151923], caps: OPEN.slate.caps };
    scene.set(open.made, open.caps);
  } catch (error) {
    console.warn("The yard is shown as a picture", error);
    root.classList.add("flat");
  }
}
