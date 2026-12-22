/** The registry's data sources, by topic and by licence; point at one to see who publishes it and how often. */
import { sourceCard } from "../client/cards";
import { pageIndex } from "../client/index";
import { $, $$, finding, seg } from "./lib";

export default async function (root: HTMLElement) {
  const card = $(root, "[data-rec-card]");
  const buttons = $$<HTMLButtonElement>(root, "[data-id]");
  const title = finding(root);
  const first = $(root, "[data-finding]").innerHTML.replace(/<\/?em>/g, "*");
  const { sources } = await pageIndex();
  const licence = (t: string) => $(root, `[data-seg="tier"] [data-v="${t}"]`).textContent!;
  const show = (b: HTMLButtonElement) => {
    for (const other of buttons) other.setAttribute("aria-pressed", String(other === b));
    card.style.setProperty("--k", b.style.getPropertyValue("--k"));
    card.innerHTML = sourceCard(b.textContent!, licence(b.dataset.tier!), sources[b.dataset.id!]!);
  };
  for (const b of buttons) {
    b.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && show(b));
    b.addEventListener("focus", () => show(b));
    b.addEventListener("click", () => show(b));
  }
  const count = (t: string) => buttons.filter((b) => b.dataset.tier === t).length;
  seg(root, "tier", (t) => {
    for (const b of buttons) b.classList.toggle("dim", t !== "all" && b.dataset.tier !== t);
    title(t === "all" ? first : `*${count(t)} of ${buttons.length}* sources: ${licence(t).toLowerCase()}`);
    const next = buttons.find((b) => t === "all" || b.dataset.tier === t);
    if (next) show(next);
  });
  show(buttons[0]!);
}
