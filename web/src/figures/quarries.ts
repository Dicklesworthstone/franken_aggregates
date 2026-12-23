/** Every quarry since 2000, and what a ton costs at a job put anywhere among them. */
import { place, project } from "../client/albers";
import { latest } from "../client/engine";
import { CITIES, cityName, countyOf, KINDS, NEAR, nameOf, nearby, type Gates, type Kind, type Offer, offerRows, offers, type Quarries, quarryVerdict, reachRequest, START, yearBars, yearReads } from "../client/quarries";
import type { Country } from "./_country3d";
import { $, $$, failed, fmt, judge, range, reader, reduced, script, seg, stage, took, usd } from "./lib";

/** The hours that make the tallest column. */
const MOST = 600_000;
const TRUCKS = 5;

export default async function (root: HTMLElement) {
  const view = $(root, "[data-scene]");
  const pick = $<HTMLSelectElement>(root, "select");
  const rows = $(root, "[data-offers]");
  const bars = $(root, "[data-years]");
  const card = $(root, "[data-spot]");
  const closer = $<HTMLButtonElement>(root, "[data-near]");
  const play = $<HTMLButtonElement>(root, "[data-play]");
  const here = $<HTMLButtonElement>(root, "[data-here]");
  const verdict = judge(root);
  const reads = { land: reader(root, "land"), near: reader(root, "near"), year: reader(root, "year") };
  const ms = took(root);
  const { gates, file, counties, miles } = JSON.parse($(root, "[data-prices]").textContent!) as { gates: Gates; file: string; counties: string; miles: number };
  const loaded = await fetch(file);
  if (!loaded.ok) return failed(root, `${file}: ${loaded.status}`);
  const q = (await loaded.json()) as Quarries;
  const spots = q.lon.map((lon, i) => project(lon / 1000, q.lat[i]! / 1000));

  let job: [number, number] = [0, 0];
  let list: Offer[] = [];
  let year = q.years[1];
  let kind = "";
  let close = false;
  let map: Country | undefined;
  const worked = (i: number, y = year) => (q.worked[i]![y - q.from[i]!] ?? 0) * 100;

  const ask = latest("reach", (reply, asked: ReturnType<typeof reachRequest>) => {
    if (!reply.ok) return failed(root, reply.error);
    ms(reply.ms);
    list = offers(q, asked, reply.data, gates);
    rows.innerHTML = offerRows(q, list);
    verdict(...quarryVerdict(q, list));
    const best = list[0]!;
    if (best.gate === null) reads.land(usd(best.cents / 100, 2), "a ton to haul it. The price is withheld here");
    else reads.land(usd(best.cents / 100, 2), `a ton at the job, ${usd(best.gate, 2)} of it at the gate`);
    const n = nearby(q, job);
    reads.near(n ? fmt(n) : "None", `${n === 1 ? "stone quarry" : "stone quarries"} within ${NEAR} miles`);
    draw();
  });
  function draw() {
    if (!map) return;
    const [x, z] = project(...job);
    const drawn = job[1] > 50 ? 0.35 : 1;
    map.job(x, z, drawn, (NEAR / miles) * drawn, list.slice(0, TRUCKS).map((o) => ({ site: o.i, label: usd(o.cents / 100, 2) })));
  }
  function put(at: [number, number], name: string) {
    job = at;
    const known = CITIES.some((c) => cityName(c) === name);
    let other = pick.querySelector<HTMLOptionElement>("[data-other]");
    if (!known) {
      if (!other) {
        other = document.createElement("option");
        other.dataset.other = "";
        pick.prepend(other);
      }
      other.textContent = other.value = name;
    } else other?.remove();
    pick.value = name;
    ask(reachRequest(q, job, gates));
  }
  const city = (name: string) => {
    const found = CITIES.find((c) => cityName(c) === name);
    if (found) put([found[2], found[3]], name);
  };
  function zoom(on: boolean) {
    close = on;
    root.classList.toggle("close", on);
    closer.setAttribute("aria-pressed", String(on));
    $(closer, "span").textContent = on ? "See the whole country" : "Go to the job";
    map?.near(on);
  }
  pick.addEventListener("change", () => {
    city(pick.value);
    zoom(true);
  });
  closer.addEventListener("click", () => zoom(!close));
  here.addEventListener("click", () => {
    here.disabled = true;
    const say = (text: string) => {
      here.disabled = false;
      $(here, "span").textContent = text;
    };
    if (!navigator.geolocation) return say("Not available in this browser");
    navigator.geolocation.getCurrentPosition(
      ({ coords }) => {
        const at: [number, number] = [coords.longitude, coords.latitude];
        const near = Math.min(...reachRequest(q, at, gates).close.map((c) => c.line));
        if (near > 500) return say("That’s outside the map");
        say("Use my location");
        put(at, "My location");
        zoom(true);
      },
      () => say("Location is turned off"),
      { maximumAge: 600_000, timeout: 10_000 },
    );
  });

  /* ---------- The years ---------- */
  const heights = new Float32Array(q.id.length);
  function show(seconds: number) {
    reads.year(...yearReads(q, year, kind));
    $$(bars, "i").forEach((bar, y) => bar.classList.toggle("on", q.years[0] + y === year));
    for (let i = 0; i < heights.length; i++) heights[i] = Math.sqrt(Math.min(1, worked(i) / MOST));
    map?.year(heights, seconds);
  }
  let timer = 0;
  const stop = () => {
    clearInterval(timer);
    timer = 0;
    play.setAttribute("aria-pressed", "false");
    $(play, "span").textContent = "Play the years";
  };
  const slider = range(root, "year", String, (v) => {
    stop();
    year = v;
    show(0.35);
  });
  play.addEventListener("click", () => {
    if (timer) return stop();
    if (year === q.years[1]) year = q.years[0] - 1;
    play.setAttribute("aria-pressed", "true");
    $(play, "span").textContent = "Pause";
    const next = () => {
      year++;
      slider.set(year);
      show(reduced ? 0 : 0.5);
      if (year >= q.years[1]) stop();
    };
    timer = window.setInterval(next, reduced ? 900 : 520);
    next();
  });
  seg(root, "kind", (v) => {
    kind = v;
    bars.innerHTML = yearBars(q, year, kind);
    map?.kinds((["c", "s", "d"] as const).map((k) => (!kind || k === kind ? 1 : 0)) as [number, number, number]);
    show(0.4);
  });

  /* ---------- Details ---------- */
  const words = (i: number) => {
    const people = q.staff[i]! && year === q.years[1] ? ` by ${fmt(q.staff[i]!)} ${q.staff[i] === 1 ? "person" : "people"}` : "";
    const [now, moves] = [q.flags[i]! & 1, q.flags[i]! & 2];
    return `<b>${nameOf(q, i).replace(/ quarry$/, (w) => (q.kind[i] === "s" ? "" : w)).replaceAll("&", "&amp;")}</b><span>${countyOf(q, i)}</span><span>${fmt(worked(i))} hours in ${year}${people}</span><small style="--k:${KINDS[q.kind[i] as Kind][1]}">${KINDS[q.kind[i] as Kind][0]}${moves ? ", portable" : ""}${now ? "" : ", closed since"} · MSHA ${q.id[i]}</small>`;
  };
  const over = (i: number | null, x: number, y: number) => {
    card.hidden = i === null;
    if (i === null) return;
    card.innerHTML = words(i);
    const [w, h] = [view.clientWidth, card.offsetHeight];
    card.style.translate = `${Math.min(w - card.offsetWidth - 10, x + 18)}px ${Math.max(8, y - h - 14)}px`;
  };
  rows.addEventListener("pointerover", (e) => {
    const row = (e.target as Element).closest<HTMLElement>("li");
    map?.light(row ? Number(row.dataset.i) : null);
  });
  rows.addEventListener("pointerleave", () => map?.light(null));

  city(START);
  show(0);
  const outlines = JSON.parse($(root, "[data-shapes]").textContent!) as string[];
  const sites = spots.map(([x, z], i) => ({ x, z, kind: "csd".indexOf(q.kind[i]!) }));
  const tapped = (x: number, z: number) => {
    const at = place(x, z);
    // The sea, Canada and Mexico have no quarries of their own here.
    if (reachRequest(q, at, gates).close[0]!.line > 250) return;
    put(at, `${Math.abs(at[1]).toFixed(2)}° N, ${Math.abs(at[0]).toFixed(2)}° W`);
    zoom(true);
  };
  const ready = (made: Country) => {
    map = made;
    show(0);
    draw();
    root.classList.add("lit");
    return made;
  };
  const made = await stage(view, async () => {
    const [{ country }, lines] = await Promise.all([script(() => import("./_country3d")), fetch(counties).then((r) => r.json() as Promise<number[][]>)]);
    return ready(country(view, $<HTMLCanvasElement>(view, "canvas"), outlines, lines, CITIES.map((c) => [c[0], ...project(c[2], c[3])]), sites, tapped, over));
  });
  if (!made) ready((await script(() => import("./_country2d"))).flatCountry(view, outlines, sites, tapped));
}
