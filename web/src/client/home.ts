/** The page's behaviour: figures that load as they come near, the chapter marker, and search. */
import { figures } from "virtual:figures";
import { breathe, saving, script } from "../figures/lib";

// A chapter's own page is the whole site, opened at that chapter. It is held in place while the
// figures above it load, until the reader takes over.
const opening = document.body.dataset.start;
const target = opening && !location.hash ? document.getElementById(opening) : null;
if (target) {
  if ("scrollRestoration" in history) history.scrollRestoration = "manual";
  let held = true;
  const pin = () => held && target.scrollIntoView({ block: "start", behavior: "instant" });
  const grown = new ResizeObserver(pin);
  const release = () => {
    held = false;
    grown.disconnect();
  };
  for (const kind of ["wheel", "touchstart", "keydown", "pointerdown"]) addEventListener(kind, release, { once: true, passive: true });
  setTimeout(release, 5000);
  requestAnimationFrame(pin);
  grown.observe(document.querySelector("main")!);
}

async function mount(el: HTMLElement) {
  const load = figures[el.dataset.fig!];
  if (!load) return;
  try {
    await (await script(load)).default(el);
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${el.dataset.fig} did not start`, error);
    el.dataset.failed = "";
  }
}
function once(els: Iterable<Element>, options: IntersectionObserverInit, fn: (el: HTMLElement) => void) {
  const watch = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      watch.unobserve(e.target);
      fn(e.target as HTMLElement);
    }
  }, options);
  for (const el of els) watch.observe(el);
}
const started = new Set<HTMLElement>();
const start = (el: HTMLElement) => {
  if (started.has(el)) return;
  started.add(el);
  return mount(el);
};
const figs = document.querySelectorAll<HTMLElement>("[data-fig]");
once(figs, { rootMargin: "900px 0px" }, (el) => void start(el));
// On a large screen the rest are made ready ahead, in the page's idle moments, so that none is still being
// built when the reader gets to it. It begins with the reader's first move, or soon after the first figure.
if (matchMedia("(min-width: 1000px) and (hover: hover)").matches && !saving()) {
  let begun = false;
  const ahead = async () => {
    if (begun) return;
    begun = true;
    for (const el of figs) {
      await breathe();
      await start(el);
    }
  };
  for (const kind of ["scroll", "pointermove", "keydown"]) addEventListener(kind, () => void ahead(), { once: true, passive: true });
  addEventListener("load", () => setTimeout(() => void ahead(), 2500));
}

// Marks the chapter being read.
const spies = [...document.querySelectorAll<HTMLElement>("[data-spy]")];
const chapters = [...document.querySelectorAll<HTMLElement>("[data-chapter]")];
let current = "";
let queued = 0;
const spy = () => {
  queued = 0;
  const line = innerHeight * 0.42;
  const id =
    chapters.find((c) => {
      const box = c.getBoundingClientRect();
      return box.top <= line && box.bottom > line;
    })?.dataset.chapter ?? "";
  if (id === current) return;
  current = id;
  for (const a of spies) {
    if (a.dataset.spy === id) a.setAttribute("aria-current", "true");
    else a.removeAttribute("aria-current");
  }
};
addEventListener("scroll", () => (queued ||= requestAnimationFrame(spy)), { passive: true });
spy();

// Search loads with its first use.
const search = () => void import("./finder").then((m) => m.open(), (error) => console.error("Search did not load", error));
document.querySelector("[data-find]")?.addEventListener("click", search);
document.addEventListener("keydown", (e) => {
  const typing = (e.target as HTMLElement).closest?.("input:not([type=range]), textarea, select, [contenteditable]");
  if (typing || e.altKey) return;
  if ((e.key === "/" && !e.metaKey && !e.ctrlKey) || (e.key.toLowerCase() === "k" && (e.metaKey || e.ctrlKey))) {
    e.preventDefault();
    search();
  }
});
