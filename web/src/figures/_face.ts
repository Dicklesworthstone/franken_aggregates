/**
 * The face the loader digs and the hopper it feeds: what the program that works the round and the scene
 * that plays it both have to know. Metres. In the pit the machine drives along x toward the bench.
 */
import { BLAST_FACTS as B, CRUSHER_FACTS } from "../measured";
import { family } from "./_stone";

/** Pieces up to this sieve size are left out of the round: too many to follow one by one, m. */
export const FINEST = 0.2;
/** What the jaw crusher takes. Anything larger is set aside for the breaker, m. */
export const LARGEST = CRUSHER_FACTS.largest.value;
/** Sieve a stone just passes, against the side of a cube that weighs the same. */
export const SIEVE = 1.15;
/** How far the machine turns on each leg of its V, and on what radius, m. Then it runs straight. */
export const TURN = { angle: (50 * Math.PI) / 180, radius: 6 } as const;
/** Bench behind the face, half the width that is worked, height, and how far off the machine turns. */
export const PIT = { back: 5, half: 4, high: 3, away: 8.1 } as const;
/** Hopper: rim and feeder above the ground, length and neck along the machine's way, width, opening at the
 *  end and speed of the feeder; then how far it is from the turn and ahead of the front axle. */
export const HOPPER = { rim: 2.9, floor: 1.1, long: 3.2, neck: 1.2, wide: 4.4, gate: 0.9, speed: 0.25, away: 8.1, ahead: 2.9 } as const;
/** Shapes of the blasted stones: sharper than what has been through a crusher. */
export const rocks = () => family(91, 28, undefined, 0.25);

/** Share of the muckpile's mass that passes a sieve of `x` metres: the Swebrec curve. */
export const passes = (x: number) => (x >= B.largest.value ? 1 : 1 / (1 + (Math.log(B.largest.value / x) / Math.log(B.largest.value / B.middle.value)) ** B.shape.value));
/** Stones of the sieved sizes, `kg` in all, as sides of cubes, in no order. */
export function pieces(kg: number, lot: () => number): number[] {
  const [low, high] = [passes(FINEST), passes(LARGEST)];
  const BINS = 600;
  const out: number[] = [];
  let owed = 0;
  for (let i = 0; i < BINS; i++) {
    const share = low + ((high - low) * (i + 0.5)) / BINS;
    // The curve turned round: the sieve that this share passes.
    const x = B.largest.value * Math.exp(-Math.log(B.largest.value / B.middle.value) * (1 / share - 1) ** (1 / B.shape.value));
    const side = x / SIEVE;
    for (owed += kg / BINS / (B.density.value * side ** 3); owed >= 1; owed--) out.push(side);
  }
  for (let i = out.length - 1; i > 0; i--) {
    const k = Math.floor(lot() * (i + 1));
    [out[i], out[k]] = [out[k]!, out[i]!];
  }
  return out;
}
