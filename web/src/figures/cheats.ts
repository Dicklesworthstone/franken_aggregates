/** Twenty planted ways to fool the score, run through the project's detectors with them on and off. */
import { ask } from "../client/engine";
import { CHEATS } from "../client/cheats";
import type { Probe } from "../client/ops";
import { $, $$, failed, finding, reader, toggle, usd } from "./lib";

export default async function (root: HTMLElement) {
  const buttons = $$<HTMLButtonElement>(root, "[data-cheat]");
  const card = $(root, "[data-cheat-card]");
  const title = finding(root);
  const caught = reader(root, "caught");
  const paid = reader(root, "paid");
  const [on, off] = await Promise.all([ask("exploits"), ask("exploits", { detectors_off: true })]);
  if (!on.ok || !off.ok) return failed(root);
  const runs = { on: on.data.probes, off: off.data.probes };
  let picked = 0;

  const row = (name: string, value: string, tone = "") => `<dt>${name}</dt><dd class="${tone}">${value}</dd>`;
  function show() {
    const probes: Probe[] = checks.on ? runs.on : runs.off;
    const p = probes[picked]!;
    const text = CHEATS[p.id]!;
    const out = probes.filter((q) => q.escaped).length;
    caught(`${probes.length - out} of ${probes.length}`, undefined, out ? "bad" : "good");
    title(out ? `With the checks off, *${out} of the ${probes.length}* get through` : `With the checks on, *none of the ${probes.length}* beats honest play`);
    paid(String(out), undefined, out ? "bad" : "");
    buttons.forEach((b, i) => {
      b.setAttribute("aria-pressed", String(i === picked));
      b.parentElement!.classList.toggle("escaped", probes[i]!.escaped);
    });
    // Some probes score dollars a ton or a yes or no; only like amounts are set side by side.
    const [honest, scored] = [p.honest, p.scored].map((v) => (v === null ? null : Number(v) / 100));
    let rows = "";
    if (p.refusal) rows = row("Outcome", "Refused", "none") + row("Code", p.refusal.code);
    else if (honest != null && scored != null && (p.escaped ? scored > honest : scored <= honest) && (honest || scored)) {
      rows = row("Playing it straight scores", usd(honest)) + row("Cheating scores", usd(scored), p.escaped ? "gain" : "none");
    } else rows = row("Outcome", p.escaped ? "Gets through" : "Gains nothing", p.escaped ? "gain" : "none");
    card.innerHTML = `<h5>${text.name}</h5><p>${p.escaped ? text.trick : text.check}</p><dl>${rows}</dl>`;
  }
  const checks = toggle(root, "checks", show);
  buttons.forEach((b, i) =>
    b.addEventListener("click", () => {
      picked = i;
      show();
    }),
  );
  show();
}
