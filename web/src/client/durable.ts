/** The README's reservation walkthrough, told in five steps. The build draws the first; the figure draws the rest. */
interface Step {
  name: string;
  what: string;
  /** What is typed, and what comes back in plain words. */
  run: string;
  said: string;
  /** Free amounts after the step; undefined while nobody can say. */
  free?: [number, number, number];
  crash?: boolean;
}
export const TANKS: [name: string, of: number, unit: string, colour: string][] = [
  ["Dry stone", 100, "tons", "var(--p0)"],
  ["Loader time", 80, "minutes", "var(--p2)"],
  ["Room in the pile", 12, "m³", "var(--water)"],
];
const CELL = "fquarry intake --cell /path/to/cell";
export const STEPS: Step[] = [
  { name: "Open the books", what: "100 tons, 80 loader minutes and 12 cubic meters of room.", run: `${CELL} --initialize scenario.json --json`, said: "opened with 100, 80 and 12 free", free: [100, 80, 12] },
  { name: "Ask for a load, and lose power", what: "60 tons, 45 minutes and 8 cubic meters. The machine dies while the ledger is writing.", run: `${CELL} --input request.json --json`, said: "exit 9, FQUARRY-REF-310: commit status unavailable", crash: true },
  { name: "Recover", what: "The ledger works out which side of the write it’s on. This one had landed.", run: `${CELL} --recover --occurrence reserve-1 --json`, said: "the original receipt for reserve-1, with nothing new booked", free: [40, 35, 4] },
  { name: "Ask again, to be safe", what: "The same request comes back with the same receipt, and no second debit.", run: `${CELL} --input request.json --json`, said: "the same receipt, still 40, 35 and 4 free", free: [40, 35, 4] },
  { name: "Look, without touching", what: "Status is read-only, so anyone allowed to look can check.", run: "fquarry action status --cell /path/to/cell --occurrence reserve-1 --json", said: "reserve-1 holds 60, 45 and 8", free: [40, 35, 4] },
];
export const stepList = (on: number) => STEPS.map((s, i) => `<li><button type="button"${s.crash ? ' class="crash"' : ""}${i === on ? ' aria-current="step"' : ""} data-step="${i}"><b>${s.name}</b><span>${s.what}</span></button></li>`).join("");
/** Until it recovers, the ledger won't say whether the load was booked, so the tanks show both readings. */
export const tank = (i: number, free?: [number, number, number]) => {
  const [name, of, unit, colour] = TANKS[i]!;
  const left = free?.[i] ?? [40, 35, 4][i]!;
  return { style: `--k:${colour};--free:${left / of};--held:${(of - left) / of}`, name, value: free ? String(left) : `${left} or ${of}`, note: free ? `${unit} free of ${of}` : `${unit} free` };
};
export const tankList = (free?: [number, number, number]) =>
  TANKS.map((_, i) => {
    const t = tank(i, free);
    return `<div class="tank" style="${t.style}"><i></i><s></s><p><small>${t.name}</small><b>${t.value}</b><em>${t.note}</em></p></div>`;
  }).join("");
export const shellText = (at: number) => STEPS.slice(Math.max(0, at - 1), at + 1).map((s) => `<i>$</i> <b>${s.run}</b>\n<span class="${s.crash ? "err" : "ok"}">${s.crash ? "" : "exit 0, "}${s.said}</span>`).join("\n");
