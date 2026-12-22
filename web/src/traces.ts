/** What the gauges on the recorded loader read, for the page that prints their traces and the script that moves them. */
import type { Round } from "./figures/_round";

type Now = ReturnType<Round["at"]>;
export interface Line {
  name: string;
  unit: string;
  colour: string;
  /** The reading, in the unit. */
  of(now: Now): number;
  text(now: Now): string;
}
const line = (name: string, unit: string, colour: string, of: (now: Now) => number, text: (v: number) => string): Line => ({ name, unit, colour, of, text: (now) => text(of(now)) });
const near = (to: number) => (v: number) => (Math.round(v / to) * to || 0).toLocaleString("en-US");
const [TON, LBF, PSI] = [907.18474, 4.448222, 6894.757];
/** Each strip has one scale for all its lines. */
export const TRACES: { lines: Line[] }[] = [
  { lines: [line("In the bucket", "tons", "#f2c14e", (n) => n.aboard / TON, (v) => v.toFixed(1))] },
  { lines: [line("Wheels push", "lb", "#d7ff3e", (n) => n.pull / LBF, near(500))] },
  { lines: [line("Front axle", "lb", "#6fc8ff", (n) => n.axles[0] / LBF, near(500)), line("Rear axle", "lb", "#b9a2ff", (n) => n.axles[1] / LBF, near(500))] },
  { lines: [line("Lift cylinders", "psi", "#ff8a3d", (n) => n.oil[0] / PSI, near(50)), line("Tilt cylinder", "psi", "#e3b28f", (n) => n.oil[2] / PSI, near(50))] },
];
/** What the operator is doing, in the order of a round. */
export const JOBS: Record<string, [short: string, long: string]> = {
  in: ["Drive in", "Drives at the face with the bucket flat"],
  dig: ["Dig", "Crowds the face and rolls the bucket back"],
  out: ["Roll back", "Lifts the bucket clear"],
  back: ["Reverse", "Backs away and turns"],
  over: ["Raise", "Raises the bucket on the way to the hopper"],
  tip: ["Tip", "Tips into the hopper"],
  away: ["Return", "Backs off and lowers the bucket"],
};
