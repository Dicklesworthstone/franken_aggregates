/** The page's side of the physics: asks the worker for motion, and shows it smoothly in between. */
import * as THREE from "three";
import type { Frame } from "../client/motion-worker";
import { skin, type Family } from "./_stone";

declare const MOTION_WASM: string;
declare const MOTION_WORKER: string;

let worker: Worker | undefined;
let count = 0;
/** Why nothing can move, once the program has failed to load. */
let broken = MOTION_WORKER ? "" : "This build has no motion program";
type Reply = { key: number; first?: Record<string, unknown>; frame?: Frame; ms?: number; error?: string };
const heard = new Map<number, (r: Reply) => void>();
function start() {
  if (!worker) {
    worker = new Worker(MOTION_WORKER, { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<Reply>) => heard.get(data.key)?.(data);
    // A worker that will not load answers nobody, so everyone who is waiting is told.
    worker.onerror = () => {
      broken = "The motion program did not start";
      heard.forEach((tell, key) => tell({ key, error: broken }));
    };
  }
  return worker;
}

/** One running scene. Frames arrive ahead of time and are played back at a steady pace. */
export class Act<First> {
  first!: First;
  private frames: Frame[] = [];
  private asked = 0;
  private at = -1;
  private key = ++count;
  /** Milliseconds of computing for each second of motion, lately. */
  cost = 0;
  /** `every`: seconds of motion between frames. `lead`: frames kept ahead. */
  constructor(
    private every: number,
    private lead = 3,
  ) {}
  open(scene: string, spec: object): Promise<this> {
    return new Promise((done, fail) => {
      if (broken) return fail(Error(broken));
      heard.set(this.key, (r) => {
        if (r.error) return fail(Error(r.error));
        if (r.first) {
          this.first = r.first as First;
          done(this);
        } else if (r.frame) {
          this.asked--;
          this.cost += (r.ms! / this.every - this.cost) * 0.1;
          this.frames.push(r.frame);
        }
      });
      start().postMessage({ key: this.key, scene, spec, url: new URL(MOTION_WASM, location.href).href });
    });
  }
  /**
   * Moves the shown time on by `dt` seconds of motion, or as far as the worker has got, and returns
   * the frames on either side of it.
   */
  play(dt: number, input: Record<string, number>): { a: Frame; b: Frame; t: number; fresh: boolean } | undefined {
    if (broken) return;
    while (this.frames.length + this.asked < this.lead + 1) {
      this.asked++;
      start().postMessage({ key: this.key, seconds: this.every, input });
    }
    if (this.frames.length < 2) return;
    if (this.at < 0) this.at = this.frames[0]!.time[0]!;
    this.at = Math.min(this.at + dt, this.frames.at(-1)!.time[0]!);
    let fresh = false;
    while (this.frames.length > 2 && this.frames[1]!.time[0]! <= this.at) {
      this.frames.shift();
      fresh = true;
    }
    const [a, b] = [this.frames[0]!, this.frames[1]!];
    return { a, b, t: Math.min(1, Math.max(0, (this.at - a.time[0]!) / (b.time[0]! - a.time[0]!))), fresh };
  }
  close() {
    heard.delete(this.key);
    worker?.postMessage({ key: this.key, close: true });
  }
}
/** Between two angles that may have wrapped. */
export const swing = (a: number, b: number, t: number) => {
  const d = ((((b - a) % (Math.PI * 2)) + Math.PI * 3) % (Math.PI * 2)) - Math.PI;
  return a + d * t;
};

const WIDE = 11;
const [p, p2, s3] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
const [q, q2] = [new THREE.Quaternion(), new THREE.Quaternion()];
const m4 = new THREE.Matrix4();
/** Draws every stone of a scene, each as the solid the physics weighs. */
export class Stones {
  mesh: THREE.BatchedMesh;
  private shown = 0;
  private index = new Map<number, number>();
  private last?: Float32Array;
  constructor(family: Family, turns: number[][], material: THREE.Material, private most: number, tone: (i: number) => THREE.Color) {
    const skins = family.solids.map((solid, i) => {
      // The physics turns a stone about its principal axes, so its drawing is laid along them.
      const [w, x, y, z] = turns[i]! as [number, number, number, number];
      return skin(solid).applyQuaternion(new THREE.Quaternion(x, y, z, w).invert());
    });
    this.mesh = new THREE.BatchedMesh(most, skins.reduce((n, g) => n + g.getAttribute("position").count, 0), 0, material);
    this.mesh.castShadow = this.mesh.receiveShadow = true;
    this.mesh.sortObjects = false;
    this.mesh.perObjectFrustumCulled = false;
    this.mesh.frustumCulled = false;
    const ids = skins.map((g) => this.mesh.addGeometry(g));
    for (let i = 0; i < most; i++) {
      const id = this.mesh.addInstance(ids[0]!);
      this.mesh.setVisibleAt(id, false);
      this.mesh.setColorAt(id, tone(i));
    }
    for (const g of skins) g.dispose();
  }
  /** `lists` are pairs of frames of stones, as the program reports them. */
  show(lists: readonly (readonly [Float32Array, Float32Array])[], t: number) {
    let slot = 0;
    for (const [a, b] of lists) {
      if (a !== this.last || lists.length > 1) {
        this.index.clear();
        for (let i = 0; i < a.length; i += WIDE) this.index.set(a[i]!, i);
        this.last = a;
      }
      for (let i = 0; i < b.length && slot < this.most; i += WIDE, slot++) {
        p.set(b[i + 3]!, b[i + 4]!, b[i + 5]!);
        q.set(b[i + 6]!, b[i + 7]!, b[i + 8]!, b[i + 9]!);
        const k = this.index.get(b[i]!);
        if (k !== undefined) {
          p.lerpVectors(p2.set(a[k + 3]!, a[k + 4]!, a[k + 5]!), p, t);
          q.slerpQuaternions(q2.set(a[k + 6]!, a[k + 7]!, a[k + 8]!, a[k + 9]!), q.clone(), t);
        }
        const size = b[i + 2]!;
        this.mesh.setMatrixAt(slot, m4.compose(p, q, s3.set(size, size, size)));
        this.mesh.setGeometryIdAt(slot, b[i + 1]!);
        if (slot >= this.shown) this.mesh.setVisibleAt(slot, true);
      }
    }
    for (let i = slot; i < this.shown; i++) this.mesh.setVisibleAt(i, false);
    this.shown = slot;
    return slot;
  }
}
