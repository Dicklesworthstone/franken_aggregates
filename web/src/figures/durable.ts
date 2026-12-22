/** A reservation, a power cut and a recovery, one step at a time. */
import { shellText, STEPS, tank } from "../client/durable";
import { $, $$ } from "./lib";

export default function (root: HTMLElement) {
  const buttons = $$<HTMLButtonElement>(root, "[data-step]");
  const tanks = $(root, "[data-tanks]");
  const shell = $(root, "[data-shell-out]");
  const show = (at: number) => {
    const { free, crash } = STEPS[at]!;
    buttons.forEach((b, i) => (i === at ? b.setAttribute("aria-current", "step") : b.removeAttribute("aria-current")));
    tanks.classList.toggle("torn", !!crash);
    $$(tanks, ".tank").forEach((el, i) => {
      const t = tank(i, free);
      el.setAttribute("style", t.style);
      $(el, "b").textContent = t.value;
      $(el, "em").textContent = t.note;
    });
    shell.innerHTML = shellText(at);
  };
  buttons.forEach((b, i) => {
    b.addEventListener("click", () => show(i));
    b.addEventListener("keydown", (e) => {
      const by = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
      const to = by && buttons[i + by];
      if (!to) return;
      e.preventDefault();
      to.focus();
      show(i + by);
    });
  });
}
