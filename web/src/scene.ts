/** Rock to road: the whole business in one drawing, from the face to the job. Each stage is a group a card can light. */
import { rng } from "./figures/lib";

const GROUND = 300;
const lots = rng(21);
const f = (v: number) => (Math.round(v * 10) / 10).toString();

/** A stockpile in profile, with a scatter of stones on it. */
function pile(x: number, w: number, h: number, colour: string, coarse: number) {
  const stones = Array.from({ length: 46 }, () => {
    const u = lots();
    const across = lots() - 0.5;
    const y = GROUND - h * (1 - u) * 0.94;
    const px = x + w / 2 + across * w * u * 0.92;
    const r = coarse * (0.6 + lots() * 0.8);
    return `<path d="M${f(px - r)} ${f(y)}l${f(r * 0.7)} ${f(-r * 0.9)}l${f(r * 1.1)} ${f(r * 0.300)}l${f(r * 0.2)} ${f(r * 0.9)}z" fill="${lots() > 0.5 ? "#fff" : "#000"}" opacity="${f(0.1 + lots() * 0.16)}"/>`;
  }).join("");
  return `<path d="M${x} ${GROUND}L${f(x + w * 0.46)} ${GROUND - h}Q${f(x + w / 2)} ${GROUND - h - 4} ${f(x + w * 0.54)} ${GROUND - h}L${x + w} ${GROUND}Z" fill="${colour}"/><path d="M${f(x + w / 2)} ${GROUND - h - 2}L${f(x + w * 0.54)} ${GROUND - h}L${x + w} ${GROUND}L${f(x + w * 0.62)} ${GROUND}Z" fill="#000" opacity=".2"/>${stones}`;
}
const truck = (x: number, y: number, load: string, more = "") =>
  `<g transform="translate(${x} ${y})" ${more}><path d="M2-23h34l-4 15H5z" fill="#d9a21f"/><path d="M5-23q14-8 28 0z" fill="${load}"/><path d="M38-20h9l5 7v9H38z" fill="#c8ccc9"/><path d="M41-17h5l3.500 5H41z" fill="#1b2125"/><path d="M0-6h53v3H0z" fill="#2a2822"/><g fill="#12110d" stroke="#6d675a" stroke-width="2"><circle cx="9" cy="-3" r="5"/><circle cx="21" cy="-3" r="5"/><circle cx="45" cy="-3" r="5"/></g></g>`;
const belt = (x1: number, y1: number, x2: number, y2: number, colour = "#cdbf9f") =>
  `<path d="M${x1} ${y1 + 6}L${x2} ${y2 + 6}" stroke="#4c4a42" stroke-width="7"/><path d="M${x1} ${y1}L${x2} ${y2}" stroke="#24231e" stroke-width="5"/><path class="run" d="M${x1} ${y1 - 3}L${x2} ${y2 - 3}" stroke="${colour}" stroke-width="4" stroke-dasharray="4 5"/>`;
const leg = (x: number, y: number) => `<path d="M${x} ${y}V${GROUND}" stroke="#5d5a50" stroke-width="3"/>`;
const label = (x: number, name: string) => `<text x="${x}" y="336" text-anchor="middle">${name}</text>`;

const strata = [
  [0, 112, 112],
  [0, 136, 116],
  [0, 184, 160],
  [0, 208, 164],
  [0, 252, 206],
  [0, 276, 210],
]
  .map(([a, y, b]) => `<path d="M${a} ${y! + 4}Q${b! / 3} ${y! - 5} ${b! * 0.66} ${y! + 3}T${b} ${y}" fill="none" stroke="#000" stroke-opacity=".28" stroke-width="2"/>`)
  .join("");
const holes = [44, 60, 76, 92]
  .map((x, i) => `<path d="M${x} 90V152" stroke="#0d0b09" stroke-width="5"/><path class="charge" style="animation-delay:${i * 0.11}s" d="M${x} 120V151" stroke="#ff8a3d" stroke-width="5"/>`)
  .join("");

export const scene = `<svg class="road-scene" viewBox="0 0 1240 350" role="img" aria-label="A cross-section of the business: a blasted rock face, a crusher, a screen tower, four stockpiles, a truck scale, the road and a bridge under construction.">
<defs><linearGradient id="rs-rock" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8d7455"/><stop offset="1" stop-color="#4c3c2c"/></linearGradient><linearGradient id="rs-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff8a3d" stop-opacity="0"/><stop offset="1" stop-color="#ff8a3d" stop-opacity=".16"/></linearGradient><radialGradient id="rs-glow"><stop offset="0" stop-color="#ffd08a" stop-opacity=".75"/><stop offset="1" stop-color="#ff8a3d" stop-opacity="0"/></radialGradient></defs>
<rect y="120" width="1240" height="${GROUND - 120}" fill="url(#rs-sky)"/>
<path d="M150 ${GROUND}Q330 214 520 262T880 240T1240 206V${GROUND}Z" fill="#241c16"/><path d="M600 ${GROUND}Q820 236 1000 262T1240 244V${GROUND}Z" fill="#1b1611"/>
<g data-stage="face"><path d="M0 90H108L118 160H158L168 230H202L214 ${GROUND}H0Z" fill="url(#rs-rock)"/>${strata}<path d="M108 90l10 70h40l10 70h34l12 70" fill="none" stroke="#ffd9a3" stroke-opacity=".5" stroke-width="1.500"/><circle class="flash" cx="70" cy="134" r="52" fill="url(#rs-glow)"/>${holes}
<path d="M10 90V38" stroke="#c8ccc9" stroke-width="3"/><path d="M4 90h26v-13H4z" fill="#d9a21f"/><path d="M2 90h32v5H2z" fill="#2a2822"/><path d="M10 40l12 37" stroke="#c8ccc9" stroke-width="1.500"/>${label(104, "Face")}</g>
<g data-stage="crush">${pile(206, 70, 26, "#7b664c", 4)}${truck(284, GROUND, "#7b664c")}<path d="M356 196h84l-18 34h-48z" fill="#6b6a62"/><path d="M364 200h68l-10 14h-48z" fill="#8a7455"/><path d="M372 230h52v40h-52z" fill="#3b3a34"/><path d="M380 238l14 26M416 238l-14 26" stroke="#d7ff3e" stroke-width="3"/><path d="M362 ${GROUND}v-30h72v30" fill="none" stroke="#5d5a50" stroke-width="4"/><path d="M340 ${GROUND}l16-70" stroke="#5d5a50" stroke-width="3"/>${belt(428, 278, 528, 122)}${leg(486, 196)}${label(396, "Crusher")}</g>
<g data-stage="screen"><path d="M520 ${GROUND}V124M602 ${GROUND}V124" stroke="#7d8285" stroke-width="5"/><path d="M520 ${GROUND}l82-78M602 ${GROUND}l-82-78" stroke="#5d5a50" stroke-width="2"/><path d="M512 124h98v7h-98zM512 178h98v5h-98zM512 226h98v5h-98z" fill="#7d8285"/><path d="M526 142l68 16v13l-68-16z" fill="#33332f" stroke="#d7ff3e" stroke-width="1.500"/><path d="M526 190l68 16v13l-68-16z" fill="#33332f" stroke="#d7ff3e" stroke-width="1.500"/><path d="M532 92h58l-10 30h-38z" fill="#45443d"/><path d="M512 118h98M512 172h98" stroke="#c9ee38" stroke-width="1.500"/>${label(561, "Screens")}</g>
<g data-stage="pile">${belt(606, 176, 872, 176)}${[640, 706, 772, 838].map((x) => leg(x + 26, 184)).join("")}${([[612, 86, 82, "#f3e7cf", 4], [680, 72, 62, "#d08d5b", 3.200], [742, 74, 66, "#f2c14e", 1.400], [806, 78, 70, "#8ca3b8", 2.600]] as const).map(([x, w, h, c, s]) => `<path class="run" d="M${x + w / 2} 182V${GROUND - h}" stroke="${c}" stroke-width="3" stroke-dasharray="2 4"/>${pile(x, w, h, c, s)}`).join("")}${label(748, "Stockpiles")}</g>
<g data-stage="scale"><path d="M900 ${GROUND}h74v-5h-74z" fill="#8b8373"/>${truck(910, GROUND - 5, "#f3e7cf")}<path d="M984 ${GROUND}v-40h30v40z" fill="#3b3a34"/><path d="M980 260h38l-5-8h-28z" fill="#6b6a62"/><path d="M990 270h12v12h-12z" fill="#ffd9a3"/>${label(954, "Scale")}</g>
<g data-stage="road"><path d="M1018 ${GROUND}H1240V${GROUND + 8}H1018Z" fill="#33302a"/><path d="M1022 ${GROUND + 4}H1240" stroke="#f2c14e" stroke-width="1.500" stroke-dasharray="10 9"/><g class="drive">${truck(1034, GROUND, "#8ca3b8")}</g><path d="M1106 ${GROUND}v-34" stroke="#8b8373" stroke-width="2.500"/><rect x="1088" y="248" width="36" height="20" rx="3" fill="#1f5c43"/><text class="sign" x="1106" y="262" text-anchor="middle">20 mi</text>${label(1072, "Road")}</g>
<g data-stage="job"><path d="M1150 ${GROUND}v-62h14v62zM1212 ${GROUND}v-62h14v62z" fill="#9b968a"/><path d="M1136 238h72v-10h-72zM1204 228h36v10h-36z" fill="#c4beb0"/><path d="M1208 228l10-5M1208 233l14-2" stroke="#ff8a3d" stroke-width="2"/><path d="M1184 238V92M1190 238V92" stroke="#f2c14e" stroke-width="2.500"/>${Array.from({ length: 12 }, (_, i) => `<path d="M1184 ${104 + i * 11}l6-11" stroke="#f2c14e" stroke-width="1.200"/>`).join("")}<path d="M1128 96H1236M1187 74l-54 22M1187 74l46 22M1187 74v22" stroke="#f2c14e" stroke-width="2.500" fill="none"/><path d="M1148 96v70" stroke="#c8ccc9" stroke-width="1.500"/><path d="M1136 166h24v7h-24z" fill="#c4beb0"/>${label(1184, "Job")}</g>
<path d="M0 ${GROUND}H1018" stroke="#6b5b48" stroke-width="2"/></svg>`;
