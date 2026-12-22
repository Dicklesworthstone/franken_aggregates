/** A morning's sales in the project's own ledger, and what happens when someone goes back and changes a page. */
import { bookVerdict, type Forgery, pages, stock, told } from "../client/book";
import { ask } from "../client/engine";
import { BOOK, type Sale } from "../client/open";
import { $, $$, failed, judge, seg, took } from "./lib";

const MOST = 9;
export default function (root: HTMLElement) {
  const book = $(root, "[data-pages]");
  const yard = $(root, "[data-stock]");
  const verdict = judge(root);
  const ms = took(root);
  const adds = $$<HTMLButtonElement>(root, "[data-add]");
  const fresh = $<HTMLButtonElement>(root, "[data-fresh]");
  let events: Sale[] = [...BOOK.events];
  const forged: Forgery = { page: 0, to: 600, effort: 0 };
  let turn = 0;

  async function show(end = false) {
    const mine = ++turn;
    const reply = await ask("ledger", { opening: BOOK.opening, events, ...(forged.effort ? { edit: forged.page, to: forged.to, effort: forged.effort } : {}) });
    if (mine !== turn) return;
    if (!reply.ok) return failed(root, reply.error);
    ms(reply.ms);
    const l = reply.data;
    const focus = (document.activeElement as HTMLElement | null)?.closest?.("[data-page]")?.getAttribute("data-page");
    book.innerHTML = pages(events, l, forged);
    if (focus) $<HTMLButtonElement>(book, `[data-page="${focus}"]`).focus({ preventScroll: true });
    if (end) book.scrollTo({ left: book.scrollWidth, behavior: "smooth" });
    yard.innerHTML = stock(l, BOOK.opening);
    verdict(...bookVerdict(l, forged));
    root.dataset.effort = String(forged.effort);
    for (const b of adds) b.disabled = events.length >= MOST;
  }
  const effort = seg(root, "effort", (v) => {
    forged.effort = Number(v) as Forgery["effort"];
    void show();
  });
  book.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLButtonElement>("[data-page]");
    if (!b) return;
    forged.page = Number(b.dataset.page);
    forged.to = Math.max(1, Math.round(told(events, forged.page).tons / 10));
    if (!forged.effort) {
      forged.effort = 1;
      effort.set("1");
    }
    void show();
  });
  for (const b of adds) {
    b.addEventListener("click", () => {
      const letter = String.fromCharCode(65 + events.filter((e) => e.kind === "promise").length);
      if (b.dataset.add === "order") events = [...events, { kind: "promise", order: letter, tons: 800 }];
      else if (b.dataset.add === "truck") events = [...events, { kind: "load", order: "A", tons: 25 }];
      else {
        const of = events.findLastIndex((e) => e.kind !== "again");
        events = [...events, { kind: "again", of }];
      }
      forged.effort = 0;
      effort.set("0");
      void show(true);
    });
  }
  fresh.addEventListener("click", () => {
    events = [...BOOK.events];
    Object.assign(forged, { page: 0, to: 600, effort: 0 });
    effort.set("0");
    void show();
  });
  void show();
}
