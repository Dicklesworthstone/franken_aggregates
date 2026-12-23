/** A radial stacker: a trussed conveyor that turns up and down about its tail, on legs that telescope. */
import * as THREE from "three";
import { breathe } from "./lib";
import { bar, beam, Kit, slab } from "./_parts";
import { AWAY, type P3 } from "./_plan";
import { conveyor, type Finish, type Finishes } from "./_plant";

type Steel = Finishes;
/** Metres a second along the belt. */
export const HASTE = 2.4;
export interface Stacker {
  group: THREE.Group;
  /** Length of the belt, and where its head is now. */
  long: number;
  head: THREE.Vector3;
  /** Raises the head to a height, or as low as the legs go. */
  raise(high: number): void;
  /** Runs the belt to a distance. */
  run(gone: number): void;
  /** A place on the belt, or past its end. */
  on(x: number, y: number, z: number, out: THREE.Vector3): THREE.Vector3;
}

/** `tail` is where the belt starts and `over` the point on the ground its head stands above. */
export async function stacker(steel: Steel, name: string, tail: P3, over: readonly [x: number, z: number]): Promise<Stacker> {
  const [fx, high, fz] = tail;
  const long = Math.hypot(over[0] - fx, over[1] - fz) + 0.5;
  const yaw = Math.atan2(-(over[1] - fz), over[0] - fx);
  const group = new THREE.Group();
  const arm = new THREE.Group();
  arm.position.set(fx, high, fz);
  const belt = await conveyor(steel, { ...AWAY, flat: 0.22, wing: 0.34, pulley: 0.28, speed: HASTE, name, from: [0, 0, 0], to: [long, 0, 0] });
  await breathe();
  const frame = new Kit<Finish>();
  for (const s of [-0.68, 0.68]) {
    // A deeper truss from the feed end to the legs and beyond, and cables over a mast.
    frame.add("galv", beam([1.2, -1.7, s], [long * 0.82, -1.7, s], 0.12, "L"), beam([long * 0.82, -1.7, s], [long * 0.92, -0.86, s], 0.12, "L"), beam([1.2, -1.7, s], [0.2, -0.86, s], 0.12, "L"));
    for (let k = 1.2, up = false; k < long * 0.8; k += 1.6, up = !up) frame.add("galv", beam([k, up ? -1.7 : -0.86, s], [k + 1.6, up ? -0.86 : -1.7, s], 0.07, "L"));
    frame.add("galv", beam([long * 0.55, -0.2, s], [long * 0.55, 2.5, s * 0.5], 0.14, "box"));
    for (const to of [0.12, 0.34, 0.76, 0.95]) frame.add("bright", beam([long * 0.55, 2.45, s * 0.5], [long * to, -0.12, s], 0.035, "box"));
  }
  for (let k = 1.2; k < long * 0.8; k += 3.2) frame.add("galv", beam([k, -1.7, -0.68], [k, -1.7, 0.68], 0.07, "L"));
  // Feed hopper over the tail.
  frame.add("body", slab(1.7, 0.7, 0.04, 0.5, 0.62, -0.62).rotateX(-0.12), slab(1.7, 0.7, 0.04, 0.5, 0.62, 0.62).rotateX(0.12), slab(0.04, 0.8, 1.3, -0.34, 0.6, 0));
  arm.add(belt.group, frame.build(steel));
  await breathe();
  // Carriage: an axle with two pairs of tyres that roll round the tail.
  const cart = new THREE.Group();
  const base = new Kit<Finish>();
  base.add("body", slab(0.36, 0.36, 4.2, 0, 0.75, 0, 0.02));
  for (const s of [-1.9, 1.9]) {
    for (const dx of [-0.75, 0.75]) base.add("rubber", bar(0.52, 0.42, dx, 0.52, s, 30)), base.add("body", bar(0.27, 0.44, dx, 0.52, s, 24));
    base.add("body", slab(1.7, 0.2, 0.2, 0, 0.62, s, 0.02));
  }
  cart.add(base.build(steel));
  const legs = [-1, 1].map((s) => {
    const [outer, inner] = [new THREE.Group(), new THREE.Group()];
    outer.add(new Kit<Finish>().add("body", slab(0.26, 3.9, 0.26, 0, 1.95, 0, 0.015)).build(steel));
    inner.add(new Kit<Finish>().add("bright", slab(0.18, 4.3, 0.18, 0, -2.15, 0, 0.01)).build(steel));
    return { s, outer, inner };
  });
  // Its tail stands on a post of its own.
  const foot = new Kit<Finish>().add("galv", ...[-0.75, 0.75].map((s) => beam([0.1, -1.6, s * 1.15], [0.1, -0.3, s], 0.16)), beam([0.1, -0.35, -0.8], [0.1, -0.35, 0.8], 0.14, "C")).build(steel);
  foot.position.copy(arm.position);
  foot.rotation.y = yaw;
  group.add(arm, cart, foot, ...legs.flatMap((l) => [l.outer, l.inner]));

  const [a, b, d, up] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3(0, 1, 0)];
  const strut = (g: THREE.Object3D, from: THREE.Vector3, toward: THREE.Vector3, sign: number) => {
    g.position.copy(from);
    g.quaternion.setFromUnitVectors(up, d.copy(toward).sub(from).normalize().multiplyScalar(sign));
  };
  const head = new THREE.Vector3();
  const mid = long * 0.55;
  return {
    group,
    long,
    head,
    raise(to) {
      arm.rotation.set(0, yaw, Math.asin(Math.min(0.42, (to - high) / long)), "YZX");
      arm.updateMatrix();
      head.set(long, 0.02, 0).applyMatrix4(arm.matrix);
      a.set(mid, -1.7, 0).applyMatrix4(arm.matrix);
      cart.position.set(a.x, 0, a.z);
      cart.rotation.y = yaw;
      for (const { s, outer, inner } of legs) {
        b.set(0, 0.8, s * 1.75).applyAxisAngle(up, yaw).add(cart.position);
        a.set(mid, -1.7, s * 0.68).applyMatrix4(arm.matrix);
        strut(outer, b, a, 1);
        strut(inner, a, b, -1);
      }
    },
    run: (gone) => belt.pose(gone),
    on: (x, y, z, out) => out.set(x, y, z).applyMatrix4(arm.matrix),
  };
}
