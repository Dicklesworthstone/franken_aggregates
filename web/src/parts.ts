import { escape } from "./layout";

export { grouped, usd } from "./money";

const ICONS = {
  right: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  down: '<path d="M12 5v14M6 13l6 6 6-6"/>',
  out: '<path d="M7 17 17 7M9 7h8v8"/>',
  menu: '<path d="M4 8h16M4 16h16"/>',
  blast: '<path d="M12 3v3.5M12 17.5V21M3 12h3.5M17.5 12H21M5.6 5.6l2.5 2.5M15.9 15.9l2.5 2.5M18.4 5.6l-2.5 2.5M8.1 15.9l-2.5 2.5"/><circle cx="12" cy="12" r="2.6"/>',
  plant: '<path d="M4 5h16l-5 7v5l-6 3v-8z"/>',
  yard: '<path d="m12 5 9 14H3z"/><path d="m8.4 10.6 2 1.6 1.7-1.4 1.8 1.4 1.8-1.5"/>',
  haul: '<path d="M2.5 7h11v9h-11zM13.5 10h4l4 3.4V16h-8z"/><circle cx="7" cy="17.5" r="2"/><circle cx="17" cy="17.5" r="2"/>',
  price: '<path d="M4 20V9M10 20V4M16 20v-7M22 20H2"/>',
  decide: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2.2"/>',
  practice: '<path d="M12 3 4 6.2v5.4c0 4.6 3.4 8.2 8 9.4 4.6-1.2 8-4.8 8-9.4V6.2z"/><path d="m8.6 12 2.4 2.4 4.4-4.7"/>',
  agents: '<rect x="4.5" y="8" width="15" height="10.5" rx="2.5"/><path d="M12 4.2V8M9 12.6h.01M15 12.6h.01M9.5 15.4h5"/>',
  outside: '<path d="M4 20V8l3-2 3 2 3-2 3 2 3-2 1 .7V20M4 13h16M4 17h16"/>',
} as const;
export type Icon = keyof typeof ICONS;
export const icon = (name: Icon) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name]}</svg>`;

/** A heading with one phrase picked out: `Know what the *next ton* is worth.` */
export const title = (s: string) => escape(s).replace(/\*(.+?)\*/g, "<em>$1</em>");
export const plain = (s: string) => s.replace(/\*|`/g, "").replace(/\[(.+?)\]\(.+?\)/g, "$1");
/** Inline copy: `code`, **bold** and [links](url). */
export const copy = (s: string) =>
  escape(s)
    .replace(/`(.+?)`/g, "<code>$1</code>")
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    .replace(/\[(.+?)\]\((.+?)\)/g, (_, text, to) => `<a class="txt" href="${to}">${text}</a>`);

export interface Chapter {
  id: string;
  number: string;
  label: string;
  colour: string;
  icon: Icon;
  title: string;
  lede: string;
  /** Who asks this, and when. */
  asks: [who: string, question: string];
  blurb: string;
  /** What to photograph for this chapter's share image: a selector, and steps to run first. */
  shot: { crop: string; line: string };
  body: string;
}

export const chapter = (c: Chapter) => `
<section class="chapter" id="${c.id}" data-chapter="${c.id}" style="--c:${c.colour}" aria-labelledby="${c.id}-title">
<div class="wrap"><header class="opener reveal"><p class="kick"><b>${c.number}</b>${escape(c.label)}</p>
<h2 class="d2" id="${c.id}-title">${title(c.title)}</h2>
<div class="opener-side"><p class="lede">${copy(c.lede)}</p><p class="asks">${icon(c.icon)}<span><b>${escape(c.asks[0])}</b>${escape(c.asks[1])}</span></p></div></header>
${c.body}</div></section>`;

/** A figure: what to do with it, the thing itself, and where its numbers come from. */
export function figure(o: { name: string; heading: string; todo: string; body: string; note?: string; code?: string; className?: string }) {
  return `<figure class="fig reveal ${o.className ?? ""}" id="fig-${o.name}" data-fig="${o.name}" aria-labelledby="fig-${o.name}-h">
<header class="fig-head"><div><h3 id="fig-${o.name}-h">${title(o.heading)}</h3><p>${copy(o.todo)}</p></div>${o.code ? `<span class="live" title="This figure calls ${escape(o.code)}, compiled to WebAssembly"><i></i>${escape(o.code)}</span>` : ""}</header>
<div class="fig-body">${o.body}</div>${o.note ? `<figcaption>${copy(o.note)}</figcaption>` : ""}</figure>`;
}

export const range = (name: string, label: string, min: number, max: number, step: number, value: number, shown: string, style = "") =>
  `<label class="range" data-range="${name}"${style ? ` style="${style}"` : ""}><span><b>${escape(label)}</b><output>${escape(shown)}</output></span><input type="range" aria-label="${escape(label)}" aria-valuetext="${escape(shown)}" min="${min}" max="${max}" step="${step}" value="${value}" style="--p:${((value - min) / (max - min)) * 100}%"></label>`;

export const seg = (name: string, label: string, options: [value: string, text: string][], on: string) =>
  `<div class="seg" role="group" aria-label="${escape(label)}" data-seg="${name}">${options
    .map(([v, text]) => `<button type="button" data-v="${v}" aria-pressed="${v === on}">${escape(text)}</button>`)
    .join("")}</div>`;

export const toggle = (name: string, label: string, on = false) =>
  `<button type="button" class="toggle" data-toggle="${name}" aria-pressed="${on}"><i></i><span>${escape(label)}</span></button>`;

export const read = (name: string, label: string, value: string, note = "", className = "") =>
  `<div class="read ${className}" data-read="${name}"><small>${escape(label)}</small><b>${escape(value)}</b><span>${escape(note)}</span></div>`;

export const verdict = (kind: "yes" | "no" | "maybe", head: string, why: string) =>
  `<div class="verdict ${kind}" data-verdict aria-live="polite"><b>${escape(head)}</b><span>${escape(why)}</span></div>`;
