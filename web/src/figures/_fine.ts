/**
 * The rock too fine to follow stone by stone. Part of every stone that breaks crumbles, and the crushing
 * tests in measured.ts say how much and how fine. That mass is carried here, by size: it falls onto the
 * main belt, rides at the belt's speed, drops through each deck whose openings it fits, and is weighed
 * with the rest. Nothing collides with it, and what goes in comes out to the gram.
 */
import { DECK, DECKS, MAIN, PRODUCTS, type Belt } from "./_plan";
import { ROCK_FACTS } from "../measured";

/** Sieves that sort it, m, from the widest: the screen's decks and finer ones. Each class is held on its sieve and passes the one before. */
export const SIEVES: readonly number[] = [...DECKS.map((d) => d.open), 0.07, 0.035, 0.02, 0.01, 0].sort((a, b) => b - a);
const KINDS = SIEVES.length;
/** Stones that pass the bottom deck are not followed one by one once they leave the crusher, m. */
export const LEAST = DECKS.at(-1)!.open;
/** Length of belt that is weighed as one, m. */
export const CELL = 0.25;

/** Share of a crushed stone that passes a sieve, by the sieve's width over the edge of a cube of the stone's volume. */
export function passes(ratio: number): number {
  const rows = ROCK_FACTS.split.map(([mm, part]) => [mm / ROCK_FACTS.edge.value, part.value] as const);
  const i = rows.findIndex(([r]) => r <= ratio);
  if (i === 0) return 1;
  const [r1, p1] = rows.at(i)!;
  // Under the finest sieve of the tests, in proportion.
  if (i < 0) return (p1 * ratio) / r1;
  const [r0, p0] = rows[i - 1]!;
  return p1 * (p0 / p1) ** (Math.log(ratio / r1) / Math.log(r0 / r1));
}

/**
 * What one closing of the jaws makes of a stone, from the same tests: two large pieces held on the 25.4 mm
 * sieve, one on 19.1 and two on 12.7 for a stone of 36 mm, and the rest too fine to follow. A piece under
 * `least` of the first stone's size is not split further.
 */
const over = (mm: number) => passes(mm / 1000 / ROCK_FACTS.edge.value);
export const SPLIT = {
  pieces: [(1 - over(25.4)) / 2, (1 - over(25.4)) / 2, over(25.4) - over(19.1), (over(19.1) - over(12.7)) / 2, (over(19.1) - over(12.7)) / 2],
  least: 0.3,
};

const length = (b: Belt) => Math.hypot(b.to[0] - b.from[0], b.to[1] - b.from[1], b.to[2] - b.from[2]);
const G = 9.81;
/** Time for the fall from a height and the height under it, s. */
const falls = (from: number, to: number) => Math.sqrt((2 * Math.max(0, from - to)) / G);

/** From where to where, m along a belt. */
type Reach = readonly [number, number];
/** The crusher's chute opens onto this much of the main belt. */
const UNDER: Reach = [0.4, 2.3];
/** A product belt runs out from under the screen, and takes rock from the whole width of its decks. */
const ACROSS: Reach = PRODUCTS[0]!.from[2] > DECK.wide ? [PRODUCTS[0]!.from[2] - DECK.wide, PRODUCTS[0]!.from[2] + DECK.wide] : [0, 2 * DECK.wide];
/** One belt's load in cells that move with it. The first cell is at its tail. */
class Load {
  kg: Float64Array[];
  /** How far the first cell has moved on, m, and how many cells have gone over the head. */
  on = 0;
  gone = 0;
  constructor(readonly belt: Belt) {
    this.kg = Array.from({ length: Math.ceil(length(belt) / CELL) }, () => new Float64Array(KINDS));
  }
  /** Lays a mass down evenly between two places on the belt. */
  put([from, to]: Reach, kg: ArrayLike<number>) {
    const [a, b] = [Math.max(0, (from - this.on) / CELL), Math.min(this.kg.length, (to - this.on) / CELL)];
    for (let i = Math.floor(a); i < b; i++) {
      const share = (Math.min(b, i + 1) - Math.max(a, i)) / (b - a);
      for (let k = 0; k < KINDS; k++) this.kg[i]![k]! += share * kg[k]!;
    }
  }
  run(dt: number, off: (kg: Float64Array) => void) {
    this.on += this.belt.speed * dt;
    while (this.on >= CELL) {
      this.on -= CELL;
      this.gone++;
      const last = this.kg.pop()!;
      off(last);
      this.kg.unshift(new Float64Array(KINDS));
    }
  }
}

export class Fine {
  private main = new Load(MAIN);
  private away = PRODUCTS.map((b) => new Load(b));
  /** In the air or on the screen: when it lands, and on which product belt (or the main one, -1). */
  private air: { time: number; to: number; kg: ArrayLike<number> }[] = [];
  private time = 0;
  /** Weighed off each product belt so far, kg. */
  weighed = new Float64Array(PRODUCTS.length);
  /** Made so far, kg. */
  made = 0;

  /** A stone of `edge` metres broke, `y` metres up. `rest` is the finest share of it that is not in its pieces. */
  broke(y: number, edge: number, rest: number) {
    const whole = ROCK_FACTS.density.value * edge ** 3;
    const kg = new Float64Array(KINDS);
    // Everything under the size at which the tests leave `rest`.
    let above = rest;
    for (let k = 0; k < KINDS; k++) {
      const under = SIEVES[k] ? Math.min(rest, passes(SIEVES[k]! / edge)) : 0;
      kg[k] = whole * (above - under);
      above = under;
    }
    this.made += whole * rest;
    this.air.push({ time: this.time + falls(y, MAIN.from[1]), to: -1, kg });
  }
  /** A whole stone of `edge` metres, `y` metres up, that is too small to follow any further. */
  took(y: number, edge: number) {
    const kg = new Float64Array(KINDS);
    kg[SIEVES.findIndex((w) => w <= edge)] = ROCK_FACTS.density.value * edge ** 3;
    this.made += ROCK_FACTS.density.value * edge ** 3;
    this.air.push({ time: this.time + falls(y, MAIN.from[1]), to: -1, kg });
  }
  run(dt: number) {
    this.time += dt;
    this.main.run(dt, (kg) => this.screen(kg));
    this.away.forEach((load, i) => load.run(dt, (kg) => (this.weighed[i]! += kg.reduce((a, b) => a + b, 0))));
    this.air = this.air.filter((a) => {
      if (a.time > this.time) return true;
      if (a.to < 0) this.main.put(UNDER, a.kg);
      else this.away[a.to]!.put(ACROSS, a.kg);
      return false;
    });
  }
  /** Off the head pulley: each size goes through every deck that is open wider than it, and over the first that isn't. */
  private screen(kg: Float64Array) {
    const split = PRODUCTS.map(() => new Float64Array(KINDS));
    for (let k = 0; k < KINDS; k++) {
      const widest = SIEVES[k - 1] ?? Infinity;
      const over = DECKS.findIndex((d) => widest > d.open);
      split[over < 0 ? DECKS.length : over]![k] = kg[k]!;
    }
    split.forEach((part, to) => {
      if (!part.some((v) => v > 0)) return;
      const high = MAIN.to[1] - (DECKS[to]?.y ?? DECKS.at(-1)!.y);
      this.air.push({ time: this.time + falls(high, PRODUCTS[to]!.from[1]) + 1.2, to, kg: part });
    });
  }
  /** Kilograms still in the line. */
  held() {
    const sum = (rows: Iterable<ArrayLike<number>>) => [...rows].reduce((a, r) => a + Array.from(r).reduce((x, y) => x + y, 0), 0);
    return sum(this.main.kg) + this.away.reduce((a, l) => a + sum(l.kg), 0) + sum(this.air.map((a) => a.kg));
  }
  /** Everything in the line as plain numbers, to start a later run from. */
  save(): number[] {
    const belts = [this.main, ...this.away].flatMap((l) => [l.on, ...l.kg.flatMap((c) => [...c])]);
    return [...belts, ...this.air.flatMap((a) => [a.time - this.time, a.to, ...Array.from(a.kg)])];
  }
  load(list: ArrayLike<number>) {
    let i = 0;
    for (const l of [this.main, ...this.away]) {
      l.on = list[i++]!;
      for (const c of l.kg) for (let k = 0; k < KINDS; k++) c[k] = list[i++]!;
    }
    for (; i < list.length; i += 2 + KINDS) this.air.push({ time: this.time + list[i]!, to: list[i + 1]!, kg: Array.from({ length: KINDS }, (_, k) => list[i + 2 + k]!) });
    this.made = this.held();
  }
  /** For the drawing, the main belt first: how far on, cells gone, then each cell's kilograms by size. `parts` cuts it up again. */
  show(): Float32Array[] {
    return [this.main, ...this.away].map((l) => new Float32Array([l.on, l.gone, ...l.kg.flatMap((c) => [...c])]));
  }
}
/** One list for each belt, the main one first, out of what `show` gave end to end. */
export function parts(list: Float32Array): Float32Array[] {
  let at = 0;
  return [MAIN, ...PRODUCTS].map((b) => list.subarray(at, (at += 2 + Math.ceil(length(b) / CELL) * KINDS)));
}
