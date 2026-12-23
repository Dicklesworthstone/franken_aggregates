/** One round of a wheel loader, played from its record, with its gauges and a slider that runs through it. */
import { TRACES } from "../traces";
import type { Dig } from "./_dig3d";
import { Round } from "./_round";
import { $, $$, loop, range, reduced, script, stage } from "./lib";

declare const LOADER_ROUND: string;

export default function (root: HTMLElement) {
  const view = $(root, "[data-scene]");
  const traces = $(root, "[data-traces]");
  const button = $<HTMLButtonElement>(root, "[data-play]");
  const job = $(root, "[data-job]");
  const values = $$(root, "[data-now]");
  const lines = TRACES.flatMap((t) => t.lines);
  let scene: Dig | undefined;
  let round: Round | undefined;
  let coming: Promise<Round> | undefined;
  const record = () =>
    (coming ??= (async () => {
      const reply = await fetch(LOADER_ROUND);
      if (!reply.ok) throw Error(`The loader's round did not arrive: ${reply.status}`);
      return (round = new Round(await reply.arrayBuffer()));
    })());
  let playing = false;
  let shown = "";
  const play = (on: boolean) => {
    playing = on;
    button.textContent = on ? "Pause" : "Play";
  };
  const show = (f: number) => {
    if (!round) return;
    const now = round.at(f);
    traces.style.setProperty("--at", (f / (round.head.frames - 1)).toFixed(4));
    lines.forEach((l, i) => {
      const text = l.text(now);
      if (values[i]!.textContent !== text) values[i]!.textContent = text;
    });
    if (now.job === shown) return;
    shown = now.job;
    const bands = $$(traces, "[data-job-of]");
    // Home again is the last look of the round, and has no band of its own.
    const band = bands.find((el) => el.dataset.jobOf === shown) ?? bands.at(-1)!;
    for (const el of bands) el.classList.toggle("on", el === band);
    job.textContent = band.title;
  };
  /** Seconds into the round that were last asked for, or that the gauges have run to on their own. */
  let at: number | undefined;
  /** Shows the round `v` seconds in, once its record is here. */
  const go = (v: number) =>
    void record().then(({ head }) => {
      show(v / head.each);
      scene?.seek(v / head.each);
      at = v;
      clock?.poke();
    }, console.warn);
  let clock: ReturnType<typeof loop> | undefined;
  const slider = range(
    root,
    "round",
    (v) => `${v.toFixed(1)} s`,
    (v) => {
      play(false);
      go(v);
    },
  );
  // Where motion is reduced nothing runs until it is asked to.
  play(!reduced);
  button.addEventListener("click", () => {
    play(!playing);
    if (playing) go(slider.value);
  });
  void stage(view, async () => {
    const it = await record();
    const { dig } = await script(() => import("./_dig3d"));
    scene = await dig(
      view,
      $<HTMLCanvasElement>(view, "canvas"),
      it,
      (f) => {
        show(f);
        slider.set(f * it.head.each);
      },
      () => playing,
    );
    // The slider may have been moved while the scene was being built.
    if (at !== undefined) scene.seek(at / it.head.each);
    root.classList.add("lit");
    return scene;
  }).then((seen) => {
    if (seen) return;
    // Without the 3D view the gauges keep their own time. Where data is saved, the record waits for the button.
    if (!round) play(false);
    clock = loop(
      root,
      (dt) => {
        if (!playing || !round) return;
        const { each, frames } = round.head;
        at = ((at ?? 0) + dt) % ((frames - 1) * each);
        slider.set(at);
        show(at / each);
        clock?.poke();
      },
      false,
    );
    clock.poke();
  });
}
