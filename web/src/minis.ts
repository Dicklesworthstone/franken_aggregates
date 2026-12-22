/** The small charts on the eight question cards. Each is drawn at build time from the engine's answers. */
const W = 280;
const H = 92;
const f = (v: number) => (Math.round(v * 10) / 10).toString();
const svg = (label: string, inner: string) => `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${label}">${inner}</svg>`;
const rect = (x: number, y: number, w: number, h: number, fill: string, more = "") => `<rect x="${f(x)}" y="${f(y)}" width="${f(Math.max(0, w))}" height="${f(Math.max(0, h))}" fill="${fill}" ${more}/>`;
const text = (x: number, y: number, s: string, more = "", fill = "#a69e8d") => `<text x="${f(x)}" y="${f(y)}" fill="${fill}" font-size="11" ${more}>${s}</text>`;
const line = (x1: number, y1: number, x2: number, y2: number, stroke: string, more = "") => `<line x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" stroke="${stroke}" ${more}/>`;
const FAINT = "rgb(255 244 214 / .13)";
const RULE = "rgb(255 244 214 / .2)";
const PRODUCT = ["#f3e7cf", "#d08d5b", "#f2c14e", "#8ca3b8"];
const NO = "#ff6f61";
const GO = "#d7ff3e";

/** Each product's margin as an outline, and what one more ton adds as the fill. */
export function nextTon(names: readonly string[], margin: readonly number[], ton: number[]) {
  const y = (v: number) => H - 18 - (v / 12) * (H - 30);
  return svg(
    "Each product’s margin, and what one more ton of it adds.",
    names
      .map((name, i) => {
        const x = 6 + i * 70;
        return `${rect(x, y(margin[i]!), 52, H - 18 - y(margin[i]!), "none", `stroke="${PRODUCT[i]}" stroke-opacity=".55" stroke-dasharray="3 3" rx="4"`)}${rect(x, y(ton[i]!), 52, Math.max(2, H - 18 - y(ton[i]!)), PRODUCT[i]!, 'rx="4"')}${text(x + 26, H - 4, name === "Intermediate" ? "Interm." : name, 'text-anchor="middle"')}`;
      })
      .join(""),
  );
}

/** Two holes 10 ms apart, each free to fire inside its band, and one 8 ms window that touches both. */
export function twoHoles(scatter: number) {
  const x = (ms: number) => 40 + (ms + 3) * 12.500;
  const hole = (t: number) => `${rect(x(t - scatter), 20, scatter * 25, 44, "#ff8a3d", 'opacity=".28" rx="3"')}${rect(x(t) - 3, 20, 6, 44, "#0d0c09")}${rect(x(t) - 3, 38, 6, 26, "#ff8a3d", 'rx="2"')}`;
  return svg(
    "Two holes ten milliseconds apart. With one millisecond of scatter, an eight-millisecond window can hold both.",
    `${rect(0, 20, W, 44, "#241d16", 'rx="6"')}${hole(0)}${hole(10)}${rect(x(1), 14, 100, 56, "none", `stroke="${NO}" stroke-width="2" rx="6"`)}${text(x(5), 10, "one 8 ms window", 'text-anchor="middle" font-weight="650"', NO)}${text(x(0), H - 6, "0 ms", 'text-anchor="middle" class="n"')}${text(x(10), H - 6, "10 ms", 'text-anchor="middle" class="n"')}`,
  );
}

/** The gaps error alone makes, and this month's. */
export function gap(sd: number, tons: number) {
  const x = (t: number) => W / 2 + (t / 11500) * (W / 2);
  const y = (t: number) => H - 18 - 62 * Math.exp(-0.5 * (t / sd) ** 2);
  const pts = Array.from({ length: 81 }, (_, i) => -11500 + i * 287.5);
  const edge = 2.5758 * sd;
  return svg(
    "The spread of gaps that measurement error makes on its own, with a 2,000-ton gap well inside it.",
    `<path d="M0 ${H - 18}${pts.map((t) => `L${f(x(t))} ${f(y(t))}`).join("")}L${W} ${H - 18}Z" fill="#f2c14e" opacity=".5"/>${rect(x(edge), 10, W - x(edge), H - 28, NO, 'opacity=".2"')}${rect(0, 10, x(-edge), H - 28, NO, 'opacity=".2"')}${line(0, H - 18, W, H - 18, RULE)}${line(x(tons), 8, x(tons), H - 18, "#fffdf6", 'stroke-width="2.500"')}${text(x(tons) + 6, 18, "this month", 'font-weight="650"', "#fffdf6")}${text(2, H - 4, "real loss")}${text(W / 2, H - 4, "error alone", 'text-anchor="middle"')}${text(W - 2, H - 4, "real loss", 'text-anchor="end"')}`,
  );
}

/** Gate price and haul, stacked, for two quarries. */
export function landed(quotes: { name: string; gate: number; total: number; colour: string }[]) {
  const x = (v: number) => 22 + (v / 27) * (W - 22);
  return svg(
    "Two quotes. The quarry with the lower gate price costs more once the truck is paid.",
    quotes
      .map((q, i) => {
        const y = 10 + i * 40;
        return `${text(0, y + 18, q.name, 'font-weight="700"', q.colour)}${rect(x(0), y, x(q.gate) - x(0) - 1.500, 28, q.colour, 'rx="4"')}${rect(x(q.gate), y, x(q.total) - x(q.gate), 28, q.colour, 'opacity=".34" rx="4"')}${text(x(0) + 8, y + 18, "gate", 'font-weight="650"', "#14130f")}${text(x(q.gate) + 8, y + 18, "truck", 'font-weight="600"', "#f4efe4")}`;
      })
      .join(""),
  );
}

/** Two years of sales: width is tons, height is price, the solid cap is margin. */
export function mixShift(prices: readonly number[], costs: readonly number[], was: number, now: number, move: number, average: [number, number]) {
  const base = H - 16;
  const y = (v: number) => base - (v / 27) * (base - 4);
  const year = (x0: number, dear: number, by: number, avg: number, name: string) => {
    let x = x0;
    const blocks = prices.map((p, i) => {
      const w = (126 * (i ? dear : 100 - dear)) / 100;
      const out = `${rect(x, y(costs[i]!), w - 1.500, base - y(costs[i]!), PRODUCT[i ? 2 : 3]!, 'opacity=".25"')}${rect(x, y(p + by), w - 1.500, y(costs[i]!) - y(p + by), PRODUCT[i ? 2 : 3]!)}`;
      x += w;
      return out;
    });
    return `${blocks.join("")}${line(x0 - 3, y(avg), x0 + 128, y(avg), "#fffdf6", 'stroke-width="2"')}${text(x0, H - 3, name)}`;
  };
  return svg("Sales by product in two years. The average price line rises while the margin caps get thinner.", year(3, was, 0, average[0], "Last year") + year(150, now, move, average[1], "This year"));
}

/** What the test is worth at each accuracy, with one accuracy marked. */
export function worthCurve(points: [accuracy: number, worth: number][], at: number) {
  const x = (a: number) => 4 + ((a - 60) / 40) * (W - 12);
  const y = (v: number) => H - 18 - (v / 200000) * (H - 28);
  const shown = points.filter(([a]) => a >= 60);
  return svg(
    "The most a test is worth against how often it is right. It is worth nothing until about 83 percent.",
    `${line(0, H - 18, W, H - 18, RULE)}<path d="M${f(x(60))} ${H - 18}${shown.map(([a, v]) => `L${f(x(a))} ${f(y(v))}`).join("")}L${f(x(100))} ${H - 18}Z" fill="#bda8ff" opacity=".22"/><path d="${shown.map(([a, v], i) => `${i ? "L" : "M"}${f(x(a))} ${f(y(v))}`).join("")}" fill="none" stroke="#bda8ff" stroke-width="2.500"/><circle cx="${f(x(at))}" cy="${H - 18}" r="6" fill="${NO}" stroke="#14130f" stroke-width="3"/>${text(x(at), H - 32, `${at}% right`, 'text-anchor="middle" font-weight="650"', "#fffdf6")}${text(4, H - 4, "60%", 'class="n"')}${text(W - 4, H - 4, "100%", 'class="n" text-anchor="end"')}`,
  );
}

/** One line, two answers: what the option is worth at each end of the range the records allow. */
export function twoAnswers(best: number, worst: number) {
  const y = (v: number) => 10 + ((best - v) / (best - worst)) * 62;
  const flip = 14 + (best / (best - worst)) * 252;
  return svg(
    "What the rail option is worth across the range of output the records allow. It starts positive and ends negative.",
    `<path d="M14 ${f(y(best))}L${f(flip)} ${f(y(0))}L14 ${f(y(0))}Z" fill="${GO}" opacity=".3"/><path d="M${f(flip)} ${f(y(0))}L266 ${f(y(worst))}L266 ${f(y(0))}Z" fill="#ff8a3d" opacity=".36"/>${line(4, y(0), W - 4, y(0), RULE)}${line(14, y(best), 266, y(worst), "#fffdf6", 'stroke-width="2.500"')}<circle cx="14" cy="${f(y(best))}" r="6" fill="${GO}" stroke="#14130f" stroke-width="3"/><circle cx="266" cy="${f(y(worst))}" r="6" fill="#ff8a3d" stroke="#14130f" stroke-width="3"/>${text(28, 18, "makes little", "", "#d0c9ba")}${text(248, H - 14, "makes a lot", 'text-anchor="end"', "#d0c9ba")}`,
  );
}

/** A hundred future runs, with the ones that could still fail picked out. */
export function hundred(rate: number) {
  const fail = rate * 100;
  return svg(
    "A hundred squares for the next hundred runs. About five of them could still fail.",
    Array.from({ length: 100 }, (_, i) => {
      const [c, r] = [i % 25, Math.floor(i / 25)];
      return rect(c * 11.200 + 1, 8 + r * 15, 8.600, 11, i < Math.floor(fail) ? "#ff8a3d" : i < fail ? "rgb(255 138 61 / .55)" : FAINT, 'rx="2"');
    }).join("") + text(1, H - 8, "the next hundred runs"),
  );
}
