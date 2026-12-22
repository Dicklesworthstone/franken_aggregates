/**
 * The projection the state outlines are drawn in, so that a latitude and longitude lands where it belongs on
 * them, and a tap on the map gives one back. us-atlas uses Albers' equal-area conic at a scale of 1300,
 * centred on (487.5, 305), with Alaska at 0.35 of that scale and Hawaii moved in beside it.
 */
type P = [number, number];
const RAD = Math.PI / 180;
const [SCALE, X, Y] = [1300, 487.5, 305];

interface Cone {
  forward(lon: number, lat: number): P;
  back(x: number, y: number): P;
}
/** `turn` is the longitude that runs straight up the page; `middle` is the point drawn at `at`, counted from it. */
function cone(turn: number, middle: P, parallels: P, scale: number, at: P): Cone {
  const south = Math.sin(parallels[0] * RAD);
  const n = (south + Math.sin(parallels[1] * RAD)) / 2;
  const c = 1 + south * (2 * n - south);
  const far = Math.sqrt(c) / n;
  const raw = (lon: number, lat: number): P => {
    const r = Math.sqrt(c - 2 * n * Math.sin(lat * RAD)) / n;
    return [r * Math.sin(n * lon * RAD), far - r * Math.cos(n * lon * RAD)];
  };
  const [mx, my] = raw(...middle);
  return {
    forward(lon, lat) {
      let from = lon - turn;
      if (from > 180) from -= 360;
      const [x, y] = raw(from, lat);
      return [at[0] + scale * (x - mx), at[1] - scale * (y - my)];
    },
    back(x, y) {
      const [u, v] = [(x - at[0]) / scale + mx, far - ((at[1] - y) / scale + my)];
      const lon = turn + Math.atan2(u, v) / n / RAD;
      return [lon < -180 ? lon + 360 : lon, Math.asin((c - (u * u + v * v) * n * n) / (2 * n)) / RAD];
    },
  };
}
const LOWER = cone(-96, [-0.6, 38.7], [29.5, 45.5], SCALE, [X, Y]);
const ALASKA = cone(-154, [-2, 58.5], [55, 65], SCALE * 0.35, [X - 0.307 * SCALE, Y + 0.201 * SCALE]);
const HAWAII = cone(-157, [-3, 19.9], [8, 18], SCALE, [X - 0.205 * SCALE, Y + 0.212 * SCALE]);

/** Where a place in one of the fifty states is drawn. */
export const project = (lon: number, lat: number): P => (lat > 50 ? ALASKA : lat < 23 && lon < -140 ? HAWAII : LOWER).forward(lon, lat);
/** The place a point of the drawing stands for. The two insets are read in their own scale. */
export function place(x: number, y: number): P {
  const [u, v] = [(x - X) / SCALE, (y - Y) / SCALE];
  const inset = v >= 0.12 && v < 0.234 && u >= -0.425 && u < -0.214 ? ALASKA : v >= 0.166 && v < 0.234 && u >= -0.214 && u < -0.115 ? HAWAII : LOWER;
  return inset.back(x, y);
}
/** Miles between two places along the ground. */
export function apart([lon, lat]: readonly [number, number], [lon2, lat2]: readonly [number, number]) {
  const h = Math.sin(((lat2 - lat) * RAD) / 2) ** 2 + Math.cos(lat * RAD) * Math.cos(lat2 * RAD) * Math.sin(((lon2 - lon) * RAD) / 2) ** 2;
  return 2 * 3958.8 * Math.asin(Math.sqrt(h));
}
