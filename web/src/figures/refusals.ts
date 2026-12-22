/** Every registered refusal as a square; point at one to read it. */
import { refusalCard } from "../client/cards";
import { pageIndex } from "../client/index";
import { $, $$ } from "./lib";

export default async function (root: HTMLElement) {
  const card = $(root, "[data-ref-card]");
  const buttons = $$<HTMLButtonElement>(root, "[data-ref]");
  const { refusals } = await pageIndex();
  const show = (b: HTMLButtonElement) => {
    for (const other of buttons) other.setAttribute("aria-pressed", String(other === b));
    card.style.setProperty("--k", b.closest<HTMLElement>("div")!.style.getPropertyValue("--k"));
    card.innerHTML = refusalCard(b.dataset.ref!, refusals[b.dataset.ref!]!);
  };
  for (const b of buttons) {
    b.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && show(b));
    b.addEventListener("focus", () => show(b));
    b.addEventListener("click", () => show(b));
  }
  show(buttons.find((b) => b.dataset.ref === "304")!);
}
