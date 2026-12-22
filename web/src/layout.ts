import { icon } from "./parts";

export const origin = "https://franken-aggregates.com";
/** Where this build is served. Link previews are fetched from here; the canonical address is always `origin`. */
export const host = process.env.SITE_ORIGIN?.replace(/\/$/, "") || origin;
export const repo = "https://github.com/Dicklesworthstone/franken_aggregates";
export const planUrl = `${repo}/blob/main/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`;
export const readmeUrl = `${repo}#readme`;
export const evidenceUrl = `${repo}/blob/main/MOR_CASE.md`;
export const registry = (name: string) => `${repo}/blob/main/registries/${name}.toml`;
export const crateUrl = (name: string) => `${repo}/tree/main/crates/${name}`;
export const escape = (s: string) =>
  s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");

/** The mark: a stockpile in four courses. site.js fills it as the page scrolls. */
export const mark = `<svg class="mark" viewBox="0 0 40 32" aria-hidden="true"><path data-course="3" d="m20 3 5.2 6.4H14.8z"/><path data-course="2" d="m13.6 11h12.8l4 4.9H9.6z"/><path data-course="1" d="M8.4 17.5h23.2l4 4.9H4.4z"/><path data-course="0" d="M3.2 24h33.6L40 29H0z"/></svg>`;

export interface Share {
  /** 1200x630, for Open Graph. */
  og: string;
  /** 1200x600, for X. */
  x: string;
  alt: string;
}
export interface Shell {
  title: string;
  path: string;
  body: string;
  description?: string;
  /** The chapter links, and the footer's columns. */
  nav?: string;
  foot?: string;
  head?: string;
  /** The search index, fetched the first time it is needed. */
  index?: string;
  /** The id the page opens at: a chapter's own page is the whole site, opened at the chapter. */
  start?: string;
  share: Share;
  version: (file: string) => string;
}

export const tagline =
  "An open-source simulator and practice ground for running a crushed stone, sand and gravel business. It works out what one more ton, plant hour or test is worth, with exact math that runs in your browser.";

export function shell(o: Shell) {
  const description = o.description ?? tagline;
  const full = o.path === "/" ? o.title : `${o.title} · FrankenAggregates`;
  const meta = [
    ["og:type", "website"],
    ["og:site_name", "FrankenAggregates"],
    ["og:title", full],
    ["og:description", description],
    ["og:url", host + o.path],
    ["og:image", host + o.share.og],
    ["og:image:secure_url", host + o.share.og],
    ["og:image:type", "image/jpeg"],
    ["og:image:width", "1200"],
    ["og:image:height", "630"],
    ["og:image:alt", o.share.alt],
  ]
    .map(([k, v]) => `<meta property="${k}" content="${escape(v!)}">`)
    .join("");
  const twitter = [
    ["card", "summary_large_image"],
    ["title", full],
    ["description", description],
    ["image", host + o.share.x],
    ["image:width", "1200"],
    ["image:height", "600"],
    ["image:alt", o.share.alt],
  ]
    .map(([k, v]) => `<meta name="twitter:${k}" content="${escape(v!)}">`)
    .join("");
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="theme-color" content="#0a0a08"><title>${escape(full)}</title><meta name="description" content="${escape(description)}">${o.path === "/404/" ? '<meta name="robots" content="noindex">' : `<link rel="canonical" href="${origin + o.path}">`}${meta}${twitter}<link rel="icon" href="/icon.svg" type="image/svg+xml"><link rel="preload" href="/fonts/inter.woff2" as="font" type="font/woff2" crossorigin><link rel="preload" href="/fonts/mono.woff2" as="font" type="font/woff2" crossorigin><link rel="stylesheet" href="${o.version("/site.css")}">${o.head ?? ""}<script type="module" src="${o.version("/site.js")}"></script></head>
<body${o.start ? ` data-start="${o.start}"` : ""}${o.index ? ` data-index="${o.index}"` : ""}><a class="skip" href="#${o.start ?? "main"}">Skip to content</a><header class="top"><div class="bar"><a href="/" class="brand">${mark}<span>FrankenAggregates</span></a>${o.nav ? `<nav class="chapters" aria-label="Chapters">${o.nav}</nav>` : ""}<div class="tools">${o.index ? `<button type="button" class="btn sm find" data-find aria-label="Search this page" aria-haspopup="dialog">${icon("search")}<span>Search</span><kbd>/</kbd></button>` : ""}<a class="btn go sm hub" href="${repo}">GitHub${icon("out")}</a><details class="menu"><summary aria-label="Menu">${icon("menu")}</summary><nav aria-label="Menu">${o.nav ?? ""}<div class="menu-more"><a href="${planUrl}">The plan</a><a href="${readmeUrl}">README</a><a href="${repo}">GitHub</a></div></nav></details></div></div><span class="progress" aria-hidden="true"><i></i></span></header>
<main id="main">${o.body}</main><footer class="end"><div class="wrap"><div class="end-brand"><a href="/" class="brand">${mark}<span>FrankenAggregates</span></a><p>Every quarry, price and customer on this page is made up, except where a public source is linked. Nothing here is engineering, legal or investment advice.</p></div>${o.foot ?? ""}</div></footer></body></html>`;
}
