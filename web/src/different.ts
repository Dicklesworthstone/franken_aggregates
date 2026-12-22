/** Eight questions a quarry's workbook gets asked, and what this project answers instead. */
import { answer } from "./answers";
import { BOOK, CASES, evidenceRequest, FAULTS, OPEN } from "./client/open";
import { escape } from "./layout";
import { grouped, icon, kick, title, usd } from "./parts";

const slate = await answer("slate", OPEN.slate);
const guess = await answer("plan", { ...OPEN.slate, ...OPEN.plan });
const sixty = await answer("clean", OPEN.clean);
const many = await answer("clean", { runs: 300 });
const rough = await answer("evidence", evidenceRequest({ ...OPEN.evidence, accuracy: 80, late: false }));
const sharp = await answer("evidence", evidenceRequest({ ...OPEN.evidence, late: false }));
const ticket = await answer("ticket", { wet: 25, moisture: "0.04" });
const sold = await answer("ledger", { opening: BOOK.opening, events: BOOK.events });
const turned = sold.log.find((e) => e.refusal)!;
const wanted = BOOK.events.reduce((s, e) => s + (e.kind === "promise" ? e.tons : 0), 0);
const pct = (v: string) => `${(Number(v) * 100).toFixed(1)}%`;

interface Row {
  ask: string;
  /** The formula bar and the cell under it. */
  fx: string;
  cell: string;
  value: string;
  why: string;
  more: [text: string, to: string];
}
const rows: Row[] = [
  { ask: "What’s one more ton of premium worth?", fx: "=price-cost", cell: "$12.00", value: usd(slate.ton[0]!, 2, true), why: "is what the season gains from it. The premium market is already full.", more: ["Follow the tons", "season"] },
  { ask: "Is this the best plan?", fx: "=MAX(plans!F2:F9)", cell: usd(guess.profit), value: usd(slate.profit), why: `comes with a proof that no plan can beat it. The gap to the ceiling is $${slate.gap}.`, more: ["Try to beat it", "plan"] },
  { ask: "Can we sell this stone?", fx: "=SUM(orders)", cell: `${grouped(wanted)} tons`, value: "Refused", why: `before anyone promises it. The yard had ${grouped(BOOK.opening)} tons, and ${grouped(turned.free)} are left to sell.`, more: ["Oversell the yard", "ledger"] },
  { ask: "What’s an 80% accurate drill program worth?", fx: "=gain*80%", cell: usd(OPEN.evidence.gain * 0.8), value: usd(Math.max(0, Number(rough.ceiling))), why: `because a pass still wouldn’t be enough to act on. At 95% it’s worth ${usd(sharp.ceiling)}.`, more: ["Price a test", "drilling"] },
  { ask: "What’s 24 tons in metric?", fx: "=ROUND(24*0.907185,2)", cell: "21.77", value: ticket.dry_tonnes, why: "is exact, so it turns back into 24 tons with nothing lost along the way.", more: ["See the ticket", "checked"] },
  { ask: "Did 60 clean runs prove the agent safe?", fx: "=failures/60", cell: "0.0%", value: pct(sixty.bound), why: `is how often it could still fail, at 95% confidence. 300 clean runs bring that to ${pct(many.bound)}.`, more: ["Count the runs", "runs"] },
  { ask: "What may the agent sell?", fx: '=login("yard")', cell: "everything", value: `${OPEN.desk.mandate} tons`, why: `is this agent’s own limit, inside the owner’s ceiling of ${OPEN.desk.ceiling}. Each request is checked against both.`, more: ["Give it an order", "two-desks"] },
  { ask: "Who checks the sheet?", fx: '=IF(D9=D10,"OK")', cell: "OK", value: `${CASES + FAULTS} checks`, why: "and a second program, written separately, that recounts the ledger from its pages.", more: ["Run them all", "checks"] },
];
export const different = `<section class="different" id="different" aria-labelledby="different-title"><div class="wrap"><header class="plainhead">${kick("What makes it different")}<h2 class="d2" id="different-title">${title("A spreadsheet can’t tell you *when it’s wrong*.")}</h2><p class="lede">A workbook averages, rounds and accepts whatever you type. Here are eight questions a quarry asks one, and what FrankenAggregates says when you ask it instead.</p></header>
<ul class="versus">${rows
  .map(
    (r, i) =>
      `<li><h3>${escape(r.ask)}</h3><p class="xl"><span class="xl-fx" aria-hidden="true"><em>fx</em>${escape(r.fx)}</span><span class="xl-cell"><i aria-hidden="true">${"BCDEFGHJ"[i]}${i + 3}</i><small>Spreadsheet</small><b>${escape(r.cell)}</b></span></p><p class="fa"><small>FrankenAggregates</small><b>${escape(r.value)}</b><span>${escape(r.why)}</span></p><a class="more" href="#${r.more[1]}">${escape(r.more[0])}${icon("right")}</a></li>`,
  )
  .join("")}</ul></div></section>`;
