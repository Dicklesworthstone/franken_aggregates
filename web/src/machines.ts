/**
 * The page's account of its own machines: the paper behind each number, and how each machine came out against
 * the figures its papers print. Everything here is read from `measured.ts`, `twin.ts` and the record that
 * `engine/measure.ts` left, so nothing is typed a second time.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { escape } from "./layout";
import { BELT_FACTS, CRUSHER_FACTS, type Fact, FEEDER_FACTS, HOUSE_FACTS, JAW_PRODUCT, LOADER_FACTS, PAPERS, ROCK_FACTS, SCREEN_FACTS, SHAKE_FACTS, SHOT_FACTS, TRUCK_FACTS } from "./measured";
import { icon, key, kick, title } from "./parts";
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
  ["Crusher, feeder, screen and belts", "#d7ff3e", [CRUSHER_FACTS, FEEDER_FACTS, SCREEN_FACTS, BELT_FACTS, JAW_PRODUCT]],
  ["The rock itself", "#f3e7cf", ROCK_FACTS],
  ["Road truck", "#6fc8ff", TRUCK_FACTS],
  ["The shot, the ground and the house", "#ff8a3d", [SHOT_FACTS, SHAKE_FACTS, HOUSE_FACTS]],
];
const COLOUR: Record<Row["machine"], string> = { "Wheel loader": "#f2c14e", "Crushing plant": "#d7ff3e", "Road truck": "#6fc8ff", "Ground under the shot": "#ff8a3d", Solver: "#bda8ff" };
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
  return `<i class="lies" style="--at:${Math.max(2, Math.min(98, at)).toFixed(1)}%"></i>`;
};
const line = (id: string, row: Row, v: number) =>
  `<tr data-row="${id}"${holds(row, v) ? "" : ' class="off"'}><th scope="row">${escape(row.what)}<small>${ROLES[row.role][0]}</small></th><td>${cite(row.fact, `${row.role === "most" ? "≤ " : ""}${printed(row, row.fact.value)} ${escape(unit(row))}`)}</td><td><b>${printed(row, v)}</b> ${escape(unit(row))}${track(row, v)}</td></tr>`;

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

/** What each machine is made from, one fact to a line. */
const sheet = ([name, colour, from]: (typeof MADE)[number]) => {
  const all = facts(from);
  const cited = all.filter((f) => f.paper).length;
  return `<details class="made" style="--c:${colour}"><summary><b>${escape(name)}</b><span>${cited} published figures${all.length > cited ? `, ${all.length - cited} estimates` : ""}</span></summary><div class="made-list" tabindex="0" role="region" aria-label="${escape(name)}: every figure"><table><thead><tr><th scope="col">Figure</th><th scope="col">Where it stands</th></tr></thead><tbody>${all
    .map((f) => `<tr><td>${power(`${number(f.value)} ${f.unit}`)}</td><td>${escape(f.where)}<small>${f.paper ? cite(f, escape(PAPERS[f.paper].by)) : "Our estimate"}</small></td></tr>`)
    .join("")}</tbody></table></div></details>`;
};

/** What a model takes in and what it does not, for whoever wants to build on it. */
const SCOPE: [machine: string, does: string][] = [
  ["Stones", "Every stone is a rigid polyhedron of its own shape and size, with rounded edges. FrankenSim finds where two of them meet. A stone breaks when it is squeezed past its strength, into pieces that add up to it."],
  ["Loader", "Frame, axles, arms, bellcrank, bucket and cylinders, in the plane the machine drives in. The pump has one flow and one pressure to share, as the real one has."],
  ["Truck", "Tractor and trailer on their springs, tires and air brakes, with the engine’s torque curve and twelve gears, in the plane it drives in."],
  ["Plant", "The jaw’s crank and toggle, and the feeder and screen on their springs, turned by motors of their rated power."],
  ["Ground", "Waves through soil and rock in layers, the same in every direction round each hole. The quarry’s open face is not in it."],
];

export const machines = {
  id: "machines",
  title: "Built from published figures, *then measured against them*.",
  blurb: "The loader, truck, crusher and blast on this site are built from manufacturers’ and government papers, run in FrankenSim, and measured against what those papers print.",
};
export const section = () => {
  const r = record();
  const papers = Object.values(PAPERS);
  const cited = MADE.flatMap(([, , from]) => facts(from)).filter((f) => f.paper).length;
  const rounds = new Set(r.weaver.map(([test]) => test)).size;
  return `<section class="machines" id="${machines.id}" data-chapter="live" aria-labelledby="${machines.id}-title"><div class="wrap"><header class="plainhead">${kick("The digital twin", `<button type="button" class="share" data-share="/${machines.id}/">${icon("link")}<span>Copy link</span></button>`)}<h2 class="d2" id="${machines.id}-title">${title(machines.title)}</h2><p class="lede">${cited} figures from ${papers.length} papers go in. FrankenSim’s solvers move the machines. Then each one is timed, weighed and stopped, and set beside what its maker or the law prints.</p></header>
<div class="against-all">${results(r)}</div><p class="op-key against-key">${(Object.keys(ROLES) as Role[]).map((k) => `<span><b>${ROLES[k][0]}</b> ${ROLES[k][1]}</span>`).join("")}</p>
<div class="weaver-row"><div><h3 class="d3">${title(`${rounds} test shots in Iowa, *fired again here*.`)}</h3><p>In a ten-year program that began in 1958, the U.S. Bureau of Mines set gages behind its shots at Weaver Quarry in Alden, Iowa, and printed the peaks. These are the ${rounds} with equal 36 ft holes in a single row. The twin was fitted to the ${SINGLES.length} that had one hole. It then had to give the other ${rounds - SINGLES.length}, of 3 to 15 holes, without help.</p><p class="weaver-n"><b>${within(r, 2)} of ${r.weaver.length}</b><span>readings within a factor of two</span></p><p class="op-key">${key([["outward", "var(--hot)"], ["up and down", "var(--water)"]])}</p><p><a class="txt" href="${PAPERS.bulletin656.url}">Bulletin 656, tables B-1 and C-1</a></p></div>${scatter(r)}</div>
<h3 class="d3 made-h">${title("What each one *is made from*.")}</h3><div class="made-all">${MADE.map(sheet).join("")}</div>
<dl class="scope">${SCOPE.map(([k, v]) => `<dt>${k}</dt><dd>${escape(v)}</dd>`).join("")}</dl>
<details class="made papers"><summary><b>The papers</b><span>${papers.length}, with the day each was read</span></summary><ol>${papers.map((p) => `<li><a class="txt" href="${p.url}">${escape(p.title)}</a> <span>${escape(p.by)}. Read ${p.read}.</span></li>`).join("")}</ol></details>
</div></section>`;
};
