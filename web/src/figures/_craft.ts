/**
 * The survey drone as a machine: its parts and their weights, and the numbers its flight is worked out from,
 * in the order the motion program asks for them. Metres and kilograms from the middle of the line where the
 * two halves of its shell meet: x to its left, y up, z forward.
 */
import { DRONE_FACTS as F } from "../measured";

/** Half the distance between rotors, across and along alike, and the radius of one. */
export const ARM = F.across.value / 2 / Math.SQRT2;
export const RADIUS = F.rotor.value / 2;
export const CANT = F.cant.value;
/** Height of the rotors, and the axis its camera nods about, as the views on page 9 of the manual have them. */
export const DISC = 0.0392;
export const EYE = [0, -0.1011, 0.0392] as const;
/** Sideways place, fore-and-aft place, and the way each rotor's drag turns the craft: against its own spin. */
export const ROTORS = [[1, 1, 1], [-1, 1, -1], [-1, -1, 1], [1, -1, -1]] as const;

interface Part { kg: number; at: readonly [number, number, number]; size: readonly [number, number, number] }
const four = (kg: number, x: number, y: number, size: Part["size"]): Part[] => ROTORS.map(([sx, sz]) => ({ kg, at: [sx * x, y, sz * x], size }));
/** The battery and the whole are weighed in the manual. How the rest is shared out is ours. */
const parts: Part[] = [
  { kg: F.battery.value, at: [0, 0.0125, -0.019], size: [0.081, 0.055, 0.11] },
  ...four(0.057, ARM, 0.021, [0.025, 0.025, 0.025]),
  ...four(0.013, ARM, DISC, [RADIUS * Math.SQRT2, 0.004, RADIUS * Math.SQRT2]),
  ...four(0.045, 0.075, 0.005, [0.07, 0.03, 0.07]),
  ...[1, -1].map((s): Part => ({ kg: 0.038, at: [s * 0.072, -0.075, 0], size: [0.01, 0.1, 0.14] })),
  { kg: 0.15, at: [0, EYE[1], 0.043], size: [0.047, 0.038, 0.045] },
  { kg: 0.07, at: [0, -0.065, 0.012], size: [0.05, 0.05, 0.04] },
  { kg: 0.055, at: [0, 0.048, 0], size: [0.046, 0.03, 0.046] },
];
/** What is left is its boards and the shell over them. */
parts.push({ kg: F.mass.value - parts.reduce((s, p) => s + p.kg, 0), at: [0, 0.005, 0.015], size: [0.11, 0.05, 0.11] });
/** Middle of its mass, and its inertia about the three axes through there. */
export const MIDDLE = [0, 1, 2].map((k) => parts.reduce((s, p) => s + p.kg * p.at[k]!, 0) / F.mass.value) as [number, number, number];
export const INERTIA = [[1, 2], [0, 2], [0, 1]].map((axes) =>
  parts.reduce((s, p) => s + p.kg * axes.reduce((t, k) => t + (p.at[k]! - MIDDLE[k]!) ** 2 + p.size[k]! ** 2 / 12, 0), 0),
) as [number, number, number];

export const SPEC = () =>
  new Float64Array([
    F.mass.value, ...INERTIA, ARM, ARM, DISC - MIDDLE[1], RADIUS,
    F.grab.value, F.angle.value, F.uneven.value, F.lag.value, F.face.value, F.reach.value, CANT,
    F.lean.value, F.climb.value, F.sink.value, F.turn.value, F.top.value,
  ]);
/** Half of what its camera takes in, as a slope, along the long side of the picture and the short one. */
export const VIEW = [(F.wide.value * F.pixel.value) / 2, (F.high.value * F.pixel.value) / 2] as const;
