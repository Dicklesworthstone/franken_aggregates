/** Fifty states, coloured by what crushed stone brings at the plant or by how much of it they sell. */
import { short, usd } from "../money";
import { heat, perTonne, STATES } from "../states";
import { $, $$, finding, fmt, seg } from "./lib";

type Measure = "price" | "tons";
export default function (root: HTMLElement) {
  const buttons = $$<HTMLButtonElement>(root, "[data-state]");
  const card = $(root, "[data-state-card]");
  const ranks = $(root, "[data-ranks]");
  const title = finding(root);
  let picked = "NC";
  const rows = STATES.map(([code, name, , , kt, kusd]) => ({ code, name, tons: kt && kt * 1000, dollars: kusd && kusd * 1000, price: perTonne(kt, kusd) }));
  const by = (code: string) => rows.find((r) => r.code === code)!;
  const shown = (r: (typeof rows)[number], m: Measure) => (r[m] === null ? "–" : m === "price" ? usd(r.price!, 2) : `${fmt(r.tons! / 1e6, 1)}M`);

  function show(code: string) {
    picked = code;
    const r = by(code);
    for (const b of buttons) b.setAttribute("aria-pressed", String(b.dataset.state === code));
    card.innerHTML =
      r.price === null
        ? `<small>2025 estimate</small><b>${r.name}</b><dl><dt>Withheld by USGS to protect company data</dt><dd></dd></dl>`
        : `<small>2025 estimate</small><b>${r.name}</b><dl><dt>Price at the plant</dt><dd>${usd(r.price, 2)} a tonne</dd><dt>Sold or used</dt><dd>${fmt(r.tons! / 1e6, 1)} million tonnes</dd><dt>Value</dt><dd>${short(r.dollars!)}</dd></dl>`;
  }
  function colour(m: Measure) {
    for (const b of buttons) {
      const r = by(b.dataset.state!);
      const h = heat(r[m], m);
      b.style.setProperty("--h", h.toFixed(3));
      b.classList.toggle("hi", h > 0.52);
      $(b, "small").textContent = r[m] === null ? "–" : m === "price" ? `$${r.price!.toFixed(0)}` : fmt(r.tons! / 1e6);
    }
    const order = rows.filter((r) => r[m] !== null).sort((a, b) => b[m]! - a[m]!);
    const top = order[0]![m]!;
    const list = m === "price" ? [...order.slice(0, 3), ...order.slice(-3)] : order.slice(0, 6);
    ranks.innerHTML = `<p>${m === "price" ? "Three highest and three lowest" : "Six largest"}</p><ul class="bars">${list
      .map((r) => `<li><span>${r.name}</span><i><s style="width:${((r[m]! / top) * 100).toFixed(1)}%;--k:var(--c)"></s></i><b>${shown(r, m)}</b></li>`)
      .join("")}</ul>`;
    title(m === "price" ? "North Carolina’s stone averaged *$28.87* a tonne and Missouri’s $9.23" : `${order[0]!.name} sold the most, *${fmt(top / 1e6)} million tonnes*`);
  }
  for (const b of buttons) {
    b.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && show(b.dataset.state!));
    b.addEventListener("focus", () => show(b.dataset.state!));
    b.addEventListener("click", () => show(b.dataset.state!));
  }
  const measure = seg(root, "measure", (v) => colour(v as Measure));
  colour(measure.value as Measure);
  show(picked);
}
