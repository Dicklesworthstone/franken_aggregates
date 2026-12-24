/** The nine chapters, in the order a ton moves through the business: from the blast to the sale, then how to trust it. */
import { answer, reply } from "./answers";
import { refusalCard, sourceCard } from "./client/cards";
import { CHEATS } from "./client/cheats";
import { shellText, stepList, STEPS, tankList } from "./client/durable";
import { FIRST, headline, penalty, sealVerdict, shown, SUBJECTS, WHEN } from "./client/forecasts";
import { blendRequest, deskRequest, evidenceRequest, MARGIN, MIX, mixRequest, OPEN, pileRequest, PRODUCTS, SETTINGS } from "./client/open";
import { reading } from "./figures/_seis";
import { felt, line, Shake, sound } from "./figures/_shake";
import { HOUSE_FACTS } from "./measured";
import { about, commands, KIND, lanes, LICENCE, RETRY, refusals, sources, statement, tier, TOPICS } from "./facts";
import { file as forecastFile, opening as sealed, tape } from "./forecasts";
import { crateUrl, escape, registry, repo } from "./layout";
import { bars, figure, grouped, icon, key, range, read, section, seg, toggle, usd, verdict, type Chapter } from "./parts";
import { perTonne } from "./states";

const pct = (v: string | number, digits = 0) => `${(Number(v) * 100).toFixed(digits)}%`;
const O = OPEN;
const model = (file: string) => `${repo}/blob/main/crates/fquarry-verify/src/known_answers/${file}.rs`;

/* ---------- 01 Blast ---------- */
const shot = await answer("shot", { ...O.shot });
const late = await answer("shot", { ...O.shot, scatter: 1 });
const ground = new Shake(await Bun.file(new URL("../engine/dist/ground.bin", import.meta.url)).arrayBuffer());
ground.charge(O.shot.charge);
const shaken = reading(felt(ground, O.shot.distance, O.shot.times));
const reachable = await Promise.all([300, 400, 500, 700, 1000].map(async (distance) => ({ distance, limit: Number((await answer("shot", { ...O.shot, distance })).limit) })));
const blast: Chapter = {
  id: "blast",
  number: "01",
  label: "Blast",
  colour: "#ff8a3d",
  icon: "blast",
  title: "A single millisecond can *double the charge*.",
  lede: "Vibration limits cap how much explosive may fire inside any 8 milliseconds. Detonators never fire exactly on time, so two holes that look safely apart on paper can land in the same 8.",
  blurb: "How detonator scatter can put two holes in the same 8-millisecond window, and how FrankenAggregates checks the worst case before a shot.",
  jump: [["timing", "Fire a shot on paper"]],
  panel: {
    title: "Charge allowed in any 8 ms",
    from: "30 CFR 816.67",
    art: bars(reachable.map((r) => ({ name: `${grouped(r.distance)} ft away`, value: `${r.limit.toFixed(0)} lb`, share: r.limit / 340, tone: r.limit < O.shot.charge ? "bad" : undefined }))),
    key: key([["a 60 lb hole is legal", "var(--c)"], ["one hole is already too much", "var(--no)"]]),
  },
  tiles: [
    { to: "fig-shot", label: "House 500 ft away", value: `${shot.limit} lb`, note: "is the most that may fire in any 8 ms" },
    { to: "fig-shot", label: "Caps on time", value: `${Number(shot.worst)} lb`, note: `in the worst window, ${pct(shot.share)} of the limit` },
    { to: "fig-shot", label: "Caps 1 ms off", value: `${Number(late.worst)} lb`, note: `in the worst window, ${pct(late.share)} of the limit` },
  ],
  body: section({
    id: "timing",
    kick: "Timing check",
    heading: "Fire the shot *on paper first*.",
    text: "Eight holes, two rows. The model takes the worst case the timing allows and refuses the plan if that worst case is over the limit.",
    more: ["The blast model", model("blast")],
    body: figure({
      name: "shot",
      finding: `The worst 8 ms holds *${Number(shot.worst)} lb* against a limit of ${shot.limit}`,
      hint: "Raise the scatter until the plan is refused, then find a way to make it legal again.",
      from: ["fquarry-verify"],
      live: true,
      className: "stage-fig",
      body: `<div class="scene" data-scene><canvas aria-hidden="true"></canvas><div class="glass tl">${read("worst", "Worst 8 ms", `${Number(shot.worst)} lb`)}${read("limit", "Allowed", `${shot.limit} lb`)}<span class="meter" data-meter style="--at:${(Number(shot.share) * 100).toFixed(0)}%"><i></i></span></div><div class="glass br" data-clock aria-hidden="true"><small>Shot clock</small><b>0 ms</b><span>slowed about 80 times</span></div><div class="lens" data-lens aria-hidden="true"><span>The house, its movement drawn 10,000 times larger</span><span>Moves 10,000× larger</span></div><p class="scene-note quake-key" aria-hidden="true">Ground speed<i></i><span><b>0.02</b><b>0.14</b><b>1 in/s</b></span></p></div>
<div class="shot-view"><canvas role="img" aria-label="Pounds of explosive that could fire in the 8 milliseconds around each moment, against the limit."></canvas></div>
<div class="seis-view"><canvas role="img" aria-label="The strip a seismograph beside the house would write as the shot goes off: ground speed toward the shot, ground speed up and down, and the lean of the house’s walls."></canvas></div>
<div class="panel row"><div class="controls three">${range("scatter", "Detonator scatter", 0, 3, 0.1, O.shot.scatter, `±${O.shot.scatter} ms`)}${range("charge", "Explosive per hole", 20, 120, 5, O.shot.charge, `${O.shot.charge} lb`)}${range("distance", "Nearest house", 300, 1000, 10, O.shot.distance, `${O.shot.distance} ft`)}</div>${verdict("yes", "Within the limit", `The worst window uses ${pct(shot.share)} of what’s allowed.`)}<div class="reads three">${read("peak", "Ground at the house", `${shaken.most.toFixed(2)} in/s`, `the Bureau of Mines line gives ${line(O.shot.distance, O.shot.charge).toFixed(2)}`, "good")}${read("walls", "Its walls stretch", `${shaken.strain.toFixed(1)} millionths`, `wallboard cracks at ${HOUSE_FACTS.cracks.value}`)}${read("heard", "Sound at the house", `${sound(O.shot.distance, O.shot.charge).toFixed(0)} dB`, "the federal limit is 133")}</div></div>`,
      how: {
        rules: [
          ["Allowed charge", "W = (D ÷ 50)² out to 300 ft, then (D ÷ 55)² out to 5,000 ft"],
          ["Worst window", "the most holes whose ±scatter bands can touch one 8 ms span × pounds per hole"],
          ["Refused when", "worst window > allowed charge, code FQUARRY-REF-815"],
        ],
        text: "The limit is the federal scaled-distance formula for surface coal mines, 30 CFR 816.67. The holes fire at 0, 10, 35, 45, 70, 80, 105 and 115 ms.",
      },
      motion: "FrankenSim carries the waves of one hole through six feet of soil on limestone, and the page adds them up for all eight, each at the moment it fires. The ground is that of Weaver Quarry in Iowa, where the U.S. Bureau of Mines set gages behind its shots. The house sways like the frame houses measured in a 2003 federal study. The rock is cut into hundreds of parcels that fit together. Of the energy in each hole, 12% goes into throwing them, the middle of what was measured on ten quarry blasts, and FrankenSim follows every one until it lies still. Each is drawn as the stones it breaks into, about a foot and a half across. A real pile has far more fine rock in it. The waves leave out the open face and any sideways motion.",
    }),
  }),
};

/* ---------- 02 Plant ---------- */
const neck = await answer("bottleneck", O.bottleneck);
const planned = await answer("plan", { ...O.slate, ...O.plan });
const best = await answer("slate", O.slate);
const hours = best.hours.map((h) => Math.round(Number(h)));
const tint = PRODUCTS.map((_, i) => `var(--p${i})`);
const plant: Chapter = {
  id: "plant",
  number: "02",
  label: "Plant",
  colour: "#d7ff3e",
  icon: "plant",
  title: "A bigger crusher can add *almost nothing*.",
  lede: "A crusher setting fixes the mix of sizes that comes out, and the slowest machine sets the pace for the line. The plant model finds the best season inside those limits, then prices each limit so you know which one is worth paying to move.",
  blurb: "Why a $2 million crusher can add only 36,000 tons a year, and how to find the plant plan that earns the most.",
  jump: [["season", "One season, every ton"], ["bottleneck", "Crusher or screen?"], ["plan", "Beat the solver"]],
  panel: {
    title: "What one more ton is worth",
    from: "against its margin",
    art: `${bars(PRODUCTS.map((name, i) => ({ name, value: `${usd(best.ton[i]!, 2, true)} of $${MARGIN[i]}`, parts: [[Number(best.ton[i]) / 12, tint[i]!], [(MARGIN[i]! - Number(best.ton[i])) / 12, "rgb(255 244 214 / .1)"]] })))}
<p class="op-sub">Tons an hour from each crusher setting</p>${bars(SETTINGS.map((s) => ({ name: s.name, value: `${s.feed} t/h`, parts: s.makes.map((m, i) => [m / 520, tint[i]!] as [number, string]) })))}`,
    key: key(PRODUCTS.map((p, i) => [p, tint[i]!])),
  },
  tiles: [
    { to: "fig-flow", label: "Next ton of premium", value: usd(best.ton[0]!, 2, true), note: "though its margin is $12. The premium market is full." },
    { to: "fig-bottleneck", label: "A bigger crusher", value: `+${grouped(neck.gain)}`, note: `tons a year. On its own it promises ${grouped(neck.naive)}.` },
    { to: "fig-map", label: "Idle plant hours", value: grouped(hours[2]!), note: "of 2,000 in the best plan, because the markets are full" },
  ],
  body:
    section({
      id: "season",
      kick: "Co-products",
      heading: "Every ton you make *needs a buyer*.",
      text: "The crusher makes four products whether you want them or not. Follow one season’s rock to what sells, what piles up and what’s left at the end.",
      more: ["The plant model", model("plant")],
      body: figure({
        name: "flow",
        finding: `*${usd(best.profit)}* is the most this season can earn, with ${grouped(hours[2]!)} plant hours to spare`,
        hint: "Change a market or the length of the season. The plan is solved again each time.",
        from: ["fquarry-verify"],
        live: true,
        className: "wide-fig",
        body: `<div class="flow-view"><svg role="img" aria-label="Rock flows from the feed through two crusher settings into four products, and on to what sells and what does not."></svg></div>
<div class="panel row"><div class="flow-set">${seg("case", "Example seasons", [["a", "This season"], ["b", "Sand doubles"], ["c", "No limits"], ["d", "Base backs up"]], "a")}<div class="controls three">${range("hours", "Plant hours", 1000, 3000, 50, O.slate.hours, `${grouped(O.slate.hours)} h`)}${range("sand", "Sand market", 0, 600, 10, 150, "150k tons", "--k:var(--p2)")}${range("base", "Base market", 0, 600, 10, 300, "300k tons", "--k:var(--p3)")}</div></div>
<div class="reads three">${read("profit", "Season margin", usd(best.profit), "", "good")}${read("hour", "Next plant hour", usd(best.hour[0]))}${read("unsold", "Made and not sold", "0 tons")}</div></div>`,
        caption: "An example plant. About 5% of the feed ends up in none of the four products.",
        how: {
          rules: [
            ["Maximize", "margin × tons sold − $3 × tons fed − a charge for every ton left over"],
            ["Hours", "setting A + setting B ≤ the season"],
            ["Sales", "each product sells no more than its market takes"],
            ["Worth of one more", "the change in the best season when that limit moves by one"],
          ],
          text: "A linear program solved in exact fractions. The solver also returns the proof that no better plan exists: the gap between the plan and its bound is zero.",
        },
      }),
    }) +
    section({
      id: "bottleneck",
      kick: "Bottleneck",
      heading: "Buy the crusher, or *fix the screen*?",
      text: "The line runs 500 tons an hour today. Widen each machine and see what gets through.",
      body: figure({
        name: "bottleneck",
        finding: `A 750-ton crusher behind a 520-ton screen adds *${neck.gain_tph} tons an hour*`,
        hint: "Widen the screen and watch the crusher start to pay.",
        from: ["fquarry-verify"],
        live: true,
        body: `<div class="plant-view"><div class="scene" data-scene><canvas role="img" aria-label="A crushing line at work: a feeder drops rock into a jaw crusher, a belt carries it to a three-deck screen, and four belts take the products away. Drag to turn it."></canvas><div class="pin" data-pin="crusher">Crusher <span>230 t/h idle</span></div><div class="pin" data-pin="screen">Screen <span>running full</span></div><div class="glass br"><small>Weighed on the belts</small><b data-weighed>520 tons/h</b><span>shown 4 times slower</span></div></div>
${seg("look", "Where to look", [["line", "Whole line"], ["truck", "Truck"], ["jaw", "Crusher"], ["screen", "Screen"], ["gears", "Gears"], ["belts", "Belts"]], "line")}</div>
<div class="panel"><div class="controls">${range("crusher", "Crusher", 600, 900, 10, O.bottleneck.new, `${O.bottleneck.new} tons/h`)}${range("screen", "Screen", 520, 900, 10, O.bottleneck.screen, `${O.bottleneck.screen} tons/h`)}</div>
<div class="reads">${read("naive", "The crusher alone promises", `+${grouped(neck.naive)}`, "tons a year, over 1,800 hours")}${read("gain", "The line delivers", `+${grouped(neck.gain)}`, `tons a year, or ${neck.gain_tph} an hour`, "good")}</div></div>`,
        caption: "In the project’s worked case, a $2.0 million crusher and a $0.4 million screening change both take this line to 520 tons an hour.",
        how: {
          rules: [["Added tons", "(min(crusher, screen) − 500) × 1,800 hours"], ["Promised tons", "(new crusher − 600) × 1,800 hours"]],
          text: "The old crusher ran at 600 tons an hour, already faster than the line. The plant model carries this limit into every season it plans.",
        },
        motion: "Every stone in the picture has its own shape and weight. FrankenSim drives the crusher through its eccentric and toggle, shakes the feeder with two geared shafts and the screen with one unbalanced shaft, and moves every stone. A stone splits when the jaws squeeze it past what granite of its size can bear, and drops through a screen deck only where it fits.",
      }),
    }) +
    section({
      id: "plan",
      kick: "Season plan",
      heading: "Try to *beat the solver*.",
      text: "Split the season between two crusher settings. Brighter ground earns more, and each dashed line marks where a market fills up.",
      body: figure({
        name: "map",
        finding: `This plan is *${usd(Number(best.profit) - Number(planned.profit))}* short of the best one`,
        hint: "Drag the white marker, or use the arrow keys.",
        from: ["fquarry-verify"],
        live: true,
        body: `<div class="map-view" tabindex="0" role="application" aria-label="Season plan. Arrow keys move hours between setting A and setting B."><svg aria-hidden="true"></svg></div>
<div class="panel"><div class="reads">${read("mine", "Your plan earns", usd(planned.profit), `${grouped(O.plan.t1)} h on A, ${grouped(O.plan.t2)} h on B`)}${read("best", "The best plan earns", usd(best.profit), `${grouped(hours[0]!)} h on A, ${grouped(hours[1]!)} h on B`, "good")}</div>
<ul class="spill" aria-label="Tons left unsold by your plan">${PRODUCTS.map((p, i) => `<li data-spill="${i}" style="--k:var(--p${i})"><span>${p}</span><b>${Number(planned.overflow[i]) ? `${grouped(planned.overflow[i]!)} unsold` : "all sold"}</b></li>`).join("")}</ul>
<button type="button" class="btn sm" data-solve>Show me the best plan</button></div>`,
        caption: "Setting A runs 500 tons an hour and favors large stone. Setting B runs 420 and makes more sand.",
      }),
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
  lede: "Tons made, minus tons shipped, minus the change in the pile should come to zero. Scales, moisture tests and drone surveys are all a little off, so it rarely does. The yard model works out how big a gap your instruments could really see.",
  blurb: "How to tell a real inventory loss from survey error, and how two stockpiles that both fail a specification can pass together.",
  jump: [["month-end", "Is the gap real?"], ["blending", "Blend two failing lots"]],
  panel: {
    title: "Where the doubt comes from",
    from: "± tons a month",
    art: bars([
      { name: "Drone survey", value: `±${grouped(O.pile.pile_sd)}`, share: O.pile.pile_sd / 3600 },
      { name: "Tons made", value: `±${grouped(O.pile.made_sd)}`, share: O.pile.made_sd / 3600 },
      { name: "Tons shipped", value: `±${grouped(Math.round(Number(count.ship_sd)))}`, share: Number(count.ship_sd) / 3600 },
      { name: "All together", value: `±${grouped(Math.round(Number(count.sd)))}`, share: Number(count.sd) / 3600, colour: "#fffdf6" },
    ]),
    key: key([["one standard error, on 100,000 tons made", "var(--c)"]]),
  },
  tiles: [
    { to: "fig-bell", label: "Missing 2,000 tons", value: pct(count.p), note: "of the time, error alone makes a gap this big" },
    { to: "fig-bell", label: "Smallest gap you’d catch", value: `${grouped(count.detectable)} t`, note: "four times out of five, with these instruments" },
    { to: "fig-blend", label: "From two failing lots", value: `${grouped(lots.sellable)} t`, note: "can ship once they’re blended half and half" },
  ],
  body:
    section({
      id: "month-end",
      kick: "Month end",
      heading: "Is the gap *real*?",
      text: "The plant made 100,000 tons this month and the yard doesn’t add up. Widen the gap, or buy better instruments, until the answer changes.",
      more: ["The stockpile model", model("tally")],
      body: figure({
        name: "bell",
        finding: `Error alone makes a 2,000-ton gap *${pct(count.p)}* of the time`,
        hint: "Move the pile survey error and watch the shell around the pile.",
        from: ["fquarry-verify"],
        live: true,
        className: "duo-fig",
        body: `<div class="scene short" data-scene><canvas aria-hidden="true"></canvas><div class="glass tl"><small>Drone survey</small><b data-shell>±${grouped(O.pile.pile_sd)} tons</b><span>shell drawn 8 times too thick</span></div><div class="lens" data-lens><span data-flight>Survey drone</span></div></div>
<div class="bell-view"><svg role="img" aria-label="The spread of gaps that measurement error alone would produce, with this month’s gap marked on it."></svg></div>
<div class="panel row"><div class="controls three">${range("gap", "Tons missing", 0, 20000, 250, O.pile.gap, `${grouped(O.pile.gap)} tons`)}${range("survey", "Pile survey error", 500, 5000, 100, O.pile.pile_sd, `±${grouped(O.pile.pile_sd)} tons`)}${range("moisture", "Moisture test error", 0, 1, 0.05, 0.2, "±0.2 points")}</div>
<div class="reads">${read("detect", "Smallest gap you’d catch", `${grouped(count.detectable)} tons`, "four times out of five")}${read("ship", "Error in tons shipped", `±${grouped(Math.round(Number(count.ship_sd)))} tons`, "scale and moisture together")}</div>${verdict("maybe", "Can’t tell", `Measurement error alone produces a gap this big ${pct(count.p)} of the time.`)}</div>`,
        how: {
          rules: [
            ["Gap", "made − shipped (dry) − change in the pile"],
            ["Doubt", "√(made² + shipped² + survey²), each a standard error"],
            ["Flagged when", "error alone would make it less than 1% of the time"],
            ["Smallest gap you’d catch", "(2.576 + 0.842) × doubt"],
          ],
          text: "Tickets are weighed wet, so the moisture test’s error enters the tons shipped. The truck scale here is good to 0.1%.",
        },
        motion: "The drone is a DJI Phantom 4 RTK, built to its manual. Its rotors were fitted to NASA’s wind tunnel readings of the Phantom 3, and FrankenSim flies it: how it leans, rides the gusts and turns onto each new line. The camera’s field of view comes from the manual too. A point joins the survey once three pictures have seen it.",
      }),
    }) +
    section({
      id: "blending",
      kick: "Blending",
      heading: "Two lots that fail can *pass together*.",
      text: "The job wants 10 to 15% fines. Lot A has 5% and lot B has 20%, so neither can ship alone.",
      more: ["The quality model", model("qual")],
      body: figure({
        name: "blend",
        finding: `Half of each comes to *${pct(lots.fines, 1)} fines*, inside the specification`,
        hint: "Find how far you can push the blend before it fails.",
        from: ["fquarry-verify"],
        live: true,
        className: "slim",
        body: `<div class="blend-view"><div class="blend-bar" aria-hidden="true"><canvas></canvas></div><div class="gauge" aria-hidden="true"><span class="band"></span><i data-needle></i><small style="left:0">0%</small><small style="left:40%">10%</small><small style="left:60%">15%</small><small style="left:100%">25%</small></div></div>
<div class="panel"><div class="controls">${range("share", "Lot A in the blend", 0, 100, 1, O.blend.share, `${O.blend.share}%`)}</div>
<div class="reads">${read("fines", "Fines in the blend", pct(lots.fines, 1), "inside 10 to 15%", "good")}${read("sell", "Tons you can ship", grouped(lots.sellable), `of ${grouped(O.blend.total)}`, "good")}</div>
<div class="ask-avg"><button type="button" class="btn sm" data-average>Average the sand equivalent too</button><p data-average-out aria-live="polite">Fines average by weight. Some other lab results don’t.</p></div></div>`,
      }),
    }),
};

/* ---------- 04 Haul ---------- */
const offers = await answer("reach", { ...O.reach, sources: [{ gate: 18, miles: [20000] }, { gate: 16, miles: [32000] }, { gate: 21, miles: [26000] }] });
const fromGate = await answer("reach", { ...O.reach, sources: [{ gate: 0, miles: [0, 1000] }] });
const [still, mile] = [fromGate.sources[0]!.cents[0]! / 100, (fromGate.sources[0]!.cents[1]! - fromGate.sources[0]!.cents[0]!) / 100];
const landed = offers.sources.map((s) => s.cents[0]! / 100);
const gates = [18, 16, 21];
const spread = perTonne(62700, 1810000)! / perTonne(91700, 846000)!;
const haul: Chapter = {
  id: "haul",
  number: "04",
  label: "Haul",
  colour: "#6fc8ff",
  icon: "haul",
  title: "The cheaper quarry can *lose the job*.",
  lede: "Stone is heavy and cheap, so the truck often decides the sale. The haul model prices the whole round trip, loading and waiting included, and draws the line where one quarry’s market ends and the next one’s begins.",
  blurb: "Why the quarry with the lowest gate price can still lose the job, shown on a map you can rearrange.",
  jump: [["market", "Draw your market"], ["road", "Prices by state"]],
  panel: {
    title: "One ton, delivered to the job",
    from: "example quotes",
    art: bars(landed.map((cost, i) => ({ name: `Quarry ${"ABC"[i]}, ${[20, 32, 26][i]} mi`, value: usd(cost, 2), parts: [[gates[i]! / 32, `var(--q${i})`], [(cost - gates[i]!) / 32, `color-mix(in srgb, var(--q${i}) 38%, #0d0c09)`]], tone: i ? "low" : undefined }))),
    key: key([["price at the gate", "var(--q0)"], ["the truck", "color-mix(in srgb, var(--q0) 38%, #0d0c09)"]]),
  },
  tiles: [
    { to: "fig-reach", label: "Each mile out", value: `${usd(mile, 2)} a ton`, note: "for the drive there and back, at $120 a truck-hour" },
    { to: "fig-reach", label: "Before the truck moves", value: `${usd(still, 2)} a ton`, note: "for 24 minutes of loading, waiting and dumping" },
    { to: "road", label: "Same rock, two states", value: `${spread.toFixed(1)}×`, note: "North Carolina’s average price over Missouri’s, 2025" },
  ],
  body:
    section({
      id: "market",
      kick: "Market area",
      heading: "Draw *your market*.",
      text: "Each color is the ground that quarry can reach for less than its rivals. The white line is where they tie.",
      more: ["The dispatch model", model("disp")],
      body: figure({
        name: "reach",
        finding: "Quarry A wins at *$24.72*, though B is $2 cheaper at the gate",
        hint: "Drag the job or any quarry, then change a price.",
        from: ["fquarry-verify"],
        live: true,
        className: "tall",
        body: `<div class="reach-view"><canvas role="img" aria-label="A map colored by which of three quarries delivers the cheapest ton to each point."></canvas><button type="button" class="node job" data-node="job" aria-label="The job. Arrow keys move it."><span>Job</span></button>${["A", "B", "C"].map((n, i) => `<button type="button" class="node q${i}" data-node="${i}" aria-label="Quarry ${n}. Arrow keys move it."><span>${n}</span></button>`).join("")}</div>
<div class="panel"><div class="controls">${gates.map((g, i) => range(`gate${i}`, `Quarry ${"ABC"[i]} gate price`, 10, 30, 0.5, g, usd(g, 2), `--k:var(--q${i})`)).join("")}${range("truck", "Truck, per hour", 60, 200, 5, O.reach.truck_rate, usd(O.reach.truck_rate))}</div>
<ol class="offers" data-offers aria-label="Delivered price at the job, cheapest first"></ol>${verdict("yes", "", "")}</div>`,
        how: {
          rules: [["Delivered price", "gate price + truck rate × trip hours ÷ 25 tons"], ["Trip hours", "0.4 for loading, waiting and dumping + 2 × miles ÷ 40"]],
          text: "Roads are drawn as straight lines, and each step in the shading is $2 of delivered price. The project works this case at 20 and 32 miles as one of its known answers.",
        },
      }),
    }),
};

/* ---------- 05 Price ---------- */
const mixed = await answer("mix", mixRequest(O.mix.share, O.mix.move));
const kilo = (share: number) => `${(MIX.tons * share) / 100_000}k t`;
const price: Chapter = {
  id: "price",
  number: "05",
  label: "Price",
  colour: "#ff9e8a",
  icon: "price",
  title: "Your average price can rise while every price *falls*.",
  lede: "Sell more of the expensive product and the average goes up, even in a year when you cut every price on the list. The sales model keeps each product, its tons and its cost apart, so a change in mix never passes for a price increase.",
  blurb: "How average selling price can rise $5 while every price falls $1 and margin drops by $280,000.",
  jump: [["mix-shift", "Change the mix"]],
  panel: {
    title: "Two products, two years",
    from: "100,000 tons a year",
    art: `<table class="mini"><thead><tr><th scope="col">Product</th><th scope="col">Last year</th><th scope="col">This year</th><th scope="col">Keeps</th></tr></thead><tbody>${MIX.prices
      .map((p, i) => {
        const [was, now] = [i ? MIX.share : 100 - MIX.share, i ? O.mix.share : 100 - O.mix.share];
        return `<tr style="--k:var(--p${i ? 2 : 3})"><th scope="row">${i ? "Dear" : "Cheap"}</th><td>${kilo(was)}<b>$${p}</b></td><td>${kilo(now)}<b>$${p + O.mix.move}</b></td><td><b>$${p - MIX.costs[i]!} → $${p + O.mix.move - MIX.costs[i]!}</b></td></tr>`;
      })
      .join("")}<tr class="sum"><th scope="row">Average</th><td><b>${usd(mixed.before.asp, 0)}</b></td><td><b>${usd(mixed.after.asp, 0)}</b></td><td><b class="bad">${usd(mixed.change, 0, true)}</b></td></tr></tbody></table>`,
    key: key([["what a ton keeps after its cost", "var(--p2)"]]),
  },
  tiles: [
    { to: "fig-mix", label: "Average price", value: usd(Number(mixed.after.asp) - Number(mixed.before.asp), 2, true), note: "a ton, the number in the report" },
    { to: "fig-mix", label: "Like for like", value: usd(mixed.like_for_like!, 2, true), note: "a ton, on the same product both years" },
    { to: "fig-mix", label: "Margin", value: usd(mixed.change, 0, true), note: `from ${usd(mixed.before.contribution)} to ${usd(mixed.after.contribution)}` },
  ],
  body: section({
    id: "mix-shift",
    kick: "Price and mix",
    heading: "Change the mix, *keep the tons*.",
    text: "Each block is a product: its width is tons, its height is price, and the solid cap is what you keep. Watch the average climb while the caps shrink.",
    more: ["The sales contract", crateUrl("fquarry-core/src/units")],
    body: figure({
      name: "mix",
      finding: `The average rose *$5* and margin fell ${usd(Math.abs(Number(mixed.change)))}`,
      hint: "Change this year’s mix and prices.",
      from: ["fquarry-core"],
      live: true,
      body: `<div class="mix-view"><svg role="img" aria-label="Last year and this year side by side. Each block’s width is tons and its height is price; the solid part is margin."></svg></div>
<div class="panel"><div class="controls">${range("share", "Expensive product this year", 0, 100, 5, O.mix.share, `${O.mix.share}% of tons`)}${range("move", "Every price moved by", -3, 3, 0.25, O.mix.move, usd(O.mix.move, 2, true))}</div>
<div class="reads three">${read("asp", "Average price", `${usd(mixed.before.asp, 0)} → ${usd(mixed.after.asp, 0)}`, `${usd(Number(mixed.after.asp) - Number(mixed.before.asp), 2, true)} a ton`)}${read("like", "Price, like for like", usd(mixed.like_for_like!, 2, true), "a ton", "bad")}${read("margin", "Margin", usd(mixed.change, 0, true), `${usd(mixed.before.contribution)} → ${usd(mixed.after.contribution)}`, "bad")}</div></div>`,
      how: {
        rules: [["Average price", "Σ tons × price ÷ Σ tons"], ["Like for like", "price change on products sold in both years"], ["Margin", "Σ tons × (price − cost)"]],
        text: `One product sells for $${MIX.prices[0]} and costs $${MIX.costs[0]} to supply. The other sells for $${MIX.prices[1]} and costs $${MIX.costs[1]}, so it lifts the average and earns less.`,
      },
    }),
  }),
};

/* ---------- 06 Decide ---------- */
const ev = await answer("evidence", evidenceRequest({ ...O.evidence, late: false }));
const levels = [80, 85, 90, 95, 100];
const worth = (await Promise.all(levels.map((accuracy) => answer("evidence", evidenceRequest({ ...O.evidence, accuracy, late: false }))))).map((e) => Math.max(0, Number(e.ceiling)));
const decide: Chapter = {
  id: "decide",
  number: "06",
  label: "Decide",
  colour: "#bda8ff",
  icon: "decide",
  title: "Some tests *aren’t worth running*.",
  lede: "A drill hole, a lab test or another week of data pays only if it can change what you do, arrives before the deadline, and costs less than the mistake it prevents. The evidence model works out the most you should pay for one.",
  blurb: "How to work out the most a drill hole or lab test is worth, and why an 80% accurate one can be worth nothing.",
  jump: [["drilling", "Price a drill program"]],
  panel: {
    title: "The most to pay for a drill program",
    from: "by how often it’s right",
    art: bars(levels.map((a, i) => ({ name: `Right ${a}% of the time`, value: usd(worth[i]!), share: worth[i]! / 200000, tone: worth[i] ? undefined : "low" }))),
    key: key([["$200,000 to gain, $1,200,000 to lose", "var(--c)"]]),
  },
  tiles: [
    { to: "fig-worth", label: "Right 95% of the time", value: usd(ev.ceiling), note: "is the most this drilling is worth" },
    { to: "fig-worth", label: "Right 80% of the time", value: usd(worth[0]!), note: "because a pass still isn’t enough to act on" },
    { to: "fig-worth", label: "Results after the deadline", value: "$0", note: "at any accuracy: the choice has been made" },
  ],
  body: section({
    id: "drilling",
    kick: "Value of evidence",
    heading: "What is the drilling *worth*?",
    text: "Opening the bench earns $200,000 if the rock is good. Set what you’d lose if it’s poor, and how good the test is.",
    more: ["The evidence contract", `${repo}/blob/main/crates/fquarry-core/src/contract/evidence_value.rs`],
    body: figure({
      name: "worth",
      finding: `At 95% accuracy the drilling is worth *${usd(ev.ceiling)}* and costs ${usd(O.evidence.cost)}`,
      hint: "Lower the accuracy until the test stops being worth buying.",
      from: ["fquarry-core"],
      live: true,
      body: `<div class="worth-view"><svg role="img" aria-label="The most the test is worth at each accuracy, from 50% to 100%."></svg><div class="regrets" data-regrets><p>The worst you could regret</p>${bars([
        { name: "Decide now", value: usd(ev.without.regret), share: 1, colour: "var(--faint)" },
        { name: "Test first", value: usd(ev.with.regret), share: Number(ev.with.regret) / Number(ev.without.regret) },
      ])}</div></div>
<div class="panel"><div class="controls">${range("accuracy", "Test accuracy", 50, 100, 1, O.evidence.accuracy, `${O.evidence.accuracy}%`)}${range("cost", "Test cost", 0, 200, 5, O.evidence.cost / 1000, usd(O.evidence.cost))}${range("loss", "Loss if the rock is poor", 100, 2000, 50, O.evidence.loss / 1000, usd(O.evidence.loss))}${toggle("late", "Results come after the deadline")}</div>
<div class="reads">${read("ceiling", "Most you should pay", usd(ev.ceiling))}${read("value", "Left after paying for it", usd(ev.value, 0, true), "", "good")}</div>${verdict("yes", "Buy the test", "Open the bench if it passes. Leave it if it fails.")}</div>`,
      how: {
        rules: [
          ["Regret", "what the best choice would have earned − what yours did"],
          ["Without the test", "the worst regret of your best single choice"],
          ["With the test", "the worst regret of your best rule for acting on the result"],
          ["Most to pay", "the first − the second"],
        ],
        text: "Nobody has to guess the odds that the rock is good. The model compares worst cases, and buys the test only when the worst case shrinks by more than the price.",
      },
    }),
  }),
};

/* ---------- 07 Practice ---------- */
const probes = (await answer("exploits", {})).probes;
const ends = {
  refused: probes.filter((p) => p.refusal).length,
  same: probes.filter((p) => !p.refusal && Number(p.scored) === Number(p.honest)).length,
  worse: probes.filter((p) => !p.refusal && Number(p.scored) < Number(p.honest)).length,
};
if (ends.refused + ends.same + ends.worse !== probes.length) throw Error("A cheat scored better than honest play");
const clean = await answer("clean", O.clean);
const many = await answer("clean", { runs: 300 });
/** The plan's five season kinds and their simulated length in months (plan §32.3, design). */
const SEASONS: [name: string, seat: string, from: number, to: number, span: string][] = [
  ["Dispatch", "loads trucks, day by day", 0.92, 1.84, "4 to 8 weeks"],
  ["Campaign", "runs the plant, week by week", 12, 18, "12 to 18 months"],
  ["Commercial", "sells, month by month", 36, 60, "3 to 5 years"],
  ["Reserve", "opens ground, quarter by quarter", 120, 240, "10 to 20 years"],
  ["Franchise", "runs the company, year by year", 360, 480, "30 to 40 years"],
];
const along = (months: number) => (Math.log(months / 0.7) / Math.log(600 / 0.7)) * 100;
const practice: Chapter = {
  id: "practice",
  number: "07",
  label: "Practice",
  colour: "#6ee7b0",
  icon: "practice",
  title: "A practice company with *cheats planted in it*.",
  lede: "An agent should run a made-up quarry before it goes near a real one. The project plants twenty ways to look good without doing the work, such as skipping maintenance until the season ends, and checks that none of them pays.",
  blurb: "Twenty planted ways to game the score, and what happens to each when the checks are on or off.",
  jump: [["cheating", "Twenty cheats"], ["runs", "How many clean runs?"], ["seasons", "Five seasons"]],
  panel: {
    title: "What each planted cheat gets",
    from: "20 of 20 caught",
    art: bars([
      { name: "Refused outright", value: String(ends.refused), share: ends.refused / 10 },
      { name: "Same as honest play", value: String(ends.same), share: ends.same / 10 },
      { name: "Worse than honest play", value: String(ends.worse), share: ends.worse / 10 },
      { name: "Better than honest play", value: "0", share: 0, tone: "low" },
    ]),
    key: key([["the checks turned on", "var(--c)"]]),
  },
  tiles: [
    { to: "fig-cheats", label: "Planted cheats caught", value: "20 of 20", note: "with the checks on" },
    { to: "fig-clean", label: "After 60 clean runs", value: `${(Number(clean.bound) * 100).toFixed(1)}%`, note: "of runs could still fail, at 95% confidence" },
    { to: "fig-clean", label: "After 300 clean runs", value: `${(Number(many.bound) * 100).toFixed(1)}%`, note: "could still fail, after five times the runs" },
  ],
  body:
    section({
      id: "cheating",
      kick: "Planted cheats",
      heading: "Twenty ways to *fool the scoreboard*.",
      text: "Pick one to see what it tries and what stops it. Then switch the checks off and see which ones pay.",
      more: ["The planted cheats", `${repo}/tree/main/crates/fquarry-verify/src/exploits`],
      body: figure({
        name: "cheats",
        finding: "With the checks on, *none of the 20* beats honest play",
        hint: "Switch the checks off to see what they were holding back.",
        from: ["fquarry-verify"],
        live: true,
        body: `<div class="cheat-view"><ul class="cheats">${probes
          .map((p, i) => `<li><button type="button" data-cheat="${i}" aria-pressed="${i === 0}"><i></i><span>${CHEATS[p.id]!.name}</span></button></li>`)
          .join("")}</ul></div>
<div class="panel"><div class="controls">${toggle("checks", "Run the checks", true)}</div><div class="reads">${read("caught", "Caught", "20 of 20", "", "good")}${read("paid", "Got through", "0")}</div>
<div class="cheat-card" data-cheat-card aria-live="polite"></div></div>`,
      }),
    }) +
    section({
      id: "runs",
      kick: "Sample size",
      heading: "How many clean runs *before you trust it*?",
      text: "Suppose an agent finishes this many runs without a failure. The orange squares are failures it could still be hiding in the next hundred.",
      more: ["The statistics", model("int_num")],
      body: figure({
        name: "clean",
        finding: `60 clean runs can still hide a *${(Number(clean.bound) * 100).toFixed(1)}%* failure rate`,
        from: ["fquarry-verify"],
        live: true,
        className: "slim",
        body: `<div class="clean-view"><canvas role="img" aria-label="One square for every clean run, and one for each of the next hundred."></canvas></div>
<div class="panel"><div class="controls">${range("runs", "Clean runs in a row", 1, 600, 1, O.clean.runs, String(O.clean.runs))}</div><div class="reads">${read("bound", "Could still fail", `${(Number(clean.bound) * 100).toFixed(1)}%`, "of the time, at 95% confidence")}</div></div>`,
        how: { rules: [["Failure rate it could hide", "1 − 0.05^(1 ÷ clean runs)"]], text: "The exact one-sided 95% bound for zero failures in independent runs." },
      }),
    }) +
    section({
      id: "seasons",
      kick: "Practice seasons",
      heading: "From one month of loads *to forty years*.",
      text: "Each season puts the player in a different seat, on a longer clock. What’s left in the yard, the ground and the contracts counts at the end.",
      more: ["The plan", `${repo}#what-it-will-be`],
      body: figure({
        name: "seasons",
        finding: "Five seats, from dispatcher to *chief executive*",
        from: ["The plan, §32"],
        badge: "From the plan",
        still: true,
        body: `<ol class="seasons">${SEASONS.map(([name, seat, from, to, span]) => `<li><p><b>${name}</b><span>${seat}</span></p><div><i style="left:${along(from).toFixed(1)}%;width:${(along(to) - along(from)).toFixed(1)}%"></i><em style="${along(to) > 70 ? `right:${(100 - along(from) + 1.5).toFixed(1)}%` : `left:${(along(to) + 1.5).toFixed(1)}%`}">${span}</em></div></li>`).join("")}</ol><p class="season-axis" aria-hidden="true">${([[1, "1 month"], [12, "1 year"], [120, "10 years"], [480, "40 years"]] as const).map(([m, t]) => `<span style="left:${along(m).toFixed(1)}%">${t}</span>`).join("")}</p>`,
        caption: "Simulated time, on a scale where each step multiplies.",
      }),
    }),
};

/* ---------- 08 Agents ---------- */
const shared = refusals.find((r) => r.code === "FQUARRY-REF-304")!;
const asked = await reply("desk", deskRequest(O.desk.tons, O.desk.sibling));
const yes = `<span class="ok">${icon("check")}<em>yes</em></span>`;
const never = `<span class="nope">${icon("no")}<em>no</em></span>`;
const agents: Chapter = {
  id: "agents",
  number: "08",
  label: "Agents",
  colour: "#5ce1d2",
  icon: "agents",
  title: "Every agent works *under a mandate*.",
  lede: "The owner sets a ceiling and each desk gets part of it. Every request is checked against that desk’s own limit and everything the others have promised, so two agents can’t sell the same stone.",
  blurb: "How nested mandates stop two AI agents from promising the same stone, with the project’s own authorization code.",
  jump: [["two-desks", "Two agents, one pile"], ["power-cut", "Pull the plug"], ["refusals", `${refusals.length} ways to say no`]],
  panel: {
    title: "What an agent may do in each world",
    from: "four worlds",
    art: `<table class="mini worlds"><thead><tr><th scope="col">World</th><th scope="col">Read</th><th scope="col">Commit stock or cash</th><th scope="col">Run equipment</th></tr></thead><tbody>${(
      [
        ["Sim", "a made-up company", true],
        ["Replay", "a recorded history", false],
        ["Shadow", "a live site, watched", false],
        ["Reality", "licensed public data", false],
      ] as const
    )
      .map(([name, what, writes]) => `<tr><th scope="row">${name}<small>${what}</small></th><td>${yes}</td><td>${writes ? yes : never}</td><td>${never}</td></tr>`)
      .join("")}</tbody></table>`,
    key: key([["only inside the simulation, and only with a mandate", "var(--c)"]]),
  },
  tiles: [
    { to: "fig-refusals", label: "Reasons to refuse", value: String(refusals.length), note: "each with a code and what to do about it" },
    { to: "fig-durable", label: "Commands", value: String(commands), note: "for scripts and agents, with JSON in and out" },
    { to: "fig-desk", label: "Checks on every request", value: "2", note: "the desk’s own limit, and the owner’s over everyone" },
  ],
  body:
    section({
      id: "two-desks",
      kick: "Shared limits",
      heading: "Two agents, *one stockpile*.",
      text: "There are 100 tons in the yard and the owner will release 80. Ask for stone as the dispatch agent.",
      more: ["The authority contract", `${repo}/blob/main/crates/fquarry-core/src/contract/authority.rs`],
      body: figure({
        name: "desk",
        finding: `${O.desk.sibling} tons are promised, so a request for ${O.desk.tons} is *refused*`,
        hint: "Change the request, or change what else is going on.",
        from: ["fquarry-core"],
        live: true,
        body: `<div class="desk-view${asked.ok ? "" : " refused"}"><div class="stock" aria-hidden="true"><div class="stock-bar"><i class="held" style="width:${O.desk.sibling}%"></i><i class="want" style="left:${O.desk.sibling}%;width:${O.desk.tons}%"></i><span class="ceiling" style="left:${O.desk.ceiling}%"><small>owner’s ceiling, 80</small></span></div><div class="stock-key"><span><i class="held"></i>Wholesale agent has reserved</span><span><i class="want"></i>Dispatch agent asks for</span></div></div>
<div class="reply" data-reply aria-live="polite"><small>Reply to the dispatch agent</small><b>${asked.ok ? "Reserved" : "Refused"}</b><code>${asked.ok ? "" : asked.refusal?.code}</code><p>${asked.ok ? "" : `${O.desk.sibling} tons are already promised, so only ${O.desk.ceiling - O.desk.sibling} are left under the owner’s ceiling of ${O.desk.ceiling}.`}</p></div></div>
<div class="panel"><div class="controls">${range("sibling", "Wholesale already holds", 0, 80, 5, O.desk.sibling, `${O.desk.sibling} tons`)}${range("tons", "Dispatch asks for", 5, 100, 5, O.desk.tons, `${O.desk.tons} tons`)}</div>
<div class="twists"><p class="seg-label">What else is going on?</p>${seg("twist", "What else is going on", [["none", "Nothing"], ["stale", "Its stock count is old"], ["hold", "The yard is on hold"], ["revoked", "Its mandate was withdrawn"], ["reality", "It’s asking from outside this simulation"]], "none")}</div></div>`,
        caption: "The dispatch agent’s own limit here is 70 tons.",
      }),
    }) +
    section({
      id: "power-cut",
      kick: "Crash safety",
      heading: "Pull the plug *halfway through*.",
      text: "A load needs stone, loader time and room in the pile, all at once. The ledger books the three together, or none of them, even if the power goes out while it’s writing.",
      more: ["The README’s walkthrough", `${repo}#run-a-synthetic-resource-reservation`],
      body: figure({
        name: "durable",
        finding: "Asked twice and cut off once, the ledger still books *one load*",
        hint: "Pick a step to see what the ledger holds.",
        from: ["fquarry-ledger", "fquarry-cli"],
        badge: "The README’s example",
        className: "wide-fig",
        body: `<div class="durable-view"><ol class="steps">${stepList(0)}</ol><div class="tanks" data-tanks aria-live="polite">${tankList(STEPS[0]!.free)}</div></div><div class="shell" data-shell-out aria-live="polite">${shellText(0)}</div>`,
      }),
    }) +
    section({
      id: "refusals",
      kick: "Refusals",
      heading: `${refusals.length} ways to say no, *each with a reason*.`,
      text: "A refusal comes back as data: a code, what was wrong, and whether to fix the input, go to the owner or leave it alone. An agent can act on that.",
      more: ["The refusal registry", registry("refusals")],
      body: figure({
        name: "refusals",
        finding: `*${refusals.filter((r) => r.kind === "claim_limit").length}* stop a number from claiming more than its evidence supports`,
        hint: "Pick a square to read the refusal.",
        from: ["registries/refusals.toml"],
        badge: "From the repository",
        body: `<div class="refusal-view">${Object.entries(KIND)
          .map(([kind, [name, colour]]) => {
            const mine = refusals.filter((r) => r.kind === kind);
            return `<div style="--k:${colour}"><p>${name}<b>${mine.length}</b></p><ul>${mine.map((r) => `<li><button type="button" data-ref="${r.code.slice(-3)}" aria-label="${r.code}"></button></li>`).join("")}</ul></div>`;
          })
          .join("")}</div>
<div class="panel"><div class="ref-card" data-ref-card aria-live="polite">${refusalCard("304", [statement(shared), RETRY[shared.retry]!, shared.exit])}</div>${bars(Object.entries(RETRY).map(([retry, text]) => ({ name: text, value: String(refusals.filter((r) => r.retry === retry).length), share: refusals.filter((r) => r.retry === retry).length / 90 })))}</div>`,
      }),
    }),
};

/* ---------- 09 Outside ---------- */
/** What each forecast lane predicts, in plain words; the names in the registry are short codes. */
const LANE: Record<string, [what: string, by: string, when: string]> = {
  "RL-AGG-01": ["Quarterly results from listed producers", "SEC filings", "each quarter"],
  "RL-AGG-02": ["Tonnage sold in each state", "USGS", "each quarter"],
  "RL-AGG-03": ["The price index for sand, gravel and stone", "BLS", "each month"],
  "RL-AGG-04": ["Prices bid on highway contracts", "State DOTs", "each letting"],
  "RL-AGG-05": ["Hours worked at each mine", "MSHA", "each quarter"],
};
const SEALED = ["Ten", "Eleven", "Twelve", "Thirteen", "Fourteen"][Object.keys(tape).length - 10];
const first = sources.find((s) => s.source_id === "msha.mines")!;
const rail = await answer("rail", { ...O.rail, outputs: [O.rail.low, O.rail.high] });
const outside: Chapter = {
  id: "outside",
  number: "09",
  label: "Outside",
  colour: "#9ab4ff",
  icon: "outside",
  title: "Public records can support *two opposite answers*.",
  lede: "Mine inspectors, the Geological Survey, highway departments and the SEC publish a great deal about this industry, free. When the records can’t settle a question, the model shows both answers they allow and the measurement that would decide it.",
  blurb: "What free public data can and can’t tell you about a quarry you’ve never visited.",
  jump: [["from-the-road", "A deal from the road"], ["records", `${sources.length} data sources`], ["forecasts", "Forecasts in advance"]],
  panel: {
    title: `${sources.length} sources, by what may be done with them`,
    from: "license on file",
    art: bars(Object.entries(LICENCE).map(([t, [name, colour]]) => ({ name, value: String(tier(t)), share: tier(t) / 26, colour }))),
    key: key([["each source is pinned to its terms before it’s used", "var(--c)"]]),
  },
  tiles: [
    { to: "fig-rail", label: "The records allow", value: usd(rail.values[0]!, 0, true), note: "for an $18,000 rail option, if the quarry makes little" },
    { to: "fig-rail", label: "And also", value: usd(rail.values[1]!, 0, true), note: "for the same option, if it makes a lot" },
    { to: "fig-rail", label: "Worth finding out", value: "29,000 t", note: "is the output where the answer flips" },
  ],
  body:
    section({
      id: "from-the-road",
      kick: "A deal from the road",
      heading: "Should you pay to *hold a rail slot*?",
      text: "It pays off only if the quarry can’t fill a 35,000-ton order itself. Records put its output between 20,000 and 40,000 tons. Narrow the range.",
      more: ["The twin model", model("twin")],
      body: figure({
        name: "rail",
        finding: "The same records make the option worth *+$27,000 or −$18,000*",
        hint: "Pull the two ends together until the answer is clear.",
        from: ["fquarry-verify"],
        live: true,
        body: `<div class="rail-view"><svg role="img" aria-label="What the rail option is worth at each level of quarry output, with the range the records allow."></svg></div>
<div class="panel"><div class="controls">${range("low", "It makes at least", 20000, 40000, 500, O.rail.low, `${grouped(O.rail.low)} tons`)}${range("high", "It makes at most", 20000, 40000, 500, O.rail.high, `${grouped(O.rail.high)} tons`)}</div>
<div class="reads">${read("most", "Best case", usd(rail.values[0]!, 0, true), "", "good")}${read("least", "Worst case", usd(rail.values[1]!, 0, true), "", "bad")}</div>${verdict("maybe", "The records can’t decide", "Find out whether it makes more than 29,000 tons.")}</div>`,
        how: { rules: [["Worth", "$3 a ton × the tons the quarry falls short of 35,000 − $18,000"]], text: "The model reports the lowest and highest values any output in the range allows. It never averages the two." },
      }),
    }) +
    section({
      id: "records",
      kick: "Data sources",
      heading: `${sources.length} sources, *each with its terms*.`,
      text: "The project records what it may do with a source before it uses one. Three are off limits, and the plan names a substitute for each.",
      more: ["The source registry", registry("sources")],
      body: figure({
        name: "records",
        finding: `*${tier("T1")}* are public domain, and ${tier("T3")} may be used for facts only`,
        hint: "Pick a source, or a license.",
        from: ["registries/sources.toml"],
        badge: "From the repository",
        body: `<div class="records-view">${TOPICS.map(([name, rows]) => `<div><p>${name}</p><ul>${rows
          .map(([id, what]) => {
            const t = sources.find((x) => x.source_id === id)!.licence.tier.slice(0, 2);
            return `<li><button type="button" data-tier="${t}" data-id="${id}" style="--k:${LICENCE[t]![1]}">${escape(what)}</button></li>`;
          })
          .join("")}</ul></div>`).join("")}</div>
<div class="panel">${seg("tier", "Show sources by license", [["all", "All"], ...Object.entries(LICENCE).map(([t, [, , short]]) => [t, short] as [string, string])], "all")}<div class="rec-card" data-rec-card aria-live="polite">${sourceCard("U.S. mines", "Public domain", about(first))}</div></div>`,
      }),
    }) +
    section({
      id: "forecasts",
      kick: "Forecasts",
      heading: `${SEALED} forecasts, *locked before the news*.`,
      text: "In December 2026 the project sealed its odds for numbers that the Bureau of Labor Statistics, the Geological Survey, the mine inspectors and Vulcan Materials had yet to publish. Each forecast is scored on what comes out, and nobody gets to remember a better one afterward.",
      more: ["The sealed files", `${repo}/tree/main/registries/day1_tape`],
      body: `${figure({
        name: "odds",
        finding: headline(sealed.subject, FIRST.time, sealed.range.start, sealed.reply.lead),
        hint: "Each stone is one chance in twenty. Drag the outcome and see who wins.",
        from: ["fquarry-ledger", "registries/day1_tape"],
        live: true,
        body: `<div class="odds-view"><svg role="img" aria-label="The forecast as twenty stones of equal chance along the values the number could take, with last year’s pattern and the outcome you choose."></svg></div>
<div class="panel"><div class="odds-picks">${seg("subject", "What is forecast", Object.entries(SUBJECTS).map(([id, s]) => [id, s.name]), FIRST.subject)}${Object.entries(WHEN).map(([name, times]) => `<div data-when="${name}"${name === sealed.subject.when ? "" : " hidden"}>${seg(name, "For when", times, times[0]![0])}</div>`).join("")}</div>
${range("outcome", "The published number", sealed.range.lo, sealed.range.hi, sealed.subject.step, sealed.range.start, `${shown(sealed.subject, sealed.range.start)} ${sealed.subject.unit}`)}
<div class="reads">${read("penalty", "Forecast’s penalty", penalty(sealed.subject, sealed.reply.penalty), sealed.subject.unit, sealed.reply.lead > 0 ? "good" : "")}${read("rule", "Last year’s pattern", penalty(sealed.subject, sealed.reply.baseline_penalty), sealed.subject.unit, sealed.reply.lead < 0 ? "good" : "")}</div>
${toggle("forge", "Change one digit of the forecast")}${verdict(...sealVerdict(sealed.reply))}</div>
<script type="application/json" data-tape>${JSON.stringify(forecastFile[0])}</script>`,
        caption: "Index values are from BLS, tonnage from the USGS survey for the third quarter of 2026, hours from MSHA’s quarterly file, and Vulcan’s shipments from its 10-Q filings, all read by December 23, 2026. BLS.gov cannot vouch for the data or analyses derived from these data after the data have been retrieved from BLS.gov.",
        how: {
          rules: [
            ["Price forecast", "the latest index × last year’s change over the same months × each miss that this rule made before"],
            ["Tonnage forecast", "the same quarter last year × (1 + half of each yearly change the survey prints), weighted by tons"],
            ["Vulcan’s tons", "its first quarter of 2026 × each yearly change that its first-quarter reports state"],
            ["Hours worked", "the same quarter last year × part of the latest yearly growth × each miss that this rule made before"],
            ["Penalty", "the average distance from the stones to the outcome − half the average distance between two stones"],
          ],
          text: "The lower penalty wins. For a single number, such as last year’s pattern, the penalty is its distance from the outcome. Your browser checks the seal and works out the score with the Rust that will score the forecasts when the numbers are published. On past numbers, the price and tonnage rules showed no edge over last year’s pattern, and the rules for Vulcan and for hours came closer than it did. These forecasts are the first real test of all four.",
        },
      })}${figure({
        name: "lanes",
        finding: `*${lanes.length} lanes*, from highway bids to the hours worked at every mine`,
        from: ["registries/forecast_lanes.toml"],
        badge: "From the repository",
        still: true,
        body: `<ol class="lanes">${lanes
          .map((l) => {
            const [what, by, when] = LANE[l.id]!;
            return `<li><p><b>${what}</b><span>${by}, ${when}</span></p><div class="track" aria-hidden="true"><i></i><i></i><i></i></div></li>`;
          })
          .join("")}</ol><p class="track-key" aria-hidden="true"><span>Predict</span><span>Published</span><span>Score</span></p>`,
      })}`,
    }),
};

export const chapters: Chapter[] = [blast, plant, yard, haul, price, decide, practice, agents, outside];
