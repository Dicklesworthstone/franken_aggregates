/**
 * Photographs the built site in Chrome: the hero's still pictures (media/yard*.jpg), and a link preview
 * for the page, each live demo and each chapter, at 1200x630 for Open Graph (media/share/<id>.jpg) and
 * 1200x600 for X (media/share/<id>-x.jpg). Each preview is the page's own figure, running, at poster
 * size, so every number in one is the engine's.
 *
 *   bun run build && bun src/share.ts [yard] [home] [demo and chapter ids...] && bun run build
 *
 * CHROME picks the browser binary.
 */
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Browser, type Page } from "playwright-core";
import { checks, demos } from "./demos";
import { chapters } from "./home";
import { host, mark } from "./layout";
import { machines } from "./machines";
import { title, type Chapter } from "./parts";
import { serve } from "./serve";

const media = resolve(import.meta.dir, "../media");
const chrome = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const only = new Set(process.argv.slice(2));
const wanted = (id: string) => !only.size || only.has(id);
mkdirSync(join(media, "share"), { recursive: true });
const SIZES = [["", 630], ["-x", 600]] as const;

/** How a chapter's figure sits in its preview: a scene fills the card behind the words, a chart gets a panel. */
interface Art {
  /** The figure, and the part of it to show. */
  fig: string;
  part: string;
  /** A scene: where its left edge falls. It runs to the right edge and fades out behind the words. */
  from?: number;
  /** A chart: the width it is laid out at before it is scaled to fill its panel. */
  lay?: number;
  set?: [name: string, value: number][];
  /** The button of the figure's own that picks the view. */
  look?: string;
  /** A heading for the panel, where the figure's own finding is about one detail. */
  head?: string;
  wait?: number;
  /** Shoots when the scene's own clock is between these, ms. */
  clock?: readonly [from: number, to: number];
  css?: string;
  /** Which of the chapter's tiles are bad news. */
  bad?: number[];
  /** Tile labels that need more said, since a preview has no room for the tile's note. */
  say?: Record<number, string>;
  /** How wide the headline may run. */
  words?: number;
}
const ART: Record<string, Art> = {
  blast: { fig: "shot", part: ".scene", from: 330, set: [["scatter", 1]], clock: [150, 185], css: ".pc-art .lens{display:none!important}.pc-art .scene{top:88px!important;-webkit-mask-image:linear-gradient(90deg,transparent,#000 34%),linear-gradient(180deg,transparent 3.5%,#000 17%)!important;-webkit-mask-composite:source-in!important;mask-composite:intersect!important}", bad: [2], say: { 0: "Limit at 500 ft" }, words: 440 },
  plant: {
    fig: "bottleneck",
    part: ".scene",
    from: 380,
    look: "truck",
    wait: 6000,
    words: 540,
    say: { 1: "Tons a year it adds" },
    css: ".pc-art .fig-body>.plant-view{display:block!important;position:static!important;margin:0!important;border:0!important}.pc-art .plant-view>:not(.scene),.pc-art .pin{display:none!important}",
  },
  stockpile: { fig: "bell", part: ".scene", from: 400, css: ".pc-art .lens{display:none}", say: { 0: "Happens by error alone", 2: "Sellable once blended" }, words: 600 },
  haul: { fig: "reach", part: ".reach-view", from: 470, words: 520 },
  price: { fig: "mix", part: ".mix-view", lay: 440, bad: [2], say: { 1: "Same product, both years" } },
  decide: { fig: "worth", part: ".worth-view", lay: 400, say: { 0: "Worth if 95% accurate", 1: "Worth if 80% accurate", 2: "Worth if it’s late" }, css: ".pc-art .regrets{display:none!important}" },
  practice: {
    fig: "cheats",
    part: ".cheat-view",
    lay: 380,
    say: { 1: "Could fail after 60 runs", 2: "After 300 clean runs" },
    // The seven that fit on a line each.
    css: ".pc-art .cheats{display:grid!important;grid-template-columns:1fr!important;gap:4px!important}.pc-art .cheats li{display:none}.pc-art .cheats li:is(:nth-child(1),:nth-child(2),:nth-child(5),:nth-child(9),:nth-child(12),:nth-child(17),:nth-child(20)){display:block}.pc-art .cheats button{font-size:18px!important;min-height:0!important;padding:5px 12px!important;opacity:1!important;color:#fffdf6!important}.pc-art .cheat-view>:not(.cheats){display:none!important}",
  },
  agents: {
    fig: "refusals",
    part: ".refusal-view",
    head: "Every square is a reason to refuse, and *each has a code*",
    lay: 460,
    // One square for each refusal, in one field.
    css: ".pc-art .refusal-view{display:flex!important;flex-wrap:wrap;gap:5px!important}.pc-art .refusal-view :is(div,ul,li){display:contents!important}.pc-art .refusal-view p{display:none!important}.pc-art .refusal-view button{width:22.7px!important;height:22.7px!important;min-width:0!important;min-height:0!important;border-radius:5px!important}",
  },
  outside: { fig: "rail", part: ".rail-view", lay: 420, say: { 0: "If the quarry makes little", 1: "If it makes a lot", 2: "The answer flips at" } },
};

const server = serve(0);
const base = `http://localhost:${server.port}`;
const open = async (browser: Browser, width: number, height: number, scale: number) => {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale });
  await page.goto(base, { waitUntil: "load" });
  return page;
};
/** Taken at twice the size and scaled down, which keeps thin lines and small type clean. */
async function shrink(browser: Browser, page: Page, h: number, file: string) {
  const png = (await page.screenshot({ type: "png" })).toString("base64");
  const small = await browser.newPage({ viewport: { width: 1200, height: h }, deviceScaleFactor: 1 });
  await small.setContent(`<body style="margin:0;background:#0a0a08"><img src="data:image/png;base64,${png}" style="display:block;width:1200px;height:${h}px">`);
  await small.locator("img").evaluate((el: HTMLImageElement) => el.decode());
  await small.screenshot({ path: join(media, "share", file), type: "jpeg", quality: 90 });
  await small.close();
}

/** The long view from rock to road, which the page shows until its live copy is ready. */
async function strip(browser: Browser) {
  const page = await open(browser, 1440, 900, 1.8);
  const scene = page.locator(".road-scene");
  await scene.scrollIntoViewIfNeeded();
  await page.waitForSelector(".road-scene.lit");
  await page.waitForTimeout(4000);
  await page.addStyleTag({ content: ".top,.road-scene ol{visibility:hidden!important}.road-wrap{border:0!important;border-radius:0!important}" });
  await scene.screenshot({ path: join(media, "strip.jpg"), type: "jpeg", quality: 76 });
  await page.close();
}

async function yard(browser: Browser) {
  for (const [file, w, h, scale] of [["yard.jpg", 1440, 900, 1.2], ["yard-small.jpg", 820, 1180, 1.2]] as const) {
    const page = await open(browser, w, h, scale);
    await page.waitForSelector(".hero.lit");
    await page.waitForTimeout(2500);
    // Only the picture: everything laid over it is hidden, in place.
    await page.addStyleTag({ content: ".top,.hero-copy,.yard-pins,.console-wrap{visibility:hidden!important}.stage::after,.stage::before{display:none!important}" });
    await page.locator(".stage").screenshot({ path: join(media, file), type: "jpeg", quality: 66 });
    await page.close();
  }
}

/** The frame every preview shares: brand, address, headline, tiles, corner ticks and the base line. */
const FRAME = `
.top,.end,.finder{display:none!important}
html{scroll-behavior:auto!important}
body{width:1200px;height:var(--h);min-height:0!important;overflow:hidden!important;background:#0a0a08}
.poster-card{position:fixed;inset:0;z-index:60;width:1200px;height:var(--h);overflow:hidden;pointer-events:none;color:#fffdf6}
.poster-card.solid{background:radial-gradient(760px 560px at 86% 34%,color-mix(in srgb,var(--c) 17%,transparent),transparent),radial-gradient(620px 420px at 0 0,color-mix(in srgb,var(--c) 12%,transparent),transparent),#0a0a08}
.poster-card.solid::before{content:"";position:absolute;inset:0;background:linear-gradient(rgb(255 244 214/.045) 1px,transparent 1px) 0 -1px/48px 48px,linear-gradient(90deg,rgb(255 244 214/.045) 1px,transparent 1px) -1px 0/48px 48px;-webkit-mask-image:radial-gradient(900px 600px at 80% 30%,#000,transparent)}
.pc-shade{position:absolute;inset:0;background:linear-gradient(90deg,#0a0a08 0,rgb(10 10 8/.93) 26%,rgb(10 10 8/.5) 46%,transparent 64%),linear-gradient(0deg,rgb(10 10 8/.94) 0,rgb(10 10 8/.5) 22%,transparent 40%),linear-gradient(180deg,rgb(10 10 8/.72),transparent 20%)}
.pc-brand{position:absolute;left:56px;top:42px;display:flex;align-items:center;gap:13px;font:800 27px/1 var(--sans);letter-spacing:-.035em}
.pc-brand svg{width:42px;height:auto}.pc-brand path{opacity:1!important}
.pc-url{position:absolute;right:52px;top:38px;padding:9px 15px 10px;border:1px solid rgb(255 244 214/.24);border-radius:11px;background:rgb(12 11 9/.82);font:500 19px/1.2 var(--mono);letter-spacing:-.03em;color:#d8d1c2}.pc-url b{font-weight:600;color:color-mix(in srgb,var(--c) 78%,#fff)}
.pc-kick{position:absolute;left:58px;top:118px;display:flex;align-items:center;gap:13px;font:600 19px/1 var(--mono);letter-spacing:.13em;text-transform:uppercase;color:color-mix(in srgb,var(--c) 66%,#fff)}
.pc-kick i{width:11px;height:11px;border-radius:2px;transform:rotate(45deg);background:var(--c);box-shadow:0 0 0 5px color-mix(in srgb,var(--c) 26%,transparent),0 0 22px var(--c)}
.pc-title{position:absolute;left:54px;top:156px;margin:0;font:800 80px/.98 var(--sans);letter-spacing:-.055em;text-wrap:balance}
.pc-title em{font-style:normal;background:linear-gradient(98deg,color-mix(in srgb,var(--c) 58%,#fff),var(--c) 70%);-webkit-background-clip:text;background-clip:text;color:transparent;padding:0 .08em .12em 0;margin-right:-.08em;-webkit-box-decoration-break:clone;box-decoration-break:clone}
.pc-line{position:absolute;left:58px;font:500 23px/1.36 var(--sans);letter-spacing:-.015em;color:#d8d1c2}
.pc-tiles{position:absolute;left:56px;bottom:46px;display:flex;gap:12px;margin:0;padding:0;list-style:none}
.pc-tiles li{padding:13px 20px 14px;border:1px solid color-mix(in srgb,var(--c) 32%,rgb(255 244 214/.12));border-top:2px solid var(--c);border-radius:15px;background:linear-gradient(180deg,color-mix(in srgb,var(--c) 11%,transparent),transparent),rgb(13 12 9/.9)}
.pc-tiles small{display:block;font:500 15.5px/1.25 var(--mono);letter-spacing:-.01em;color:#cfc8b9;white-space:nowrap}
.pc-tiles b{display:block;margin-top:5px;font:800 38px/1 var(--sans);letter-spacing:-.05em;white-space:nowrap}
.pc-tiles .bad{border-top-color:#ff6f61}.pc-tiles .bad b{color:#ff8f82}
.pc-base{position:absolute;inset:auto 0 0;height:7px;background:linear-gradient(90deg,#ff8a3d,#d7ff3e,#f2c14e,#6fc8ff,#ff9e8a,#bda8ff,#6ee7b0,#5ce1d2,#9ab4ff)}
.pc-tick{position:absolute;width:20px;height:20px;border:solid rgb(255 244 214/.4);border-width:1.5px 0 0 1.5px;left:20px;top:20px}.pc-tick+.pc-tick{left:auto;right:20px;border-width:1.5px 1.5px 0 0}`;
const words = (o: { kick: string; head: string; path?: string; line?: string; tiles: string }) =>
  `<div class="pc-brand">${mark}FrankenAggregates</div><p class="pc-url">${host.replace("https://", "")}<b>${o.path ?? ""}</b></p><p class="pc-kick"><i></i>${o.kick}</p><h1 class="pc-title">${title(o.head)}</h1>${o.line ? `<p class="pc-line">${o.line}</p>` : ""}<ul class="pc-tiles">${o.tiles}</ul><i class="pc-tick"></i><i class="pc-tick"></i><i class="pc-base"></i>`;
const tile = (label: string, value: string, bad = false) => `<li${bad ? ' class="bad"' : ""}><small>${label}</small><b>${value}</b></li>`;
/** Shrinks the headline until it clears the tiles. */
const settle = (page: Page, wide: number, tall: number, most = 86) =>
  page.evaluate(
    ({ wide, tall, most }) => {
      const el = document.querySelector<HTMLElement>(".pc-title")!;
      el.style.width = `${wide}px`;
      let size = most;
      el.style.fontSize = `${Math.min(80, size)}px`;
      while (size > 44 && (el.scrollHeight > tall || el.scrollWidth > wide + 6)) el.style.fontSize = `${--size}px`;
      const line = document.querySelector<HTMLElement>(".pc-line");
      if (line) line.style.top = `${el.offsetTop + el.offsetHeight + 8}px`;
    },
    { wide, tall, most },
  );

async function home(browser: Browser) {
  const running = chapters.reduce((n, c) => n + (c.body.match(/badge on/g)?.length ?? 0), 0);
  for (const [tail, h] of SIZES) {
    const page = await open(browser, 1200, h, 2);
    await page.addStyleTag({
      content: `:root{--h:${h}px}${FRAME}
      .hero{min-height:${h}px!important;height:${h}px;padding:0!important;gap:0!important}.console-wrap,.pill,.hero .lede,.hero .cta{display:none!important}
      .hero-copy{position:absolute!important;left:0;top:0;margin:0!important;padding:0!important;visibility:hidden}.hero .d1{margin:156px 0 0 54px;width:480px;font-size:86px!important}
      .stage::after{background:linear-gradient(90deg,#0a0a08 0,rgb(10 10 8/.9) 24%,rgb(10 10 8/.45) 42%,transparent 58%),linear-gradient(0deg,rgb(10 10 8/.95) 0,rgb(10 10 8/.45) 22%,transparent 38%)!important}
      .pins-title{display:none}.yard-pins{z-index:61}.pin{padding:7px 14px!important}.pin small{font-size:15px!important}.pin b{font-size:19px!important}
      .poster-card{--c:#d7ff3e}.pc-title em{background:linear-gradient(98deg,#efffa8 0%,#d7ff3e 28%,#f2c14e 66%,#ff8a3d 100%);-webkit-background-clip:text;background-clip:text}`,
    });
    await page.evaluate(
      (html) => document.body.insertAdjacentHTML("beforeend", `<div class="poster-card">${html}</div>`),
      words({
        kick: "Quarry simulator",
        head: "Know what the *next ton* is worth.",
        line: "Open source, in Rust, for people who<br>make, haul and sell crushed stone.",
        tiles: tile("Premium’s margin", "$12.00") + tile("One more ton adds", "+$1.08") + tile("Models to try in the browser", String(running)),
      }),
    );
    await settle(page, 500, h - 384);
    await page.waitForSelector(".hero.lit");
    await page.evaluate(() => dispatchEvent(new Event("resize")));
    await page.waitForTimeout(2600);
    await shrink(browser, page, h, `home${tail}.jpg`);
    await page.close();
  }
}

async function card(browser: Browser, c: Chapter) {
  const art = ART[c.id]!;
  for (const [tail, h] of SIZES) {
    const page = await open(browser, 1200, h, 2);
    const fig = page.locator(`#fig-${art.fig}`);
    await fig.evaluate((el) => el.scrollIntoView({ block: "start", behavior: "instant" }));
    await fig.and(page.locator("[data-ready]")).waitFor();
    for (const [name, value] of art.set ?? []) {
      await fig.locator(`[data-range="${name}"] input`).evaluate((el: HTMLInputElement, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event("input", { bubbles: true }));
      }, value);
    }
    if (art.look) await fig.locator(`[data-seg="look"] [data-v="${art.look}"]`).evaluate((el: HTMLElement) => el.click());
    // The figure itself moves onto the card, still running, with only the wanted part showing.
    const scene = art.from !== undefined;
    const box = scene
      ? `.pc-art .fig{position:absolute;inset:0;margin:0;border:0;background:none;box-shadow:none;overflow:visible}.pc-art .fig-head{display:none!important}
      .pc-art ${art.part}{position:absolute!important;left:${art.from}px;top:0;width:${1200 - art.from!}px!important;max-width:none!important;height:${h}px!important;margin:0!important;border:0!important;border-radius:0!important;-webkit-mask-image:linear-gradient(90deg,transparent,#000 34%)}`
      : `.pc-art .fig{position:absolute;left:640px;top:106px;width:508px;height:${h - 270}px;margin:0;padding:20px 24px;border:1px solid color-mix(in srgb,var(--c) 40%,transparent);border-radius:22px;background:linear-gradient(180deg,color-mix(in srgb,var(--c) 9%,transparent),transparent 60%),rgb(15 14 11/.92);box-shadow:0 0 0 1px rgb(0 0 0/.5),0 26px 90px color-mix(in srgb,var(--c) 24%,transparent);overflow:hidden;display:flex;flex-direction:column;gap:12px}
      .pc-art .fig-head{display:block!important;padding:0!important;margin:0!important;border:0!important}.pc-art .fig-head :is(.hint,.tags){display:none!important}.pc-art .fig-head [data-finding]{font:750 21px/1.22 var(--sans)!important;letter-spacing:-.03em;max-width:none!important}
      .pc-art .fig-body{flex:1;position:relative!important;min-height:0}.pc-art ${art.part}{position:absolute!important;left:0;top:0;width:${art.lay}px!important;max-width:none!important;margin:0!important;transform-origin:0 0}`;
    await page.addStyleTag({
      content: `:root{--h:${h}px}${FRAME}
      .pc-art{position:absolute;inset:0}.pc-art .fig::before,.pc-art .fig::after{display:none!important}
      .pc-art .fig>:not(.fig-body,.fig-head),.pc-art .fig-body>:not(${art.part}){display:none!important}.pc-art .fig-body{display:block!important;padding:0!important;position:static}
      ${box}
      .pc-art .scene canvas,.pc-art .reach-view canvas{height:100%!important}.pc-art .glass{display:none!important}${art.css ?? ""}`,
    });
    await page.evaluate(
      ({ html, colour, id, scene, head }) => {
        document.body.insertAdjacentHTML("beforeend", `<div class="poster-card solid" style="--c:${colour}"><div class="pc-art"></div>${scene ? '<div class="pc-shade"></div>' : ""}${html}</div>`);
        document.querySelector(".pc-art")!.append(document.getElementById(id)!);
        if (head) document.querySelector(".pc-art [data-finding]")!.innerHTML = head;
      },
      {
        html: words({ kick: `${c.number}&nbsp; ${c.label}`, head: c.title, path: `/${c.id}`, tiles: c.tiles.map((t, i) => tile(art.say?.[i] ?? t.label, t.value, art.bad?.includes(i))).join("") }),
        colour: c.colour,
        id: `fig-${art.fig}`,
        scene,
        head: art.head && title(art.head),
      },
    );
    await settle(page, art.words ?? 555, h - 156 - 46 - 108 - 16);
    await page.waitForTimeout(art.wait ?? 1200);
    if (art.clock)
      await page.waitForFunction(
        ([from, to]) => {
          const said = document.querySelector(".pc-art [data-clock] b")!.textContent!;
          const ms = parseFloat(said) * (said.endsWith(" ms") ? 1 : 1000);
          return ms >= from && ms <= to;
        },
        art.clock,
        { timeout: 60_000 },
      );
    if (!scene) {
      await fig.locator(art.part).evaluate((el: HTMLElement) => {
        const room = el.parentElement!;
        const k = Math.min(room.clientWidth / el.offsetWidth, room.clientHeight / el.offsetHeight);
        el.style.transform = `translate(${(room.clientWidth - el.offsetWidth * k) / 2}px,${(room.clientHeight - el.offsetHeight * k) / 2}px) scale(${k})`;
      });
    }
    await shrink(browser, page, h, `${c.id}${tail}.jpg`);
    await page.close();
  }
}

/** How a live demo sits in its preview. The section itself moves onto the card, still running, and only `part` shows. */
interface Stage {
  kick: string;
  part: string;
  /** Where the part goes, and anything else it needs at this size. */
  css: (h: number) => string;
  /** The headline's width, its largest size and the lowest it may reach, measured up from the bottom edge. */
  words: number;
  size?: number;
  floor?: number;
  shade?: string;
  paper?: boolean;
  /** What to wait for, where it is not the section itself. */
  ready?: string;
  /** Run in the page once the demo is ready. */
  act?: string;
  /** What to wait for once the scene is on the card. */
  until?: string;
  /** Milliseconds for the scene to settle on the card. */
  wait?: number;
  /** Each value is read off the running demo when it starts with "[". */
  tiles: [label: string, value: string, bad?: boolean][];
}
const STAGES: Record<string, Stage> = {
  quarries: {
    kick: "Federal mine records, live",
    part: ".demo-scene",
    words: 450,
    size: 65,
    css: (h) => `.pc-art .demo-scene{inset:-26px auto auto 62px!important;width:1138px!important;height:${h}px!important;margin:0!important}`,
    shade: "linear-gradient(90deg,#070b10 0,rgb(7 11 16/.7) 30%,transparent 46%),linear-gradient(0deg,rgb(7 11 16/.95),transparent 24%)",
    tiles: [["Quarries and pits, open today", "[data-open]"], ["Best price landed in St. Louis", '[data-read="land"] b']],
  },
  machines: {
    kick: "The digital twin",
    part: ".dig-scene",
    ready: '[data-fig="dig"].lit',
    words: 600,
    size: 70,
    wait: 4000,
    // The loader on its way to the hopper with a full bucket.
    act: `{ const at = document.querySelector('[data-fig="dig"] input'); at.value = "15.6"; at.dispatchEvent(new Event("input", { bubbles: true })); }`,
    css: (h) => `.pc-art .fig{border:0!important;background:none!important;box-shadow:none!important}.pc-art .fig::before,.pc-art .fig::after{display:none!important}.pc-art .dig-scene{position:absolute!important;inset:0 -210px 0 auto!important;width:1140px!important;height:${h}px!important;-webkit-mask-image:linear-gradient(90deg,transparent,rgb(0 0 0/.35) 26%,#000 52%);mask-image:linear-gradient(90deg,transparent,rgb(0 0 0/.35) 26%,#000 52%)}.pc-art .dig-scene .glass{display:none!important}`,
    shade: "linear-gradient(0deg,rgb(10 10 8/.92),rgb(10 10 8/.4) 26%,transparent 42%)",
    tiles: [["Published figures in it", "[data-cited]"], ["Gages matched within 2×", "[data-within]"]],
  },
  truck: {
    kick: "Federal weight law, live",
    part: ".demo-scene",
    until: "[data-parked]",
    wait: 900,
    words: 1080,
    size: 66,
    floor: 366,
    css: (h) => `.pc-tiles{right:56px;justify-content:space-between}.pc-art .demo-scene{inset:0!important;height:${h}px!important;max-height:none!important;margin:0!important;background:none!important}`,
    shade: "linear-gradient(180deg,rgb(10 10 8/.9),rgb(10 10 8/.35) 34%,transparent 48%),linear-gradient(0deg,rgb(10 10 8/.35),transparent 20%)",
    tiles: [["Legal load", '[data-read="load"] b'], ["Loads for a lane-mile", '[data-read="trips"] b']],
  },
  filing: {
    kick: "Vulcan Materials, 2025",
    part: ".bands-view",
    words: 500,
    size: 76,
    floor: 250,
    paper: true,
    css: (h) => `.pc-art .bands-view{position:absolute;zoom:1.5;left:394px;top:70px;width:372px;height:${(h - 150) / 1.5}px;padding:18px 20px;border-radius:20px;background:#fffdf7;box-shadow:0 0 0 1px rgb(40 30 6/.12),0 40px 80px -40px rgb(60 44 10/.7)}.pc-art .bands-view svg{height:100%!important;width:100%!important}`,
    tiles: [["Tons, as printed", "226.8 million"], ["The only tonnages that fit every figure", "[data-answer] b"]],
  },
  road: {
    kick: "Government price data, live",
    part: ".demo-scene",
    words: 470,
    size: 72,
    css: (h) => `.pc-art .demo-scene{inset:0!important;height:${h}px!important;margin:0!important}`,
    shade: "linear-gradient(90deg,#0a0d11 0,rgb(10 13 17/.85) 26%,transparent 48%),linear-gradient(0deg,rgb(10 13 17/.95),transparent 26%)",
    tiles: [["A North Carolina lane-mile", '[data-read="total"] b'], ["The rock", '[data-read="stone"] b'], ["The trucks", '[data-read="haul"] b']],
  },
  ledger: {
    kick: "The project’s own ledger, live",
    part: ".pages",
    words: 1080,
    size: 78,
    floor: 380,
    act: `document.querySelector('.demo-ledger [data-range],.demo-ledger [data-seg="effort"] [data-v="2"]')?.click()`,
    css: (h) => `.pc-art .pages{position:absolute;left:0;top:${h - 372}px;width:1200px;margin:0!important;padding:0 56px!important;gap:26px!important;overflow:visible!important}.pc-art .page{flex:1 1 0!important}.pc-art .page button{min-height:158px!important}`,
    tiles: [["Tons sold twice", "0"], ["Page 1, forged and resealed", "Caught", true], ["Checked by", "A second program"]],
  },
  checks: {
    kick: "The test bench, live",
    part: ".suites",
    words: 470,
    size: 78,
    act: `document.querySelector(".bench [data-go]").click()`,
    css: (h) => `.pc-art .suites{position:absolute;left:566px;top:104px;width:588px;margin:0!important;gap:13px 18px!important;padding:22px 24px;border:1px solid color-mix(in srgb,var(--c) 40%,transparent);border-radius:22px;background:rgb(15 14 11/.92);transform-origin:0 0;align-content:space-between;height:${h - 150}px}.pc-art .suites li{flex:0 0 calc(25% - 14px)!important}.pc-art .suites li:last-child{flex:1 1 40%!important}.pc-art .suites p b{display:none}.pc-art .suites p{margin-bottom:6px!important;font-size:15px!important;white-space:nowrap}.pc-art .suites i{width:11.5px!important;height:11.5px!important}`,
    tiles: [["Known answers", "221"], ["Planted mistakes", "118"]],
  },
};

async function stage(browser: Browser, d: { id: string; title: string; colour: string }) {
  const art = STAGES[d.id]!;
  for (const [tail, h] of SIZES) {
    const page = await open(browser, 1200, h, 2);
    const root = page.locator(d.id === "checks" ? ".bench" : `#${d.id}`);
    await root.evaluate((el) => el.scrollIntoView({ block: "start", behavior: "instant" }));
    if (art.ready) {
      await page.locator(art.part).scrollIntoViewIfNeeded();
      await page.locator(art.ready).waitFor();
    } else await root.and(page.locator("[data-ready]")).waitFor();
    if (art.part === ".demo-scene") await page.waitForSelector(`#${d.id}.lit`);
    if (art.act) await page.evaluate(art.act);
    if (d.id === "checks") await page.waitForSelector(".bench.ran");
    const tiles = await page.evaluate(
      ({ id, tiles }) => tiles.map(([label, value, bad]) => [label, value.startsWith("[") ? document.querySelector(`#${id} ${value}`)!.textContent! : value, bad] as [string, string, boolean?]),
      { id: d.id, tiles: art.tiles },
    );
    const paper = `.poster-card.paper{color:#14110a;background:radial-gradient(760px 460px at 92% 0,#fbf6ea,transparent),linear-gradient(rgb(40 30 6/.05) 1px,transparent 1px) 0 0/100% 34px,#ece4d2}.paper .pc-kick{color:#4b5a14}.paper .pc-kick i{background:#6d8a00;box-shadow:0 0 0 5px rgb(109 138 0/.22)}.paper .pc-url{color:#3d3729;background:rgb(255 253 246/.8);border-color:rgb(40 30 6/.24)}.paper .pc-url b{color:#4b5f00}.paper .pc-title em{background:linear-gradient(96deg,#3f5200,#6d8a00);-webkit-background-clip:text;background-clip:text}.paper .pc-tick{border-color:rgb(40 30 6/.4)}.paper .pc-tiles{flex-direction:column;align-items:flex-start}.paper .pc-tiles li{background:#14130d;border-color:#14130d;border-top-color:#d7ff3e;color:#e4ff7a}`;
    await page.addStyleTag({
      content: `:root{--h:${h}px}${FRAME}${paper}
      .pc-art,.pc-art>*{position:absolute!important;inset:0!important;margin:0!important;padding:0!important;border:0!important;background:none!important;box-shadow:none!important;overflow:visible!important;isolation:auto}
      .pc-art *:not(${art.part},${art.part} *):not(:has(${art.part})){display:none!important}
      .pc-art :has(${art.part}){position:static!important;display:block!important;max-width:none!important;margin:0!important;padding:0!important}
      .pc-art ${art.part}{z-index:0!important}.pc-art .demo-scene::after{display:none!important}
      .pc-shade{background:${art.shade ?? "none"}}${art.css(h)}`,
    });
    await page.evaluate(
      ({ html, colour, sel, paper }) => {
        document.body.insertAdjacentHTML("beforeend", `<div class="poster-card ${paper ? "paper" : "solid"}" style="--c:${colour}"><div class="pc-art"></div><div class="pc-shade"></div>${html}</div>`);
        document.querySelector(".pc-art")!.append(document.querySelector(sel)!);
        dispatchEvent(new Event("resize"));
      },
      { html: words({ kick: art.kick, head: d.title, path: `/${d.id}`, tiles: tiles.map(([label, value, bad]) => tile(label, value, bad)).join("") }), colour: d.colour, sel: d.id === "checks" ? ".bench" : `#${d.id}`, paper: !!art.paper },
    );
    await settle(page, art.words, h - 156 - (art.floor ?? 170), art.size);
    if (art.until) await page.waitForSelector(art.until, { state: "attached", timeout: 60_000 });
    await page.waitForTimeout(art.wait ?? (art.part === ".demo-scene" ? 5200 : 1400));
    await shrink(browser, page, h, `${d.id}${tail}.jpg`);
    await page.close();
  }
}

const browser = await chromium.launch({ executablePath: chrome, args: ["--use-angle=metal", "--ignore-gpu-blocklist"] });
try {
  if (wanted("yard")) await yard(browser);
  if (wanted("strip")) await strip(browser);
  if (wanted("home")) await home(browser);
  const stages = [...demos, machines, { ...checks, colour: "#d7ff3e" }].filter((d) => wanted(d.id));
  for (let i = 0; i < stages.length; i += 3) await Promise.all(stages.slice(i, i + 3).map((d) => stage(browser, d)));
  const cards = chapters.filter((c) => wanted(c.id));
  for (let i = 0; i < cards.length; i += 3) await Promise.all(cards.slice(i, i + 3).map((c) => card(browser, c)));
} finally {
  await browser.close();
  void server.stop(true);
}
