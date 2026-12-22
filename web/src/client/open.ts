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
