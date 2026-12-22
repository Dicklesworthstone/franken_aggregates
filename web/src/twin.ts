/**
 * Every published figure that a run of the twin is held against, and how it came out. `engine/measure.ts`
 * runs the machines and writes what they did to `engine/dist/twin.json`; the page about the twin prints it,
 * and `twin.test.ts` fails if a figure has moved or the record is older than the program it describes.
 */
import { BLAST_FACTS as B, DRONE_FACTS as D, type Fact, LOADER_FACTS as L, SHOT_FACTS, TRUCK_FACTS as T } from "./measured";

/**
 * `set`: a constant of the model was chosen so that this comes out, so it shows only that the parts agree.
 * `free`: nothing in the model was chosen with it in view, so it is a test.
 * `most`: a legal limit, to be kept under.
 */
export type Role = "set" | "free" | "most";
export interface Row {
  machine: "Wheel loader" | "Road truck" | "Survey drone" | "Ground under the shot" | "Crushing plant" | "Solver";
  what: string;
  /** What it is held against. */
  fact: Fact;
  /** Where the paper prints a least and a most. The result has to lie between them, and `fact` is their middle. */
  range?: readonly [least: Fact, most: Fact];
  role: Role;
  /** Farthest off that the test lets it be, as a share. */
  within: number;
  digits: number;
  /** Printed in another unit than the one it is worked in. */
  shown?: { unit: string; by: number };
}
const exact = (value: number, unit: string, where: string): Fact => ({ value, unit, where });
const between = (least: Fact, most: Fact, where = most.where) => ({
  fact: { ...most, value: (least.value + most.value) / 2, where },
  range: [least, most] as const,
  within: (most.value - least.value) / (most.value + least.value),
});
/** Twin over gage, the middle of many readings: one is a match. */
const gages = (where: string): Fact => ({ value: 1, unit: "× gage", where: `Bulletin 656, Tables B-1 and C-1, ${where}`, paper: "bulletin656" });
/** A reading from the drone in NASA's tunnel, in newtons: the row for a rotor speed, the column for how far its nose is down. */
const POUND = 4.4482216;
const held = (table: readonly (readonly number[])[], what: string, rpm: (typeof D.speeds)[number], nose: (typeof D.noses)[number]): Fact => ({
  value: table[D.speeds.indexOf(rpm)]![D.noses.indexOf(nose)]! * POUND,
  unit: "N",
  where: `${what}: ${rpm.toLocaleString("en-US")} rpm, nose ${nose}° down, 20 ft/s`,
  paper: D.wind.paper,
});
const [KMH, FEET, MPH] = [{ unit: "km/h", by: 3.6 }, { unit: "ft", by: 1 / 0.3048 }, 0.44704];

export const ROWS: Record<string, Row> = {
  "loader.weight": { machine: "Wheel loader", what: "Weight on its tires", fact: L.weight, role: "set", within: 0.01, digits: 0 },
  "loader.raise": { machine: "Wheel loader", what: "Arms up from carry height", fact: L.raise, role: "set", within: 0.05, digits: 2 },
  "loader.dump": { machine: "Wheel loader", what: "Bucket tipped at full height", fact: L.dump, role: "set", within: 0.06, digits: 2 },
  "loader.lower": { machine: "Wheel loader", what: "Arms down, empty", fact: L.lower, role: "set", within: 0.05, digits: 2 },
  "loader.first": { machine: "Wheel loader", what: "Top speed in first", fact: L.forward[0]!, role: "set", within: 0.08, digits: 1, shown: KMH },
  "loader.second": { machine: "Wheel loader", what: "Top speed in second", fact: L.forward[1]!, role: "set", within: 0.08, digits: 1, shown: KMH },
  "loader.back": { machine: "Wheel loader", what: "Top speed in second, backing", fact: L.reverse[1]!, role: "set", within: 0.08, digits: 1, shown: KMH },
  "loader.bucket": {
    machine: "Wheel loader",
    what: "What the bucket brings out, against its rated heap",
    ...between(L.fillLeast, L.fillMost, "Blasted rock, average to well blasted: 75 to 95%"),
    role: "free",
    digits: 0,
    shown: { unit: "%", by: 100 },
  },
  "loader.round": {
    machine: "Wheel loader",
    what: "One round: dig, back off, tip and return",
    ...between(L.roundLeast, L.roundMost),
    role: "free",
    digits: 0,
  },
  "loader.face": {
    machine: "Wheel loader",
    what: "Share of the blasted pile that is rock and not hollows",
    fact: { ...B.swell, value: 1 / B.swell.value, where: "A real muckpile surveyed by drone, 1.49 times the rock it was" },
    role: "free",
    within: 0.1,
    digits: 0,
    shown: { unit: "%", by: 100 },
  },
  ...Object.fromEntries(
    T.stops.map(([speed, far]) => {
      const mph = Math.round(speed.value / MPH);
      return [`truck.stop${mph}`, { machine: "Road truck", what: `Full stop from ${mph} mph`, fact: far, role: "most", within: 0, digits: 0, shown: FEET } satisfies Row];
    }),
  ),
  "drone.still": {
    machine: "Survey drone",
    what: "Lift in still air, rotors at 5,300 rpm",
    fact: { ...D.still, value: D.still.value * 4 * 1.2 * Math.PI * (D.rotor.value / 2) ** 4 * ((5300 * Math.PI) / 30) ** 2, unit: "N" },
    role: "set",
    within: 0.05,
    digits: 1,
  },
  "drone.lift20": { machine: "Survey drone", what: "Lift in a wind tunnel, nose 20° down", fact: held(D.lifts, "Figure 19", 5300, 20), role: "free", within: 0.05, digits: 1 },
  "drone.lift40": { machine: "Survey drone", what: "Lift, nose 40° down", fact: held(D.lifts, "Figure 19", 5300, 40), role: "free", within: 0.05, digits: 1 },
  "drone.pull20": { machine: "Survey drone", what: "Pull forward, nose 20° down", fact: held(D.drags, "Figure 20", 5300, 20), role: "free", within: 0.12, digits: 1 },
  "drone.pull40": { machine: "Survey drone", what: "Pull forward, nose 40° down", fact: held(D.drags, "Figure 20", 5300, 40), role: "free", within: 0.12, digits: 1 },
  "drone.lifts": {
    machine: "Survey drone",
    what: "All thirty lifts that nothing was fitted to",
    fact: { value: 1, unit: "× tunnel", where: "Figure 19: five rotor speeds, nose 2° to 40° down", paper: D.wind.paper },
    role: "free",
    within: 0.05,
    digits: 2,
  },
  "drone.top": { machine: "Survey drone", what: "Top speed, leaning as far as its autopilot allows", fact: D.fastest, role: "free", within: 0.13, digits: 0, shown: KMH },
  "ground.singles": { machine: "Ground under the shot", what: "Shaking behind four single holes at Weaver Quarry", fact: gages("tests 4, 9, 10 and 18: 52 readings"), role: "set", within: 0.05, digits: 2 },
  "ground.outward": { machine: "Ground under the shot", what: "Behind twelve rounds of 3 to 15 holes, outward", fact: gages("the other twelve tests: 81 readings"), role: "free", within: 0.35, digits: 2 },
  "ground.upward": { machine: "Ground under the shot", what: "Behind the same twelve, up and down", fact: gages("the other twelve tests: 81 readings"), role: "free", within: 0.4, digits: 2 },
  "ground.house": {
    machine: "Ground under the shot",
    what: "Peak at a house 500 ft from the opening shot, 60 lb a hole",
    fact: { ...SHOT_FACTS.groundA, value: SHOT_FACTS.groundA.value * (500 / Math.sqrt(60)) ** -SHOT_FACTS.groundB.value },
    role: "free",
    within: 0.35,
    digits: 2,
  },
  "solver.surface": { machine: "Solver", what: "Speed of a surface wave on bare rock", fact: exact(2131, "m/s", "Rayleigh’s equation for rock of 4,360 and 2,295 m/s"), role: "free", within: 0.01, digits: 0 },
  "solver.energy": { machine: "Solver", what: "Energy kept while a wave crosses the ground, nothing damped", fact: exact(1, "×", "Conservation of energy"), role: "free", within: 0.005, digits: 3 },
  "solver.house": { machine: "Solver", what: "Swing of the house’s frame shaken at its own pace", fact: exact(6.0976, "×", "Textbook answer for one mass on a damped spring"), role: "free", within: 0.005, digits: 3 },
};

export interface Record_ {
  /** First sixteen digits of the SHA-256 of the motion program that was run. */
  program: string;
  got: Record<string, number>;
  /** Peak speeds at Weaver Quarry, in/s: test, feet, 0 outward or 1 up, read by the gage, worked out by the twin. */
  weaver: [test: number, feet: number, way: number, read: number, ours: number][];
  /** For each sieve, in: percent of the jaw's product that passes it, by the published chart, with the chamber kept full, and fed at the plant's rate. */
  jaw: [open: number, chart: number, full: number, fed: number][];
  /** Metric tons an hour through the jaw with its chamber kept full. */
  rate: number;
}
export const printed = (row: Row, v: number) => (v * (row.shown?.by ?? 1)).toLocaleString("en-US", { minimumFractionDigits: row.digits, maximumFractionDigits: row.digits });
export const unit = (row: Row) => row.shown?.unit ?? row.fact.unit;
/** Whether a figure came out as it has to. */
export const holds = (row: Row, v: number) => (row.role === "most" ? v <= row.fact.value : Math.abs(v / row.fact.value - 1) <= row.within);
