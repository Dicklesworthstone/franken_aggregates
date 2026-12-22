/**
 * Photographs the built site in Chrome: the hero's still pictures (media/yard*.jpg) and one 1200x630
 * share image for the page and for each chapter (media/share/<id>.jpg). The figures are live when the
 * picture is taken, so every number in a share image is the engine's.
 *
 *   bun run build && bun src/share.ts [yard] [home] [chapter ids...] && bun run build
 *
 * CHROME picks the browser binary.
 */
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Browser } from "playwright-core";
import { chapters } from "./home";
import { mark } from "./layout";
import { title, type Chapter } from "./parts";
import { serve } from "./serve";

const media = resolve(import.meta.dir, "../media");
const chrome = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const only = new Set(process.argv.slice(2));
const wanted = (id: string) => !only.size || only.has(id);
mkdirSync(join(media, "share"), { recursive: true });

/** What to do to a figure before its picture is taken: sliders to set, or something to press. */
const POSE: Record<string, { set?: [name: string, value: number][]; press?: string }> = {
  blast: { set: [["scatter", 1.6]] },
  plant: { press: "[data-solve]" },
  practice: { press: '[data-toggle="checks"]' },
};

const server = serve(0);
const base = `http://localhost:${server.port}`;
const open = async (browser: Browser, width: number, height: number, scale: number) => {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale });
  await page.goto(base, { waitUntil: "load" });
  return page;
};

async function yard(browser: Browser) {
  for (const [file, w, h, scale] of [["yard.jpg", 1440, 900, 1.5], ["yard-small.jpg", 820, 1180, 1.5]] as const) {
    const page = await open(browser, w, h, scale);
    await page.waitForSelector(".hero.lit");
    await page.waitForTimeout(2500);
    // Only the picture: everything laid over it is hidden, in place.
    await page.addStyleTag({ content: ".top,.hero-copy,.yard-pins,.console-wrap{visibility:hidden!important}.stage::after,.stage::before{display:none!important}" });
    await page.locator(".stage").screenshot({ path: join(media, file), type: "jpeg", quality: 74 });
    await page.close();
  }
}

async function home(browser: Browser) {
  const page = await open(browser, 1200, 630, 1);
  await page.addStyleTag({
    content: `.top,.hero .cta,.hero .pill,.console-wrap{display:none!important}.hero .lede{position:absolute;left:56px;width:510px;visibility:hidden}.hero{min-height:630px!important;height:630px;padding:0!important}
      .hero-copy{position:absolute;left:0;top:0;height:630px;display:grid;align-content:center;padding:0 0 0 56px!important;margin:0!important}
      .hero .d1{font-size:78px!important;max-width:520px!important}.pins-title{top:44px!important;right:48px!important}
      .card-brand{position:absolute;left:56px;top:46px;display:flex;align-items:center;gap:12px;font:800 25px var(--display);font-stretch:108%;letter-spacing:-.03em;color:#fffdf6}.card-brand svg{width:40px}.card-brand path{opacity:1!important}
      .card-line{position:absolute;left:58px;bottom:50px;max-width:470px;font:500 23px/1.4 var(--sans);color:#d0c9ba}`,
  });
  await page.evaluate((m) => {
    document.querySelector(".hero")!.insertAdjacentHTML("beforeend", `<div class="card-brand">${m}FrankenAggregates</div><p class="card-line">An open-source simulator for running a crushed stone, sand and gravel business.</p>`);
  }, mark);
  await page.waitForSelector(".hero.lit");
  await page.waitForTimeout(2600);
  await page.screenshot({ path: join(media, "share/home.jpg"), type: "jpeg", quality: 88 });
  await page.close();
}

async function card(browser: Browser, c: Chapter) {
  const page = await open(browser, 1440, 1000, 2);
  const fig = page.locator(`#${c.id} .fig`, { has: page.locator(c.shot.crop) });
  await fig.evaluate((el) => el.scrollIntoView({ block: "start", behavior: "instant" }));
  await fig.and(page.locator("[data-ready]")).waitFor();
  const pose = POSE[c.id];
  for (const [name, value] of pose?.set ?? []) {
    await fig.locator(`[data-range="${name}"] input`).evaluate((el: HTMLInputElement, v) => {
      el.value = String(v);
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }, value);
  }
  if (pose?.press) await fig.locator(pose.press).click();
  await page.waitForTimeout(2200);
  const view = fig.locator(c.shot.crop);
  const box = (await view.boundingBox())!;
  const shot = (await view.screenshot({ type: "png" })).toString("base64");
  // The card borrows the site's own page for its fonts and colors.
  await page.setViewportSize({ width: 1200, height: 630 });
  await page.evaluate(
    ({ html, colour }) => {
      document.body.innerHTML = html;
      document.body.style.cssText = `--c:${colour};width:1200px;height:630px;min-height:0;overflow:hidden;position:relative;background:radial-gradient(900px 620px at 100% 0,color-mix(in srgb,${colour} 20%,#0a0a08),#0a0a08 72%)`;
      scrollTo(0, 0);
    },
    {
      colour: c.colour,
      html: `<style>.k{position:absolute;left:56px;top:48px;display:flex;align-items:center;gap:12px;font:800 25px var(--display);font-stretch:108%;letter-spacing:-.03em;color:#fffdf6}.k svg{width:40px}.k path{opacity:1!important}
        .t{position:absolute;left:56px;top:132px;width:480px;font:800 53px/1.02 var(--display);font-stretch:107%;letter-spacing:-.045em;color:#fffdf6;text-wrap:balance}.t em{font-style:normal;color:var(--c)}
        .l{position:absolute;left:58px;bottom:50px;width:440px;font:500 21.5px/1.42 var(--sans);color:#d0c9ba;text-wrap:pretty}
        .p{position:absolute;left:576px;top:50%;transform:translateY(-50%);width:700px;padding:26px;border-radius:26px;background:#14130f;border:1px solid rgb(255 244 214/.2);box-shadow:0 30px 90px rgb(0 0 0/.6)}.p img{display:block;width:100%;border-radius:12px}</style>
        <div class="k">${mark}FrankenAggregates</div><h1 class="t">${title(c.title)}</h1><p class="l">${c.shot.line}</p><div class="p"><img alt="" src="data:image/png;base64,${shot}" width="${box.width}" height="${box.height}" style="height:auto"></div>`,
    },
  );
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(media, `share/${c.id}.jpg`), type: "jpeg", quality: 88 });
  await page.close();
}

const browser = await chromium.launch({ executablePath: chrome, args: ["--use-angle=metal", "--ignore-gpu-blocklist"] });
try {
  if (wanted("yard")) await yard(browser);
  if (wanted("home")) await home(browser);
  const cards = chapters.filter((c) => wanted(c.id));
  for (let i = 0; i < cards.length; i += 3) await Promise.all(cards.slice(i, i + 3).map((c) => card(browser, c)));
} finally {
  await browser.close();
  void server.stop(true);
}
