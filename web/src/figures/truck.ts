/** A truck against federal weight law: stretch it, wet the stone, or add one pound too many. */
import { latest } from "../client/engine";
import { type Rig, type RigName, RIGS, truckRequest } from "../client/open";
import { groupBars, truckReads, truckVerdict } from "../client/truck";
import type { Bridge } from "./_truck3d";
import { $, clamp, failed, judge, range, reader, script, seg, stage, took } from "./lib";

/** A full semi carries this much; every truck's heap is drawn against it. */
const FULL = 50000;

export default function (root: HTMLElement) {
  const view = $(root, "[data-scene]");
  const bars = $(root, "[data-groups]");
  const verdict = judge(root);
  const load = reader(root, "load");
  const gross = reader(root, "gross");
  const trips = reader(root, "trips");
  const ms = took(root);
  const more = $<HTMLButtonElement>(root, "[data-pound]");
  let bridge: Bridge | undefined;
  let name: RigName = "semi";
  let legal = FULL;
  let pound = false;
  let last: Parameters<Bridge["set"]> | undefined;
  const rig = (): Rig => RIGS[name];

  const ask = latest("truck", (reply, q: ReturnType<typeof truckRequest>) => {
    if (!reply.ok) return failed(root, reply.error);
    const t = reply.data;
    legal = t.payload;
    ms(reply.ms);
    const words = truckReads(t);
    load(words.load[0]!, words.load[1]!, t.legal ? "good" : "bad");
    gross(words.gross[0]!, undefined, t.legal ? "" : "bad");
    trips(words.trips[0]!);
    bars.innerHTML = groupBars(t);
    verdict(...truckVerdict(t));
    more.textContent = pound ? "Take the pound off" : "Add one more pound";
    more.setAttribute("aria-pressed", String(pound));
    const room = rig().volume * 1.35 * 2000;
    last = [t, q.spacings[rig().slide]!, t.carried / room];
    bridge?.set(...last);
  });
  const send = () => ask(truckRequest(name, gap.value, water.value, pound ? legal + 1 : undefined));
  const changed = () => {
    pound = false;
    send();
  };
  const gap = range(root, "gap", (v) => `${v} ft`, changed);
  const water = range(root, "water", (v) => `${v}%`, changed);
  seg(root, "rig", (v) => {
    name = v as RigName;
    const r = rig();
    const input = $<HTMLInputElement>(root, '[data-range="gap"] input');
    input.min = String(r.range[0]);
    input.max = String(r.range[1]);
    gap.set(r.gaps[r.slide]!);
    bridge?.rig(r, gap.value);
    changed();
  });
  more.addEventListener("click", () => {
    pound = !pound;
    send();
  });
  send();
  void stage(view, async () => {
    const { bridge: build } = await script(() => import("./_truck3d"));
    bridge = await build(view, $<HTMLCanvasElement>(view, "canvas"), (feet) => {
      const [lo, hi] = rig().range;
      const to = clamp(Math.round(gap.value + feet), lo, hi);
      if (to === gap.value) return;
      gap.set(to);
      changed();
    });
    bridge.rig(rig(), gap.value);
    if (last) bridge.set(...last);
    root.classList.add("lit");
    return bridge;
  });
}
