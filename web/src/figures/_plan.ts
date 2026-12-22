/**
 * One crushing line, dimensioned. The drawing and the physics both read this table, so a plate on
 * screen is the plate the stone hits. Metres, kilograms, radians; x runs with the stone, y is up and
 * z comes toward the reader, whose side of each machine is cut away.
 *
 * The jaw is a Metso Nordberg C120, the feeder a 42 in by 16 ft Telsmith, and the screen a 5 by 16 ft inclined
 * three-deck one on a single shaft, set as the published guide has it for its coarsest decks. The belts lie on
 * rollers at 35 degrees, 1050 mm wide to the screen and 900 after it, and rise less than 18. `measured.ts` has
 * the published numbers and where each is printed; what is only our estimate says so.
 */
import { BELT_FACTS, CRUSHER_FACTS, FEEDER_FACTS, HAULER_FACTS, ROCK_FACTS, SCREEN_FACTS } from "../measured";
export type P3 = readonly [number, number, number];

/** A flat plate the stone slides on: centre, half sizes, and its tilt about z (or x where said). */
export interface Slide {
  at: P3;
  half: P3;
  tilt: number;
  /** Turned about x instead, for the belts that run away from the reader. */
  roll?: number;
}
const DEG = Math.PI / 180;

/* ---------- Jaw crusher, about its shaft ---------- */
export const JAW = {
  shaft: [0, 5.3, 0] as P3,
  /** Eccentric throw: the top of the jaw moves twice this. */
  throw: 0.019,
  rpm: CRUSHER_FACTS.speed.value,
  power: CRUSHER_FACTS.power.value,
  pitman: 6200,
  flywheels: 4600,
  gyration: 0.6,
  /** Half the width of the chamber. */
  half: CRUSHER_FACTS.wide.value / 2,
  /** Faces of the fixed and moving jaw, top and bottom, from the shaft. */
  fixed: [[-1.3, 0.32], [-0.46, -1.62]] as const,
  moving: [[-0.42, 0.32], [-0.27, -1.62]] as const,
  liner: 0.09,
  /** Toggle seats on the pitman, from the eccentric, and on the frame, from the shaft. */
  foot: [0.12, -1.48] as const,
  seat: [0.82, -1.84] as const,
  flywheel: { r: 0.82, wide: 0.3, z: 1.02 },
  motor: { at: [2.35, -1.72] as const, r: 0.128 },
};

/* ---------- The two shaken machines ---------- */
interface Shaken {
  rest: P3;
  mass: number;
  gyration: number;
  /** Half the distance between the spring seats, and how far below the middle they are. */
  half: number;
  drop: number;
  spring: { wire: number; mean: number; turns: number; height: number };
  /** Shaft places from the centre of mass; their distance is the gears' centre distance. */
  shafts: readonly [readonly [number, number], readonly [number, number]];
  weight: { mass: number; at: number };
  stroke: number;
  power: number;
  /** Below zero it turns clockwise, with the flow of rock to the right. */
  rpm: number;
  /** Timing gears, where two shafts turn against each other. One shaft alone shakes the box in a circle. */
  gears?: { teeth: number; module: number; face: number };
}
const twin = (x: number, y: number, gap: number, stroke: number): Shaken["shafts"] => {
  // The shafts lie across the stroke, so their pull runs through the middle of the box.
  const [s, c] = [Math.sin(stroke), Math.cos(stroke)];
  return [[x - (s * gap) / 2, y + (c * gap) / 2], [x + (s * gap) / 2, y - (c * gap) / 2]];
};
/** What a box of `mass` needs on each of its `shafts` to travel `stroke` from end to end, its middle at `at`. */
const unbalance = (mass: number, stroke: number, at: number, shafts: number) => ({ mass: (mass * stroke) / 2 / (at - stroke / 2) / shafts, at });
export const FEEDER = {
  rest: [-3.75, 6, 0],
  mass: 3300,
  gyration: 1.35,
  half: 1.55,
  drop: 0.12,
  spring: { wire: 0.026, mean: 0.15, turns: 6, height: 0.34 },
  shafts: twin(0.45, -0.48, 0.24, 35 * DEG),
  weight: unbalance(3300, FEEDER_FACTS.stroke.value, 0.075, 2),
  stroke: 35 * DEG,
  power: FEEDER_FACTS.power.value,
  rpm: FEEDER_FACTS.speed.value,
  gears: { teeth: 24, module: 0.01, face: 0.06 },
} satisfies Shaken;
/** Its pan, from the centre of mass: it falls five degrees toward the crusher. */
export const PAN: Slide = { at: [0.02, -0.02, 0], half: [2.25, 0.03, 0.5], tilt: -5 * DEG };

/**
 * How far the screen's decks fall toward their discharge, and a place on the box from its middle. The steepest
 * the guide gives for this stroke: at 20 degrees, stones near the size of the openings sit in them and the decks fill up.
 */
export const LEAN = -SCREEN_FACTS.slope[1].value * DEG;
export const leant = (x: number, y: number): readonly [number, number] => [x * Math.cos(LEAN) - y * Math.sin(LEAN), x * Math.sin(LEAN) + y * Math.cos(LEAN)];
/** An inclined screen on one unbalanced shaft through its middle, which turns with the flow. */
export const SCREEN = {
  rest: [13.84, 3.86, 0],
  // The printed weight has the base in it. About two thirds of that is our estimate for what moves.
  mass: 3000,
  gyration: 1.5,
  half: 1.85,
  drop: 0.62,
  spring: { wire: 0.024, mean: 0.15, turns: 6, height: 0.36 },
  shafts: [leant(0, 0.2), leant(0, 0.2)],
  weight: unbalance(3000, SCREEN_FACTS.stroke.value, 0.09, 1),
  stroke: 0,
  power: SCREEN_FACTS.power.value,
  rpm: -SCREEN_FACTS.speed.value,
} satisfies Shaken;
/** The tube around the shaft, across the box between its two upper decks. */
export const HOUSING = { at: [0, 0.2], r: 0.1 } as const;
/**
 * Decks from the top, along the box: height from the centre of mass, clear width and length of the
 * openings, and wire: 6, 4 and 2 in. They are slotted along the flow, so that stones near the width don't lodge.
 */
export const DECKS = [
  { y: 0.5, open: 0.1524, slot: 0.305, wire: 0.02 },
  { y: -0.14, open: 0.1016, slot: 0.203, wire: 0.016 },
  { y: -0.62, open: 0.0508, slot: 0.102, wire: 0.01 },
] as const;
/** Half length and half width of a deck, and the friction of rock on its wire. */
export const DECK = { long: 2.35, wide: 0.75, grip: ROCK_FACTS.grip.value };
/** The plate that closes the feed end of the box, from its foot to its lip, and how far back it is. */
export const TAIL = { x: -2.45, foot: -0.92, lip: 0.58 } as const;
/** The feed lip on that plate: it reaches back under the belt's head and shakes with the box. */
export const LIP = { x: [-2.65, -2.25], y: 0.6 } as const;

/* ---------- Belts ---------- */
export interface Belt {
  name: string;
  /** Where the carrying side starts and ends, along its middle. */
  from: P3;
  to: P3;
  /** Half the flat middle and the width of each wing, and the wings' angle. */
  flat: number;
  wing: number;
  trough: number;
  speed: number;
  pulley: number;
}
const TROUGH = BELT_FACTS.trough.value * DEG;
/** A belt on three equal rollers. */
const rolled = (width: number) => ({ flat: width / 6, wing: width / 3, trough: TROUGH });
export const MAIN: Belt = { name: "main", from: [-1.15, 1.83, 0], to: [11.33, 5.88, 0], ...rolled(1.05), speed: 1.75, pulley: 0.25 };
/** The belts that take each product away, and those of the stacker and the yard. */
export const AWAY = { ...rolled(0.9), speed: 1.5, pulley: 0.2 } as const;
const away = (name: string, x: number, y: number): Belt => ({ ...AWAY, name, from: [x, y, 0.85], to: [x, y + 1.35, -7.4] });
/** Products in the order the page lists them: over the top deck, the middle, the bottom, and through. */
export const PRODUCTS: Belt[] = [away("p0", 18.99, 0.7), away("p1", 17.84, 0.7), away("p2", 16.69, 0.7), away("p3", 14.74, 0.7)];

/* ---------- Chutes: plates between machines ---------- */
const plank = (x0: number, y0: number, x1: number, y1: number, half: number, thick = 0.02, z = 0): Slide => ({
  at: [(x0 + x1) / 2, (y0 + y1) / 2, z],
  half: [Math.hypot(x1 - x0, y1 - y0) / 2, thick, half],
  tilt: Math.atan2(y1 - y0, x1 - x0),
});
const side = (x0: number, x1: number, y0: number, y1: number, z: number): Slide => ({ at: [(x0 + x1) / 2, (y0 + y1) / 2, z], half: [(x1 - x0) / 2, (y1 - y0) / 2, 0.02], tilt: 0 });
/** A plate that leans in toward the belt from above, on either side of it. */
const lean = (x0: number, x1: number, y0: number, z0: number, y1: number, z1: number): Slide => ({
  at: [(x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2],
  half: [(x1 - x0) / 2, Math.hypot(y1 - y0, z1 - z0) / 2, 0.02],
  tilt: 0,
  roll: Math.atan2(z1 - z0, y1 - y0),
});
/** A skirt along the main belt, clear of its wings. */
const RISE = Math.atan2(MAIN.to[1] - MAIN.from[1], MAIN.to[0] - MAIN.from[0]);
const skirt = (x0: number, x1: number, gap: number, high: number, z: number): Slide => {
  const [mid, up] = [(x0 + x1) / 2, gap + high / 2];
  const y = MAIN.from[1] + (mid - MAIN.from[0]) * Math.tan(RISE);
  return { at: [mid - Math.sin(RISE) * up, y + Math.cos(RISE) * up, z], half: [(x1 - x0) / 2 / Math.cos(RISE), high / 2, 0.02], tilt: RISE };
};
/** Skirts beside a product belt where the stone lands on it. */
const beside = (b: Belt): Slide[] => {
  const slope = (b.to[1] - b.from[1]) / (b.from[2] - b.to[2]);
  return [-1, 1].map((s) => ({ at: [b.from[0] + s * 0.3, b.from[1] + (b.from[2] + 0.7) * slope + 0.27, -0.7], half: [0.012, 0.15, 1.5], tilt: 0, roll: Math.atan(slope) }));
};
/** The top of a product belt's skirts where they stand highest under a chute. Lips reach over them, or stones wedge in the gap and dam the chute. */
const LIPS = 1.43;
const [HEAD, FLOW] = [MAIN.to, PRODUCTS.map((b) => b.from[0])] as [P3, [number, number, number, number]];
const box = (x: number, y: number): readonly [number, number] => {
  const [a, b] = leant(x, y);
  return [SCREEN.rest[0] + a, SCREEN.rest[1] + b];
};
/** Height of the foot of the box, over a place along the floor. */
const foot = (x: number) => {
  const [a, b] = box(0, TAIL.foot);
  return b + (x - a) * Math.tan(LEAN);
};
/** From under the end of a deck to over the belt that takes its stone: near enough that no stone falls between, and clear of the shaking. */
const off = (deck: number, to: number): Slide => {
  const [x, y] = box(DECK.long, DECKS[deck]!.y);
  return plank(x + 0.05, y - 0.11, to - 0.26, LIPS, 0.78);
};
export const CHUTES = {
  /** Under the crusher, onto the main belt. */
  drop: [plank(-1.28, 3.55, -0.8, 2.04, 0.62), plank(0.3, 3.34, 1.14, 3.1, 0.6), lean(-1.25, 0.95, 2.74, -0.38, 3.5, -0.68), lean(-1.25, 0.95, 2.74, 0.38, 3.5, 0.68), skirt(-1.05, 2.3, 0.17, 0.42, -0.43), skirt(-1.05, 2.3, 0.17, 0.42, 0.43)],
  /** From the head pulley onto the top deck. */
  feed: [
    plank(HEAD[0] + 1.16, HEAD[1] + 0.7, HEAD[0] + 1.29, HEAD[1] - 0.25, 0.62),
    ...[-0.64, 0.64].flatMap((z) => [side(HEAD[0] - 0.22, HEAD[0] + 1.28, HEAD[1] - 0.09, HEAD[1] + 0.8, z), side(HEAD[0] + 0.38, HEAD[0] + 1.28, HEAD[1] - 0.32, HEAD[1] - 0.09, z)]),
  ],
  /** Off the end of each deck. The dividers keep the products apart. */
  off: [
    off(0, FLOW[0]),
    off(1, FLOW[1]),
    off(2, FLOW[2]),
    plank(FLOW[0] + 0.65, 3.4, FLOW[0] + 0.33, 1.25, 0.78),
    ...[-0.81, 0.81].map((z) => side(box(DECK.long, 0)[0] + 0.1, FLOW[0] + 0.65, 1.41, 3.7, z)),
  ],
  /** Hopper under the bottom deck. */
  under: [
    plank(box(-DECK.long, 0)[0] - 0.3, 3.62, FLOW[3] - 0.26, LIPS, 0.79),
    // It starts under the third deck's chute, so that what drops at the very end of the deck still lands on it.
    plank(box(DECK.long, DECKS[2].y)[0] + 0.14, 2.08, FLOW[3] + 0.26, LIPS, 0.79),
    // Its sides step down under the box, clear of its foot.
    ...[-0.81, 0.81].flatMap((z) => [0, 1, 2, 3, 4].map((i) => side(FLOW[3] - 3.35 + i * 0.9, FLOW[3] - 2.45 + i * 0.9, 1.35, foot(FLOW[3] - 2.45 + i * 0.9) - 0.13, z))),
  ],
  skirts: PRODUCTS.flatMap(beside),
};
/* ---------- The truck that feeds it ---------- */
const H = HAULER_FACTS;
/** Courses of 0.61 m concrete block in the wall that the truck backs up to. */
export const COURSES = 12;
/**
 * A Caterpillar 770G backed up to the hopper. Its own measures run back from the rear axle and up from the
 * ground. The floor falls from the tail to the foot of the front wall; the hinge is where the drawing in the
 * brochure has it, and leaves the printed clearance under the tail when the body is all the way up.
 */
export const TRUCK = {
  pin: [0.41, 1.65],
  /** The end of the floor, how thick it is there, and the other end, at the front wall. */
  lip: [H.tail.value, H.rail.value - 0.7],
  brow: 0.17,
  heel: [H.tail.value - H.bed.value + 0.56, H.rail.value - H.deep.value],
  held: H.held.value * DEG,
} as const;
/** A place on the body, once it is raised by `up`. */
export const raised = ([x, y]: readonly [number, number], up: number = TRUCK.held): readonly [number, number] => {
  const [a, b] = [x - TRUCK.pin[0], y - TRUCK.pin[1]];
  return [TRUCK.pin[0] + a * Math.cos(up) + b * Math.sin(up), TRUCK.pin[1] + b * Math.cos(up) - a * Math.sin(up)];
};
/** Where the tail hangs over the hopper, the ground the truck stands on, and so its rear axle. */
const TAILS = -6.98;
export const PAD = COURSES * 0.61;
export const PARKED = [TAILS - raised(TRUCK.lip)[0], PAD] as const;
/** The floor of the body as it is held: its end over the hopper, its slope, and a place on it so far up from the end. */
export const SPOUT = { x: TAILS, y: PAD + raised(TRUCK.lip)[1], slope: TRUCK.held - Math.atan2(TRUCK.lip[1] - TRUCK.heel[1], TRUCK.lip[0] - TRUCK.heel[0]), half: H.inside.value / 2 };
export const upFloor = (s: number): readonly [number, number] => [SPOUT.x - s * Math.cos(SPOUT.slope), SPOUT.y + s * Math.sin(SPOUT.slope)];
const floorOf = (long: number): Slide => {
  const [x, y] = upFloor(long / 2);
  return { at: [x - 0.05 * Math.sin(SPOUT.slope), y - 0.05 * Math.cos(SPOUT.slope), 0], half: [long / 2, 0.05, SPOUT.half], tilt: -SPOUT.slope };
};
/** The part of the body that loose rock slides through: its floor and its sides. */
export const BODY: Slide[] = [
  floorOf(4.4),
  ...[-1, 1].map((z): Slide => {
    const [x, y] = upFloor(2.2);
    return { at: [x + 0.4 * Math.sin(SPOUT.slope), y + 0.4 * Math.cos(SPOUT.slope), z * (SPOUT.half + 0.02)], half: [2.2, 0.5, 0.02], tilt: -SPOUT.slope };
  }),
];

/** Hopper over the feeder: upright beside the pan, then wings at 45 degrees that open wider than the truck, and a front with a gate under it. */
export const HOP = { from: -6.93, to: -3.4, neck: 0.54, foot: 6.66, bend: 7.05, top: 8.95, gate: 7.55 } as const;
const WING = HOP.neck + HOP.top - HOP.bend;
export const HOPPER: Slide[] = [
  plank(-7.1, 8.22, -6.05, 6.25, WING),
  side(-6.4, HOP.to, HOP.foot, HOP.bend, -HOP.neck),
  side(-6.4, HOP.to, HOP.foot, HOP.bend, HOP.neck),
  ...[-1, 1].map((z) => lean(HOP.from, HOP.to, HOP.bend, z * HOP.neck, HOP.top, z * WING)),
  { at: [HOP.to, (HOP.gate + HOP.top) / 2, 0], half: [0.02, (HOP.top - HOP.gate) / 2, WING], tilt: 0 },
  // Beside the gate the wings close off to the neck.
  ...[-1, 1].map((z): Slide => ({ at: [HOP.to, (HOP.bend + HOP.gate) / 2 - 0.1, z * (HOP.neck + 0.35)], half: [0.02, (HOP.gate - HOP.bend) / 2 + 0.1, 0.35], tilt: 0 })),
];

/** Stones that go in, as the edge of a cube of the same volume: they come loose from the load in the truck, up its floor, and slide down it. */
const [LOOSE, FAST] = [upFloor(3.75), 0.8];
export const FEED = {
  small: 0.24,
  large: 0.44,
  area: [[LOOSE[0], LOOSE[1] + 0.36, -1.4], [LOOSE[0] + 0.3, LOOSE[1] + 0.5, 1.4]] as const,
  speed: [FAST * Math.cos(SPOUT.slope), -FAST * Math.sin(SPOUT.slope), 0] as P3,
};
/** Real minutes are shown this many times slower, so that an eccentric at 230 rpm can be followed. */
export const SLOW = 4;
/** What the stones are cut from: the seed of their shapes, and how many kinds of whole stone go in. */
export const KIN = { seed: 41, whole: 3 } as const;
/** What it takes for every belt to carry a steady load from empty: seconds at a feed in short tons an hour. */
export const FULL = { seconds: 180, feed: 520 };
