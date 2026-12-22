/**
 * Every published figure that a run of the twin is held against, and how it came out. `engine/measure.ts`
 * runs the machines and writes what they did to `engine/dist/twin.json`; the page about the twin prints it,
 * and `twin.test.ts` fails if a figure has moved or the record is older than the program it describes.
 */
import { type Fact, LOADER_FACTS as L, SHOT_FACTS, TRUCK_FACTS as T } from "./measured";

/**
 * `set`: a constant of the model was chosen so that this comes out, so it shows only that the parts agree.
 * `free`: nothing in the model was chosen with it in view, so it is a test.
 * `most`: a legal limit, to be kept under.
 */
export type Role = "set" | "free" | "most";
export interface Row {
  machine: "Wheel loader" | "Road truck" | "Ground under the shot" | "Crushing plant" | "Solver";
  what: string;
  /** What it is held against. */
  fact: Fact;
  role: Role;
  /** Farthest off that the test lets it be, as a share. */
  within: number;
  digits: number;
  /** Printed in another unit than the one it is worked in. */
  shown?: { unit: string; by: number };
}
const exact = (value: number, unit: string, where: string): Fact => ({ value, unit, where });
/** Twin over gage, the middle of many readings: one is a match. */
const gages = (where: string): Fact => ({ value: 1, unit: "× gage", where: `Bulletin 656, Tables B-1 and C-1, ${where}`, paper: "bulletin656" });
const [KMH, FEET, MPH] = [{ unit: "km/h", by: 3.6 }, { unit: "ft", by: 1 / 0.3048 }, 0.44704];

export const ROWS: Record<string, Row> = {
  "loader.weight": { machine: "Wheel loader", what: "Weight on its tires", fact: L.weight, role: "set", within: 0.01, digits: 0 },
  "loader.raise": { machine: "Wheel loader", what: "Arms up from carry height", fact: L.raise, role: "set", within: 0.05, digits: 2 },
  "loader.dump": { machine: "Wheel loader", what: "Bucket tipped at full height", fact: L.dump, role: "set", within: 0.06, digits: 2 },
  "loader.lower": { machine: "Wheel loader", what: "Arms down, empty", fact: L.lower, role: "set", within: 0.05, digits: 2 },
  "loader.first": { machine: "Wheel loader", what: "Top speed in first", fact: L.forward[0]!, role: "set", within: 0.08, digits: 1, shown: KMH },
  "loader.second": { machine: "Wheel loader", what: "Top speed in second", fact: L.forward[1]!, role: "set", within: 0.08, digits: 1, shown: KMH },
  "loader.back": { machine: "Wheel loader", what: "Top speed in second, backing", fact: L.reverse[1]!, role: "set", within: 0.08, digits: 1, shown: KMH },
  ...Object.fromEntries(
    T.stops.map(([speed, far]) => {
      const mph = Math.round(speed.value / MPH);
      return [`truck.stop${mph}`, { machine: "Road truck", what: `Full stop from ${mph} mph`, fact: far, role: "most", within: 0, digits: 0, shown: FEET } satisfies Row];
    }),
  ),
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
}
export const printed = (row: Row, v: number) => (v * (row.shown?.by ?? 1)).toLocaleString("en-US", { minimumFractionDigits: row.digits, maximumFractionDigits: row.digits });
export const unit = (row: Row) => row.shown?.unit ?? row.fact.unit;
/** Whether a figure came out as it has to. */
export const holds = (row: Row, v: number) => (row.role === "most" ? v <= row.fact.value : Math.abs(v / row.fact.value - 1) <= row.within);
