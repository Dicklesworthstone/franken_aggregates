/**
 * The road truck as a machine: what its axles, brakes, engine and gears are, in the order the motion
 * program asks for them. Lengths in metres back from the steer axle.
 */
import { TRUCK_FACTS as F } from "../measured";

const LB = 0.45359237;
const G = 9.81;
/** Rolling radius of the tires, m, from how often they turn in a mile. */
export const TIRE = 1609.344 / (F.tireTurns.value * 2 * Math.PI);
/** Stiffness of one tire, N/m: its rated load over how far that flattens it. */
const STIFF = F.tireLoad.value / (F.tireAcross.value / 2 - F.tireLoaded.value);
/** Time of each of two equal stages of air, s, that together take `fills` to 60 psi of 100 and `empties` from 95 to 5. */
const lag = (fills: number, empties: number) => [fills / 2.022, empties / 4.655];
const TRUCK_AIR = lag(F.fills.value, F.empties.value);
const TRAILER_AIR = lag(F.fillsTrailer.value, F.emptiesTrailer.value);
/** Push of a trailer's brakes for each psi past the touch, over the axle's rating: a line through the rule's table. */
const [first, last] = [F.retards[0]!, F.retards.at(-1)!];
const TRAILER_BITE = (last[1].value - first[1].value) / (last[0] - first[0]);

export type AxleKind = "steer" | "drive" | "lift" | "trailer" | "bare";
/** Spring, mass, tires, inertia of the wheels, and whether the engine turns it. `bare` has no brakes. */
const KINDS: Record<AxleKind, [spring: number, mass: number, tires: number, inertia: number, driven: number]> = {
  steer: [3.8e5, 540, 2, 2 * F.single.value, 0],
  drive: [F.springs.value, 980, 4, 2 * F.dual.value + 4, 1],
  lift: [F.springs.value, 980, 4, 2 * F.dual.value, 0],
  trailer: [3.6e5, 680, 4, 2 * F.dual.value, 0],
  bare: [3.6e5, 680, 4, 2 * F.dual.value, 0],
};
/** Mass of an axle with its wheels, kg, which the bodies on it leave out. */
export const axleMass = (kind: AxleKind) => KINDS[kind][1];
export interface AxleSpec {
  at: number;
  kind: AxleKind;
  /** Load it is rated for, lb. */
  rating: number;
}
/** The usual ratings: a steer axle, drives and trailer axles of a semi, or the axles under a dump body. */
export const under = (kind: "semi" | "dump", at: readonly number[]): AxleSpec[] =>
  at.map((x, i) => {
    const own: AxleKind = i === 0 ? "steer" : kind === "semi" ? (i > 2 ? "trailer" : "drive") : i < at.length - 2 ? "lift" : "drive";
    return { at: x, kind: own, rating: own === "steer" ? (kind === "semi" ? 12000 : 20000) : 20000 };
  });
/** Ten numbers for each axle. */
export function axles(list: AxleSpec[]): Float64Array {
  return new Float64Array(
    list.flatMap(({ at, kind, rating }) => {
      const [spring, mass, tires, inertia, driven] = KINDS[kind];
      const bite = kind === "bare" ? 0 : kind === "trailer" ? TRAILER_BITE : F.brakes.value;
      return [at, spring, mass, tires * STIFF, inertia, TIRE, bite * rating * LB * G, ...(kind === "trailer" ? TRAILER_AIR : TRUCK_AIR), driven];
    }),
  );
}
/** The engine, its gears, and what the road and the air hold back. */
export function engine(grip = F.grip.value): Float64Array {
  const curve = F.curve.flatMap(([n, t]) => [n.value, t.value]);
  // The governor cuts the fuel over the next hundred turns a minute.
  const governed = F.curve.at(-1)![0].value + 100 * (Math.PI / 30);
  return new Float64Array([
    ...curve, governed, 0,
    F.clutch.value, 800 * (Math.PI / 30),
    ...F.ratios.map((r) => r.value),
    F.axleRatio.value, F.efficiency.value, F.engineInertia.value, F.change.value,
    grip, F.rolling.value, 0.5 * 1.2 * F.dragArea.value,
  ]);
}
/** How a drawn truck of `n` axles sits, from the state's numbers. */
export const stance = (v: (k: number) => number, n: number) => {
  const own = Array.from({ length: n }, (_, i) => i);
  return { gone: v(0), bounce: v(1), pitch: v(2), trailer: v(3), hops: own.map((i) => v(4 + 2 * i)), turned: own.map((i) => v(10 + 2 * n + 4 * i)), brake: v(9 + 2 * n) };
};
/** What the truck tells of itself, from `Truck.state`, for `n` axles. */
export function told(s: ArrayLike<number>, n: number) {
  const at = 4 + 2 * n;
  return {
    gone: s[0]!, bounce: s[1]!, pitch: s[2]!, trailer: s[3]!,
    speed: s[at]!, gear: s[at + 1]!, engine: s[at + 2]!, pull: s[at + 3]!, throttle: s[at + 4]!, brake: s[at + 5]!,
    axles: Array.from({ length: n }, (_, i) => {
      const own = at + 6 + 4 * i;
      return { rise: s[4 + 2 * i]!, load: s[5 + 2 * i]!, turned: s[own]!, air: s[own + 1]!, push: s[own + 2]!, slip: s[own + 3]! };
    }),
  };
}
