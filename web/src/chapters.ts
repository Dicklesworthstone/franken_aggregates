/** The nine chapters, in the order a ton moves through the business: from the blast to the sale, then how to trust it. */
import { answer, reply } from "./answers";
import { CHEATS } from "./client/cheats";
import { blendRequest, deskRequest, evidenceRequest, MIX, mixRequest, OPEN, pileRequest, PRODUCTS } from "./client/open";
import { cited, lanes, sources, tier } from "./facts";
import { figure, grouped, range, read, seg, toggle, usd, verdict, type Chapter } from "./parts";

const pct = (v: string | number, digits = 0) => `${(Number(v) * 100).toFixed(digits)}%`;
const O = OPEN;

/* ---------- 01 Blast ---------- */
const shot = await answer("shot", { ...O.shot });
const blast: Chapter = {
  id: "blast",
  number: "01",
  label: "Blast",
  colour: "#ff8a3d",
  icon: "blast",
  title: "A single millisecond can *double the charge*.",
  lede: "Vibration limits cap how much explosive may fire inside any 8 milliseconds. Detonators never fire exactly on time, so two holes that look safely apart on paper can fire inside the same 8. The blast model takes the worst case the timing allows and refuses the plan if that worst case is over the limit.",
  asks: ["Asked before every shot", "Is this timing still legal when the caps scatter?"],
  blurb: "How detonator scatter can put two holes in the same 8-millisecond window, and how FrankenAggregates checks the worst case before a shot.",
  shot: { crop: ".shot-view", line: "Drag the detonator scatter and watch a legal blast plan break its vibration limit." },
  body: figure({
    name: "shot",
    heading: "Check an eight-hole shot",
    todo: "Raise the scatter until the plan is refused, then find a way to make it legal again.",
    code: "fquarry-verify",
    body: `<div class="shot-view"><canvas role="img" aria-label="Eight blast holes on a timeline, each with a band showing when it might fire, and the worst 8-millisecond window marked."></canvas></div>
<div class="panel"><div class="controls">${range("scatter", "Detonator scatter", 0, 3, 0.1, O.shot.scatter, `±${O.shot.scatter} ms`)}${range("charge", "Explosive per hole", 20, 120, 5, O.shot.charge, `${O.shot.charge} lb`)}${range("distance", "Nearest house", 300, 1000, 10, O.shot.distance, `${O.shot.distance} ft`)}</div>
<div class="reads">${read("worst", "Worst 8 ms", `${Number(shot.worst)} lb`)}${read("limit", "Allowed", `${shot.limit} lb`)}</div>${verdict("yes", "Within the limit", `The worst window uses ${pct(shot.share)} of what’s allowed.`)}</div>`,
    note: "The limit is the federal scaled-distance formula for surface coal mines, 30 CFR 816.67, used here as a worked reference. Quarry limits come from state rules and permits. This is not blasting advice.",
  }),
};

/* ---------- 02 Plant ---------- */
const neck = await answer("bottleneck", O.bottleneck);
const planned = await answer("plan", { ...O.slate, ...O.plan });
const best = await answer("slate", O.slate);
const plant: Chapter = {
  id: "plant",
  number: "02",
  label: "Plant",
  colour: "#d7ff3e",
  icon: "plant",
  title: "A bigger crusher can add *almost nothing*.",
  lede: "A crusher setting fixes the mix of sizes that comes out. Push one product and three others pile up beside it, while the slowest machine sets the pace for the whole line. The plant model finds the best season within the hours, the machines and what each market will take. Then it prices every limit, so you can see which one is worth paying to move.",
  asks: ["Asked every season", "Which setting, for how long, and what should I fix first?"],
  blurb: "Why a $2 million crusher can add only 36,000 tons a year, and how to find the plant plan that earns the most.",
  shot: { crop: ".map-view", line: "Try to beat the best crushing plan for a season. The solver shows what each limit is worth." },
  body:
    figure({
      name: "bottleneck",
      heading: "Buy the crusher, or fix the screen?",
      todo: "The line runs 500 tons an hour today. Widen each machine and see what gets through.",
      code: "fquarry-verify",
      body: `<div class="pipe-view"><canvas role="img" aria-label="Rock flowing through a crusher and then a screen. Each machine is as tall as its capacity, and the part that can’t be used is hatched."></canvas></div>
<div class="panel"><div class="controls">${range("crusher", "Crusher", 600, 900, 10, O.bottleneck.new, `${O.bottleneck.new} tons/h`)}${range("screen", "Screen", 520, 900, 10, O.bottleneck.screen, `${O.bottleneck.screen} tons/h`)}</div>
<div class="reads">${read("naive", "The crusher alone promises", `+${grouped(neck.naive)}`, "tons a year, over 1,800 hours")}${read("gain", "The line delivers", `+${grouped(neck.gain)}`, `tons a year, or ${neck.gain_tph} an hour`)}</div></div>`,
      note: "In the project’s worked case a $2.0 million crusher and a $0.4 million screening change both take this line to 520 tons an hour.",
    }) +
    figure({
      name: "map",
      heading: "Beat the best plan",
      todo: "Drag the white marker to split the season between two crusher settings. Lines mark where a market fills up.",
      code: "fquarry-verify",
      body: `<div class="map-view" tabindex="0" role="application" aria-label="Season plan. Arrow keys move hours between setting A and setting B."><svg aria-hidden="true"></svg></div>
<div class="panel"><div class="reads">${read("mine", "Your plan earns", usd(planned.profit), `${grouped(O.plan.t1)} h on A, ${grouped(O.plan.t2)} h on B`)}${read("best", "The best plan earns", usd(best.profit), `${grouped(Math.round(Number(best.hours[0])))} h on A, ${grouped(Math.round(Number(best.hours[1])))} h on B`)}</div>
<ul class="spill" aria-label="Tons left unsold by your plan">${PRODUCTS.map((p, i) => `<li data-spill="${i}" style="--k:var(--p${i})"><span>${p}</span><b>${Number(planned.overflow[i]) ? `${grouped(planned.overflow[i]!)} unsold` : "all sold"}</b></li>`).join("")}</ul>
<button type="button" class="btn sm" data-solve>Show me the best plan</button></div>`,
      note: "Setting A runs 500 tons an hour and favors large stone. Setting B runs 420 and makes more sand. Each earns a margin per ton sold, less $3 a ton for the feed and a small cost for every ton nobody buys.",
    }),
};

/* ---------- 03 Yard ---------- */
const count = await answer("pile", pileRequest(O.pile.gap, O.pile.pile_sd, 0.2));
const lots = await answer("blend", blendRequest(O.blend.share));
const yard: Chapter = {
  id: "stockpile",
  number: "03",
  label: "Yard",
  colour: "#f2c14e",
  icon: "yard",
  title: "A missing 2,000 tons may be *survey error*.",
  lede: "Tons made, minus tons shipped, minus the change in the pile should come to zero. It rarely does, because scales, moisture tests and drone surveys are all a little wrong. The yard model carries each of those errors through the sum. It tells you whether a gap is real, and how big a gap would have to be before your instruments could see it.",
  asks: ["Asked at every month end", "Did we lose stone, or did we measure it badly?"],
  blurb: "How to tell a real inventory loss from survey error, and how two stockpiles that both fail a specification can pass together.",
  shot: { crop: ".bell-view", line: "Is the yard short 2,000 tons, or is the survey off? Move the instruments and find out." },
  body:
    figure({
      name: "bell",
      heading: "Is the gap real?",
      todo: "The plant made 100,000 tons this month. Widen the gap, or buy better instruments, until the answer changes.",
      code: "fquarry-verify",
      body: `<div class="bell-view"><svg role="img" aria-label="The spread of gaps that measurement error alone would produce, with this month’s gap marked on it."></svg></div>
<div class="panel"><div class="controls">${range("gap", "Tons missing", 0, 20000, 250, O.pile.gap, `${grouped(O.pile.gap)} tons`)}${range("survey", "Pile survey error", 500, 5000, 100, O.pile.pile_sd, `±${grouped(O.pile.pile_sd)} tons`)}${range("moisture", "Moisture test error", 0, 1, 0.05, 0.2, "±0.2 points")}</div>
<div class="reads">${read("detect", "Smallest gap you’d catch", `${grouped(count.detectable)} tons`, "four times out of five")}${read("ship", "Error in tons shipped", `±${grouped(Math.round(Number(count.ship_sd)))} tons`, "scale and moisture together")}</div>${verdict("maybe", "Can’t tell", `Measurement error alone produces a gap this big ${pct(count.p)} of the time.`)}</div>`,
      note: "Flags a gap only when error alone would produce it less than 1% of the time. The truck scale is good to 0.1%.",
    }) +
    figure({
      name: "blend",
      heading: "Two lots that fail can pass together",
      todo: "The job wants 10 to 15% fines. Lot A has 5% and lot B has 20%, so neither can ship alone. Mix them.",
      code: "fquarry-verify",
      className: "slim",
      body: `<div class="blend-view"><div class="blend-bar" aria-hidden="true"><canvas></canvas></div><div class="gauge" aria-hidden="true"><span class="band"></span><i data-needle></i><small style="left:0">0%</small><small style="left:40%">10%</small><small style="left:60%">15%</small><small style="left:100%">25%</small></div></div>
<div class="panel"><div class="controls">${range("share", "Lot A in the blend", 0, 100, 1, O.blend.share, `${O.blend.share}%`)}</div>
<div class="reads">${read("fines", "Fines in the blend", pct(lots.fines, 1))}${read("sell", "Tons you can ship", grouped(lots.sellable), `of ${grouped(O.blend.total)}`)}</div>
<div class="ask-avg"><button type="button" class="btn sm" data-average>Average the sand equivalent too</button><p data-average-out aria-live="polite">Fines average by weight. Some other lab results don’t.</p></div></div>`,
    }),
};

/* ---------- 04 Haul ---------- */
const haul: Chapter = {
  id: "haul",
  number: "04",
  label: "Haul",
  colour: "#6fc8ff",
  icon: "haul",
  title: "The cheaper quarry can *lose the job*.",
  lede: `Stone is heavy and cheap, so the truck often decides the sale. That’s one reason prices vary so much by state: in 2025 crushed stone averaged [$28.87 a tonne in North Carolina and $9.23 in Missouri](${cited.usgsSurvey}). The haul model prices the whole round trip, loading and waiting included, and draws the line where one quarry’s market ends and the next one’s begins.`,
  asks: ["Asked on every quote", "Who can land a ton on that site for less than we can?"],
  blurb: "Why the quarry with the lowest gate price can still lose the job, shown on a map you can rearrange.",
  shot: { crop: ".reach-view", line: "Move the job, the quarries and their prices, and watch each market’s border shift." },
  body: figure({
    name: "reach",
    heading: "Draw your market",
    todo: "Drag the job or any quarry. Each color is the ground that quarry can reach for less than its rivals.",
    code: "fquarry-verify",
    className: "tall",
    body: `<div class="reach-view"><canvas role="img" aria-label="A map colored by which of three quarries delivers the cheapest ton to each point."></canvas><button type="button" class="node job" data-node="job" aria-label="The job. Arrow keys move it."><span>Job</span></button>${["A", "B", "C"].map((n, i) => `<button type="button" class="node q${i}" data-node="${i}" aria-label="Quarry ${n}. Arrow keys move it."><span>${n}</span></button>`).join("")}</div>
<div class="panel"><div class="controls">${[18, 16, 21].map((g, i) => range(`gate${i}`, `Quarry ${"ABC"[i]} gate price`, 10, 30, 0.5, g, usd(g, 2), `--k:var(--q${i})`)).join("")}${range("truck", "Truck, per hour", 60, 200, 5, O.reach.truck_rate, usd(O.reach.truck_rate))}</div>
<ol class="offers" data-offers aria-label="Delivered price at the job, cheapest first"></ol>${verdict("yes", "", "")}</div>`,
    note: "Trucks carry 25 tons at 40 miles an hour and spend 24 minutes a trip loading, waiting and dumping. Roads are drawn as straight lines.",
  }),
};

/* ---------- 05 Price ---------- */
const mixed = await answer("mix", mixRequest(O.mix.share, O.mix.move));
const price: Chapter = {
  id: "price",
  number: "05",
  label: "Price",
  colour: "#ff9e8a",
  icon: "price",
  title: "Your average price can rise while every price *falls*.",
  lede: "Sell more of the expensive product and the average goes up, even in a year when you cut every price on the list. The sales model keeps each product, quantity and cost separate, so a change in mix never passes for a price increase. It shows what happened to margin, which is the part you keep.",
  asks: ["Asked at every price increase", "Did the increase stick, or did the mix move?"],
  blurb: "How average selling price can rise $5 while every price falls $1 and margin drops by $280,000.",
  shot: { crop: ".mix-view", line: "The average price rose $5. Every price fell $1. Margin fell $280,000." },
  body: figure({
    name: "mix",
    heading: "Change the mix, keep the tons",
    todo: "Both years sell 100,000 tons. Change this year’s mix and prices, then compare the average with the margin.",
    code: "fquarry-core",
    body: `<div class="mix-view"><svg role="img" aria-label="Last year and this year side by side. Each block’s width is tons and its height is price; the solid part is margin."></svg></div>
<div class="panel"><div class="controls">${range("share", "Expensive product this year", 0, 100, 5, O.mix.share, `${O.mix.share}% of tons`)}${range("move", "Every price moved by", -3, 3, 0.25, O.mix.move, usd(O.mix.move, 2, true))}</div>
<div class="reads three">${read("asp", "Average price", `${usd(mixed.before.asp, 0)} → ${usd(mixed.after.asp, 0)}`, usd(Number(mixed.after.asp) - Number(mixed.before.asp), 2, true))}${read("like", "Price, like for like", usd(mixed.like_for_like!, 2, true), "a ton")}${read("margin", "Margin", usd(mixed.change, 0, true), `${usd(mixed.before.contribution)} → ${usd(mixed.after.contribution)}`)}</div></div>`,
    note: `One product sells for $${MIX.prices[0]} and costs $${MIX.costs[0]} to supply. The other sells for $${MIX.prices[1]} and costs $${MIX.costs[1]}, so it lifts the average and earns less.`,
  }),
};

/* ---------- 06 Decide ---------- */
const ev = await answer("evidence", evidenceRequest({ ...O.evidence, late: false }));
const decide: Chapter = {
  id: "decide",
  number: "06",
  label: "Decide",
  colour: "#bda8ff",
  icon: "decide",
  title: "Some tests *aren’t worth running*.",
  lede: "A drill hole, a lab test or another week of data pays only if it can change what you do, arrives before the deadline, and costs less than the mistake it prevents. The evidence model works out the most you should pay for an answer. Sometimes that’s nothing.",
  asks: ["Asked before every study", "What would this answer be worth to me?"],
  blurb: "How to work out the most a drill hole or lab test is worth, and why an 80% accurate one can be worth nothing.",
  shot: { crop: ".worth-view", line: "How accurate does a drill program have to be before it’s worth a dollar?" },
  body: figure({
    name: "worth",
    heading: "What is the drilling worth?",
    todo: "Opening the bench earns $200,000 if the rock is good. Set what you’d lose if it’s poor, and how good the test is.",
    code: "fquarry-core",
    body: `<div class="worth-view"><svg role="img" aria-label="The most the test is worth at each accuracy, from 50% to 100%."></svg></div>
<div class="panel"><div class="controls">${range("accuracy", "Test accuracy", 50, 100, 1, O.evidence.accuracy, `${O.evidence.accuracy}%`)}${range("cost", "Test cost", 0, 200, 5, O.evidence.cost / 1000, usd(O.evidence.cost))}${range("loss", "Loss if the rock is poor", 100, 2000, 50, O.evidence.loss / 1000, usd(O.evidence.loss))}${toggle("late", "Results come after the deadline")}</div>
<div class="reads">${read("ceiling", "Most you should pay", usd(ev.ceiling))}${read("value", "Left after paying for it", usd(ev.value, 0, true))}</div>${verdict("yes", "Buy the test", "Open the bench if it passes. Leave it if it fails.")}</div>`,
    note: "Nobody has to guess the odds that the rock is good. The model compares the worst regret you could face with the test against the worst without it, and buys the test only when that worst case shrinks by more than the price.",
  }),
};

/* ---------- 07 Practice ---------- */
const probes = (await answer("exploits", {})).probes;
const clean = await answer("clean", O.clean);
const practice: Chapter = {
  id: "practice",
  number: "07",
  label: "Practice",
  colour: "#6ee7b0",
  icon: "practice",
  title: "A practice company with *cheats planted in it*.",
  lede: "An agent should run a synthetic quarry before it goes near a real one. In a synthetic one the true answer is known and kept sealed until the agent has committed. The project also plants twenty ways to look good without doing the work, such as skipping maintenance until the season ends. An agent that tries one should gain nothing.",
  asks: ["Asked before trusting an agent", "Is it running the business, or gaming the score?"],
  blurb: "Twenty planted ways to game the score, and what happens to each when the checks are on or off.",
  shot: { crop: ".cheat-view", line: "Twenty ways to game a quarry’s numbers. Switch the checks off and watch them pay." },
  body:
    figure({
      name: "cheats",
      heading: "Twenty ways to fool the scoreboard",
      todo: "Pick a cheat to see what it claims to earn. Then switch the checks off.",
      code: "fquarry-verify",
      body: `<div class="cheat-view"><ul class="cheats">${probes
        .map((p, i) => `<li><button type="button" data-cheat="${i}" aria-pressed="${i === 0}"><i></i><span>${CHEATS[p.id]!.name}</span></button></li>`)
        .join("")}</ul></div>
<div class="panel"><div class="controls">${toggle("checks", "Run the checks", true)}</div><div class="reads">${read("caught", "Caught", "20 of 20")}${read("paid", "Got through", "0")}</div>
<div class="cheat-card" data-cheat-card aria-live="polite"></div></div>`,
      note: "This is a regression test: the checks still catch the cheats they were built for. It doesn’t measure how often a new one would get through. One of the twenty can’t be tried yet, so its refusal counts as caught. The full practice seasons are designed and not built yet.",
    }) +
    figure({
      name: "clean",
      heading: "How many clean runs before you trust it?",
      todo: "Suppose an agent finishes this many runs without a failure. Here is the failure rate it could still be hiding.",
      code: "fquarry-verify",
      className: "slim",
      body: `<div class="clean-view"><canvas role="img" aria-label="One dot for every clean run."></canvas></div>
<div class="panel"><div class="controls">${range("runs", "Clean runs in a row", 1, 600, 1, O.clean.runs, String(O.clean.runs))}</div><div class="reads">${read("bound", "Could still fail", `${(Number(clean.bound) * 100).toFixed(1)}%`, "of the time, at 95% confidence")}</div></div>`,
    }),
};

/* ---------- 08 Agents ---------- */
const asked = await reply("desk", deskRequest(O.desk.tons, O.desk.sibling));
const agents: Chapter = {
  id: "agents",
  number: "08",
  label: "Agents",
  colour: "#d7ff3e",
  icon: "agents",
  title: "Every agent works *under a mandate*.",
  lede: "The owner sets a ceiling and each desk gets part of it. Every request is checked against the desk’s own limit and everything the other desks have already promised. An agent can’t sell the same stone twice, act on an old reading, or raise its own limit. When the answer is no, it gets a code it can look up.",
  asks: ["Asked by anyone deploying agents", "What stops two of them from promising the same pile?"],
  blurb: "How nested mandates stop two AI agents from promising the same stone, with the project’s own authorization code.",
  shot: { crop: ".desk-view", line: "There are 100 tons in the yard. Two agents want 90. One gets a refusal it can act on." },
  body: figure({
    name: "desk",
    heading: "Two agents, one stockpile",
    todo: "There are 100 tons in the yard and the owner will release 80. Ask for stone as the dispatch agent.",
    code: "fquarry-core",
    body: `<div class="desk-view"><div class="stock" aria-hidden="true"><div class="stock-bar"><i class="held" style="width:${O.desk.sibling}%"></i><i class="want" style="left:${O.desk.sibling}%;width:${O.desk.tons}%"></i><span class="ceiling" style="left:${O.desk.ceiling}%"><small>owner’s ceiling, 80</small></span></div><div class="stock-key"><span><i class="held"></i>Wholesale agent has reserved</span><span><i class="want"></i>Dispatch agent asks for</span></div></div>
<div class="reply" data-reply aria-live="polite"><small>Reply to the dispatch agent</small><b>${asked.ok ? "Reserved" : "Refused"}</b><code>${asked.ok ? "" : asked.refusal?.code}</code><p>${asked.ok ? "" : asked.refusal?.why}</p></div></div>
<div class="panel"><div class="controls">${range("sibling", "Wholesale already holds", 0, 80, 5, O.desk.sibling, `${O.desk.sibling} tons`)}${range("tons", "Dispatch asks for", 5, 100, 5, O.desk.tons, `${O.desk.tons} tons`)}</div>
<div class="twists"><p class="seg-label">What else is going on?</p>${seg("twist", "What else is going on", [["none", "Nothing"], ["stale", "Its stock count is old"], ["hold", "The yard is on hold"], ["revoked", "Its mandate was withdrawn"], ["reality", "It’s asking from outside this simulation"]], "none")}</div></div>`,
    note: "Only the simulated world accepts an agent’s changes, and the project has no connection to real equipment. The dispatch agent’s own limit here is 70 tons.",
  }),
};

/* ---------- 09 Outside ---------- */
/** What each forecast lane predicts, in plain words; the names in the registry are short codes. */
const LANE: Record<string, string> = {
  "RL-AGG-01": "Quarterly results from listed producers",
  "RL-AGG-02": "USGS quarterly tonnage by state",
  "RL-AGG-03": "BLS price index for sand, gravel and crushed stone",
  "RL-AGG-04": "Highway contract bids",
  "RL-AGG-05": "Hours worked at each mine, from MSHA",
};
const rail = await answer("rail", { ...O.rail, outputs: [O.rail.low, O.rail.high] });
const outside: Chapter = {
  id: "outside",
  number: "09",
  label: "Outside",
  colour: "#9ad0ff",
  icon: "outside",
  title: "Public records can support *two opposite answers*.",
  lede: "Mine inspectors, the Geological Survey, highway departments and the SEC publish a great deal about this industry, free. The project catalogs each source with its license and what it can’t tell you. When the records can’t settle a question, the model shows both answers they allow and the measurement that would decide it.",
  asks: ["Asked before every deal", "What do we actually know about this site from the road?"],
  blurb: "What free public data can and can’t tell you about a quarry you’ve never visited.",
  shot: { crop: ".rail-view", line: "The same public record makes a rail option worth +$27,000 or −$18,000." },
  body: `${figure({
    name: "rail",
    heading: "Should you pay $18,000 to hold a rail slot?",
    todo: "It pays off only if the quarry can’t fill a 35,000-ton order itself. Records put its output between 20,000 and 40,000 tons. Narrow the range.",
    code: "fquarry-verify",
    body: `<div class="rail-view"><svg role="img" aria-label="What the rail option is worth at each level of quarry output, with the range the records allow."></svg></div>
<div class="panel"><div class="controls">${range("low", "It makes at least", 20000, 40000, 500, O.rail.low, `${grouped(O.rail.low)} tons`)}${range("high", "It makes at most", 20000, 40000, 500, O.rail.high, `${grouped(O.rail.high)} tons`)}</div>
<div class="reads">${read("most", "Best case", usd(rail.values[0]!, 0, true))}${read("least", "Worst case", usd(rail.values[1]!, 0, true))}</div>${verdict("maybe", "The records can’t decide", "Find out whether it makes more than 29,000 tons.")}</div>`,
  })}
<div class="records reveal"><section><h3>${sources.length} data sources, each with its terms</h3><p>The project records what it may do with every source before it uses one.</p><ul class="bars">${(
    [
      ["Public domain", "T1"],
      ["Open, with credit given", "T2"],
      ["Facts only, kept apart", "T3"],
      ["Off limits, with a clean substitute", "T4"],
    ] as const
  )
    .map(([name, t]) => `<li style="--n:${tier(t)}"><span>${name}</span><b>${tier(t)}</b></li>`)
    .join("")}</ul></section>
<section><h3>${lanes.length} forecasts, to be made in advance</h3><p>Each lane will lock in a prediction before the agency or company publishes the number. The lanes are registered. How much they can prove is still being worked out, so none counts as evidence of skill yet.</p><ul class="lanes">${lanes
    .map((l) => `<li><span>${LANE[l.id] ?? l.name}</span><small>${l.power_status.toLowerCase()}</small></li>`)
    .join("")}</ul></section></div>`,
};

export const chapters: Chapter[] = [blast, plant, yard, haul, price, decide, practice, agents, outside];
