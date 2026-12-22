/** The page's behaviour: figures that load as they come near, the chapter marker, and search. */
import { figures } from "virtual:figures";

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
    await (await load()).default(el);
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
once(document.querySelectorAll("[data-fig]"), { rootMargin: "900px 0px" }, (el) => void mount(el));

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
