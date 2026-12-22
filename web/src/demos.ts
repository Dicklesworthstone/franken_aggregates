/** The live demos under the hero: questions put to the project's own Rust with real rules and published numbers. */
import { answer } from "./answers";
import { bookVerdict, pages, stock } from "./client/book";
import { digits, filingChart, filingFinding } from "./client/filing";
import { BOOK, CASES, FAULTS, FILING, filingRequest, RIGS, ROAD, roadRequest, SUITES, truckRequest } from "./client/open";
import { heatOf, ladder, type Priced, roadReads } from "./client/road";
import { groupBars, truckReads, truckVerdict } from "./client/truck";
import { cited } from "./facts";
import { MILES, SHAPES } from "./geography";
import { crateUrl, escape, repo } from "./layout";
import { copy, icon, kick, range, read, seg, title, usd, verdict, type Icon } from "./parts";
import { quarryDemo } from "./quarries";
import { perTonne, STATES } from "./states";

export interface Demo {
  id: string;
  label: string;
  colour: string;
  icon: Icon;
  title: string;
  lede: string;
  blurb: string;
  /** The answer it opens with, for the row of links and the share picture. */
  value: string;
  note: string;
  body: string;
}
/** Where the numbers come from, then where they're worked out. */
const chips = (links: [text: string, to: string][], ms: number) =>
  `<ul class="chips">${links.map(([text, to]) => `<li><a href="${to}">${escape(text)}${icon("out")}</a></li>`).join("")}<li class="ran"><i class="joint"></i><span data-ms>${ms ? "Solved by the project’s Rust" : ""}</span></li></ul>`;
const head = (d: Pick<Demo, "id" | "label" | "title" | "lede">, tags: string) =>
  `<header class="demo-head">${kick(escape(d.label), `<button type="button" class="share" data-share="/${d.id}/">${icon("link")}<span>Copy link</span></button>`)}<h2 class="d2" id="${d.id}-title">${title(d.title)}</h2><p class="lede">${copy(d.lede)}</p>${tags}</header>`;

/* ---------- A truck against the bridge rule ---------- */
const semi = RIGS.semi;
const truck = await answer("truck", truckRequest("semi", semi.gaps[semi.slide], 4));
const reads = truckReads(truck);
const rule = "https://www.law.cornell.edu/cfr/text/23/658.17";
const T = {
  id: "truck",
  label: "Federal weight law",
  title: "What can this truck *legally carry*?",
  lede: "The bridge rule limits every run of neighboring axles, so the same truck carries less when it’s shorter. Drag the rear wheels in, and each arch under the deck shows how close that group is to its limit.",
};
const truckDemo: Demo = {
  ...T,
  colour: "#ff9a4d",
  icon: "haul",
  blurb: "Stretch a truck, wet the stone or add one pound too many, and see the federal bridge rule answered by real Rust in your browser.",
  value: reads.load[0]!,
  note: "is all a 51-foot semi may load",
  body: `<div class="demo-scene" data-scene><canvas aria-hidden="true"></canvas></div>
<div class="wrap demo-over">${head(T, chips([["23 CFR 658.17", rule], ["The truck model", `${repo}/blob/main/crates/fquarry-verify/src/known_answers/haul.rs`], ["Springs by FrankenSim", "https://github.com/Dicklesworthstone/frankensim"]], 1))}
<div class="demo-side">${read("load", "Legal load", reads.load[0]!, reads.load[1]!, "good")}${read("trips", "Loads needed", reads.trips[0]!, reads.trips[1]!)}</div></div>
<div class="wrap"><div class="console three"><div><p class="micro">The truck</p>${seg("rig", "Truck", Object.entries(RIGS).map(([k, r]) => [k, r.name] as [string, string]), "semi")}<div class="controls">${range("gap", "Gap to the rear axles", semi.range[0], semi.range[1], 1, semi.gaps[semi.slide], `${semi.gaps[semi.slide]} ft`)}${range("water", "Water in the stone", 0, 10, 0.5, 4, "4%")}</div></div>
<div><p class="micro">Axle groups nearest their limit, in pounds</p><ul class="groups" data-groups>${groupBars(truck)}</ul></div>
<div class="demo-end">${read("gross", "On the scale", reads.gross[0]!, reads.gross[1]!)}${verdict(...truckVerdict(truck))}<button type="button" class="btn sm" data-pound aria-pressed="false">Add one more pound</button></div></div></div>`,
};

/* ---------- A filing against itself ---------- */
const filed = await answer("filing", filingRequest([0, 0, 0, 0]));
const said = filingFinding(filed);
const annual = "https://www.sec.gov/Archives/edgar/data/1396009/000162828026009546/vmc-20251231.htm";
const F = {
  id: "filing",
  label: "Vulcan’s annual report",
  title: "Can all these numbers *be true at once*?",
  lede: "Vulcan Materials rounds the tons and dollars it reports, and every rounded figure still has to come from one real tonnage. The model finds each tonnage that fits them all. Change any last digit and watch the fit break.",
};
const money = (v: string) => `$${Number(v).toLocaleString("en-US", { minimumFractionDigits: 1 })}M`;
const filingDemo: Demo = {
  ...F,
  colour: "#5b7300",
  icon: "file",
  blurb: "Four rounded numbers from Vulcan’s 2025 annual report pin its true tonnage to a 24,444-ton window. Change a digit and see them stop agreeing.",
  value: `${Number(filed.width_tons).toLocaleString("en-US")} tons`,
  note: "is how tightly four figures pin Vulcan’s year",
  body: `<div class="wrap">${head(F, chips([["Vulcan’s 2025 annual report", annual], ["The accounting model", `${repo}/blob/main/crates/fquarry-verify/src/known_answers/acct.rs`]], 1))}
<div class="filing"><div class="sheet"><p class="sheet-head"><b>Vulcan Materials, 2025</b><span>Aggregates segment</span></p><div class="line"><p><b>Tons shipped</b><span>in millions</span></p><div class="digits" role="group" aria-label="Tons shipped, in millions" data-digits>${digits(0, 0)}</div></div>${FILING.lines
    .map((l, i) => `<div class="line"><p><b>${l.name}</b><span>${money(l.amount)}, or this much a ton</span></p><div class="digits" role="group" aria-label="${l.name} per ton" data-digits>${digits(i + 1, 0, filed.near[i])}</div></div>`)
    .join("")}<p class="sheet-foot"><span class="fits">fits the other figures</span><span class="cant">can’t be true</span><button type="button" data-reset>Put it back as printed</button></p></div>
<div class="bands"><div class="answer" data-answer aria-live="polite"><small>The true tonnage</small><b>${said.head}</b><span>${said.why}</span></div><div class="bands-view"><svg data-bands role="img" aria-label="Four bands, one for each printed figure, and the narrow range of tonnages they all allow." viewBox="0 0 760 ${filingChart(filed, 760).h}">${filingChart(filed, 760).svg}</svg></div></div></div></div>`,
};

/* ---------- A mile of road in every state ---------- */
export const PRICED: Priced[] = STATES.flatMap(([code, name, , , kt, kusd]) => (kt && kusd ? [{ code, name, per_tonne: perTonne(kt, kusd)!, mt: kt / 1000 }] : []));
const road = await answer("road", roadRequest(ROAD.miles, ROAD.haul, PRICED.map((s) => s.per_tonne)));
const at = PRICED.findIndex((s) => s.code === ROAD.state);
const costs = roadReads(road, at, ROAD.miles);
const ranked = [...PRICED].sort((a, b) => a.per_tonne - b.per_tonne);
const end = (s: Priced) => `${usd(road.states[PRICED.indexOf(s)]!.gate, 2)} in ${s.name}`;
const here = SHAPES.find((s) => s.code === ROAD.state)!;
const R = {
  id: "road",
  label: "Government price data",
  title: "What does a mile of road cost *where you live*?",
  lede: "One lane-mile of base takes 2,268 tons of stone. Taller states pay more for it. The ring marks how far a ton can ride before the truck has cost as much as the rock.",
};
const roadDemo: Demo = {
  ...R,
  colour: "#6fc8ff",
  icon: "pin",
  blurb: "Price a mile of road base in any state with the Geological Survey’s 2025 figures, and see how far the stone can travel before the truck costs more.",
  value: usd(road.states[at]!.stone),
  note: "of stone in a North Carolina lane-mile",
  body: `<div class="demo-scene" data-scene><canvas aria-hidden="true"></canvas><svg class="flat" data-flat data-miles="${MILES}" viewBox="0 0 975 610" aria-hidden="true">${SHAPES.map((s) => {
    const p = PRICED.find((x) => x.code === s.code);
    return `<path data-code="${s.code}" data-at="${s.at}" d="${s.d}" style="--t:${p ? heatOf(p.per_tonne).toFixed(3) : 0}"${p ? "" : ' class="none"'}/>`;
  }).join("")}<circle cx="${here.at[0]}" cy="${here.at[1]}" r="${(Number(road.states[at]!.reach) / MILES).toFixed(1)}"/></svg></div>
<div class="wrap demo-over">${head(R, chips([["USGS survey, 2025 prices", cited.usgsSurvey], ["ATRI trucking costs", "https://truckingresearch.org/wp-content/uploads/2025/07/ATRI-Operational-Costs-of-Trucking-07-2025.pdf"]], 1))}</div>
<div class="wrap"><div class="console three"><div><label class="pick"><span class="micro">State</span><select aria-label="State">${[...PRICED].sort((a, b) => a.name.localeCompare(b.name)).map((s) => `<option value="${s.code}"${s.code === ROAD.state ? " selected" : ""}>${s.name}</option>`).join("")}</select></label><div class="controls">${range("miles", "Lane to build", 1, 50, 1, ROAD.miles, "1 mile")}${range("haul", "Quarry to job", 1, 150, 1, ROAD.haul, `${ROAD.haul} miles`)}</div></div>
<div class="bill">${read("total", "Stone on the job", costs.total[0]!, costs.total[1]!, "good")}<p class="split-bar" data-split aria-hidden="true" style="--at:${((Number(road.states[at]!.stone) / Number(road.states[at]!.delivered)) * 100).toFixed(1)}%"><i></i></p><div class="reads">${read("stone", "The rock", costs.stone[0]!, costs.stone[1]!)}${read("haul", "The trucks", costs.haul[0]!, costs.haul[1]!)}</div></div>
<div class="demo-end">${read("reach", "Reach", costs.reach[0]!, costs.reach[1]!)}<div class="ladder"><p class="micro">Price a ton, cheapest to dearest</p><div data-ladder>${ladder(PRICED, road, ROAD.state)}</div><p class="ladder-ends"><span>${end(ranked[0]!)}</span><span>${end(ranked.at(-1)!)}</span></p></div></div></div></div>
<script type="application/json" data-prices>${JSON.stringify(PRICED.map((s) => ({ ...s, per_tonne: Number(s.per_tonne.toFixed(2)) })))}</script>`,
};

/* ---------- A ledger someone edits ---------- */
const book = await answer("ledger", { opening: BOOK.opening, events: BOOK.events });
const honest = { page: 0, to: 600, effort: 0 } as const;
const L = {
  id: "ledger",
  label: "The project’s own ledger",
  title: "Try to *sell the same ton twice*.",
  lede: "Take orders, load trucks and click twice. Then pick a page and change its number. A second program that shares no code with the ledger recounts the yard from the pages alone.",
};
const ledgerDemo: Demo = {
  ...L,
  colour: "#5ce1d2",
  icon: "layers",
  blurb: "Oversell a stockpile, double-click a truck or forge a page of the ledger, and see each one caught by real Rust in your browser.",
  value: "0 tons",
  note: "sold twice, however often you click",
  body: `<div class="wrap">${head(L, chips([["The ledger", crateUrl("fquarry-ledger")], ["The program that checks it", crateUrl("fquarry-verify")]], 1))}
<div class="ledger"><div class="ledger-top"><div class="tally" data-stock>${stock(book, BOOK.opening)}</div><div class="ledger-do"><button type="button" class="btn sm" data-add="order">Sell 800 tons</button><button type="button" class="btn sm" data-add="truck">Load a truck</button><button type="button" class="btn sm" data-add="again">Click it again</button><button type="button" class="link" data-fresh>Start over</button></div></div>
<ol class="pages" data-pages tabindex="0" aria-label="The ledger, page by page">${pages(BOOK.events, book, honest)}</ol>
<div class="ledger-foot"><div><p class="micro">Pick a page above, then choose how far you’ll go to hide the change</p>${seg("effort", "How far to go", [["0", "Leave it alone"], ["1", "Change the number"], ["2", "And reseal that page"], ["3", "And reseal every page after it"]], "0")}</div>${verdict(...bookVerdict(book, honest))}</div></div></div>`,
};

/* ---------- Every quarry on a map ---------- */
const mapDemo: Demo = await quarryDemo(Object.fromEntries(PRICED.map((s, i) => [s.code, road.states[i]!.gate])), head, chips);

export const demos: Demo[] = [mapDemo, truckDemo, filingDemo, roadDemo, ledgerDemo];
const section = (d: Demo) => `<section class="demo demo-${d.id}" id="${d.id}" data-fig="${{ quarries: "quarries", truck: "truck", filing: "filing", road: "states", ledger: "book" }[d.id]}" data-chapter="live" style="--c:${d.colour}" aria-labelledby="${d.id}-title">${d.body}</section>`;

/** The bench: every known answer and planted mistake as a square, grouped by what it is about. */
export const checks = {
  id: "checks",
  title: `Run all ${CASES + FAULTS} checks *on your own machine*.`,
  blurb: `${CASES} worked answers and ${FAULTS} planted mistakes, run whole in your browser by the project’s own verifier.`,
};
export const bench = `<div class="bench" data-fig="checks"><div class="bench-top"><div class="bench-go"><button type="button" class="btn go" data-go>${icon("check")}<span>Run every check</span></button><button type="button" class="btn" data-spoil>Break one first</button></div><p class="bench-clock"><span class="bench-time"><b data-clock>0.00</b> seconds</span><span><b data-done>0</b> of ${CASES + FAULTS}</span></p></div>
<ul class="suites">${SUITES.map(([id, name, cases, faults]) => `<li data-suite="${id}" style="--n:${cases + faults}"><p><span>${name}</span><b></b></p><div aria-hidden="true">${"<i></i>".repeat(cases)}${'<i class="fault"></i>'.repeat(faults)}</div></li>`).join("")}</ul>
<div class="bench-foot"><p class="op-key"><span style="--k:var(--go)">${CASES} known answers</span><span style="--k:var(--hot)">${FAULTS} planted mistakes, each of which has to be caught</span></p><p data-say aria-live="polite">Nothing is sent anywhere. The bench downloads once and runs here.</p></div></div>`;

const tiles: [to: string, icon: Icon, colour: string, label: string, value: string, note: string][] = [
  ...demos.map((d): [string, Icon, string, string, string, string] => [d.id, d.icon, d.id === "filing" ? "#d7ff3e" : d.colour, d.label, d.value, d.note]),
  ["checks", "practice", "#bda8ff", "The test bench", `${CASES + FAULTS} checks`, "run right here, in your browser"],
];
export const live = `<section class="live" id="live" data-chapter="live" aria-labelledby="live-title"><div class="wrap"><header class="plainhead">${kick("Live demos")}<h2 class="d2" id="live-title">${title("Put *real numbers* through it.")}</h2><p class="lede">Federal mine records, weight law, a public company’s annual report and government stone prices, worked by the same Rust that’s in the repository. It’s compiled to WebAssembly and runs on your device, so nothing you try leaves the page.</p></header>
<ul class="doors">${tiles.map(([to, i, colour, label, value, note]) => `<li style="--c:${colour}"><a href="#${to}">${icon(i)}<small>${escape(label)}</small><b>${escape(value)}</b><span>${escape(note)}</span></a></li>`).join("")}</ul></div></section>
${demos.map(section).join("\n")}`;
