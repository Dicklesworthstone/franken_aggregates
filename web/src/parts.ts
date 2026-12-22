import { escape } from "./layout";

import { tidy } from "./money";

export { grouped, usd } from "./money";

const ICONS = {
  right: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  down: '<path d="M12 5v14M6 13l6 6 6-6"/>',
  out: '<path d="M7 17 17 7M9 7h8v8"/>',
  menu: '<path d="M4 8h16M4 16h16"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>',
  link: '<path d="M10 14a4.2 4.2 0 0 0 6 0l3-3a4.2 4.2 0 0 0-6-6l-1 1M14 10a4.2 4.2 0 0 0-6 0l-3 3a4.2 4.2 0 0 0 6 6l1-1"/>',
  copy: '<rect x="8.5" y="8.5" width="11" height="11" rx="2.5"/><path d="M15.5 8.5V6A1.5 1.5 0 0 0 14 4.500H6A1.500 1.500 0 0 0 4.500 6v8A1.500 1.500 0 0 0 6 15.500h2.500"/>',
  check: '<path d="m5 12.500 4.500 4.500L19 7.500"/>',
  no: '<path d="M6.500 6.500l11 11M17.500 6.500l-11 11"/>',
  file: '<path d="M7 3.500h7l4.500 4.500v12.500H7zM14 3.500V8h4.500M10 12.500h5M10 16h5"/>',
  layers: '<path d="m12 3.500 8.500 4.500L12 12.500 3.500 8zM4 12.300l8 4.200 8-4.200M4 16.300l8 4.200 8-4.200"/>',
  person: '<circle cx="12" cy="8" r="3.600"/><path d="M4.800 20c.8-4 3.700-6 7.200-6s6.400 2 7.200 6"/>',
  pin: '<path d="M12 21s6.500-6 6.500-11a6.500 6.500 0 0 0-13 0c0 5 6.500 11 6.500 11z"/><circle cx="12" cy="10" r="2.300"/>',
  blast: '<path d="M12 3v3.500M12 17.500V21M3 12h3.500M17.500 12H21M5.600 5.600l2.500 2.500M15.900 15.900l2.500 2.500M18.400 5.600l-2.500 2.500M8.100 15.900l-2.500 2.500"/><circle cx="12" cy="12" r="2.600"/>',
  plant: '<path d="M4 5h16l-5 7v5l-6 3v-8z"/>',
  yard: '<path d="m12 5 9 14H3z"/><path d="m8.400 10.600 2 1.600 1.700-1.400 1.800 1.400 1.800-1.500"/>',
  haul: '<path d="M2.500 7h11v9h-11zM13.500 10h4l4 3.400V16h-8z"/><circle cx="7" cy="17.500" r="2"/><circle cx="17" cy="17.500" r="2"/>',
  price: '<path d="M4 20V9M10 20V4M16 20v-7M22 20H2"/>',
  decide: '<circle cx="12" cy="12" r="8.500"/><path d="M12 7.500V12l3 2.200"/>',
  practice: '<path d="M12 3 4 6.200v5.400c0 4.600 3.400 8.200 8 9.400 4.600-1.200 8-4.800 8-9.400V6.200z"/><path d="m8.600 12 2.400 2.400 4.400-4.700"/>',
  agents: '<rect x="4.500" y="8" width="15" height="10.500" rx="2.500"/><path d="M12 4.200V8M9 12.600h.01M15 12.600h.01M9.500 15.400h5"/>',
  outside: '<path d="M4 20V8l3-2 3 2 3-2 3 2 3-2 1 .7V20M4 13h16M4 17h16"/>',
} as const;
export type Icon = keyof typeof ICONS;
export const icon = (name: Icon) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name]}</svg>`;

/** A heading with one phrase picked out: `Know what the *next ton* is worth.` */
export const title = (s: string) => escape(tidy(s)).replace(/\*(.+?)\*/g, "<em>$1</em>");
export const plain = (s: string) => s.replace(/\*|`/g, "").replace(/\[(.+?)\]\(.+?\)/g, "$1");
/** Inline copy: `code`, **bold** and [links](url). */
export const copy = (s: string) =>
  escape(s)
    .replace(/`(.+?)`/g, "<code>$1</code>")
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    .replace(/\[(.+?)\]\((.+?)\)/g, (_, text, to) => `<a class="txt" href="${to}">${text}</a>`);

export const kick = (text: string, more = "") => `<p class="kick"><i class="joint" aria-hidden="true"></i>${text}${more}</p>`;

export interface Tile {
  /** The figure or section the tile opens. */
  to: string;
  label: string;
  value: string;
  note: string;
}
export interface Chapter {
  id: string;
  number: string;
  label: string;
  colour: string;
  icon: Icon;
  title: string;
  lede: string;
  blurb: string;
  /** The sections below, by id. */
  jump: [to: string, text: string][];
  /** The live panel beside the opening: its title, where its numbers come from, the drawing and its key. */
  panel: { title: string; from: string; art: string; key?: string };
  tiles: [Tile, Tile, Tile];
  body: string;
}

export const chapter = (c: Chapter) => `
<section class="chapter" id="${c.id}" data-chapter="${c.id}" style="--c:${c.colour}" aria-labelledby="${c.id}-title">
<header class="opener"><div class="wrap op-grid"><div class="op-copy">${kick(`<b>${c.number}</b>${escape(c.label)}`, `<button type="button" class="share" data-share="/${c.id}/">${icon("link")}<span>Copy link</span></button>`)}
<h2 class="d2" id="${c.id}-title">${title(c.title)}</h2><p class="lede">${copy(c.lede)}</p>
${c.jump.length > 1 ? `<ul class="jump">${c.jump.map(([to, text]) => `<li><a href="#${to}">${escape(text)}</a></li>`).join("")}</ul>` : ""}</div>
<div class="op-side" data-num="${c.number}"><div class="op-vis"><p class="op-head"><span>${escape(c.panel.title)}</span><span>${escape(c.panel.from)}</span></p><div class="op-art">${c.panel.art}</div>${c.panel.key ? `<p class="op-key">${c.panel.key}</p>` : ""}</div></div>
<ul class="tiles">${c.tiles
  .map((t) => `<li><a href="#${t.to}"><small>${escape(t.label)}${icon("down")}</small><b>${escape(t.value)}</b><span>${escape(t.note)}</span></a></li>`)
  .join("")}</ul></div></header>
${c.body}</section>`;

/** A section of a chapter: a small label, a heading, a line or two, and a figure. */
export const section = (o: { id: string; kick: string; heading: string; text: string; more?: [text: string, to: string]; body: string }) => `
<section class="sec" id="${o.id}" aria-labelledby="${o.id}-h"><div class="wrap"><header class="sec-head"><div>${kick(escape(o.kick))}<h3 class="d3" id="${o.id}-h">${title(o.heading)}</h3><p class="kicker">${copy(o.text)}</p></div>${o.more ? `<a class="more" href="${o.more[1]}">${escape(o.more[0])}${icon("right")}</a>` : ""}</header>${o.body}</div></section>`;

export interface Figure {
  name: string;
  /** What the figure shows, with its numbers. A script may rewrite it as the numbers change. */
  finding: string;
  /** 3 where the figure stands right under a chapter's title. Most stand under a section's. */
  level?: 3 | 4;
  hint?: string;
  /** Where the numbers come from. */
  from: string[];
  /** Live figures call the engine; the rest are drawn from the repository or a cited source. */
  live?: boolean;
  badge?: string;
  body: string;
  caption?: string;
  /** How the numbers are worked out: rules, one to a line, then a sentence or two. */
  how?: { rules?: [name: string, rule: string][]; text: string };
  /** What moves the scene, where the motion program works it out. */
  motion?: string;
  className?: string;
  /** A picture only: no script draws it. */
  still?: boolean;
}
export const figure = (o: Figure) => `<figure class="fig ${o.className ?? ""}" id="fig-${o.name}"${o.still ? "" : ` data-fig="${o.name}"`} aria-labelledby="fig-${o.name}-h">
<header class="fig-head"><div><h${o.level ?? 4} id="fig-${o.name}-h" data-finding>${title(o.finding)}</h${o.level ?? 4}>${o.hint ? `<p class="hint">${escape(o.hint)}</p>` : ""}</div><p class="tags">${[...o.from, ...(o.motion ? ["FrankenSim"] : [])].map((f) => `<span class="src"><i></i>${escape(f)}</span>`).join("")}<span class="badge${o.live ? " on" : ""}">${o.live ? "Rust in your browser" : escape(o.badge ?? "Drawn at build")}</span></p></header>
<div class="fig-body">${o.body}</div>${
  o.caption || o.how
    ? `<figcaption>${o.caption ? `<p>${copy(o.caption)}</p>` : ""}${
        o.how
          ? `<details class="how"><summary>How it’s worked out</summary><div>${o.how.rules ? `<dl>${o.how.rules.map(([k, v]) => `<dt>${escape(k)}</dt><dd>${escape(v)}</dd>`).join("")}</dl>` : ""}<p>${copy(o.how.text)}</p>${o.motion ? `<p>${copy(o.motion)}</p>` : ""}</div></details>`
          : ""
      }</figcaption>`
    : ""
}</figure>`;

export const range = (name: string, label: string, min: number, max: number, step: number, value: number, shown: string, style = "") =>
  `<label class="range" data-range="${name}"${style ? ` style="${style}"` : ""}><span><b>${escape(label)}</b><output>${escape(shown)}</output></span><input type="range" aria-label="${escape(label)}" aria-valuetext="${escape(shown)}" min="${min}" max="${max}" step="${step}" value="${value}" style="--p:${((value - min) / (max - min)) * 100}%"></label>`;

export const seg = (name: string, label: string, options: [value: string, text: string][], on: string) =>
  `<div class="seg" role="group" aria-label="${escape(label)}" data-seg="${name}">${options
    .map(([v, text]) => `<button type="button" data-v="${v}" aria-pressed="${v === on}">${escape(text)}</button>`)
    .join("")}</div>`;

export const toggle = (name: string, label: string, on = false) =>
  `<button type="button" class="toggle" data-toggle="${name}" aria-pressed="${on}"><i></i><span>${escape(label)}</span></button>`;

export const read = (name: string, label: string, value: string, note = "", tone = "") =>
  `<div class="read" data-read="${name}"${tone ? ` data-tone="${tone}"` : ""}><small>${escape(label)}</small><b>${escape(value)}</b><span>${escape(note)}</span></div>`;

export const verdict = (kind: "yes" | "no" | "maybe", head: string, why: string) =>
  `<div class="verdict ${kind}" data-verdict aria-live="polite"><b>${escape(head)}</b><span>${escape(why)}</span></div>`;

/** Labelled bars: one row each, `share` from 0 to 1. A bar can be split into parts. */
export interface Bar {
  name: string;
  value: string;
  share?: number;
  colour?: string;
  parts?: [share: number, colour: string][];
  tone?: "low" | "bad";
}
export const bars = (rows: Bar[]) =>
  `<ul class="bars">${rows
    .map(
      (r) =>
        `<li${r.tone ? ` class="${r.tone}"` : ""}><span>${escape(r.name)}</span><i>${(r.parts ?? [[r.share ?? 0, r.colour ?? "var(--c)"] as [number, string]])
          .map(([share, colour]) => `<s style="width:${(share * 100).toFixed(2)}%;--k:${colour}"></s>`)
          .join("")}</i><b>${escape(r.value)}</b></li>`,
    )
    .join("")}</ul>`;
export const key = (items: [text: string, colour: string][]) => items.map(([text, colour]) => `<span style="--k:${colour}">${text}</span>`).join("");
