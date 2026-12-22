/**
 * The wheel loader as a machine: its pins, its masses, its cylinders and the person who works it.
 * It is a Caterpillar 980 where Caterpillar prints a number, and follows from the printed numbers
 * where it does not. The motion program moves it; the drawing reads the same pins.
 *
 * Metres: x forward from the front axle, y up from the ground. The bucket is measured from its hinge.
 */
import { LOADER_FACTS as F } from "../measured";

export type P2 = readonly [number, number];
const DEG = Math.PI / 180;
export const turnBy = ([x, y]: P2, a: number): P2 => [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
export const plus = (a: P2, b: P2): P2 => [a[0] + b[0], a[1] + b[1]];
export const far = (a: P2, b: P2) => Math.hypot(b[0] - a[0], b[1] - a[1]);

/**
 * Pins of the Z-bar linkage. `crank` and `arm` are along the arms and square to them. The tower, the
 * cylinders' seats and the bucket's pins are where Caterpillar's side view shows them, moved by a few
 * centimetres until the printed heights, reaches and lengths came out. The rest was searched for: one
 * cylinder at its longest has to hold the bucket at all three rack angles that are printed.
 */
export const PINS = {
  tower: [-0.813, 2.368],
  reach: 3.197,
  crank: [1.745, 0.453],
  top: 0.83,
  foot: 1.002,
  link: 0.981,
  bucket: [-0.106, 0.481],
  tilt: [-0.436, 2.351],
  lift: [-1.005, 1.64],
  arm: [1.35, -0.05],
} as const;

/** Where every pin is with the arms at `lift` and the bucket's floor at `curl`, both from level. */
export function linkage(lift: number, curl: number) {
  const hinge = plus(PINS.tower, turnBy([PINS.reach, 0], lift));
  const crank = plus(PINS.tower, turnBy(PINS.crank, lift));
  const pull = plus(hinge, turnBy(PINS.bucket, curl));
  // The crank's foot is at once `foot` from its pivot and `link` from the bucket's upper pin.
  const d = far(crank, pull);
  const along = (PINS.foot ** 2 - PINS.link ** 2 + d * d) / (2 * d);
  const off = PINS.foot ** 2 - along * along;
  const [ux, uy] = [(pull[0] - crank[0]) / d, (pull[1] - crank[1]) / d];
  const h = Math.sqrt(Math.max(0, off));
  const foot: P2 = [crank[0] + ux * along + uy * h, crank[1] + uy * along - ux * h];
  const k = PINS.top / PINS.foot;
  const top: P2 = [crank[0] - (foot[0] - crank[0]) * k, crank[1] - (foot[1] - crank[1]) * k];
  const arm = plus(PINS.tower, turnBy(PINS.arm, lift));
  return { hinge, crank, pull, foot, top, arm, tilt: far(PINS.tilt, top), lift: far(PINS.lift, arm), sound: off > 0 };
}
/** Point of the cutting edge from the hinge, with the bucket's floor level. */
export const EDGE: P2 = [1.557, -0.298];
/** Angle of the arms that puts the hinge at a height. */
export const armsAt = (height: number) => Math.asin((height - PINS.tower[1]) / PINS.reach);
/** Arms with the bucket's floor on the ground, at carry height and all the way up. */
export const LOW = armsAt(-EDGE[1]);
export const CARRY = armsAt(F.carry.value);
export const HIGH = armsAt(F.high.value);
/** Farthest back that the bucket goes with the arms at `lift`, and farthest down with them up. */
const between = (a: number, b: number, u: number) => a + (b - a) * Math.min(1, Math.max(0, u));
export const racked = (lift: number) =>
  DEG * (lift < CARRY ? between(F.rackGround.value, F.rackCarry.value, (lift - LOW) / (CARRY - LOW)) : between(F.rackCarry.value, F.rackHigh.value, (lift - CARRY) / (HIGH - CARRY)));
export const TIPPED = -F.dumpAngle.value * DEG;

/** Section of the bucket's shell, inside, from lip to top, from the hinge; and the guard above it. */
export const SHELL: P2[] = [[1.44, -0.265], [0.46, -0.265], [0.25, -0.215], [0.14, -0.07], [0.115, 0.2], [0.125, 0.52], [0.16, 0.8], [0.21, 0.98]];
export const GUARD: readonly [P2, P2] = [[0.21, 0.98], [1.12, 1.51]];
export const BUCKET_WIDE = F.bucketWide.value;

/** Plates that carry the stone, for the motion program: half sizes, middle and tilt, from the hinge. */
export function plates() {
  const out: { half: [number, number, number]; at: [number, number, number]; tilt: number }[] = [];
  const half = BUCKET_WIDE / 2;
  const T = 0.02;
  const lay = (p: P2, q: P2) => {
    const long = far(p, q);
    // Each plate runs from its front backward, and its thickness is on the outside.
    const [nx, ny] = [-(p[1] - q[1]) / long, (p[0] - q[0]) / long];
    out.push({ half: [long / 2, T, half], at: [(p[0] + q[0]) / 2 - nx * T, (p[1] + q[1]) / 2 - ny * T, 0], tilt: Math.atan2(p[1] - q[1], p[0] - q[0]) });
  };
  for (let i = 0; i + 1 < SHELL.length; i++) lay(SHELL[i]!, SHELL[i + 1]!);
  lay(GUARD[1], GUARD[0]);
  // The bolt-on edge, then each side in three pieces under its sloping front.
  out.push({ half: [0.1, 0.016, half], at: [EDGE[0] - 0.1, EDGE[1] + 0.016, 0], tilt: 0 });
  for (const s of [-1, 1])
    for (const [x0, x1, y1] of [[0.13, 0.72, 1.02], [0.72, 1, 0.6], [1, 1.25, 0.12]] as const)
      out.push({ half: [(x1 - x0) / 2, (y1 + 0.28) / 2, 0.02], at: [(x0 + x1) / 2, (y1 - 0.28) / 2, s * half], tilt: 0 });
  return out;
}

/* ---------- What follows from the published numbers ---------- */
/** Middle of a full bucket's load, and of the bucket's own steel, from the hinge with its floor level. */
export const LOAD: P2 = [0.72, 0.3];
const STEEL: P2 = [0.55, 0.05];
/** How far the middle of the front frame, its axle and its wheels is behind the front axle. */
const FRONT = 0.45;
/** Leverage of the tilt cylinder on the bucket. */
export const tiltLever = (lift: number, curl: number) => (linkage(lift, curl + 1e-4).tilt - linkage(lift, curl - 1e-4).tilt) / 2e-4;

/**
 * Masses with their middles, [kg, x, y, radius of gyration], each from the joint it hangs on.
 *
 * A loader is tipped with its arms level and its bucket rolled back. Load and machine then balance about
 * the front axle, and with the machine bent by 40 degrees everything behind the hitch reaches back less.
 * The two printed loads give the weight behind the hitch and where its middle is.
 */
export function bodies() {
  const [arms, bucket] = [F.armsMass.value, F.bucketMass.value];
  const hinge = PINS.tower[0] + PINS.reach;
  const reach = hinge + turnBy(LOAD, racked(0))[0];
  const hitch = F.base.value - F.hitch.value;
  /** Rear mass times the distance of its middle behind the hitch. */
  const heft = ((F.tips.value - F.tipsTurned.value) * reach) / (1 - Math.cos(40 * DEG));
  const ahead = arms * (PINS.tower[0] + PINS.reach / 2) + bucket * (hinge + turnBy(STEEL, racked(0))[0]);
  const rest = F.weight.value - arms - bucket;
  // tips * reach + ahead = front * FRONT + rear * hitch + heft, and front + rear = rest.
  const rear = (F.tips.value * reach + ahead - heft - rest * FRONT) / (hitch - FRONT);
  const front = rest - rear;
  return {
    frames: [rest, -(front * FRONT + rear * hitch + heft) / rest, 1.3, 1.9],
    arms: [arms, PINS.reach / 2, 0.15, 0.95],
    bucket: [bucket, ...STEEL, 0.7],
    /** Mass in front of the hitch and behind it, kg, and how far the rear's middle is behind the hitch. */
    split: [front, rear, heft / rear],
  };
}
/** Cylinders: head and rod area together, m², shortest and longest, m. */
export function cylinders() {
  // The pump fills the lift cylinders from carry to full height in the published time.
  const [from, to] = [linkage(CARRY, racked(CARRY)).lift, linkage(HIGH, racked(HIGH)).lift];
  const lift = (F.flow.value * F.raise.value) / (to - from);
  // The tilt cylinder gives the published breakout force, 102 mm behind the edge of a level bucket,
  // and lifts the bucket with it.
  const tilt = (F.breakout.value * (EDGE[0] - 0.102) + F.bucketMass.value * 9.81 * STEEL[0]) / tiltLever(LOW, 0) / F.pressure.value;
  // It stops the bucket: rolled back it is at its longest, and tipped at full height at its shortest.
  const tilts = [linkage(HIGH, TIPPED).tilt, linkage(CARRY, racked(CARRY)).tilt];
  return {
    lift: [lift, lift * 0.7, linkage(LOW - 0.03, 0).lift, to],
    tilt: [tilt, tilt * 0.7, ...tilts],
  };
}
/** How wide each valve opens to the tank, m³/s/√Pa, and the most of the pump's oil it lets by: set so that the empty bucket comes down, and tips, in the published times. */
const VALVES = { lift: [6.7e-6, 1], tilt: [5e-6, 0.656] } as const;

/** Everything `Works.loader` asks for, in its order. */
export function numbers(place: number, lane = 0, lift = CARRY, curl = racked(CARRY)) {
  const [b, c] = [bodies(), cylinders()];
  return new Float64Array(
    [
      PINS.tower, PINS.reach, PINS.crank, PINS.top, PINS.foot, PINS.link, PINS.bucket, PINS.tilt, PINS.lift, PINS.arm,
      b.frames, b.arms, b.bucket,
      F.base.value, F.tire.value * 2, F.roll.value,
      F.power.value, F.driveline.value, F.forward.map((g) => g.value), F.reverse.map((g) => g.value),
      F.flow.value, F.pressure.value,
      c.lift, VALVES.lift, c.tilt, VALVES.tilt,
      F.grip.value, F.rolling.value,
      place, lane, lift, curl,
    ].flat() as number[],
  );
}

/* ---------- The person at the controls ---------- */
/** What the operator sees, from `Works.riding`. */
export function seen(s: ArrayLike<number>) {
  const [x, y, pitch, lift, curl, speed, wheels, front, rear, pull, liftHead, liftRod, tiltHead, tiltRod, pump] = Array.from(s) as number[];
  return { x: x!, y: y!, pitch: pitch!, lift: lift!, curl: curl!, speed: speed!, wheels: wheels!, axles: [front!, rear!] as const, pull: pull!, oil: [liftHead!, liftRod!, tiltHead!, tiltRod!] as const, pump: pump! };
}
export type Seen = ReturnType<typeof seen>;
/** Throttle, gear, brake, lift lever and tilt lever. */
export type Hands = [throttle: number, gear: number, brake: number, lift: number, tilt: number];
const clamp = (v: number, most = 1) => Math.min(most, Math.max(-most, v));

export type Job = "in" | "dig" | "out" | "back" | "over" | "tip" | "away" | "home" | "done";
/** How far the cutting edge is ahead of the front axle with the bucket flat on the ground. */
export const LIP = PINS.tower[0] + PINS.reach * Math.cos(LOW) + EDGE[0];
/** Places along the line the machine drives: the foot of the pile, where it turns, and the truck's side. */
export interface Round {
  pile: number;
  turn: number;
  side: number;
}
/** Works a round with the five controls a loader has, looking up thirty times a second or so. */
export class Operator {
  job: Job = "in";
  /** Seconds in the present job. */
  since = 0;
  constructor(public round: Round) {}
  private next(job: Job) {
    [this.job, this.since] = [job, 0];
  }
  /** Drives to `x` and stops there, no faster than `most`. */
  private to(s: Seen, x: number, most: number): [number, number, number] {
    const off = x - s.x;
    // Speed from which it still stops in the distance left at a gentle 1.2 m/s².
    const want = Math.sign(off) * Math.min(most, Math.sqrt(2 * 1.2 * Math.max(0, Math.abs(off) - 0.05)));
    if (Math.abs(off) < 0.12 && Math.abs(s.speed) < 0.3) return [0, 0, 1];
    const short = want - s.speed;
    const way = Math.sign(want) || 1;
    const gear = way * (most > 2 ? 2 : 1);
    return short * way > 0 ? [Math.min(1, 0.25 + short * way * 0.9), gear, 0] : [0, gear, Math.min(1, -short * way * 0.8)];
  }
  /** Levers that bring the arms and the bucket to a pose. */
  private pose(s: Seen, lift: number, curl: number): [number, number] {
    return [clamp((lift - s.lift) * 9), clamp((curl - s.curl) * 7)];
  }
  look(s: Seen, dt: number): Hands {
    this.since += dt;
    const { round: r } = this;
    switch (this.job) {
      case "in": {
        // Floor flat on the ground, in first gear, straight at the pile until the bucket is half its
        // depth inside or the pile holds the machine back.
        const inside = s.x + LIP - r.pile;
        if (inside > 0.7 || (this.since > 1 && inside > 0.1 && s.speed < 0.6)) this.next("dig");
        const ready = s.lift - LOW < 0.03 && Math.abs(s.curl) < 0.06;
        return [ready || s.x < r.pile - 6 ? 0.75 : 0.1, 1, 0, ...this.pose(s, LOW, -0.02)];
      }
      case "dig": {
        // Push, load the front tires with a little lift, and roll the bucket back a bite at a time
        // whenever the pile stops it.
        const back = racked(s.lift) - 0.05;
        if (s.curl > back || this.since > 14) this.next("out");
        const stuck = s.speed < 0.45;
        // Rear tires that go light say the pile is too heavy to break out here: ease off the levers.
        const firm = clamp((s.axles[1] - 25e3) / 45e3, 1);
        const ease = Math.max(0, firm);
        // No use in pushing on once the whole floor of the bucket is under the pile.
        const push = s.x + LIP - r.pile > 1.7 ? 0.35 : 1;
        return [push, 1, 0, (stuck ? 0.45 : 0.15) * ease, (stuck ? 0.8 : 0.3) * ease];
      }
      case "out": {
        const [lift, tilt] = this.pose(s, CARRY + 0.05, racked(CARRY));
        if (s.lift > CARRY - 0.03 && s.curl > racked(CARRY) - 0.06) this.next("back");
        return [0.2, 0, 0.4, lift, tilt];
      }
      case "back": {
        if (Math.abs(s.x - r.turn) < 0.15 && Math.abs(s.speed) < 0.3) this.next("over");
        return [...this.to(s, r.turn, 3), ...this.pose(s, CARRY, racked(CARRY))];
      }
      case "over": {
        const up = s.lift > HIGH - 0.03;
        if (up && Math.abs(s.x - r.side) < 0.15 && Math.abs(s.speed) < 0.3) this.next("tip");
        // The arms go up on the way across; it waits short of the truck until they are there.
        return [...this.to(s, up ? r.side : r.side - 2, 2.6), ...this.pose(s, HIGH, racked(HIGH) - 0.12)];
      }
      case "tip": {
        if (s.curl < TIPPED + 0.05 && this.since > 2.6) this.next("away");
        return [0, 0, 1, clamp((HIGH - s.lift) * 9), clamp((TIPPED - s.curl) * 7)];
      }
      case "away": {
        if (Math.abs(s.x - r.turn) < 0.15 && Math.abs(s.speed) < 0.3) this.next("home");
        // Down only once the bucket is clear of the truck.
        const clear = s.x < r.side - 2.4;
        return [...this.to(s, r.turn, 3), ...this.pose(s, clear ? LOW + 0.02 : HIGH, clear ? 0 : 0.1)];
      }
      default:
        return [0, 0, 1, 0, 0];
    }
  }
}
