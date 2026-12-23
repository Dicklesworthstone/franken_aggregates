/** A lane-mile of road base, priced in every state with the Geological Survey's 2025 figures. */
import { latest } from "../client/engine";
import { ROAD, roadRequest } from "../client/open";
import { heatOf, ladder, type Priced, roadReads } from "../client/road";
import type { Road } from "../client/ops";
import type { Relief } from "./_map3d";
import { $, $$, failed, range, reader, script, stage, took, usd } from "./lib";

export default function (root: HTMLElement) {
  const view = $(root, "[data-scene]");
  const flat = $<SVGSVGElement>(root, "[data-flat]");
  const pick = $<HTMLSelectElement>(root, "select");
  const strip = $(root, "[data-ladder]");
  const split = $(root, "[data-split]");
  const ring = $<SVGCircleElement>(flat, "circle");
  const states = JSON.parse($(root, "[data-prices]").textContent!) as Priced[];
  const reads = Object.fromEntries((["total", "stone", "haul", "reach"] as const).map((n) => [n, reader(root, n)]));
  const ms = took(root);
  const perUnit = Number(flat.dataset.miles);
  let code: string = ROAD.state;
  let road: Road | undefined;
  let relief: Relief | undefined;

  function show() {
    const i = states.findIndex((s) => s.code === code);
    if (!road || i < 0) return;
    const words = roadReads(road, i, miles.value);
    for (const [name, [value, note]] of Object.entries(words)) reads[name]!(value, note);
    const s = road.states[i]!;
    const share = Number(s.stone) / Number(s.delivered);
    split.style.setProperty("--at", `${(share * 100).toFixed(1)}%`);
    strip.innerHTML = ladder(states, road, code);
    pick.value = code;
    const outline = $<SVGPathElement>(flat, `[data-code="${code}"]`);
    for (const p of $$<SVGPathElement>(flat, "[data-code]")) p.classList.toggle("on", p === outline);
    // Alaska is drawn at about a third of the scale of the rest.
    const reach = (Number(s.reach) / perUnit) * (code === "AK" ? 0.35 : 1);
    const [x, y] = outline.dataset.at!.split(",");
    ring.setAttribute("cx", x!);
    ring.setAttribute("cy", y!);
    ring.setAttribute("r", reach.toFixed(1));
    relief?.pick(code, `${states[i]!.name}  ${usd(s.delivered)}`, reach);
  }
  const ask = latest("road", (reply, _q: object) => {
    if (!reply.ok) return failed(root, reply.error);
    road = reply.data;
    ms(reply.ms);
    show();
  });
  const send = () => ask(roadRequest(miles.value, haul.value, states.map((s) => s.per_tonne)));
  const miles = range(root, "miles", (v) => (v === 1 ? "1 mile" : `${v} miles`), send);
  const haul = range(root, "haul", (v) => `${v} miles`, send);
  const choose = (to: string) => {
    if (!states.some((s) => s.code === to)) return;
    code = to;
    show();
  };
  pick.addEventListener("change", () => choose(pick.value));
  strip.addEventListener("click", (e) => choose((e.target as HTMLElement).dataset.state ?? ""));
  strip.addEventListener("pointermove", (e) => {
    const to = (e.target as HTMLElement).dataset.state;
    if (to && to !== code && (e.pointerType === "mouse" || e.pressure > 0)) choose(to);
  });
  flat.addEventListener("click", (e) => choose((e.target as SVGElement).dataset.code ?? ""));
  send();
  void stage(view, async () => {
    const { relief: build } = await script(() => import("./_map3d"));
    const prices = new Map(states.map((s) => [s.code, s.per_tonne]));
    relief = build(
      view,
      $<HTMLCanvasElement>(view, "canvas"),
      $$<SVGPathElement>(flat, "[data-code]").map((p) => {
        const price = prices.get(p.dataset.code!);
        return { code: p.dataset.code!, d: p.getAttribute("d")!, at: p.dataset.at!.split(",").map(Number) as [number, number], tall: price === undefined ? null : heatOf(price) };
      }),
      choose,
    );
    show();
    root.classList.add("lit");
    return relief;
  });
}
