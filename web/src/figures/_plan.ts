/**
 * One crushing line, dimensioned. The drawing and the physics both read this table, so a plate on
 * screen is the plate the stone hits. Metres, kilograms, radians; x runs with the stone, y is up and
 * z comes toward the reader, whose side of each machine is cut away.
 *
 * Sizes are in the class of common machines: a 1200 x 870 mm single-toggle jaw at 230 rpm on 160 kW
 * (Metso Nordberg C120 brochure), a 1.5 x 4.8 m triple-deck screen, eighteen degrees downhill with
 * a 19 mm stroke along 45 degrees to its decks, and troughed belts, 1120 mm wide to the screen and 880 mm
 * after it, at under 18 degrees (CEMA, Belt Conveyors for Bulk Materials).
 */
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
  rpm: 230,
  power: 160e3,
  pitman: 6200,
  flywheels: 4600,
  gyration: 0.6,
  /** Half the width of the chamber. */
  half: 0.6,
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
  rpm: number;
  gears: { teeth: number; module: number; face: number };
}
const twin = (x: number, y: number, gap: number, stroke: number): Shaken["shafts"] => {
  // The shafts lie across the stroke, so their pull runs through the middle of the box.
  const [s, c] = [Math.sin(stroke), Math.cos(stroke)];
  return [[x - (s * gap) / 2, y + (c * gap) / 2], [x + (s * gap) / 2, y - (c * gap) / 2]];
};
export const FEEDER = {
  rest: [-3.75, 6, 0],
  mass: 3300,
  gyration: 1.35,
  half: 1.55,
  drop: 0.12,
  spring: { wire: 0.026, mean: 0.15, turns: 6, height: 0.34 },
  shafts: twin(0.45, -0.48, 0.24, 35 * DEG),
  weight: { mass: 120, at: 0.075 },
  stroke: 35 * DEG,
  power: 22e3,
  rpm: 820,
  gears: { teeth: 24, module: 0.01, face: 0.06 },
} satisfies Shaken;
/** Its pan, from the centre of mass: it falls five degrees toward the crusher. */
export const PAN: Slide = { at: [0.02, -0.02, 0], half: [2.25, 0.03, 0.5], tilt: -5 * DEG };

/** How far the screen's decks fall toward their discharge, and a place on the box from its middle. */
export const LEAN = -18 * DEG;
export const leant = (x: number, y: number): readonly [number, number] => [x * Math.cos(LEAN) - y * Math.sin(LEAN), x * Math.sin(LEAN) + y * Math.cos(LEAN)];
export const SCREEN = {
  rest: [12.3, 3.62, 0],
  mass: 5600,
  gyration: 1.55,
  half: 1.85,
  drop: 0.62,
  spring: { wire: 0.03, mean: 0.165, turns: 6, height: 0.36 },
  shafts: twin(...leant(0.62, 0.94), 0.24, 45 * DEG + LEAN),
  weight: { mass: 290, at: 0.098 },
  stroke: 45 * DEG + LEAN,
  power: 30e3,
  // Slower than this, stones close to the size of the openings wedge and the decks fill up.
  rpm: 900,
  gears: { teeth: 24, module: 0.01, face: 0.08 },
} satisfies Shaken;
/**
 * Decks from the top, along the box: height from the centre of mass, clear width and length of the
 * openings, and wire. They are slotted along the flow, so that stones near the width don't lodge.
 */
export const DECKS = [
  { y: 0.36, open: 0.18, slot: 0.36, wire: 0.02 },
  { y: -0.14, open: 0.135, slot: 0.27, wire: 0.018 },
  { y: -0.62, open: 0.1, slot: 0.2, wire: 0.014 },
] as const;
/** Half length and half width of a deck, and the friction of rock on its wire. */
export const DECK = { long: 2.35, wide: 0.75, grip: 0.55 };
/** The plate that closes the feed end of the box, from its foot to its lip, and how far back it is. */
export const TAIL = { x: -2.45, foot: -0.92, lip: 0.44 } as const;
/** The feed lip on that plate: it reaches back under the belt's head and shakes with the box. */
export const LIP = { x: [-2.585, -2.25], y: 0.46 } as const;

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
const TROUGH = 32 * DEG;
export const MAIN: Belt = { name: "main", from: [-1.15, 1.83, 0], to: [9.57, 5.3, 0], flat: 0.2, wing: 0.36, trough: TROUGH, speed: 1.75, pulley: 0.25 };
const away = (name: string, x: number, y: number): Belt => ({ name, from: [x, y, 0.85], to: [x, y + 1.35, -7.4], flat: 0.17, wing: 0.27, trough: TROUGH, speed: 1.5, pulley: 0.2 });
/** Products in the order the page lists them: over the top deck, the middle, the bottom, and through. */
export const PRODUCTS: Belt[] = [away("p0", 18, 0.7), away("p1", 16.7, 0.7), away("p2", 15.4, 0.7), away("p3", 13.1, 0.7)];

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
export const CHUTES = {
  /** Under the crusher, onto the main belt. */
  drop: [plank(-1.28, 3.55, -0.8, 2.04, 0.62), plank(0.3, 3.34, 1.14, 3.1, 0.6), lean(-1.25, 0.95, 2.74, -0.38, 3.5, -0.68), lean(-1.25, 0.95, 2.74, 0.38, 3.5, 0.68), skirt(-1.05, 2.3, 0.17, 0.42, -0.43), skirt(-1.05, 2.3, 0.17, 0.42, 0.43)],
  /** From the head pulley onto the top deck. */
  feed: [plank(10.73, 6, 10.86, 5.05, 0.62), ...[-0.64, 0.64].flatMap((z) => [side(9.35, 10.85, 5.21, 6.1, z), side(9.95, 10.85, 4.98, 5.21, z)])],
  /** Off the end of each deck. The dividers keep the products apart. */
  off: [plank(14.77, 3.08, 17.64, 1.43, 0.78), plank(14.61, 2.6, 16.34, 1.47, 0.78), plank(14.46, 2.14, 15.04, 1.37, 0.78), plank(18.65, 3.05, 18.36, 1.25, 0.78), side(14.45, 18.65, 1.41, 3.35, -0.81), side(14.45, 18.65, 1.41, 3.35, 0.81)],
  /** Hopper under the bottom deck. Its lips reach over the belt's skirts: short of them, small stones wedge in the gap and dam the chute. */
  under: [
    plank(9.8, 3.3, 12.84, 1.43, 0.79),
    plank(14.36, 1.96, 13.36, 1.43, 0.79),
    ...[-0.81, 0.81].flatMap((z) => [side(9.8, 11.4, 1.35, 2.7, z), side(11.4, 12.9, 1.35, 2.24, z), side(12.9, 14.36, 1.35, 1.86, z)]),
  ],
  skirts: PRODUCTS.flatMap(beside),
};
/** Hopper over the feeder. */
export const HOPPER: Slide[] = [plank(-7.1, 8.22, -6.05, 6.25, 0.72), side(-6.4, -3.4, 6.66, 8.22, -0.54), side(-6.4, -3.4, 6.66, 8.22, 0.54)];

/** Stones that go in, as the edge of a cube of the same volume. */
export const FEED = { small: 0.24, large: 0.44, area: [[-5.9, 7.6, -0.27], [-4.2, 8, 0.27]] as const };
/** Real minutes are shown this many times slower, so that an eccentric at 230 rpm can be followed. */
export const SLOW = 4;
/** The stones the line starts with, and how they break: three parents, then 5, 4 and 3 pieces. */
export const KIN = [41, 3, [5, 4, 3]] as const;
/** What it takes for every belt to carry a steady load from empty: seconds at a feed in short tons an hour. */
export const FULL = { seconds: 180, feed: 520 };
