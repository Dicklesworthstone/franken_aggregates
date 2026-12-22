import { answer } from "./answers";
import { insight, limit } from "./client/insight";
import { evidenceRequest, mixRequest, OPEN, PRODUCTS } from "./client/open";
import { chapters } from "./chapters";
import { cited, commands, refusals } from "./facts";
import { planUrl, readmeUrl, repo } from "./layout";
import { chapter, copy, grouped, icon, range, read, seg, title, usd, type Icon } from "./parts";

const slate = await answer("slate", OPEN.slate);
const ticket = await answer("ticket", { wet: 25, moisture: "0.04" });

/* ---------- Hero ---------- */
const pins = PRODUCTS.map(
  (name, i) =>
    `<li class="pin p${i}" data-pin="${i}"><small>${name}</small><b>${usd(slate.ton[i]!, 2, true)}</b></li>`,
).join("");
const market = PRODUCTS.map((name, i) => range(`cap${i}`, name, 0, 600, 10, OPEN.slate.caps[i]! / 1000, `${OPEN.slate.caps[i]! / 1000}k`, `--k:var(--p${i})`)).join("");

const hero = `<section class="hero" aria-labelledby="hero-title" data-fig="yard">
<div class="stage" aria-hidden="true"><picture><source media="(max-width: 999px)" srcset="/media/yard-small.jpg"><img class="poster" src="/media/yard.jpg" alt="" width="1600" height="900" fetchpriority="high"></picture><canvas></canvas></div>
<div class="wrap hero-copy"><p class="pill"><i></i>Open source, in development</p>
<h1 class="d1" id="hero-title">${title("Know what the *next ton* is worth.")}</h1>
<p class="lede">Crushing rock makes every size at once, so the stone with the best margin is often the wrong one to make more of. FrankenAggregates is building a simulator of the whole business, from the blast to the delivered price. It works out what one more ton, plant hour or test would earn.</p>
<div class="cta"><a class="btn go" href="#blast">Follow a ton through${icon("down")}</a><a class="btn" href="${repo}">View on GitHub${icon("out")}</a></div></div>
<div class="yard-pins"><p class="pins-title">One more ton in the yard adds</p><ul>${pins}</ul></div>
<div class="wrap console-wrap"><div class="console" id="yard" aria-label="Season planner">
<div class="console-out">${read("profit", "Season margin", usd(slate.profit), "the best plan for these markets")}${read("hour", "One more plant hour", usd(slate.hour[0]), limit(slate))}</div>
<div class="console-in"><div class="console-head"><h2>How much will each market take?</h2>${seg("case", "Example seasons", [["a", "This season"], ["b", "Sand doubles"], ["c", "No limits"], ["d", "Base backs up"]], "a")}</div>
<div class="sliders">${market}</div></div>
<p class="insight" data-insight aria-live="polite">${insight(slate)}</p></div>
<p class="fine">A synthetic quarry with a 2,000-hour season. Each change is solved again by the project’s own Rust, running in your browser.</p></div></section>`;

/* ---------- The industry ---------- */
const stats = [
  ["2.4 billion", "tonnes of construction aggregates sold or used in the U.S. in 2025", "USGS", cited.usgsSurvey],
  ["$40 billion", "their value at the plant, before anyone pays for a truck", "USGS", cited.usgsSurvey],
  ["7.7 tons", "for every person in the country, in short tons", "USGS, Census", cited.census],
  ["10,000", "sites, by estimate: 3,500 crushed stone quarries and 6,500 sand and gravel pits", "USGS", cited.usgsSand],
] as const;
const industry = `<section class="industry" aria-label="The industry in numbers"><div class="wrap"><ul class="stats reveal">${stats
  .map(([n, what, by, to]) => `<li><b>${n}</b><span>${what}</span><a href="${to}">${by}</a></li>`)
  .join("")}</ul></div></section>`;

/* ---------- One decision, priced twice ---------- */
const crusher = await answer("bottleneck", OPEN.bottleneck);
// KA-AGG-01 in the README: 20 miles from the $18 quarry and 32 from the $16 one.
const landed = await answer("reach", { ...OPEN.reach, sources: [{ gate: 18, miles: [20000] }, { gate: 16, miles: [32000] }] });
const near = landed.sources[0]!.cents[0]! / 100;
const cheap = landed.sources[1]!.cents[0]! / 100;
const sales = await answer("mix", mixRequest(OPEN.mix.share, OPEN.mix.move));
const drill = await answer("evidence", evidenceRequest({ ...OPEN.evidence, accuracy: 80, late: false }));
const pairs: { what: string; alone: string; note: string; whole: string; unit: string; why: string; to: string }[] = [
  { what: "Make one more ton of premium stone", alone: "+$12.00", note: "its margin", whole: usd(slate.ton[0]!, 2, true), unit: "to the season", why: "The premium market is already full, so an extra ton only saves some crushing.", to: "plant" },
  { what: "Buy a bigger crusher", alone: `+${grouped(crusher.naive)}`, note: "tons a year", whole: `+${grouped(crusher.gain)}`, unit: "tons a year", why: "The screen behind it is the tight spot, and it stays tight.", to: "plant" },
  { what: "Bid from the quarry with the lowest price", alone: "$16.00", note: "a ton at the gate", whole: usd(cheap, 2), unit: "a ton at the job", why: `Its trucks drive 32 miles. The $18 quarry is 20 miles out and lands a ton for ${usd(near, 2)}.`, to: "haul" },
  { what: "Report a higher average price", alone: usd(Number(sales.after.asp) - Number(sales.before.asp), 2, true), note: "a ton", whole: usd(sales.change, 0, true), unit: "of margin", why: "Sales moved to a product that sells for more and earns less, so margin fell.", to: "price" },
  { what: "Drill before opening a new bench", alone: "80%", note: "accurate", whole: usd(Math.max(0, Number(drill.ceiling))), unit: "is the most to pay for it", why: "At that accuracy a good result still isn’t enough to act on, so the drilling is worth nothing.", to: "decide" },
];
const whole = `<section class="whole" id="whole" aria-labelledby="whole-title"><div class="wrap"><header class="plainhead reveal"><h2 class="d2" id="whole-title">${title("The obvious number is *often the wrong one*.")}</h2><p class="lede">A blast changes the plant, the plant changes the yard, and the yard decides what you can sell. FrankenAggregates is being built to keep them in one model. The pieces below already run. Each prices a made-up decision on its own, then with what it touches.</p></header>
<div class="pairs reveal"><div class="pairs-head" aria-hidden="true"><span>The decision</span><span>On its own</span><span>Counting the rest</span></div><ul>${pairs
  .map((p) => `<li><a href="#${p.to}"><h3>${p.what}</h3><p class="alone"><small>On its own</small><b>${p.alone}</b><span>${p.note}</span></p><p class="all${p.whole.startsWith("−") ? " loss" : ""}"><small>Counting the rest</small><b>${p.whole}</b><span>${p.unit}</span></p><p class="why">${p.why}</p>${icon("down")}</a></li>`)
  .join("")}</ul></div></div></section>`;

/* ---------- Who it is for ---------- */
const roles: [Icon, string, string, string][] = [
  ["plant", "Plant manager", "Which setting should I run, and when does the base pile start costing me?", "plant"],
  ["blast", "Blasting superintendent", "Does this timing still hold if the detonators fire a little early or late?", "blast"],
  ["yard", "Controller", "Are we short 2,000 tons, or is the drone survey off?", "stockpile"],
  ["haul", "Dispatcher", "How far can I haul before the quarry up the road wins the job?", "haul"],
  ["price", "Sales manager", "Did our prices go up, or did we just sell more of the expensive stone?", "price"],
  ["decide", "Regional VP", "Should I pay for more drilling before I commit to the new bench?", "decide"],
  ["outside", "Investor or acquirer", "How much can public records tell me about a site I can’t visit?", "outside"],
  ["practice", "AI builder", "How do I find out what an agent does with a quarry before it runs one?", "practice"],
];
const who = `<section class="who" id="who" aria-labelledby="who-title"><div class="wrap"><header class="plainhead reveal"><h2 class="d2" id="who-title">${title("Start with the question *on your desk*.")}</h2><p class="lede">Each of these opens a working model further down the page. Move the controls and it answers with the same code the project uses to test itself.</p></header>
<ul class="roles reveal">${roles
  .map(([i, who, q, to]) => `<li><a href="#${to}"><span class="role-icon">${icon(i)}</span><small>${who}</small><p>${q}</p>${icon("down")}</a></li>`)
  .join("")}</ul></div></section>`;

/* ---------- How the answers are checked ---------- */
const trust = `<section class="trust" id="checked" aria-labelledby="trust-title"><div class="wrap"><header class="plainhead reveal"><h2 class="d2" id="trust-title">${title("The math is checked by *other software*.")}</h2><p class="lede">A number you’d move a crusher for should survive a second opinion. These checks are in the repository now.</p></header>
<div class="checks reveal">
<article class="check wide"><h3>Tons and dollars are exact fractions</h3><p>A 25-ton ticket at 4% moisture is ${Number(ticket.dry)} tons of stone and ${Number(ticket.water)} ton of water. In metric the stone is exactly ${ticket.dry_tonnes} tonnes, and it converts back without losing a gram.</p><div class="weigh" aria-hidden="true"><span class="w-dry" style="flex:24">${Number(ticket.dry)} tons of stone</span><span class="w-wet" style="flex:3">${Number(ticket.water)} water</span></div></article>
<article class="check"><h3>Compared with HiGHS and SciPy</h3><p>The season planner has been compared with HiGHS, a well-known optimizer, on 11 cases. The statistics have been compared with SciPy on 52.</p></article>
<article class="check"><h3>A second program re-does the books</h3><p>The ledger can export its journal. A separate verifier that uses none of the ledger’s code replays every entry and recomputes what is reserved and what is free.</p></article>
<article class="check"><h3>“No” comes with a reason</h3><p>There are ${refusals.length} registered refusals. Each has a code, a plain statement of what went wrong, and a suggested next step.</p></article>
</div></div></section>`;

/* ---------- Status ---------- */
const milestones = [
  ["Month 3", "A core that refuses correctly", "Exact units and money, the ledger, the verifier and the first public data. This is where the project is."],
  ["Month 6", "One load, traced end to end", "From the yard count to the plant plan, the reservation, the truck and the receipt, then checked independently."],
  ["Month 12", "Logistics and the national picture", "Truck, rail and barge networks, field data import and decision cards."],
  ["Month 18", "Water, space and a first real site to watch", "Read-only: it compares its answers with what the site did."],
  ["Month 24", "The whole company", "Capital projects, acquisitions and a link to the accounting system."],
];
const install = `git clone ${repo}
cd franken_aggregates
cargo run -p fquarry-cli -- capabilities --json
cargo run -p fquarry-cli -- robot-docs schemas --json`;
const status = `<section class="status" id="status" aria-labelledby="status-title"><div class="wrap"><header class="plainhead reveal"><h2 class="d2" id="status-title">${title("What runs *today*, and what’s next.")}</h2><p class="lede">The first milestone is written as candidate code. Its independent acceptance gates are still pending, and the full simulator isn’t finished.</p></header>
<div class="ledger reveal"><section><h3>In the repository now</h3><ul>
<li>Exact units, money and dates, with the rules for what each number may claim</li>
<li>A crash-safe ledger that reserves stock, loading time and stockpile space together</li>
<li>${commands} command-line verbs built for scripts and AI agents, with JSON in and out</li>
<li>An offline verifier with its own code</li>
<li>Reference models for the blast, plant, yard, haul, price and evidence figures on this page</li>
<li>Tools that capture public mining data and record its license</li></ul></section>
<section class="later"><h3>Designed, still to build</h3><ul>
<li>The full simulated company, running season after season</li>
<li>Practice seasons for agents, scored on sealed worlds</li>
<li>The national and metro maps, starting with Dallas–Fort Worth</li>
<li>Wash water, wear, capital projects and acquisitions</li>
<li>A cockpit for people, on the same data the agents use</li></ul></section></div>
<ol class="road reveal">${milestones.map(([when, what, detail], i) => `<li${i ? "" : ' class="here"'}><small>${when}</small><b>${what}</b><span>${detail}</span></li>`).join("")}</ol>
<div class="limits reveal"><h3>What it won’t do</h3><p>It doesn’t control a real plant, scale, truck or bank account; people carry out every decision. It gives no legal, engineering or investment advice, signs off no reserves, and keeps no private data about competitors.</p></div>
</div></section>
<section class="final" aria-labelledby="final-title"><div class="wrap"><div class="final-copy reveal"><h2 class="d1" id="final-title">${title("Bring it a *hard question*.")}</h2><p class="lede">The plan, the evidence behind it and the code are all public. If you run a quarry, sell stone or build agents that might, read it and say where the model is wrong.</p><div class="cta"><a class="btn go" href="${repo}">Open the repository${icon("out")}</a><a class="btn" href="${planUrl}">Read the plan</a></div></div>
<div class="term reveal"><header><span>Try the command line</span><button type="button" data-copy="#install">Copy</button></header><pre id="install" tabindex="0" role="region" aria-label="Commands"><code>${copy(install)}</code></pre><p>Needs the Rust toolchain. <a class="txt" href="${readmeUrl}">The README</a> walks through a reservation, a crash and its recovery.</p></div></div></section>`;

export const nav = chapters
  .map((c) => `<a href="#${c.id}" data-spy="${c.id}" style="--c:${c.colour}"><b>${c.number}</b>${c.label}</a>`)
  .join("");
export const home = () => [hero, industry, whole, who, ...chapters.map(chapter), trust, status].join("\n");
export { chapters, grouped };
