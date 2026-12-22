/**
 * The loader's recorded round, read back: where the machine and every stone was at each look. `engine/dig.ts`
 * works the round out with the motion program and writes the file; the scene and its gauges read it here.
 */
import { linkage, seen, type Seen, turnBy } from "./_digger";
import { TURN } from "./_face";

/** Steps in a metre and in one part of a turn, as the file keeps them. */
export const [SPAN, SPUN] = [500, 32000] as const;
/** Numbers of the machine at each look: `Works.riding`, then what lies in the bucket, kg. */
export const NUMBERS = 16;
/** Looks between the places of a stone that the file was made from. */
export const SOME = 2;

export interface Head {
  /** Seconds between looks, how many there are, and the first at the hopper. */
  each: number;
  frames: number;
  change: number;
  jobs: [job: string, from: number][];
  /** Along the machine's way, m: where it turns, the foot of the face and the middle of the hopper. */
  turn: number;
  foot: number;
  hopper: number;
  /** How much of the face is rock and not the hollows between, as a share. */
  rock: number;
  /** What the bucket brought out: kg, and the room it takes up with its hollows, m³. */
  load: number;
  space: number;
  /** Seconds of processor time that the round took. */
  cost: number;
  /** The set of shapes that the stones were cut from. */
  shapes: string;
  /** Shape and size, mm, of each stone. */
  stones: [shape: number, size: number][];
}
/** A stone's place at look `k`: x, y, z and its turn, from the bucket when it rides in it. Between two of them it goes straight. */
export interface Key {
  k: number;
  rides: boolean;
  p: [x: number, y: number, z: number, qx: number, qy: number, qz: number, qw: number];
}

/** The bucket's hinge from where the front axle stands on the ground, and how its floor lies. */
export function held(s: Seen) {
  const [x, y] = turnBy(linkage(s.lift, s.curl).hinge, s.pitch);
  return { x, y: s.y + y, a: s.curl + s.pitch };
}

/**
 * The machine's way over the ground, seen from where it turns: `s` metres along the leg to the face (`side`
 * -1) or to the hopper (1). Metres ahead and to the right of the turn, and the way it heads, about y.
 */
export function way(s: number, side: number) {
  const { angle, radius: r } = TURN;
  const arc = angle * r;
  if (s <= 0) return { x: s, z: 0, turn: 0 };
  const a = Math.min(s, arc) / r;
  const on = Math.max(0, s - arc);
  return { x: r * Math.sin(a) + on * Math.cos(a), z: side * (r * (1 - Math.cos(a)) + on * Math.sin(a)), turn: -side * a };
}

export class Round {
  readonly head: Head;
  readonly keys: Key[][];
  private readonly riding: Float32Array;
  constructor(file: ArrayBuffer) {
    const long = new DataView(file).getUint32(0, true);
    this.head = JSON.parse(new TextDecoder().decode(new Uint8Array(file, 4, long))) as Head;
    let at = 4 + long + ((4 - (long % 4)) % 4);
    this.riding = new Float32Array(file, at, this.head.frames * NUMBERS);
    at += this.riding.byteLength;
    const n = new Int16Array(file, at);
    let i = 0;
    this.keys = this.head.stones.map(() =>
      Array.from({ length: n[i++]! }, (): Key => {
        const [k, x, y, z, a, b, c] = n.subarray(i, (i += 7)) as unknown as [number, ...Key["p"]];
        const [qx, qy, qz] = [a / SPUN, b / SPUN, c / SPUN];
        return { k: k >> 1, rides: (k & 1) === 1, p: [x / SPAN, y / SPAN, z / SPAN, qx, qy, qz, Math.sqrt(Math.max(0, 1 - qx * qx - qy * qy - qz * qz))] };
      }),
    );
  }
  /** Length of the round, s. */
  get long() {
    return (this.head.frames - 1) * this.head.each;
  }
  /** The machine at look `f`, which may lie between two, and what its bucket holds, kg. */
  at(f: number): Seen & { aboard: number; job: string } {
    const { frames, change, jobs } = this.head;
    const i = Math.min(frames - 1, Math.max(0, Math.floor(f)));
    // Nothing lies between the last look at the face and the first at the hopper.
    const j = i + 1 === change || i + 1 === frames ? i : i + 1;
    const t = f - i;
    const row = Array.from({ length: NUMBERS }, (_, n) => this.riding[i * NUMBERS + n]! * (1 - t) + this.riding[j * NUMBERS + n]! * t);
    return { ...seen(row), aboard: row[NUMBERS - 1]!, job: jobs.findLast(([, from]) => from <= f)?.[0] ?? jobs[0]![0] };
  }
}
