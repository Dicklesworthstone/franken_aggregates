/** The repository's own known answers and planted mistakes, run whole on the reader's device. */
import { ask } from "../client/engine";
import { CASES, FAULTS, SUITES } from "../client/open";
import type { Check } from "../client/ops";
import { $, $$, failed, fmt, reduced } from "./lib";

/** A statistic whose expected answer gets its last digit changed, for anyone who wants to see a check fail. */
const SPOILED = "int-t-01";
export default function (root: HTMLElement) {
  const cells = new Map(SUITES.map(([id]) => [id, $$(root, `[data-suite="${id}"] i`)]));
  const names = new Map(SUITES.map(([id]) => [id, $(root, `[data-suite="${id}"]`)]));
  const clock = $(root, "[data-clock]");
  const done = $(root, "[data-done]");
  const say = $(root, "[data-say]");
  const go = $<HTMLButtonElement>(root, "[data-go]");
  const spoil = $<HTMLButtonElement>(root, "[data-spoil]");
  let running = false;

  async function run(broken: boolean) {
    if (running) return;
    running = true;
    go.disabled = spoil.disabled = true;
    root.classList.add("running");
    for (const group of cells.values()) for (const c of group) c.className = c.className.replace(/ ?\b(ok|no)\b/g, "");
    for (const el of names.values()) $(el, "b").textContent = "";
    say.textContent = "Fetching the test bench…";
    let [spent, count] = [0, 0];
    const wrong: Check[] = [];
    // The first request also downloads and compiles the bench, which isn't part of the checking.
    const ready = await ask("bench", { suite: "cap" });
    if (!ready.ok) return failed(root, ready.error);
    say.textContent = broken ? "Checking, with one expected answer changed in its last digit…" : "Checking…";
    for (const [id] of SUITES) {
      const reply = await ask("bench", { suite: id, ...(broken ? { spoil: SPOILED } : {}) });
      if (!reply.ok) return failed(root, reply.error);
      const all = [...reply.data.cases, ...reply.data.faults];
      const group = cells.get(id)!;
      all.forEach((c, i) => {
        const cell = group[i]!;
        cell.style.setProperty("--d", reduced ? "0ms" : `${i * 7}ms`);
        cell.classList.add(c.ok ? "ok" : "no");
        if (!c.ok) wrong.push(c);
      });
      spent += reply.ms ?? 0;
      count += all.length;
      $(names.get(id)!, "b").textContent = `${fmt(reply.ms ?? 0)} ms`;
      clock.textContent = (spent / 1000).toFixed(2);
      done.textContent = fmt(count);
    }
    root.classList.toggle("broken", wrong.length > 0);
    say.textContent = wrong.length
      ? `Caught: ${wrong.map((c) => c.id.toUpperCase()).join(", ")}. One expected answer had its last digit changed, too small a change to see at twelve decimal places, and the exact comparison still refused it.`
      : `All ${CASES} known answers match, and all ${FAULTS} planted mistakes are caught.`;
    root.classList.remove("running");
    root.classList.add("ran");
    go.disabled = spoil.disabled = false;
    $(go, "span").textContent = "Run them again";
    running = false;
  }
  go.addEventListener("click", () => void run(false));
  spoil.addEventListener("click", () => void run(true));
}
