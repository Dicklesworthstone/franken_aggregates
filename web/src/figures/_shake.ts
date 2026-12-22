/**
 * How the ground answers one hole of explosive, and what eight of them add up to. frankensim's stepper works
 * the waves out once, when the site is built, for one hole in six feet of soil on limestone (`waves`). They are
 * small enough to add, so any shot is that one answer over again, moved to each hole and each hole's own time.
 *
 * The ground and the strength of the charge are those of Weaver Quarry in Alden, Iowa, where the Bureau of
 * Mines put gages behind single holes and rounds of three, seven and fifteen (`SHAKE_FACTS`).
 */
import { HOUSE_FACTS as H, SHAKE_FACTS as F, SHOT_FACTS as S } from "../measured";

/** What the solver offers; the motion program's own class, or a stand-in when it is being checked. */
export interface Ground {
  readonly step: number;
  load(top: number, bottom: number, grows: number, rise: number, from: number, speed: number): void;
  run(steps: number): void;
  row(j: number): Float64Array;
  free(): void;
}
export type NewGround = (r: Float64Array, z: Float64Array, layers: Float64Array, fade: number) => Ground;

const FT = 0.3048;
/** Metres between the places kept, how many of them, seconds between the moments kept, and how many. */
export const KEPT = { every: 1.5, places: 220, tick: 0.002, moments: 240 } as const;
/** The charge is kept in three lengths of the hole, filled from the foot up, so many pounds each. */
export const SECTION = 40;
export const SECTIONS = 3;

/** Even steps as far as `even`, then longer ones, each `grow` times the last, up to `most`. */
function spaced(first: number, even: number, grow: number, most: number, end: number) {
  const out = [0];
  for (let d = first; out.at(-1)! < end; ) {
    out.push(out.at(-1)! + d);
    if (out.at(-1)! > even) d = Math.min(d * grow, most);
  }
  return out;
}

/** The grid: 0.75 m elements as far as anyone stands, five rows in the soil, coarser below and beyond. */
export function grid() {
  const deep = F.soil.value;
  const rows = 5;
  const z = Array.from({ length: rows + 1 }, (_, j) => (deep * j) / rows);
  for (const v of spaced(0.8, 14 - deep, 1.12, 5, 128).slice(1)) z.push(deep + v);
  const sway = (2 * Math.PI * F.soilShear.value) / 4 / deep;
  const damp = F.soilDamping.value;
  const layers = [
    rows, F.soilDensity.value, F.soilPress.value, F.soilShear.value, damp / sway, damp * sway,
    z.length - 1 - rows, F.rockDensity.value, F.rockPress.value, F.rockPress.value / F.rockRatio.value, 0, F.rockLoss.value,
  ];
  return { r: spaced(0.75, KEPT.every * KEPT.places, 1.05, 4, 380), z, layers };
}

/** Foot and top of the hole's explosive, m down from the soil, for so many pounds; the foot is below the floor. */
export const column = (pounds: number, foot: number) => [foot - (pounds / F.perFoot.value) * FT, foot] as const;

/**
 * Works out one hole: outward and upward speed of the ground, m/s for a full section, at each place kept and
 * each moment. `foot` is the depth of the hole's foot below the soil, m.
 */
export function* waves(make: NewGround, foot: number, which = Array.from({ length: SECTIONS }, (_, s) => s)): Generator<{ section: number; out: Float32Array; up: Float32Array }> {
  const g = grid();
  // Pounds a foot fixes kilograms a metre, and those how much each metre of hole pushes outward.
  const grows = (F.push.value * F.perFoot.value * 0.45359237) / FT;
  for (const section of which) {
    const ground = make(Float64Array.from(g.r), Float64Array.from(g.z), Float64Array.from(g.layers), 0.5 * (KEPT.every * KEPT.places + 380));
    const [top] = column(SECTION * (section + 1), foot);
    const [bottom] = column(SECTION * section, foot);
    // The explosive is set off at the foot and burns upward.
    ground.load(top, bottom, grows, F.rise.value, foot, F.burn.value);
    const [out, up] = [new Float32Array(KEPT.places * KEPT.moments), new Float32Array(KEPT.places * KEPT.moments)];
    let before = ground.row(0);
    let [time, n] = [0, 1];
    while (n < KEPT.moments) {
      ground.run(1);
      time += ground.step;
      if (time < n * KEPT.tick) continue;
      const now = ground.row(0);
      const back = (time - n * KEPT.tick) / ground.step;
      for (let p = 0; p < KEPT.places; p++) {
        // Places kept fall on every second column.
        const i = 2 * Math.round((p * KEPT.every) / 0.75);
        out[p * KEPT.moments + n] = now[i]! + (before[i]! - now[i]!) * back;
        up[p * KEPT.moments + n] = now[i + 1]! + (before[i + 1]! - now[i + 1]!) * back;
      }
      n++;
      before = now;
    }
    ground.free();
    yield { section, out, up };
  }
}

/** One byte a reading, against the peak of its own place: 3 sections, outward then upward, place by place. */
export function pack(all: { out: Float32Array; up: Float32Array }[]) {
  const traces = all.flatMap((a) => [a.out, a.up]);
  const peaks = new Float32Array(traces.length * KEPT.places);
  const bytes = new Int8Array(traces.length * KEPT.places * KEPT.moments);
  traces.forEach((t, k) => {
    for (let p = 0; p < KEPT.places; p++) {
      const one = t.subarray(p * KEPT.moments, (p + 1) * KEPT.moments);
      const peak = one.reduce((m, v) => Math.max(m, Math.abs(v)), 1e-12);
      peaks[k * KEPT.places + p] = peak;
      one.forEach((v, n) => (bytes[(k * KEPT.places + p) * KEPT.moments + n] = Math.round((127 * v) / peak)));
    }
  });
  const file = new Uint8Array(peaks.byteLength + bytes.byteLength);
  file.set(new Uint8Array(peaks.buffer), 0);
  file.set(new Uint8Array(bytes.buffer), peaks.byteLength);
  return file;
}

/** One hole's waves for a given charge: outward and upward speed, m/s, and how far the ground has moved, m. */
export class Shake {
  private readonly peaks: Float32Array;
  private readonly bytes: Int8Array;
  readonly speed = [new Float32Array(KEPT.places * KEPT.moments), new Float32Array(KEPT.places * KEPT.moments)] as const;
  readonly moved = [new Float32Array(KEPT.places * KEPT.moments), new Float32Array(KEPT.places * KEPT.moments)] as const;
  constructor(file: ArrayBuffer) {
    const n = SECTIONS * 2 * KEPT.places;
    this.peaks = new Float32Array(file, 0, n);
    this.bytes = new Int8Array(file, 4 * n, n * KEPT.moments);
  }
  charge(pounds: number) {
    for (const c of [0, 1] as const) {
      const [speed, moved] = [this.speed[c].fill(0), this.moved[c]];
      for (let s = 0; s < SECTIONS; s++) {
        const full = Math.min(1, Math.max(0, pounds / SECTION - s));
        if (!full) continue;
        for (let p = 0; p < KEPT.places; p++) {
          const k = (2 * s + c) * KEPT.places + p;
          const by = (full * this.peaks[k]!) / 127;
          for (let n = 0; n < KEPT.moments; n++) speed[p * KEPT.moments + n]! += this.bytes[k * KEPT.moments + n]! * by;
        }
      }
      for (let p = 0; p < KEPT.places; p++) {
        let far = 0;
        for (let n = 0; n < KEPT.moments; n++) moved[p * KEPT.moments + n] = far += speed[p * KEPT.moments + n]! * KEPT.tick;
      }
    }
  }
  /**
   * The ground at one spot through a shot: speeds east, up and north (x, y, z), m/s, a reading a millisecond
   * from the first hole's planned time. `holes` are places on the plan, `fired` their times, ms.
   */
  at(x: number, z: number, holes: readonly (readonly [number, number])[], fired: readonly number[], ms: number) {
    const sum = [new Float32Array(ms), new Float32Array(ms), new Float32Array(ms)] as const;
    holes.forEach(([hx, hz], h) => {
      const [dx, dz] = [x - hx, z - hz];
      const far = Math.hypot(dx, dz) || 1e-6;
      const p = Math.min(far / KEPT.every, KEPT.places - 1.001);
      const [i, u] = [Math.floor(p), p % 1];
      for (let t = Math.max(0, Math.ceil(fired[h]!)); t < ms; t++) {
        const q = (t - fired[h]!) / 1000 / KEPT.tick;
        const n = Math.floor(q);
        if (n + 1 >= KEPT.moments) break;
        const w = q - n;
        const read = (of: Float32Array) => {
          const [a, b] = [i * KEPT.moments + n, (i + 1) * KEPT.moments + n];
          return (of[a]! * (1 - w) + of[a + 1]! * w) * (1 - u) + (of[b]! * (1 - w) + of[b + 1]! * w) * u;
        };
        const out = read(this.speed[0]);
        sum[0][t]! += (out * dx) / far;
        sum[1][t]! += read(this.speed[1]);
        sum[2][t]! += (out * dz) / far;
      }
    });
    return sum;
  }
}

/* ---------- The shot in the picture ---------- */
/** Places on the plan, m (x, z): holes 1, 3, 5, 7 in the front row, 2, 4, 6, 8 behind. 3 m of burden, 4.6 m apart. */
export const HOLES = Array.from({ length: 8 }, (_, i) => [-15 + Math.floor(i / 2) * 4.6 + (i % 2) * 2.3, i % 2 ? -6.1 : -3] as [number, number]);
/** The house stands behind the last hole, this far round from straight back, and its distance is from that hole. */
export const TOWARD = 0.42;
export const houseAt = (feet: number) => [HOLES[7]![0] + feet * FT * Math.sin(TOWARD), HOLES[7]![1] - feet * FT * Math.cos(TOWARD)] as const;

/** What a seismograph beside the house would write, and how far the frame leans, a reading a millisecond. */
export interface Felt {
  /** Along x, up and along z, m/s; the same as movement, m; and the lean along x and z, m. */
  speed: readonly Float32Array[];
  moved: readonly Float32Array[];
  leans: readonly Float32Array[];
}
export function felt(shake: Shake, feet: number, fired: readonly number[], ms = 900): Felt {
  const speed = shake.at(...houseAt(feet), HOLES, fired, ms);
  const moved = speed.map((of) => {
    let far = 0;
    return of.map((v) => (far += v / 1000));
  });
  return { speed, moved, leans: [lean(speed[0]), lean(speed[2])] };
}

/** Largest speed of any one of the three directions, in/s, as a seismograph prints it. */
export const peak = (of: readonly Float32Array[]) => Math.max(...of.map((a) => a.reduce((m, v) => Math.max(m, Math.abs(v)), 0))) / 0.0254;

/** The Bureau of Mines line through its coal-mine readings, in/s: feet over the root of pounds (RI 8507). */
export const line = (feet: number, pounds: number) => S.groundA.value * (feet / Math.sqrt(pounds)) ** -S.groundB.value;

/** Sound at the house, dB, on the Bureau's line for highwall shots (RI 8485): feet over the cube root of pounds. */
export const sound = (feet: number, pounds: number) => 20 * Math.log10((S.airA.value * (feet / Math.cbrt(pounds)) ** -S.airB.value) / 2.9e-9);

/**
 * How far a house's frame leans over its footings through a shot, m, a reading a millisecond, for one
 * direction of the ground's speed: one mass on a spring with the sway and damping measured in frame houses.
 */
export function lean(ground: Float32Array, sway = H.sway.value, damping = H.damping.value) {
  const w = 2 * Math.PI * sway;
  const [h, soft, stiff] = [1e-3, 2 * damping * w, w * w];
  const out = new Float32Array(ground.length);
  // The mass's own speed is what the state carries, so the ground's never has to be differentiated.
  let [x, v] = [0, 0];
  const rate = (at: number, own: number, below: number) => [own - below, -soft * (own - below) - stiff * at] as const;
  for (let t = 1; t < ground.length; t++) {
    const [a, b] = [ground[t - 1]!, ground[t]!];
    const [x1, v1] = rate(x, v, a);
    const [x2, v2] = rate(x + 0.5 * h * x1, v + 0.5 * h * v1, 0.5 * (a + b));
    const [x3, v3] = rate(x + 0.5 * h * x2, v + 0.5 * h * v2, 0.5 * (a + b));
    const [x4, v4] = rate(x + h * x3, v + h * v3, b);
    x += (h / 6) * (x1 + 2 * x2 + 2 * x3 + x4);
    v += (h / 6) * (v1 + 2 * v2 + 2 * v3 + v4);
    out[t] = x;
  }
  return out;
}

/** Stretch in a wall that leans by `far` metres over its height, in millionths: half the shear, as the report has it. */
export const stretch = (far: number) => (0.5e6 * far) / H.wall.value;
