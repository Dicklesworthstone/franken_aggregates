/** Search over the page's questions, chapters, figures, sources and refusals. Opened with the button or `/`. */
import type { Entry } from "../home";
import { pageIndex } from "./index";

const FIRST = ["Question", "Chapter"];
const MOST = 40;
let dialog: HTMLDialogElement | undefined;
let entries: Entry[] = [];
let shown: Entry[] = [];
let at = 0;

const escape = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");

function match(query: string): Entry[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return entries.filter((e) => FIRST.includes(e[0]));
  return entries
    .map((e, i) => {
      const [title, all] = [e[1].toLowerCase(), `${e[0]} ${e[1]} ${e[4]}`.toLowerCase()];
      if (!words.every((w) => all.includes(w))) return { e, score: -1 };
      const hits = words.reduce((s, w) => s + (new RegExp(`\\b${w.replace(/[^\p{L}\p{N}]/gu, "\\$&")}`, "u").test(title) ? 4 : title.includes(w) ? 2 : 1), 0);
      return { e, score: hits - (e[0] === "Refusal" ? 1.5 : 0) - i / 10000 };
    })
    .filter((r) => r.score >= 0)
    .sort((a, b) => b.score - a.score)
    .slice(0, MOST)
    .map((r) => r.e);
}

function build() {
  const d = document.createElement("dialog");
  d.className = "finder";
  d.setAttribute("aria-label", "Search");
  d.innerHTML = `<div><label><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.500 4.500"/></svg><input type="text" role="combobox" aria-expanded="true" aria-controls="found" aria-autocomplete="list" aria-label="Search this page" placeholder="Search questions, figures, sources, refusals" autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="go"></label><ul id="found" role="listbox" aria-label="Results"></ul><p><span><kbd>↑</kbd> <kbd>↓</kbd> to move</span><span><kbd>↵</kbd> to open</span><span><kbd>esc</kbd> to close</span></p></div>`;
  document.body.append(d);
  const input = d.querySelector("input")!;
  const list = d.querySelector("ul")!;
  const paint = () => {
    list.innerHTML = shown.length
      ? shown.map((e, i) => `<li role="option" id="found-${i}" aria-selected="${i === at}" data-i="${i}" style="--k:${e[3]}"><small>${e[0]}</small><span>${escape(e[1])}</span></li>`).join("")
      : `<li class="none">Nothing on this page matches.</li>`;
    if (shown.length) input.setAttribute("aria-activedescendant", `found-${at}`);
    else input.removeAttribute("aria-activedescendant");
  };
  const search = () => {
    shown = match(input.value);
    at = 0;
    paint();
    list.scrollTop = 0;
  };
  const move = (by: number) => {
    if (!shown.length) return;
    list.children[at]?.setAttribute("aria-selected", "false");
    at = (at + by + shown.length) % shown.length;
    const row = list.children[at]!;
    row.setAttribute("aria-selected", "true");
    row.scrollIntoView({ block: "nearest" });
    input.setAttribute("aria-activedescendant", `found-${at}`);
  };
  const go = () => {
    const to = shown[at]?.[2];
    if (!to) return;
    d.close();
    if (to.startsWith("#")) {
      const el = document.querySelector<HTMLElement>(to);
      history.pushState(null, "", to);
      el?.scrollIntoView({ block: "start", behavior: "instant" });
    } else location.href = to;
  };
  input.addEventListener("input", search);
  input.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") move(1);
    else if (e.key === "ArrowUp") move(-1);
    else if (e.key === "Enter") go();
    else return;
    e.preventDefault();
  });
  list.addEventListener("click", (e) => {
    const row = (e.target as Element).closest<HTMLElement>("[data-i]");
    if (!row) return;
    at = Number(row.dataset.i);
    go();
  });
  d.addEventListener("click", (e) => e.target === d && d.close());
  d.addEventListener("close", () => (input.value = ""));
  return { d, search };
}

let ready: ReturnType<typeof build> | undefined;
export async function open() {
  if (dialog?.open) return;
  ready ??= build();
  dialog = ready.d;
  dialog.showModal();
  try {
    entries = (await pageIndex()).entries;
  } catch (error) {
    console.error("The search index did not load", error);
  }
  ready.search();
}
