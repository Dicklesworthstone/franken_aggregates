/** The gaps that measurement error makes on its own, and where this month's gap falls among them. */
import { latest } from "../client/engine";
import { pileRequest } from "../client/open";
import type { Pile } from "../client/ops";
import type { Scan } from "./_pile3d";
import { $, clamp, failed, finding, fmt, INK, judge, mix, onWidth, range, reader, script, stage } from "./lib";
import { draw, HALO, line, n, path, text } from "./_svg";

const REACH = 21000;
/** Two-sided 1%: beyond this many standard deviations, error alone is a poor explanation. */
const Z = 2.5758;

export default function (root: HTMLElement) {
  const view = $(root, ".bell-view");
  const el = $<SVGSVGElement>(view, "svg");
  const detect = reader(root, "detect");
  const ship = reader(root, "ship");
  const verdict = judge(root);
  const title = finding(root);
  const scene = $(root, "[data-scene]");
  const shell = $(root, "[data-shell]");
  let scan: Scan | undefined;
  let w = 0;
  let pile: Pile | undefined;

  const ask = latest("pile", (reply) => {
    if (!reply.ok) return failed(root, reply.error);
    pile = reply.data;
    const p = Number(pile.p);
    const share = p >= 0.0995 ? `${fmt(p * 100)}%` : p >= 0.001 ? `${fmt(p * 100, 1)}%` : "less than 0.1%";
    detect(`${fmt(pile.detectable)} tons`);
    ship(`±${fmt(pile.ship_sd)} tons`);
    if (gap.value === 0) verdict("yes", "The books close", "Tons made, shipped and piled agree exactly this month.");
    else if (pile.agrees) verdict("maybe", "Can’t tell", `Measurement error alone produces a gap this big ${share} of the time.`);
    else verdict("no", "Stone is missing", `Error alone would do this ${share} of the time. Go and look for it.`);
    title(gap.value ? `Error alone makes a ${fmt(gap.value)}-ton gap *${share}* of the time` : "No gap at all: *the books close*");
    scan?.set(survey.value, gap.value, !pile.agrees);
    paint();
  });
  const send = () => {
    shell.textContent = `±${fmt(survey.value)} tons`;
    scan?.set(survey.value, gap.value, pile ? !pile.agrees : false);
    paint();
    ask(pileRequest(gap.value, survey.value, moisture.value) as never);
  };
  const gap = range(root, "gap", (v) => `${fmt(v)} tons`, send);
  const survey = range(root, "survey", (v) => `±${fmt(v)} tons`, send);
  const moisture = range(root, "moisture", (v) => `±${v} points`, send);

  function paint() {
    if (!w || !pile) return;
    const small = w < 520;
    const h = Math.round(clamp(w * 0.56, 230, 384));
    const base = h - 34;
    const top = 40;
    const sd = Number(pile.sd);
    const x = (tons: number) => mix(6, w - 6, (tons + REACH) / (2 * REACH));
    // Steadier instruments make a taller, narrower curve.
    const y = (tons: number) => base - (base - top - 14) * Math.min(1, (1700 / sd) ** 0.4) * Math.exp(-0.5 * (tons / sd) ** 2);
    const area = (a: number, b: number) => {
      const pts: [number, number][] = [[x(a), base]];
      for (let k = 0; k <= 90; k++) pts.push([x(mix(a, b, k / 90)), y(mix(a, b, k / 90))]);
      pts.push([x(b), base]);
      return path(pts, true);
    };
    const edge = Z * sd;
    const mark = x(gap.value);
    const real = !pile.agrees;
    const tone = real ? INK.no : "#fffdf6";
    const right = gap.value > REACH * 0.45;
    const ticks = (small ? [-10000, 0, 10000, 20000] : [-20000, -10000, 0, 10000, 20000])
      .map((v) => text(clamp(x(v), 24, w - 24), h - 10, v === 0 ? "no gap" : `${v > 0 ? "+" : ""}${fmt(v)}`, 'text-anchor="middle" class="n"', INK.muted, 12))
      .join("");
    draw(
      el,
      w,
      h,
      `<defs><linearGradient id="bell" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f2c14e" stop-opacity=".8"/><stop offset="1" stop-color="#f2c14e" stop-opacity=".16"/></linearGradient></defs>
<rect x="${n(x(edge))}" y="${top - 12}" width="${n(Math.max(0, w - x(edge)))}" height="${n(base - top + 12)}" fill="rgba(255,111,97,.1)"/><rect x="0" y="${top - 12}" width="${n(Math.max(0, x(-edge)))}" height="${n(base - top + 12)}" fill="rgba(255,111,97,.1)"/>
<path d="${area(-REACH, REACH)}" fill="url(#bell)"/>
${line(x(edge), top - 12, x(edge), base, "rgba(255,111,97,.65)", 'stroke-dasharray="4 5" stroke-width="1.5"')}${line(x(-edge), top - 12, x(-edge), base, "rgba(255,111,97,.65)", 'stroke-dasharray="4 5" stroke-width="1.5"')}
${edge < REACH * 0.8 ? text(w - 8, top - 22, small ? "Real loss" : "Too big to be error", 'text-anchor="end" font-weight="600"', INK.no) : ""}
${text(x(-sd * 1.15) - 8, y(-sd * 1.15) - 4, "Error alone", `text-anchor="end" font-weight="650" ${HALO}`, "#f2c14e", small ? 12.5 : 14)}
${line(0, base, w, base)}
${line(mark, top - 4, mark, base, tone, 'stroke-width="3" stroke-linecap="round"')}<circle cx="${n(mark)}" cy="${n(base)}" r="6" fill="${tone}"/>
${text(mark + (right ? -10 : 10), top + 8, `${fmt(gap.value)} tons missing`, `text-anchor="${right ? "end" : "start"}" font-weight="700" ${HALO}`, tone, small ? 13.5 : 15)}
${ticks}`,
    );
  }
  onWidth(view, (width) => {
    w = width;
    paint();
  });
  send();
  void stage(scene, async () => {
    const { scan: build } = await script(() => import("./_pile3d"));
    scan = await build(scene, $<HTMLCanvasElement>(scene, "canvas"));
    scan.set(survey.value, gap.value, pile ? !pile.agrees : false);
    return scan;
  });
}
