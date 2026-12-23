/** Shared pieces for the figures: a frame loop that sleeps off screen, canvases that fit, and controls. */
export const reduced = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

export const $ = <T extends Element = HTMLElement>(root: ParentNode, selector: string): T => {
  const el = root.querySelector<T>(selector);
  if (!el) throw Error(`Missing ${selector}`);
  return el;
};
export const $$ = <T extends Element = HTMLElement>(root: ParentNode, selector: string): T[] => [...root.querySelectorAll<T>(selector)];
export const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const smooth = (t: number) => ((t = clamp(t, 0, 1)), t * t * (3 - 2 * t));
export const fmt = (v: number | string, digits = 0) =>
  Number(v).toLocaleString("en-US", { minimumFractionDigits: digits, maximumFractionDigits: digits }).replace("-", "−");
import { tidy } from "../money";

export { short, usd } from "../money";

/** mulberry32: anything drawn by lot repeats from its seed. */
export function rng(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export interface Loop {
  /** Draws one frame soon, even when motion is reduced. */
  poke(): void;
  /** On screen, or about to be. */
  readonly shown: boolean;
}
/** Calls draw on every frame while `root` is on screen and the page is visible. */
export function loop(root: Element, draw: (dt: number, now: number) => void, running = !reduced): Loop {
  let raf = 0;
  let last = 0;
  let shown = false;
  let once = false;
  const tick = (now: number) => {
    raf = 0;
    once = false;
    const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
    last = now;
    draw(dt, now);
    if (running) wake();
  };
  const wake = () => {
    if (raf || document.hidden || !shown || !(running || once)) return;
    if (!last || performance.now() - last > 100) last = performance.now() - 16;
    raf = requestAnimationFrame(tick);
  };
  new IntersectionObserver(
    ([entry]) => {
      shown = entry!.isIntersecting;
      if (!shown && raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
      wake();
    },
    { rootMargin: "60px" },
  ).observe(root);
  document.addEventListener("visibilitychange", wake);
  return {
    poke() {
      once = true;
      wake();
    },
    get shown() {
      return shown;
    },
  };
}

/** Keeps a canvas at its displayed size and calls back with CSS pixels after every change. */
export function fit(canvas: HTMLCanvasElement, onSize: (w: number, h: number) => void, maxRatio = 2) {
  const ctx = canvas.getContext("2d")!;
  const apply = () => {
    const { clientWidth: w, clientHeight: h } = canvas;
    if (!w || !h) return;
    const ratio = Math.min(maxRatio, devicePixelRatio || 1);
    const pw = Math.round(w * ratio);
    const ph = Math.round(h * ratio);
    if (canvas.width !== pw || canvas.height !== ph) {
      canvas.width = pw;
      canvas.height = ph;
    }
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    onSize(w, h);
  };
  new ResizeObserver(apply).observe(canvas);
  // After the caller has finished setting up what onSize draws with.
  queueMicrotask(apply);
  return ctx;
}

/** Calls back with the width of an element, so that drawn text keeps its size on a phone. */
export function onWidth(el: Element, draw: (w: number) => void) {
  let last = 0;
  const apply = () => {
    const w = Math.max(280, Math.round(el.clientWidth));
    if (w === last) return;
    last = w;
    draw(w);
  };
  new ResizeObserver(apply).observe(el);
  apply();
}

export interface Slider {
  readonly value: number;
  set(v: number): void;
}
/** Binds a range control: keeps its fill and its readout in step with its value. */
export function range(root: ParentNode, name: string, shown: (v: number) => string, onInput: (v: number) => void): Slider {
  const label = $(root, `[data-range="${name}"]`);
  const input = $<HTMLInputElement>(label, "input");
  const output = $<HTMLOutputElement>(label, "output");
  const paint = () => {
    const [lo, hi, v] = [Number(input.min), Number(input.max), Number(input.value)];
    input.style.setProperty("--p", `${((v - lo) / (hi - lo)) * 100}%`);
    output.textContent = shown(v);
    input.setAttribute("aria-valuetext", shown(v));
  };
  input.addEventListener("input", () => {
    paint();
    onInput(Number(input.value));
  });
  paint();
  return {
    get value() {
      return Number(input.value);
    },
    set(v) {
      input.value = String(v);
      paint();
    },
  };
}

export function seg(root: ParentNode, name: string, onPick: (v: string) => void) {
  const group = $(root, `[data-seg="${name}"]`);
  const buttons = $$<HTMLButtonElement>(group, "button");
  const state = {
    value: buttons.find((b) => b.getAttribute("aria-pressed") === "true")?.dataset.v ?? "",
    /** An unknown value leaves nothing pressed: the controls have moved off every preset. */
    set(v: string) {
      state.value = v;
      for (const b of buttons) b.setAttribute("aria-pressed", String(b.dataset.v === v));
    },
  };
  group.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("button");
    if (!button) return;
    state.set(button.dataset.v!);
    onPick(state.value);
  });
  return state;
}

export function toggle(root: ParentNode, name: string, onChange: (on: boolean) => void) {
  const button = $(root, `[data-toggle="${name}"]`);
  const state = { on: button.getAttribute("aria-pressed") === "true" };
  button.addEventListener("click", () => {
    state.on = !state.on;
    button.setAttribute("aria-pressed", String(state.on));
    onChange(state.on);
  });
  return state;
}

export function reader(root: ParentNode, name: string) {
  const el = $(root, `[data-read="${name}"]`);
  const [b, span] = [$(el, "b"), $(el, "span")];
  return (value: string, note?: string, tone = "") => {
    if (b.textContent !== value) b.textContent = value;
    if (note !== undefined && span.textContent !== note) span.textContent = note;
    el.dataset.tone = tone;
  };
}
export function judge(root: ParentNode) {
  const el = $(root, "[data-verdict]");
  return (kind: "yes" | "no" | "maybe", head: string, why: string) => {
    el.className = `verdict ${kind}`;
    if ($(el, "b").textContent !== head) $(el, "b").textContent = head;
    if ($(el, "span").textContent !== why) $(el, "span").textContent = why;
  };
}
/** Rewrites a figure's title as its numbers change. *Stars* mark the part in the chapter's colour. */
export function finding(root: ParentNode) {
  const el = $(root, "[data-finding]");
  let last = "";
  return (text: string) => {
    if (text === last) return;
    last = text;
    el.innerHTML = tidy(text).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replace(/\*(.+?)\*/g, "<em>$1</em>");
  };
}
/** Says how long the engine took, on this device, for the answer being shown. */
export function took(root: ParentNode) {
  const el = root.querySelector<HTMLElement>("[data-ms]");
  return (ms?: number) => {
    if (el && ms !== undefined) el.textContent = ms < 1 ? "Solved in under 1 ms on your device" : `Solved in ${fmt(ms, ms < 10 ? 1 : 0)} ms on your device`;
  };
}
export const saving = () => !!(navigator as { connection?: { saveData?: boolean } }).connection?.saveData;

/* ---------- Building scenes: one at a time, the one nearest the reader first ---------- */
/** The page's words come first: scenes start once the browser has shown its first picture. */
const painted = new Promise<void>((go) => {
  if (typeof document === "undefined") return go();
  setTimeout(go, 1500);
  if (performance.getEntriesByName("first-contentful-paint").length) return go();
  if (PerformanceObserver.supportedEntryTypes?.includes("paint")) new PerformanceObserver(() => go()).observe({ type: "paint", buffered: true });
  else requestAnimationFrame(() => setTimeout(go));
});
const queue: { box: Element; go: () => void }[] = [];
/** Work a scene has left once it is built, such as sending it to the graphics card, and where it stands. */
const finishing = new Map<Promise<unknown>, Element>();
const building = new Set<Element>();
/** How far off screen something is, in pixels. */
export const away = (el: Element) => {
  const r = el.getBoundingClientRect();
  return Math.max(0, r.top - innerHeight, -r.bottom);
};
const near = (el: Element) => away(el) < Math.max(900, innerHeight);
/** The place a canvas belongs to while its scene is being built. Only part of it may be on screen. */
const place = (el: Element) => [...building].find((b) => b.contains(el)) ?? el;
/** True while the reader is looking at the place where a scene will be. It is then built as fast as it can be. */
export const watched = (el: Element) => away(place(el)) === 0;
const rank = (el: Element) => (watched(el) ? 2 : near(el) ? 1 : 0);
/** True for a scene that stands further from the reader than one that is being built beside it. */
export const yields = (el: Element) => [...building].some((b) => rank(b) > rank(place(el)));
function next() {
  queue.sort((a, b) => away(a.box) - away(b.box));
  const first = queue[0];
  // After a jump down the page, the scene the reader is looking at doesn't wait for one that is further off.
  if (!first || [...building].some((b) => rank(b) >= rank(first.box))) return;
  queue.shift();
  building.add(first.box);
  first.go();
}
if (typeof document !== "undefined") addEventListener("scroll", () => queue.length && next(), { passive: true });
export function finish<T>(box: Element, work: Promise<T>): Promise<T> {
  finishing.set(work, box);
  const done = () => void finishing.delete(work);
  work.then(done, done);
  return work;
}
/** Loads a script of the page, and asks twice more if it doesn't arrive, as on a weak connection. */
export async function script<T>(load: () => Promise<T>, waits = [1000, 4000]): Promise<T> {
  for (const wait of waits) {
    try {
      return await load();
    } catch {
      await new Promise((go) => setTimeout(go, wait));
    }
  }
  return load();
}
/** Starts a scene when there is WebGL and data to spare; otherwise its labels stand on their own. */
export async function stage<T>(box: HTMLElement, load: () => Promise<T>): Promise<T | undefined> {
  if (!saving()) {
    await painted;
    await new Promise<void>((go) => {
      queue.push({ box, go });
      queueMicrotask(next);
    });
    const leave = () => {
      if (building.delete(box)) next();
    };
    // A slow download doesn't hold up the others.
    setTimeout(leave, 8000);
    try {
      return await load();
    } catch (error) {
      console.warn("This figure is shown without its 3D view", error);
    } finally {
      const mine = [...finishing].filter(([, at]) => box.contains(at) || at.contains(box));
      void Promise.allSettled(mine.map(([work]) => work)).then(leave);
    }
  }
  box.classList.add("flat");
}
/** The next frame the page draws. */
export const frame = () => new Promise<void>((go) => requestAnimationFrame(() => go()));
/** Does something that can wait when the page has a moment to spare. */
export const idly = (work: () => void) => void (typeof requestIdleCallback === "function" ? requestIdleCallback(work, { timeout: 2000 }) : setTimeout(work, 300));
/** When the present slice of building work ends. */
let until = 0;
/** Comes back after the page has had its turn, without the wait of a few milliseconds that timers have. */
const turn = new MessageChannel();
/**
 * Lets the page draw, scroll and answer a tap in the middle of a long piece of work. It costs nothing
 * until a slice of a few milliseconds is used up, so it can stand inside a loop.
 */
export const breathe = () => {
  if (performance.now() < until) return Promise.resolve();
  return new Promise<void>((go) => {
    const on = (left: number) => {
      until = performance.now() + left;
      go();
    };
    if ([...building].some(watched)) {
      turn.port1.addEventListener("message", () => on(9), { once: true });
      turn.port1.start();
      return turn.port2.postMessage(0);
    }
    // A scene the reader is about to see goes ahead; one that is further off uses moments when the page is idle.
    const wanted = [...building].some(near) || queue.some((q) => near(q.box));
    if (wanted || typeof requestIdleCallback !== "function") setTimeout(on, 0, 6);
    else requestIdleCallback((idle) => on(Math.min(10, Math.max(4, idle.timeRemaining() - 1))), { timeout: 150 });
  });
};
/** Shown when the engine cannot answer, in place of a stale number. */
export function failed(root: HTMLElement, why = "") {
  root.dataset.failed = "";
  console.error("The engine could not answer", why);
}

export const INK = {
  text: "#f4efe4",
  soft: "#d0c9ba",
  muted: "#a69e8d",
  faint: "#8b8373",
  line: "rgba(255,244,214,0.10)",
  line2: "rgba(255,244,214,0.20)",
  go: "#d7ff3e",
  hot: "#ff8a3d",
  no: "#ff6f61",
  water: "#6fc8ff",
};
export const PRODUCT = ["#f3e7cf", "#d08d5b", "#f2c14e", "#8ca3b8"] as const;
export const mono = (px: number, weight = 500) => `${weight} ${px}px "JetBrains Mono", ui-monospace, monospace`;
