/**
 * The fine rock of `_fine.ts` as it lies on a belt: a bed whose cross-section holds the mass that is
 * there, and grains of each size in the number that the mass of that size makes. Each cell keeps its
 * grains from the tail to the head, where they fly off as the belt throws them.
 */
import * as THREE from "three";
import type { Belt } from "./_plan";
import { BELT_FACTS, ROCK_FACTS } from "../measured";
import { CELL, SIEVES } from "./_fine";

const LOOSE = ROCK_FACTS.loose.value;
/** Slope at the edge of a load that rides on a belt. */
const SURCHARGE = Math.tan((BELT_FACTS.heap.value * Math.PI) / 180);
const KINDS = SIEVES.length;

/** Half the width of a load of `area` m² on a troughed belt, m. Its top is a parabola that meets the belt at the surcharge angle. */
export function spread(area: number, flat: number, trough: number): number {
  const top = (2 / 3) * SURCHARGE;
  if (area <= top * flat * flat) return Math.sqrt(area / top);
  const wall = Math.tan(trough);
  return Math.sqrt((area + flat * flat * wall) / (wall + top));
}
/** Height of the load's top over the flat of the belt, `u` metres from the middle. */
export const crown = (u: number, half: number, flat: number, trough: number) => Math.max(0, half - flat) * Math.tan(trough) + (SURCHARGE * (half * half - u * u)) / (2 * Math.max(half, 1e-6));

/** A number from 0 to 1 that belongs to a grain for good. */
const chance = (a: number, b: number, c: number) => {
  let h = (Math.imul(a, 374761393) + Math.imul(b, 668265263) + Math.imul(c, 2147483647)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const ACROSS = 10;
const [p, e, s] = [new THREE.Vector3(), new THREE.Euler(), new THREE.Vector3()];
const q = new THREE.Quaternion();
const m4 = new THREE.Matrix4();

export class Bed {
  group = new THREE.Group();
  private ride = new THREE.Group();
  private top: THREE.BufferGeometry;
  private grains: THREE.InstancedMesh;
  private flung: THREE.InstancedMesh;
  private long: number;
  private gone = -1;
  private cells = 0;
  /** What went over the head lately: its number, when, and its kilograms by size. */
  private off: { id: number; at: number; kg: Float32Array }[] = [];
  private last = new Float32Array(KINDS);
  private down: THREE.Vector3;
  /** `land`: how far under the head the rock comes down, m. `least`: the smallest grains that are drawn one by one. */
  constructor(
    private belt: Belt,
    grain: THREE.BufferGeometry,
    rock: THREE.Material,
    sand: THREE.Material,
    private land: number,
    private least: number,
    most: number,
  ) {
    const [from, to] = [new THREE.Vector3(...belt.from), new THREE.Vector3(...belt.to)];
    this.long = from.distanceTo(to);
    const along = to.clone().sub(from).normalize();
    const across = new THREE.Vector3().crossVectors(along, new THREE.Vector3(0, 1, 0)).normalize();
    const up = new THREE.Vector3().crossVectors(across, along);
    this.group.matrixAutoUpdate = false;
    this.group.matrix.makeBasis(along, up, across).setPosition(from);
    this.down = new THREE.Vector3(-along.y, -up.y, -across.y);
    this.cells = Math.ceil(this.long / CELL);
    const [rows, wide] = [this.cells + 1, ACROSS + 1];
    this.top = new THREE.BufferGeometry();
    this.top.setAttribute("position", new THREE.BufferAttribute(new Float32Array(rows * wide * 3), 3));
    this.top.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(rows * wide * 3), 3));
    this.top.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(rows * wide * 2), 2));
    const index: number[] = [];
    for (let i = 0; i + 1 < rows; i++) {
      for (let k = 0; k < ACROSS; k++) {
        const a = i * wide + k;
        index.push(a, a + 1, a + wide, a + 1, a + wide + 1, a + wide);
      }
    }
    this.top.setIndex(index);
    const bed = new THREE.Mesh(this.top, sand);
    this.grains = new THREE.InstancedMesh(grain, rock, most);
    this.flung = new THREE.InstancedMesh(grain, rock, Math.ceil(most / 5));
    for (const m of [bed, this.grains, this.flung]) {
      m.frustumCulled = false;
      m.castShadow = m.receiveShadow = true;
    }
    this.grains.count = this.flung.count = 0;
    this.ride.add(bed, this.grains);
    this.group.add(this.ride, this.flung);
  }

  /** Where grain `n` of size `k` in cell `id` lies, and its size. The same for as long as it is on the belt. */
  private grain(id: number, k: number, n: number, half: number) {
    const [low, high] = [SIEVES[k]!, SIEVES[k - 1] ?? SIEVES[k]! * 1.3];
    const size = low + (high - low) * chance(id, k * 7 + 1, n) ** 1.5;
    const u = (chance(id, k * 7 + 2, n) * 2 - 1) * Math.max(0, half - size * 0.3);
    return { size, u, v: chance(id, k * 7 + 3, n) * CELL, turn: chance(id, k * 7 + 4, n) * 6.28, roll: chance(id, k * 7 + 5, n) * 6.28 };
  }
  /** How many grains a mass of one size makes. The part of a grain left over falls to chance. */
  private count(id: number, k: number, kg: number) {
    const [low, high] = [SIEVES[k]!, SIEVES[k - 1] ?? SIEVES[k]! * 1.3];
    return Math.floor(kg / (ROCK_FACTS.density.value * ((low + high) / 2) ** 3) + chance(id, k, 99));
  }

  /** `load` is this belt's part of `Fine.show()`, `ahead` the metres it has moved on since, `time` the scene's clock. */
  show(load: Float32Array, ahead: number, time: number) {
    const [on, gone] = [load[0]!, load[1]!];
    this.ride.position.x = on + ahead;
    if (gone !== this.gone) {
      if (this.gone >= 0 && gone === this.gone + 1) this.off.push({ id: this.gone - this.cells + 1, at: time, kg: this.last });
      this.gone = gone;
      this.last = load.slice(2 + (this.cells - 1) * KINDS, 2 + this.cells * KINDS);
      this.lay(load);
    }
    this.fling(time);
  }
  private lay(load: Float32Array) {
    const { flat, trough } = this.belt;
    const kg = (i: number) => {
      let sum = 0;
      if (i >= 0 && i < this.cells) for (let k = 0; k < KINDS; k++) sum += load[2 + i * KINDS + k]!;
      return sum;
    };
    const [at, uv] = [this.top.getAttribute("position"), this.top.getAttribute("uv")];
    const halves: number[] = [];
    for (let i = 0; i <= this.cells; i++) {
      // Between two cells the bed holds the mean of them.
      const half = spread((kg(i - 1) + kg(i)) / 2 / CELL / LOOSE, flat, trough);
      halves.push(half);
      for (let k = 0; k <= ACROSS; k++) {
        const u = ((k / ACROSS) * 2 - 1) * half;
        const n = i * (ACROSS + 1) + k;
        // Rough by a few millimetres, and always the same for one cell.
        const lump = half > 0.02 && k > 0 && k < ACROSS ? (chance(this.gone - i, k, 5) - 0.5) * 0.012 : 0;
        at.setXYZ(n, Math.min(i * CELL, this.long), crown(u, half, flat, trough) + 0.003 + lump - (half < 0.02 ? 0.02 : 0), u);
        uv.setXY(n, (i - this.gone) * CELL, u);
      }
    }
    at.needsUpdate = uv.needsUpdate = true;
    this.top.computeVertexNormals();
    let slot = 0;
    for (let i = 0; i < this.cells; i++) {
      const [id, half] = [this.gone - i, (halves[i]! + halves[i + 1]!) / 2];
      for (let k = 0; k < KINDS && SIEVES[k]! >= this.least; k++) {
        const many = this.count(id, k, load[2 + i * KINDS + k]!);
        for (let n = 0; n < many && slot < this.grains.instanceMatrix.count; n++) {
          const g = this.grain(id, k, n, half);
          const x = i * CELL + g.v;
          if (x > this.long) continue;
          p.set(x, crown(g.u, half, flat, trough) + g.size * 0.22, g.u);
          this.grains.setMatrixAt(slot++, m4.compose(p, q.setFromEuler(e.set(g.turn, g.roll, 0)), s.setScalar(g.size)));
        }
      }
    }
    this.grains.count = slot;
    this.grains.instanceMatrix.needsUpdate = true;
  }
  /** Over the head the rock keeps the belt's speed and falls freely. */
  private fling(time: number) {
    const { flat, trough, speed } = this.belt;
    const over = Math.sqrt((2 * this.land) / 9.81);
    this.off = this.off.filter((o) => time - o.at < over + CELL / speed);
    let slot = 0;
    for (const o of this.off) {
      const half = spread(o.kg.reduce((a, b) => a + b, 0) / CELL / LOOSE, flat, trough * 0.3);
      for (let k = 0; k < KINDS && SIEVES[k]! >= this.least; k++) {
        const many = this.count(o.id, k, o.kg[k]!);
        for (let n = 0; n < many && slot < this.flung.instanceMatrix.count; n++) {
          const g = this.grain(o.id, k, n, half);
          const t = time - o.at - (CELL - g.v) / speed;
          if (t < 0 || t > over) continue;
          p.set(this.long + speed * t, crown(g.u, half, flat, trough * 0.3) + g.size * 0.22, g.u).addScaledVector(this.down, (9.81 * t * t) / 2);
          this.flung.setMatrixAt(slot++, m4.compose(p, q.setFromEuler(e.set(g.turn + t * 4 * (g.u + 0.3), g.roll, 0)), s.setScalar(g.size)));
        }
      }
    }
    this.flung.count = slot;
    this.flung.instanceMatrix.needsUpdate = true;
  }
}
