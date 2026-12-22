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
/** Starts a scene when there is WebGL and data to spare; otherwise its labels stand on their own. */
export async function stage<T>(box: HTMLElement, load: () => Promise<T>): Promise<T | undefined> {
  const saving = (navigator as { connection?: { saveData?: boolean } }).connection?.saveData;
  try {
    if (!saving) return await load();
  } catch (error) {
    console.warn("This figure is shown without its 3D view", error);
  }
  box.classList.add("flat");
}
/** Lets the page answer a tap or a scroll in the middle of a long piece of work. */
export const breathe = () => new Promise<void>((go) => setTimeout(go));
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
