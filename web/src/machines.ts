/**
 * The page's account of its own machines: the paper behind each number, and how each machine came out against
 * the figures its papers print. Everything here is read from `measured.ts`, `twin.ts` and the record that
 * `engine/measure.ts` left, so nothing is typed a second time.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { escape } from "./layout";
import { BELT_FACTS, BLAST_FACTS, C120_CAPACITY, CRUSHER_FACTS, DRONE_FACTS, type Fact, FEEDER_FACTS, HAULER_FACTS, HOUSE_FACTS, JAW_PRODUCT, LOADER_FACTS, PAPERS, ROCK_FACTS, SCREEN_FACTS, SHAKE_FACTS, SHOT_FACTS, TRUCK_FACTS } from "./measured";
import { Round } from "./figures/_round";
import { figure, icon, key, kick, range, title } from "./parts";
import { JOBS, TRACES } from "./traces";
import { FINEST } from "./figures/_face";
import { FULL } from "./figures/_plan";
import { SINGLES } from "./weaver";
import { holds, printed, type Record_, type Role, type Row, ROWS, unit } from "./twin";

export const record = () => JSON.parse(readFileSync(join(import.meta.dir, "../engine/dist/twin.json"), "utf8")) as Record_;

/** Every fact in a table of them, however deep. */
export const facts = (o: unknown): Fact[] => {
  if (!o || typeof o !== "object") return [];
  if ("value" in o && "where" in o) return [o as Fact];
  return Object.values(o).flatMap(facts);
};
/** What each machine is made from. */
export const MADE: [name: string, colour: string, from: unknown][] = [
  ["Wheel loader", "#f2c14e", LOADER_FACTS],
  ["Haul truck", "#e0a31a", HAULER_FACTS],
  ["Crusher, feeder, screen and belts", "#d7ff3e", [CRUSHER_FACTS, FEEDER_FACTS, SCREEN_FACTS, BELT_FACTS, JAW_PRODUCT]],
  ["The rock itself", "#f3e7cf", [ROCK_FACTS, BLAST_FACTS]],
  ["Road truck", "#6fc8ff", TRUCK_FACTS],
  ["Survey drone", "#b9a2ff", DRONE_FACTS],
  ["The shot, the ground and the house", "#ff8a3d", [SHOT_FACTS, SHAKE_FACTS, HOUSE_FACTS]],
];
const COLOUR: Record<Row["machine"], string> = { "Wheel loader": "#f2c14e", "Crushing plant": "#d7ff3e", "Road truck": "#6fc8ff", "Survey drone": "#b9a2ff", "Ground under the shot": "#ff8a3d", Solver: "#cfc8b9" };
const ROLES: Record<Role, [label: string, means: string]> = {
  free: ["Tested", "nothing in the model was chosen with this figure in view"],
  set: ["Fitted", "a setting was chosen to give this, so it shows that the parts agree"],
  most: ["Legal limit", "the machine has to stay under it"],
};

const number = (v: number) => (v === 0 ? "0" : Math.abs(v) >= 1e5 || Math.abs(v) < 1e-3 ? v.toExponential(2).replace("e+", " × 10^").replace("e", " × 10^") : v.toLocaleString("en-US", { maximumSignificantDigits: 4 }));
const power = (s: string) => escape(s).replace(/\^(-?\d+)/, "<sup>$1</sup>");
const cite = (f: Fact, text: string) => (f.paper ? `<a class="txt" href="${PAPERS[f.paper].url}">${text}</a>` : `<span>${text}</span>`);

/** Where a result lies: against the figure and how far off it may be, or how much of a limit it uses. */
const track = (row: Row, v: number) => {
  if (row.role === "most") return `<i class="lies most" style="--at:${((v / row.fact.value) * 100).toFixed(1)}%"></i>`;
  const at = 50 + ((v / row.fact.value - 1) / row.within) * 50;
  return `<i class="lies${row.range ? " range" : ""}" style="--at:${Math.max(2, Math.min(98, at)).toFixed(1)}%"></i>`;
};
/** What the paper prints: one figure, a limit, or a least and a most. */
const says = (row: Row) => (row.range ? row.range.map((f) => printed(row, f.value)).join("–") : `${row.role === "most" ? "≤ " : ""}${printed(row, row.fact.value)}`);
const line = (id: string, row: Row, v: number) =>
  `<tr data-row="${id}"${holds(row, v) ? "" : ' class="off"'}><th scope="row">${escape(row.what)}<small>${ROLES[row.role][0]}</small></th><td>${cite(row.fact, `${says(row)} ${escape(unit(row))}`)}</td><td><b>${printed(row, v)}</b> ${escape(unit(row))}${track(row, v)}</td></tr>`;

const results = (r: Record_) =>
  (Object.keys(COLOUR) as Row["machine"][])
    .map((machine) => [machine, Object.entries(ROWS).filter(([id, row]) => row.machine === machine && r.got[id] !== undefined)] as const)
    .filter(([, rows]) => rows.length)
    .map(([machine, rows]) => `<article class="against" style="--c:${COLOUR[machine]}"><h3>${machine}</h3><table><thead><tr><th scope="col">What</th><th scope="col">${machine === "Solver" ? "Exact" : "Published"}</th><th scope="col">Here</th></tr></thead><tbody>${rows.map(([id, row]) => line(id, row, r.got[id]!)).join("")}</tbody></table></article>`)
    .join("");

/** Each reading at Weaver Quarry against the twin's, on two log scales. */
export const within = (r: Record_, times: number) => r.weaver.filter(([, , , read, ours]) => Math.max(read / ours, ours / read) <= times).length;
const scatter = (r: Record_) => {
  const [W, H, PAD] = [520, 460, 46];
  const [low, high] = [0.03, 14].map(Math.log10) as [number, number];
  const x = (v: number) => PAD + ((Math.log10(v) - low) / (high - low)) * (W - PAD - 12);
  const y = (v: number) => H - PAD - ((Math.log10(v) - low) / (high - low)) * (H - PAD - 12);
  const ticks = [0.05, 0.1, 0.5, 1, 5, 10];
  const p = (a: number, b: number) => `${x(a).toFixed(1)} ${y(b).toFixed(1)}`;
  return `<svg class="weaver" viewBox="0 0 ${W} ${H}" role="img" aria-label="${r.weaver.length} peak ground speeds recorded behind sixteen test shots at Weaver Quarry, Iowa, each against the twin’s. ${within(r, 2)} lie within a factor of two.">
<clipPath id="weaver-clip"><rect x="${PAD}" y="12" width="${W - PAD - 12}" height="${H - PAD - 12}"/></clipPath>
<g clip-path="url(#weaver-clip)"><path d="M${p(0.01, 0.02)}L${p(20, 40)}L${p(20, 10)}L${p(0.01, 0.005)}Z" fill="rgb(255 244 214 / .07)"/><path d="M${p(0.01, 0.01)}L${p(20, 20)}" stroke="var(--soft)" stroke-dasharray="4 5" fill="none"/></g>
${ticks.map((t) => `<path d="M${x(t).toFixed(1)} 12V${H - PAD}M${PAD} ${y(t).toFixed(1)}H${W - 12}" stroke="rgb(255 244 214 / .08)"/><text x="${x(t).toFixed(1)}" y="${H - PAD + 18}" text-anchor="middle">${t}</text><text x="${PAD - 8}" y="${(y(t) + 4).toFixed(1)}" text-anchor="end">${t}</text>`).join("")}
${r.weaver.map(([test, feet, way, read, ours]) => `<circle cx="${x(read).toFixed(1)}" cy="${y(ours).toFixed(1)}" r="3.6" fill="${way ? "var(--water)" : "var(--hot)"}" fill-opacity=".8"><title>Shot ${test}, ${Math.round(feet)} ft, ${way ? "up" : "outward"}: gage ${read}, twin ${ours.toPrecision(3)} in/s</title></circle>`).join("")}
<text x="${(W + PAD) / 2}" y="${H - 6}" text-anchor="middle">Read by the gage, in/s</text><text transform="translate(12 ${(H - PAD) / 2}) rotate(-90)" text-anchor="middle">Worked out here, in/s</text></svg>`;
};

/** Percent of the jaw's product that passes each sieve: the published chart, and the twin fed two ways. */
const sieves = (r: Record_) => {
  const [W, H, PAD] = [520, 400, 46];
  const [low, high] = [0.2, 10.5].map(Math.log10) as [number, number];
  const x = (v: number) => PAD + ((Math.log10(v) - low) / (high - low)) * (W - PAD - 12);
  const y = (v: number) => H - PAD - (v / 104) * (H - PAD - 12);
  const line = (k: 1 | 2 | 3) => r.jaw.map((row, i) => `${i ? "L" : "M"}${x(row[0]).toFixed(1)} ${y(row[k]).toFixed(1)}`).join("");
  const dots = (k: 2 | 3, colour: string, name: string) => r.jaw.map((row) => `<circle cx="${x(row[0]).toFixed(1)}" cy="${y(row[k]).toFixed(1)}" r="3.6" fill="${colour}"><title>${name}: ${row[k].toFixed(0)}% passes ${row[0]} in, by the chart ${row[1]}%</title></circle>`).join("");
  return `<svg class="weaver" viewBox="0 0 ${W} ${H}" role="img" aria-label="Percent of the jaw’s product that passes each of ${r.jaw.length} sieves. With a full chamber it stays within ${apart(r)} points of the published chart. Fed at the plant’s rate it is coarser.">
${[0.25, 0.5, 1, 2, 4, 8].map((t) => `<path d="M${x(t).toFixed(1)} 12V${H - PAD}" stroke="rgb(255 244 214 / .08)"/><text x="${x(t).toFixed(1)}" y="${H - PAD + 18}" text-anchor="middle">${t}</text>`).join("")}
${[0, 25, 50, 75, 100].map((t) => `<path d="M${PAD} ${y(t).toFixed(1)}H${W - 12}" stroke="rgb(255 244 214 / .08)"/><text x="${PAD - 8}" y="${(y(t) + 4).toFixed(1)}" text-anchor="end">${t}</text>`).join("")}
<path d="${line(1)}" fill="none" stroke="var(--text)" stroke-width="1.6" stroke-dasharray="5 5"/><path d="${line(3)}" fill="none" stroke="var(--hot)" stroke-width="2"/><path d="${line(2)}" fill="none" stroke="var(--go)" stroke-width="2"/>${dots(3, "var(--hot)", "Fed at 520 tons an hour")}${dots(2, "var(--go)", "Chamber full")}
<text x="${(W + PAD) / 2}" y="${H - 6}" text-anchor="middle">Square opening, in</text><text transform="translate(12 ${(H - PAD) / 2}) rotate(-90)" text-anchor="middle">Percent that passes</text></svg>`;
};
/** Where the jaw's linkage closes, mm. */
const CLOSED = 158;
/** Short tons an hour that the maker prints for a jaw closed so far, between the two settings nearest to it. */
const printedRate = () => {
  const i = C120_CAPACITY.findIndex(([setting]) => setting > CLOSED);
  const [[s0, ...low], [s1, ...high]] = [C120_CAPACITY[i - 1]!, C120_CAPACITY[i]!];
  return low.map((v, k) => tons(v + ((CLOSED - s0) / (s1 - s0)) * (high[k]! - v)));
};
/** Metric tons as short tons, to the nearest ten. */
const tons = (metric: number) => (Math.round(metric / 9.0718474) * 10).toLocaleString("en-US");
/** The most that a sieve is off the chart with the chamber full, in points, rounded up. */
export const apart = (r: Record_) => Math.ceil(Math.max(...r.jaw.map(([, chart, full]) => Math.abs(full - chart))));
const crushing = (r: Record_) => {
  const six = r.jaw.find(([open]) => open === 6)!;
  const from = PAPERS[JAW_PRODUCT[0]![2].paper!];
  return `<div class="weaver-row sieve-row"><div><h3 class="d3">${title("Keep the jaw full, *and it makes finer rock*.")}</h3><p>Published charts give the sizes that a jaw turns out at each setting. This jaw closes to ${(CLOSED / 25.4).toFixed(1)} inches, nearest the chart’s column for 6. It was run with its chamber kept full, and what fell out went through the chart’s ${r.jaw.length} sieves. It stays within ${apart(r)} points of the chart on every one, and nothing in it was adjusted to do so.</p><p>Then it was fed ${FULL.feed} tons an hour, as the plant feeds it. The chamber runs part full, and the rock comes out coarser. The chart doesn’t say how full its crushers ran, so both curves are here. We chose to hold the full one to it after seeing both.</p><p class="weaver-n"><b>${six[3].toFixed(0)}% to ${six[2].toFixed(0)}%</b><span>of the rock passes 6 inches once the chamber is kept full</span></p><p class="op-key">${key([["chart for a 6 in setting", "var(--text)"], ["chamber full", "var(--go)"], [`fed ${FULL.feed} tons an hour`, "var(--hot)"]])}</p><p><a class="txt" href="${from.url}">${escape(from.title)}, ${escape(from.by)}</a></p></div>${sieves(r)}</div>`;
};

/** What each machine is made from, one fact to a line. */
const sheet = ([name, colour, from]: (typeof MADE)[number]) => {
  const all = facts(from);
  const cited = all.filter((f) => f.paper).length;
  return `<details class="made" style="--c:${colour}"><summary><b>${escape(name)}</b><span>${cited} published figures${all.length > cited ? `, ${all.length - cited} estimate${all.length - cited > 1 ? "s" : ""}` : ""}</span></summary><div class="made-list" tabindex="0" role="region" aria-label="${escape(name)}: every figure"><table><thead><tr><th scope="col">Figure</th><th scope="col">Where it stands</th></tr></thead><tbody>${all
    .map((f) => `<tr><td>${power(`${number(f.value)} ${f.unit}`)}</td><td>${escape(f.where)}<small>${f.paper ? cite(f, escape(PAPERS[f.paper].by)) : "Our estimate"}</small></td></tr>`)
    .join("")}</tbody></table></div></details>`;
};

/** The round as `engine/dig.ts` recorded it. */
export const round = () => {
  const file = readFileSync(join(import.meta.dir, "../engine/dist/dig.bin"));
  return new Round(file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength) as ArrayBuffer);
};
/** The loader's round: a scene, and under it what its gauges read all the way through, with a slider. */
const digging = () => {
  const dug = round();
  const { frames, jobs, stones, load, space, cost } = dug.head;
  const looks = Array.from({ length: Math.ceil((frames - 1) / 4) + 1 }, (_, i) => Math.min(i * 4, frames - 1));
  const seen = looks.map((f) => dug.at(f));
  const [W, H] = [1000, 60];
  const strips = TRACES.map(({ lines }) => {
    const all = lines.flatMap((l) => seen.map((n) => l.of(n)));
    const [low, top] = [Math.min(0, ...all) * 1.06, Math.max(...all) * 1.06];
    const y = (v: number) => (H - ((v - low) / (top - low)) * H).toFixed(1);
    const path = (l: (typeof lines)[number]) => seen.map((n, i) => `${i ? "L" : "M"}${Math.round((looks[i]! / (frames - 1)) * W)} ${y(l.of(n))}`).join("");
    return `<div class="trace"><p>${lines.map((l) => `<span style="--k:${l.colour}"><small>${l.name}</small><b data-now>${l.text(seen[0]!)}</b> <i>${l.unit}</i></span>`).join("")}</p><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" aria-hidden="true">${low < 0 ? `<path class="zero" d="M0 ${y(0)}H${W}"/>` : ""}${lines.map((l) => `<path d="${path(l)}" stroke="${l.colour}"/>`).join("")}</svg></div>`;
  }).join("");
  const spans = jobs.filter(([job]) => JOBS[job]).map(([job, from], i, all) => [job, from, all[i + 1]?.[1] ?? frames] as const);
  const bands = spans.map(([job, from, to]) => `<span data-job-of="${job}" title="${JOBS[job]![1]}" style="--from:${(from / frames).toFixed(4)};--wide:${((to - from) / frames).toFixed(4)}">${JOBS[job]![0]}</span>`).join("");
  const heap = (100 * space) / LOADER_FACTS.bucket.value;
  return figure({
    name: "dig",
    className: "dig-fig",
    finding: "One bucket of blasted rock, *stone by stone*.",
    level: 3,
    hint: "Drag the view to look around. Drag the slider to move through the round.",
    from: ["Caterpillar", "Rock Mechanics and Rock Engineering"],
    motion: `FrankenSim moves the loader and all ${stones.length.toLocaleString("en-US")} stones: the engine and pump drive it, the operator works five controls, and the bucket fills only as far as the rock lets it. That took ${Math.round(cost / 60)} minutes of processor time for ${dug.long.toFixed(0)} seconds of work, so it was worked out ahead and your browser plays the record.`,
    badge: "Recorded in FrankenSim",
    body: `<div class="scene dig-scene" data-scene><canvas role="img" aria-label="A wheel loader digs into a face of blasted rock, backs away, and tips its bucket into a steel hopper."></canvas><div class="glass tl dig-job"><small>Now</small><b data-job>${JOBS.in![1]}</b></div></div>
<div class="traces" data-traces style="--at:0"><div class="trace-jobs">${bands}</div>${strips}<i class="playhead" aria-hidden="true"></i></div>
<div class="dig-run"><button type="button" class="btn sm" data-play>Pause</button>${range("round", "Seconds into the round", 0, Number(dug.long.toFixed(1)), 0.1, 0, "0.0 s")}</div>`,
    caption: `The bucket comes out with ${(load / 907.18474).toFixed(1)} tons, ${heap.toFixed(0)}% of its rated heap. Caterpillar tells its owners to expect ${LOADER_FACTS.fillLeast.value * 100} to ${LOADER_FACTS.fillMost.value * 100}% in rock that was blasted well or fairly well.`,
    how: {
      rules: [
        ["Rock", `Sizes follow a real shot whose pile was weighed over sieves: half of it passes ${(BLAST_FACTS.middle.value / 0.0254).toFixed(1)} inches. Pieces under ${(FINEST / 0.0254).toFixed(0)} inches are left out, and so are those too big for the crusher.`],
        ["Machine", "The 980’s own pins, cylinders, pump, gears, weights and tires, from its specification."],
        ["Fill", "The space that the load takes up in the bucket, hollows and all, against the heap the bucket is rated for."],
        ["Turns", "The machine is worked out in the upright plane it drives in. The page lays its path along the curve that its joint allows."],
      ],
      text: "The rock beyond the lane that is dug is the same pile, seen in a mirror.",
    },
  });
};

/** What a model takes in and what it does not, for whoever wants to build on it. */
const scope = (r: Record_): [machine: string, does: string][] => [
  ["Stones", "Every stone is a rigid polyhedron of its own shape and size, with rounded edges. FrankenSim finds where two of them meet. A stone breaks when it is squeezed past its strength, into pieces that add up to it."],
  ["Loader", "Frame, axles, arms, bellcrank, bucket and cylinders, in the plane the machine drives in. The pump has one flow and one pressure to share, as the real one has."],
  ["Haul truck", "Drawn to its maker’s dimensions, with its body held at 32 degrees. The stones that slide down the floor, over the tail and into the hopper are FrankenSim’s. The load they come from is drawn at the slope of loose rock and stays where it is."],
  ["Truck", "Tractor and trailer on their springs, tires and air brakes, with the engine’s torque curve and twelve gears, in the plane it drives in."],
  ["Drone", "Four rotors on a rigid body, each drawing air through its own disc, with an autopilot that holds to the maker’s limits. Gusts follow the Dryden model. The draught of one rotor on another is not in it."],
  ["Plant", "The jaw’s crank and toggle, and the feeder and screen on their springs, turned by motors of their rated power. " + `With its chamber kept full the jaw passes about ${tons(r.rate)} tons an hour, where its maker prints ${printedRate().join(" to ")} for this setting.`],
  ["Ground", "Waves through soil and rock in layers, the same in every direction round each hole. The quarry’s open face is not in it."],
];

export const machines = {
  id: "machines",
  colour: "#6fc8ff",
  title: "Built from published figures, *then measured against them*.",
  blurb: "The loader, truck, drone, crusher and blast on this site are built from manufacturers’ and government papers, run in FrankenSim, and measured against what those papers print.",
};
export const section = () => {
  const r = record();
  const papers = Object.values(PAPERS);
  const cited = MADE.flatMap(([, , from]) => facts(from)).filter((f) => f.paper).length;
  const rounds = new Set(r.weaver.map(([test]) => test)).size;
  return `<section class="machines" id="${machines.id}" data-chapter="live" aria-labelledby="${machines.id}-title"><div class="wrap"><header class="plainhead">${kick("The digital twin", `<button type="button" class="share" data-share="/${machines.id}/">${icon("link")}<span>Copy link</span></button>`)}<h2 class="d2" id="${machines.id}-title">${title(machines.title)}</h2><p class="lede"><span data-cited>${cited}</span> figures from ${papers.length} papers go in. FrankenSim’s solvers move the machines. Then each one is timed, weighed and stopped, and set beside what its maker or the law prints.</p></header>
${digging()}
<div class="against-all">${results(r)}</div><p class="op-key against-key">${(Object.keys(ROLES) as Role[]).map((k) => `<span><b>${ROLES[k][0]}</b> ${ROLES[k][1]}</span>`).join("")}</p>
<div class="weaver-row"><div><h3 class="d3">${title(`${rounds} test shots in Iowa, *fired again here*.`)}</h3><p>In a ten-year program that began in 1958, the U.S. Bureau of Mines set gages behind its shots at Weaver Quarry in Alden, Iowa, and printed the peaks. These are the ${rounds} with equal 36 ft holes in a single row. The twin was fitted to the ${SINGLES.length} that had one hole. It then had to give the other ${rounds - SINGLES.length}, of 3 to 15 holes, without help.</p><p class="weaver-n"><b data-within>${within(r, 2)} of ${r.weaver.length}</b><span>readings within a factor of two</span></p><p class="op-key">${key([["outward", "var(--hot)"], ["up and down", "var(--water)"]])}</p><p><a class="txt" href="${PAPERS.bulletin656.url}">Bulletin 656, tables B-1 and C-1</a></p></div>${scatter(r)}</div>
${crushing(r)}
<h3 class="d3 made-h">${title("What each one *is made from*.")}</h3><div class="made-all">${MADE.map(sheet).join("")}</div>
<dl class="scope">${scope(r).map(([k, v]) => `<dt>${k}</dt><dd>${escape(v)}</dd>`).join("")}</dl>
<details class="made papers"><summary><b>The papers</b><span>${papers.length}, with the day each was read</span></summary><ol>${papers.map((p) => `<li><a class="txt" href="${p.url}">${escape(p.title)}</a> <span>${escape(p.by)}. Read ${p.read}.</span></li>`).join("")}</ol></details>
</div></section>`;
};
