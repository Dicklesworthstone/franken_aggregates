/** The inputs every figure opens with. The build runs these too, so the page arrives with real answers in it. */
export const PRODUCTS = ["Premium", "Intermediate", "Sand", "Base"] as const;
/** Margin per ton sold, before the shared cost of blasting and crushing the feed. */
export const MARGIN = [12, 8, 10, 4] as const;
/** Tons an hour of each product at the plant's two settings. */
export const SETTINGS = [
  { name: "Setting A", feed: 500, makes: [200, 100, 75, 100] },
  { name: "Setting B", feed: 420, makes: [117.6, 92.4, 126, 63] },
] as const;

export const OPEN = {
  slate: { caps: [300000, 250000, 150000, 300000], hours: 2000 },
  plan: { t1: 1000, t2: 1000 },
  bottleneck: { old: 600, new: 750, screen: 520, line: 500, hours: 1800 },
  shot: { distance: 500, charge: 60, scatter: 0.5, times: [0, 10, 35, 45, 70, 80, 105, 115] },
  pile: { made: 100000, made_sd: 1500, ticket_wet: 96842, moisture: "0.05", moisture_sd: 0.002, scale_rel: "0.001", pile_sd: 3000, gap: 2000 },
  blend: { total: 100000, share: 50 },
  reach: { speed: 40, fixed_h: "0.4", truck_rate: 120, payload: 25 },
  mix: { share: 80, move: -1 },
  evidence: { gain: 200000, loss: 1200000, accuracy: 95, cost: 50000 },
  desk: { ceiling: 80, mandate: 70, sibling: 60, tons: 30 },
  rail: { order: 35000, yard: 35000, saving: 3, cost: 18000, low: 20000, high: 40000 },
  clean: { runs: 60 },
};

/** Two products, last year and this year. Unit costs hold; tons shift between them and both prices move together. */
export const MIX = { tons: 100000, prices: [15, 25], costs: [10, 23], share: 20 } as const;
export function mixRequest(share: number, move: number) {
  const lines = (s: number, by: number) =>
    MIX.prices.map((p, i) => ({ tons: (MIX.tons * (i ? s : 100 - s)) / 100, price: (p + by).toFixed(2), cost: MIX.costs[i] }));
  return { before: lines(MIX.share, 0), after: lines(share, move) };
}
/** Lot A is too clean for the specification and lot B too dirty: 5% and 20% fines against a 10 to 15% band. */
export const blendRequest = (share: number) => ({
  tons_a: (OPEN.blend.total * share) / 100,
  tons_b: (OPEN.blend.total * (100 - share)) / 100,
  fines_a: "0.05",
  fines_b: "0.20",
  low: "0.10",
  high: "0.15",
});
/** The dispatch desk asks for tons from a yard whose ceiling it shares with the wholesale desk. */
export const deskRequest = (tons: number, sibling: number, twist = "") => ({
  desk: "dispatch",
  ceiling: OPEN.desk.ceiling,
  mandate: OPEN.desk.mandate,
  used_yard: sibling,
  used_desk: 0,
  tons,
  twist,
});
export const pileRequest = (gap: number, pile_sd: number, moisture_points: number) => ({
  ...OPEN.pile,
  gap,
  pile_sd,
  moisture_sd: (moisture_points / 100).toFixed(4),
});
/** Accuracies the value curve is drawn through, in percent. */
export const CURVE = Array.from({ length: 51 }, (_, i) => 50 + i);
export const evidenceRequest = (o: { gain: number; loss: number; accuracy: number; cost: number; late: boolean }) => ({
  ...o,
  accuracy: (o.accuracy / 100).toFixed(2),
  curve: CURVE.map((a) => (a / 100).toFixed(2)),
});

/** Trucks to weigh: axle gaps in feet, what each axle carries empty in pounds, and how the load spreads over them. */
export interface Rig {
  name: string;
  kind: "dump" | "semi";
  gaps: number[];
  tare: number[];
  share: number[];
  rating: number[];
  /** Cubic yards in the box. */
  volume: number;
  /** The gap the reader can stretch, and how far. */
  slide: number;
  range: [lo: number, hi: number];
}
export const RIGS = {
  semi: { name: "5-axle semi", kind: "semi", gaps: [11, 4, 32, 4], tare: [10000, 5000, 5000, 5000, 5000], share: [2, 12, 12, 12, 12], rating: [12000, 20000, 20000, 20000, 20000], volume: 24, slide: 2, range: [10, 36] },
  short: { name: "Short semi", kind: "semi", gaps: [11, 4, 18, 4], tare: [10000, 5000, 5000, 5000, 5000], share: [2, 12, 12, 12, 12], rating: [12000, 20000, 20000, 20000, 20000], volume: 24, slide: 2, range: [10, 36] },
  tri: { name: "4-axle dump", kind: "dump", gaps: [12, 4, 4], tare: [11000, 5700, 5700, 5700], share: [4, 10, 10, 10], rating: [18000, 20000, 20000, 20000], volume: 18, slide: 0, range: [8, 20] },
  dump: { name: "3-axle dump", kind: "dump", gaps: [14, 4.33], tare: [11000, 8000, 8000], share: [4, 11, 11], rating: [18000, 20000, 20000], volume: 16, slide: 0, range: [8, 20] },
} as const satisfies Record<string, Rig>;
export type RigName = keyof typeof RIGS;
/** One lane-mile of base: 12 feet wide, 8 inches deep, at 1.45 short tons a cubic yard. */
export const LANE_MILE = "2268.44";
/** `pounds` loads the truck by hand; without it the engine fills to the legal limit. */
export function truckRequest(name: RigName, gap: number, water: number, pounds?: number) {
  const r: Rig = RIGS[name];
  return {
    spacings: r.gaps.map((g, i) => (i === r.slide ? gap : g)),
    tare: r.tare,
    share: r.share,
    rating: r.rating,
    volume: r.volume,
    density: "1.35",
    moisture: (water / 100).toFixed(3),
    need: LANE_MILE,
    ...(pounds === undefined ? {} : { payload: pounds }),
  };
}

/** Vulcan Materials, 2025 annual report: millions of tons, and dollars in millions beside dollars a ton. */
export const FILING = {
  tons: "226.8",
  lines: [
    { name: "Freight-adjusted revenue", amount: "4985.4", rate: "21.98" },
    { name: "Gross profit", amount: "1964.8", rate: "8.66" },
    { name: "Cash gross profit", amount: "2568.3", rate: "11.33" },
  ],
} as const;
/** The filing with the last digit of its tonnage and of each rate moved by whole steps. */
export const filingRequest = (steps: readonly number[]) => ({
  tons: (Number(FILING.tons) + (steps[0] ?? 0) / 10).toFixed(1),
  lines: FILING.lines.map((l, i) => ({ amount: l.amount, rate: (Number(l.rate) + (steps[i + 1] ?? 0) / 100).toFixed(2) })),
});

/** A truck costs $90.89 an hour with fuel (ATRI, 2024) and averages 40 mph, with 24 minutes to load, wait and dump. */
export const ROAD = { state: "NC", miles: 1, haul: 20, truck_rate: "90.89" } as const;
export const roadRequest = (miles: number, haul: number, per_tonne: number[]) => ({
  miles,
  width: 12,
  inches: 8,
  density: "1.45",
  haul,
  truck_rate: ROAD.truck_rate,
  payload: 25,
  speed: 40,
  fixed_h: "0.4",
  per_tonne: per_tonne.map((v) => v.toFixed(2)),
});

export type Sale = { kind: "promise" | "load"; order: string; tons: number } | { kind: "again"; of: number };
/** A morning at the yard: three orders, one more than there is stone for, then a truck booked by a double-click. */
export const BOOK = {
  opening: 10000,
  events: [
    { kind: "promise", order: "A", tons: 6000 },
    { kind: "promise", order: "B", tons: 3000 },
    { kind: "promise", order: "C", tons: 2500 },
    { kind: "load", order: "A", tons: 25 },
    { kind: "again", of: 3 },
  ] as Sale[],
};

/** The repository's known-answer suites, in the order the page runs them, and what each one is about. */
export const SUITES: [id: string, name: string, cases: number, faults: number][] = [
  ["haul", "Truck weights", 24, 6],
  ["blast", "Blast timing", 9, 6],
  ["plant", "Plant plans", 10, 11],
  ["qual", "Stone quality", 8, 6],
  ["tally", "Stockpile counts", 13, 20],
  ["disp", "Dispatch", 8, 6],
  ["mkt", "Markets", 8, 6],
  ["acct", "The books", 16, 11],
  ["dep", "Reserves", 6, 13],
  ["cap", "Capital", 3, 3],
  ["logi", "Freight", 7, 6],
  ["logi_int", "Integer routing", 12, 5],
  ["twin", "Public records", 20, 2],
  ["wall", "Fair competition", 24, 10],
  ["int_num", "Statistics", 53, 7],
];
export const CASES = SUITES.reduce((s, x) => s + x[2], 0);
export const FAULTS = SUITES.reduce((s, x) => s + x[3], 0);
