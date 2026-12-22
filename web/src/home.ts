import { answer } from "./answers";
import { insight, limit } from "./client/insight";
import { CURVE, evidenceRequest, MARGIN, MIX, mixRequest, OPEN, pileRequest, PRODUCTS } from "./client/open";
import { chapters } from "./chapters";
import { about, cited, commands, lines, refusals, RETRY, sources, statement, TOPICS } from "./facts";
import { crateUrl, evidenceUrl, planUrl, readmeUrl, repo } from "./layout";
import { gap, hundred, landed, mixShift, nextTon, twoAnswers, twoHoles, worthCurve } from "./minis";
import { bars, chapter, copy, grouped, icon, kick, plain, range, read, seg, title, usd, type Icon } from "./parts";
import { scene } from "./scene";
import { perTonne, STATES } from "./states";

const slate = await answer("slate", OPEN.slate);
const ticket = await answer("ticket", { wet: 25, moisture: "0.04" });

/* ---------- Hero ---------- */
const pins = PRODUCTS.map((name, i) => `<li class="pin p${i}" data-pin="${i}"><small>${name}</small><b>${usd(slate.ton[i]!, 2, true)}</b></li>`).join("");
const market = PRODUCTS.map((name, i) => range(`cap${i}`, name, 0, 600, 10, OPEN.slate.caps[i]! / 1000, `${OPEN.slate.caps[i]! / 1000}k`, `--k:var(--p${i})`)).join("");
const [a, b, idle] = slate.hours.map((h) => Math.round(Number(h))) as [number, number, number];
const hero = `<section class="hero" aria-labelledby="hero-title" data-fig="yard">
<div class="stage" aria-hidden="true"><picture><source media="(max-width: 999px)" srcset="/media/yard-small.jpg"><img class="poster" src="/media/yard.jpg" alt="" width="1600" height="900" fetchpriority="high"></picture><canvas></canvas></div>
<div class="wrap hero-copy"><p class="pill"><i class="joint"></i>Open source <s></s> Rust <s></s> In development</p>
<h1 class="d1" id="hero-title">${title("Know what the *next ton* is worth.")}</h1>
<p class="lede">Every crusher setting makes all four products at once, so the one with the best margin is often the wrong one to make more of. FrankenAggregates is a simulator of the whole quarry business, being built to price that next ton, plant hour or test.</p>
<div class="cta"><a class="btn go" href="#questions">Find your question${icon("down")}</a><a class="btn" href="#season">See a season</a></div></div>
<div class="yard-pins"><p class="pins-title">One more ton in the yard adds</p><ul>${pins}</ul></div>
<div class="wrap console-wrap"><div class="console" id="yard" aria-label="Season planner">
<div class="console-out">${read("profit", "Season margin", usd(slate.profit), "", "good")}${read("hour", "One more plant hour", usd(slate.hour[0]), limit(slate))}
<div class="split" data-hours aria-label="How the season’s 2,000 plant hours are used"><p><i style="flex:${a};--k:var(--go)"></i><i style="flex:${b};--k:var(--p2)"></i><i style="flex:${idle};--k:rgb(255 244 214 / .16)"></i></p><ul><li style="--k:var(--go)"><b>${grouped(a)}</b> h setting A</li><li style="--k:var(--p2)"><b>${grouped(b)}</b> h setting B</li><li style="--k:rgb(255 244 214 / .3)"><b>${grouped(idle)}</b> h idle</li></ul></div></div>
<div class="console-in"><div class="console-head"><h2 class="micro">How many tons will each market take?</h2>${seg("case", "Example seasons", [["a", "This season"], ["b", "Sand doubles"], ["c", "No limits"], ["d", "Base backs up"]], "a")}</div>
<div class="sliders">${market}</div><p class="insight" data-insight aria-live="polite">${insight(slate)}</p></div></div>
<p class="fine">A synthetic quarry with a 2,000-hour season. Each change is solved again by the project’s own Rust, running in your browser.</p></div></section>`;

/* ---------- The industry ---------- */
const stats: [Icon, string, string, string, string, string, string][] = [
  ["layers", "Sold in 2025", "2.4 billion", "tonnes of crushed stone, sand and gravel in the U.S.", "USGS", cited.usgsSurvey, "#d7ff3e"],
  ["price", "Worth at the plant", "$40 billion", "before anyone pays for a truck", "USGS", cited.usgsSurvey, "#f2c14e"],
  ["person", "For each person", "7.7 tons", "a year, in short tons", "USGS, Census", cited.census, "#ff9e8a"],
  ["pin", "Working sites", "10,000", "by estimate: 3,500 quarries, 6,500 pits", "USGS", cited.usgsSand, "#6fc8ff"],
  ["haul", "Price gap", "3.1×", "North Carolina’s crushed stone over Missouri’s", "USGS", cited.usgsSurvey, "#bda8ff"],
];
const industry = `<section class="industry" aria-label="The industry in numbers"><div class="wrap"><ul class="stats">${stats
  .map(([i, name, n, what, by, to, colour]) => `<li style="--c:${colour}"><p>${icon(i)}${name}</p><b>${n}</b><span>${what}</span><a href="${to}">${by}</a></li>`)
  .join("")}</ul></div></section>`;

/* ---------- Eight questions, answered twice ---------- */
// KA-AGG-01 in the README: 20 miles from the $18 quarry and 32 from the $16 one.
const quotes = await answer("reach", { ...OPEN.reach, sources: [{ gate: 18, miles: [20000] }, { gate: 16, miles: [32000] }] });
const [near, cheap] = quotes.sources.map((s) => s.cents[0]! / 100) as [number, number];
const sales = await answer("mix", mixRequest(OPEN.mix.share, OPEN.mix.move));
const drill = await answer("evidence", evidenceRequest({ ...OPEN.evidence, accuracy: 80, late: false }));
const month = await answer("pile", pileRequest(OPEN.pile.gap, OPEN.pile.pile_sd, 0.2));
const caps = await answer("shot", { ...OPEN.shot, scatter: 1 });
const onTime = await answer("shot", { ...OPEN.shot, scatter: 0 });
const rail = await answer("rail", { ...OPEN.rail, outputs: [OPEN.rail.low, OPEN.rail.high] });
const runs = await answer("clean", OPEN.clean);
interface Card {
  to: string;
  icon: Icon;
  who: string;
  ask: string;
  lights: string;
  first: [value: string, note: string];
  then: [value: string, note: string, bad?: boolean];
  art: string;
}
const cards: Card[] = [
  { to: "plant", icon: "plant", who: "Plant manager", ask: "Should I make more premium?", lights: "crush screen pile", first: ["+$12.00", "margin on a ton"], then: [usd(slate.ton[0]!, 2, true), "added to the season"], art: nextTon(PRODUCTS, MARGIN, slate.ton.map(Number)) },
  { to: "blast", icon: "blast", who: "Blasting superintendent", ask: "Does this timing hold if the caps scatter?", lights: "face", first: [`${Number(onTime.worst)} lb`, "in 8 ms, as drawn"], then: [`${Number(caps.worst)} lb`, "with caps 1 ms off", true], art: twoHoles(1) },
  { to: "stockpile", icon: "yard", who: "Controller", ask: "Did we lose 2,000 tons this month?", lights: "pile scale", first: ["−2,000 t", "on the books"], then: [`${Math.round(Number(month.p) * 100)}%`, "of the time, that’s just error"], art: gap(Number(month.sd), OPEN.pile.gap) },
  { to: "haul", icon: "haul", who: "Dispatcher", ask: "Do we bid from the cheaper quarry?", lights: "road", first: ["$16.00", "at quarry B’s gate"], then: [usd(cheap, 2), `delivered. A lands it for ${usd(near, 2)}`, true], art: landed([{ name: "A", gate: 18, total: near, colour: "#6fc8ff" }, { name: "B", gate: 16, total: cheap, colour: "#ffb35c" }]) },
  { to: "price", icon: "price", who: "Sales manager", ask: "Did our price increase stick?", lights: "scale job", first: [usd(Number(sales.after.asp) - Number(sales.before.asp), 2, true), "average price a ton"], then: [usd(sales.change, 0, true), "margin", true], art: mixShift(MIX.prices, MIX.costs, MIX.share, OPEN.mix.share, OPEN.mix.move, [Number(sales.before.asp), Number(sales.after.asp)]) },
  { to: "decide", icon: "decide", who: "Regional VP", ask: "Do we drill before opening the bench?", lights: "face", first: ["80%", "accurate drilling"], then: [usd(Math.max(0, Number(drill.ceiling))), "is the most to pay for it"], art: worthCurve(CURVE.map((x, i) => [x, Number(drill.curve[i])]), 80) },
  { to: "outside", icon: "outside", who: "Investor or acquirer", ask: "What do public records say about a site?", lights: "face crush screen pile scale", first: [usd(rail.values[0]!, 0, true), "at one end of the records"], then: [usd(rail.values[1]!, 0, true), "at the other end", true], art: twoAnswers(Number(rail.values[0]), Number(rail.values[1])) },
  { to: "practice", icon: "practice", who: "AI builder", ask: "Are 60 clean runs enough to trust an agent?", lights: "face crush screen pile scale road job", first: ["0 of 60", "runs failed"], then: [`${(Number(runs.bound) * 100).toFixed(1)}%`, "could still fail", true], art: hundred(Number(runs.bound)) },
];
const colourOf = (id: string) => chapters.find((c) => c.id === id)!.colour;
const questions = `<section class="questions" id="questions" aria-labelledby="questions-title"><div class="wrap"><header class="plainhead">${kick("Rock to road")}<h2 class="d2" id="questions-title">${title("The first number you see is *often the wrong one*.")}</h2><p class="lede">A blast changes the plant, the plant changes the yard, and the yard decides what you can sell. Each card gives the quick answer to a question, then the one that counts the rest.</p></header>
<div class="road-wrap" tabindex="0" role="region" aria-label="The business from rock face to job site">${scene}</div>
<ul class="cards">${cards
  .map(
    (c) => `<li style="--c:${colourOf(c.to)}"><a href="#${c.to}" data-lights="${c.lights}"><p class="card-who">${icon(c.icon)}${c.who}${icon("down")}</p><h3>${c.ask}</h3>${c.art}<p class="card-two"><span><small>At first glance</small><b>${c.first[0]}</b>${c.first[1]}</span><span class="${c.then[2] ? "bad" : ""}"><small>Worked out</small><b>${c.then[0]}</b>${c.then[1]}</span></p></a></li>`,
  )
  .join("")}</ul><p class="fine">The quarries, prices and tests are made up. The arithmetic is the project’s own, and each card opens the working model behind it.</p></div></section>`;

/* ---------- How the answers are checked ---------- */
const CRATES: [name: string, what: string][] = [
  ["fquarry-verify", "independent checks and known answers"],
  ["fquarry-core", "units, money, time, claims, refusals"],
  ["fquarry-ledger", "journal, reservations, recovery"],
  ["fquarry-cli", "the command line"],
  ["fquarry-wire", "message formats"],
  ["fquarry-runtime", "intake and supervision"],
  ["fquarry-sealer", "sealed worlds and custody"],
];
const counted = CRATES.map(([name, what]) => ({ name, what, n: lines(`crates/${name}`) }));
const all = counted.reduce((s, c) => s + c.n, 0);
const k = (n: number) => `${Math.round(n / 1000)}k`;
const HIGHS = 11;
const SCIPY = 52;
const trust = `<section class="trust" id="checked" aria-labelledby="trust-title"><div class="wrap"><header class="plainhead">${kick("Second opinions")}<h2 class="d2" id="trust-title">${title("The math is checked by *other software*.")}</h2><p class="lede">A number you’d move a crusher for should survive a second opinion. These checks are in the repository now.</p></header>
<div class="bento">
<article class="cell w7"><h3>A ticket converts exactly, there and back</h3><div class="ticket"><div><small>On the scale</small><span class="t-wet"><b>25</b> tons, wet</span></div>${icon("right")}<div><small>Take out 4% water</small><span class="t-two"><span class="t-dry"><b>${Number(ticket.dry)}</b> stone</span><span class="t-water"><b>${Number(ticket.water)}</b></span></span></div>${icon("right")}<div><small>In metric</small><span class="t-dry"><b>${ticket.dry_tonnes}</b> t</span></div></div><p>Tons and dollars are exact fractions, so nothing is rounded on the way through and the metric figure turns back into 24 tons on the nose.</p></article>
<article class="cell w5"><h3>${HIGHS + SCIPY} cases against outside solvers</h3><div class="dots" aria-hidden="true">${Array.from({ length: HIGHS }, () => '<i class="h"></i>').join("")}${Array.from({ length: SCIPY }, () => "<i></i>").join("")}</div><p class="op-key"><span style="--k:var(--go)">${HIGHS} season plans against HiGHS</span><span style="--k:var(--water)">${SCIPY} statistics against SciPy</span></p></article>
<article class="cell w5"><h3>A second program re-does the books</h3><svg class="twoprog" viewBox="0 0 420 150" role="img" aria-label="The ledger writes a journal. The verifier, which shares none of the ledger’s code, replays it and recomputes the balances."><g fill="#1b1914" stroke="rgb(255 244 214 / .24)"><rect x="1" y="30" width="118" height="78" rx="12"/><rect x="301" y="30" width="118" height="78" rx="12" stroke="#d7ff3e" stroke-opacity=".7"/></g><path d="M176 22h50l18 18v76h-68z" fill="#24211a" stroke="rgb(255 244 214 / .3)"/><path d="M226 22v18h18" fill="none" stroke="rgb(255 244 214 / .3)"/><g stroke="#8b8373" stroke-width="3" stroke-linecap="round"><path d="M188 56h44M188 68h36M188 80h44M188 92h28M188 104h40"/></g><g fill="none" stroke="#d7ff3e" stroke-width="2"><path class="run" stroke-dasharray="4 5" d="M121 69h50"/><path class="run" stroke-dasharray="4 5" d="M247 69h50"/></g><g text-anchor="middle" font-weight="700" font-size="15" fill="#fffdf6"><text x="60" y="66">Ledger</text><text x="360" y="66">Verifier</text></g><g text-anchor="middle" font-size="12" fill="#a69e8d"><text x="60" y="86">books the load</text><text x="360" y="86">replays it all</text><text x="210" y="136">exported journal</text></g></svg><p>The verifier uses none of the ledger’s code. It recomputes what is reserved and what is free from the journal alone.</p></article>
<article class="cell w7"><h3>${title(`*${Math.round((counted[0]!.n / all) * 100)}%* of the Rust is there to check the rest`)}</h3>${bars(counted.map((c, i) => ({ name: `${c.name.replace("fquarry-", "")}: ${c.what}`, value: k(c.n), share: c.n / counted[0]!.n, colour: i ? "var(--faint)" : "var(--go)" })))}<p class="op-key"><span style="--k:var(--faint)">lines in the main workspace, tests included, counted at this build</span></p></article>
</div></div></section>`;

/* ---------- Status ---------- */
const WORK: [what: string, from: number, to: number][] = [
  ["Exact units, money and dates", 0, 3],
  ["A ledger that survives a crash", 0, 3],
  ["An independent verifier", 0, 3],
  ["The first public data", 0, 3],
  ["One load, traced end to end", 3, 6],
  ["Truck, rail and barge networks", 6, 12],
  ["National and metro maps", 6, 12],
  ["Wash water and space", 12, 18],
  ["A first real site, watched and never touched", 12, 18],
  ["Capital projects and acquisitions", 18, 24],
  ["The accounting system connected", 18, 24],
];
const WONT: [Icon, string][] = [
  ["plant", "Run a real plant, scale or truck"],
  ["file", "Give legal, engineering or investment advice"],
  ["person", "Hold private data about competitors"],
  ["layers", "Sign off on reserves"],
  ["price", "Move money"],
];
const steps: [string, string, string][] = [
  ["Get the code", `git clone ${repo}\ncd franken_aggregates`, "One repository. You need the Rust toolchain."],
  ["See what it can do", "cargo run -p fquarry-cli -- capabilities --json", `Lists the ${commands} commands and what each may touch.`],
  ["Take the read-only tour", "cargo run -p fquarry-cli -- robot-docs tour --json", "The shortest useful path through the commands."],
];
const status = `<section class="status" id="status" aria-labelledby="status-title"><div class="wrap"><header class="plainhead">${kick("Where it stands")}<h2 class="d2" id="status-title">${title("What runs *today*, and what’s next.")}</h2><p class="lede">The first milestone is written as candidate code, and its independent acceptance gates are still pending. The full simulator isn’t finished.</p></header>
<div class="plan-chart"><ol>${WORK.map(([what, from, to], i) => `<li${to === 3 ? ' class="now"' : ""} style="--a:${((from / 24) * 100).toFixed(2)}%;--w:${(((to - from) / 24) * 100).toFixed(2)}%;--i:${i}"><span>${what}</span><i></i></li>`).join("")}</ol><p class="plan-axis" aria-hidden="true">${[3, 6, 12, 18, 24].map((m) => `<span style="left:${((m / 24) * 100).toFixed(2)}%">${m === 24 ? "Month 24" : m}</span>`).join("")}</p><p class="op-key"><span style="--k:var(--go)">in the repository as candidate code</span><span style="--k:rgb(255 244 214 / .24)">designed, still to build</span></p></div>
<div class="wont"><p class="micro">What it won’t do</p><ul>${WONT.map(([i, text]) => `<li>${icon(i)}<span>${text}</span></li>`).join("")}</ul></div></div></section>
<section class="final" id="start" aria-labelledby="final-title"><div class="wrap"><header class="plainhead">${kick("Open source")}<h2 class="d2" id="final-title">${title("Bring it a *hard question*.")}</h2><p class="lede">The plan, the evidence behind it and the code are all public. If you run a quarry, sell stone or build agents that might, read it and say where the model is wrong.</p></header>
<div class="start"><ol>${steps
  .map(([name, cmd, note], i) => `<li><p><b>${i + 1}</b><strong>${name}</strong><span>${note}</span></p><div class="code"><pre id="step-${i + 1}" tabindex="0" role="region" aria-label="${name}"><code>${copy(cmd)}</code></pre><button type="button" data-copy="#step-${i + 1}" aria-label="Copy: ${name}">${icon("copy")}${icon("check")}</button></div></li>`)
  .join("")}</ol>
<aside class="today"><p class="micro">In the repository today</p><ul>${[
  [`${k(all)} lines`, "of Rust in the main workspace"],
  [`${refusals.length} refusals`, "registered, each with a code"],
  [`${commands} commands`, "that read and write JSON"],
  [`${sources.length} data sources`, "with their licences on file"],
]
  .map(([n, what]) => `<li>${icon("check")}<span><b>${n}</b> ${what}</span></li>`)
  .join("")}</ul><div class="cta"><a class="btn go" href="${repo}">Open the repository${icon("out")}</a><a class="btn" href="${planUrl}">Read the plan</a></div></aside></div></div></section>`;

export const nav = chapters.map((c) => `<a href="#${c.id}" data-spy="${c.id}" style="--c:${c.colour}"><i class="joint" aria-hidden="true"></i>${c.label}</a>`).join("");
const column = (name: string, links: [text: string, to: string][]) => `<nav aria-label="${name}"><p class="micro">${name}</p><ul>${links.map(([text, to]) => `<li><a href="${to}">${text}</a></li>`).join("")}</ul></nav>`;
export const foot = `<div class="end-cols">${column("Rock to road", chapters.slice(0, 5).map((c) => [c.label, `/${c.id}/`]))}${column("Trust it", chapters.slice(5).map((c) => [c.label, `/${c.id}/`] as [string, string]))}${column("Project", [["GitHub", repo], ["The plan", planUrl], ["README", readmeUrl], ["The evidence file", evidenceUrl], ["The verifier", crateUrl("fquarry-verify")], ["License: MIT with a rider", `${repo}/blob/main/LICENSE`]])}${column("Public sources", [["USGS quarterly survey", cited.usgsSurvey], ["USGS crushed stone", cited.usgsStone], ["USGS sand and gravel", cited.usgsSand], ["Census population", cited.census]])}</div>`;

export const home = () => [hero, industry, questions, ...chapters.map(chapter), trust, status].join("\n");
export { chapters, grouped };

/** What the search box looks through: [kind, title, address, colour, words it also answers to]. */
export type Entry = [kind: string, title: string, to: string, colour: string, also: string];
const headings = (html: string) => [...html.matchAll(/<section class="sec" id="([^"]+)"[\s\S]*?<h3 class="d3"[^>]*>([\s\S]*?)<\/h3><p class="kicker">([\s\S]*?)<\/p>/g)].map((m) => [m[1]!, m[2]!, m[3]!].map((s) => s.replace(/<[^>]+>/g, "")) as [string, string, string]);
const said = (s: string) => s.replaceAll("&amp;", "&").replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">");
const known = new Map(TOPICS.flatMap(([, rows]) => rows));
export const index = () => ({
  entries: [
    ...cards.map((c): Entry => ["Question", c.ask, `#${c.to}`, colourOf(c.to), c.who]),
    ...chapters.map((c): Entry => ["Chapter", `${c.label}: ${plain(c.title)}`, `#${c.id}`, c.colour, c.blurb]),
    ...chapters.flatMap((c) => headings(c.body).map(([id, name, text]): Entry => ["Figure", said(name), `#${id}`, c.colour, said(text)])),
    ["Section", "How the answers are checked", "#checked", "#d7ff3e", "HiGHS SciPy verifier exact fractions second opinion"],
    ["Section", "What runs today, and what’s next", "#status", "#d7ff3e", "roadmap milestones progress"],
    ["Section", "Try the command line", "#start", "#d7ff3e", "install clone cargo run"],
    ["Link", "The repository on GitHub", repo, "#d0c9ba", "source code"],
    ["Link", "The full plan", planUrl, "#d0c9ba", "design document"],
    ["Link", "The evidence file", evidenceUrl, "#d0c9ba", "sources citations facts"],
    ...STATES.map(([code, name, , , kt, kusd]): Entry => {
      const price = perTonne(kt, kusd);
      return ["State", price === null ? `${name}: withheld by USGS` : `${name}: ${usd(price, 2)} a tonne`, "#states", "#6fc8ff", `${code} crushed stone price tonnage`];
    }),
    ...sources.map((s): Entry => ["Source", known.get(s.source_id)!, "#records", "#9ab4ff", `${s.publisher} ${s.source_id}`]),
    ...refusals.map((r): Entry => ["Refusal", `${r.code}: ${statement(r)}`, "#refusals", "#5ce1d2", r.kind.replaceAll("_", " ")]),
  ] as Entry[],
  refusals: Object.fromEntries(refusals.map((r) => [r.code.slice(-3), [statement(r), RETRY[r.retry]!, r.exit] as const])),
  sources: Object.fromEntries(sources.map((s) => [s.source_id, about(s)])),
});
export type Index = ReturnType<typeof index>;
