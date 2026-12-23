/**
 * A wheel loader digs blasted rock and feeds it to a hopper, close by. The machine and each stone go where
 * the motion program put them when the round was recorded (`engine/dig.ts`); this draws the record. The
 * camera stands on the ground between the face and the hopper and turns after the machine. Metres.
 */
import * as THREE from "three";
import { orbit, sunlit } from "./_camera";
import { PINS } from "./_digger";
import { HOPPER, PIT, rocks, TURN } from "./_face";
import { face, field, floor } from "./_ground";
import { loader } from "./_loader";
import { Bakery, clad, daylight } from "./_matter";
import { bar, beam, bolts, Kit, plate, slab, turned } from "./_parts";
import { finishes, type Finish } from "./_plant";
import { rigFinishes } from "./_rig";
import { held, type Key, type Round, way } from "./_round";
import { skin } from "./_stone";
import { studio } from "./_studio";
import { forest, type Planted } from "./_trees";
import { breathe, clamp, mix, reduced, rng, smooth } from "./lib";
import { LOADER_FACTS } from "../measured";

const PI = Math.PI;
/** Where the camera stands, seen from the turn, and how high. */
const STAND = [0, 4.2, 17] as const;
const FADE = 0.45;

/** The hopper on its legs, with the apron feeder under it that carries the rock away. Along x is the machine's way. */
function hopper(kit: Kit<Finish>) {
  const H = HOPPER;
  const [rise, run, half] = [H.rim - H.floor, (H.long - H.neck) / 2, H.wide / 2];
  for (const s of [-1, 1]) {
    const a = Math.atan2(run, rise);
    const long = Math.hypot(run, rise);
    const at = [s * (H.neck / 2 + run / 2), H.floor + rise / 2] as const;
    // Sloping side, lined with wear plate, and its ribs.
    kit.add("worn", slab(0.03, long, H.wide, 0, 0, 0, 0.002).rotateZ(-s * a).translate(at[0], at[1], 0));
    kit.add("body", slab(0.02, long, H.wide + 0.1, 0, 0, 0, 0.002).rotateZ(-s * a).translate(at[0] + s * 0.03 * Math.cos(a), at[1] - 0.03 * Math.sin(a), 0));
    for (let i = 0; i <= 6; i++) kit.add("body", slab(0.14, long, 0.016, 0, 0, 0, 0.002).rotateZ(-s * a).translate(at[0] + s * 0.11 * Math.cos(a), at[1] - 0.11 * Math.sin(a), -half + (i / 6) * H.wide));
    // Ends: the far one is cut away over the feeder.
    const foot = s > 0 ? H.floor + H.gate : H.floor;
    const wide = (y: number) => H.neck / 2 + (run * (y - H.floor)) / rise;
    const end = [[-wide(foot), foot], [wide(foot), foot], [H.long / 2, H.rim], [-H.long / 2, H.rim]] as const;
    kit.add("body", plate(end, 0.03, s * (half + 0.02), [], 0.002));
    for (const x of [-0.42, 0, 0.42]) kit.add("body", slab(0.016, H.rim - foot - 0.12, 0.12, x, (H.rim + foot) / 2, s * (half + 0.1), 0.002));
    // Rim: a square tube, and bump rails worn bright where buckets touch.
    kit.add("yellow", slab(0.14, 0.14, H.wide + 0.3, s * (H.long / 2 + 0.05), H.rim, 0, 0.012), slab(H.long + 0.24, 0.14, 0.14, 0, H.rim, s * (half + 0.08), 0.012));
    for (const z of [-half - 0.02, half + 0.02]) {
      const x = s * (H.long / 2 - 0.1);
      kit.add("body", beam([x, 0.06, z * 1.03], [x, H.rim - 0.08, z * 1.03], 0.22, "I"), beam([x, 0.3, z * 1.03], [s * 0.25, H.floor - 0.35, z * 1.03], 0.1, "L"));
      kit.add("steel", slab(0.42, 0.03, 0.42, x, 0.075, z * 1.03, 0.003), ...bolts(0.03, [[-0.15, -0.15], [0.15, -0.15], [0.15, 0.15], [-0.15, 0.15]], 0).map((b) => b.rotateX(-PI / 2).translate(x, 0.095, z * 1.03)));
      kit.add("concrete", slab(0.7, 0.16, 0.7, x, 0, z * 1.03, 0.02));
    }
  }
  kit.add("cut", slab(0.03, 0.2, H.wide, -H.long / 2 - 0.1, H.rim - 0.18, 0, 0.004));
  // The feeder: two side frames, rollers under its pans, a sprocket at each end, and its drive.
  const [from, to] = [-half - 0.25, half + 2.1];
  const mid = (from + to) / 2;
  for (const s of [-1, 1]) {
    kit.add("yellow", slab(0.05, 0.5, to - from, s * (H.neck / 2 + 0.16), H.floor - 0.42, mid, 0.006), slab(0.16, 0.03, to - from, s * (H.neck / 2 + 0.16), H.floor - 0.18, mid, 0.004), slab(0.16, 0.03, to - from, s * (H.neck / 2 + 0.16), H.floor - 0.66, mid, 0.004));
    for (let z = from + 0.35; z < to; z += 1.15) kit.add("body", slab(0.12, H.floor - 0.7, 0.12, s * (H.neck / 2 + 0.16), (H.floor - 0.7) / 2, z, 0.006));
    kit.add("galv", slab(0.02, 0.62, to - half, s * (H.neck / 2 + 0.12), H.floor + 0.3, (half + to) / 2, 0.003));
  }
  for (let z = from + 0.3; z < to; z += 0.42) kit.add("steel", bar(0.075, H.neck, 0, 0, 0, 16).rotateY(PI / 2).translate(0, H.floor - 0.3, z));
  for (const z of [from, to]) kit.add("steel", bar(0.22, H.neck + 0.5, 0, 0, 0, 20).rotateY(PI / 2).translate(0, H.floor - 0.36, z));
  kit.add("body", turned([[0, -0.36], [0.24, -0.36], [0.26, -0.3], [0.26, 0.3], [0.24, 0.36], [0, 0.36]], 32).rotateY(PI / 2).translate(-H.neck / 2 - 0.75, H.floor - 0.36, to));
  // It drops into a steel box on the crusher's floor.
  kit.add("body", slab(2.2, 2.4, 0.04, 0, H.floor + 0.1, to + 1.75, 0.004), slab(0.04, 2.4, 1.6, -1.1, H.floor + 0.1, to + 0.95, 0.004), slab(0.04, 2.4, 1.6, 1.1, H.floor + 0.1, to + 0.95, 0.004));
  for (const x of [-0.7, 0, 0.7]) kit.add("body", slab(0.08, 2.4, 0.1, x, H.floor + 0.1, to + 1.82, 0.003));
}

export interface Dig {
  /** Draws the round at look `f` until told otherwise, or runs on from it. */
  seek(f: number): void;
}

export async function dig(root: HTMLElement, canvas: HTMLCanvasElement, round: Round, onLook: (f: number) => void, playing: () => boolean): Promise<Dig> {
  const { head, keys } = round;
  const small = innerWidth < 760;
  // Opens with the bucket in the rock.
  let f = head.jobs.find(([job]) => job === "dig")![1] + 40;
  let reach = 1;
  const s = studio(root, canvas, 27, (dt) => {
    if (playing()) {
      f += Math.min(dt, 0.1) / head.each;
      if (reduced) s.frame.poke();
    }
    // A breath at the end, then the round begins again from a face that nobody has dug.
    if (f > head.frames - 1 + FADE / head.each) f = 0;
    pose(Math.min(dt, 0.1));
    onLook(Math.min(f, head.frames - 1));
  }, (w, h) => {
    reach = clamp(1.55 / (w / h), 1, 1.75);
  });
  const { scene, camera, renderer } = s;
  camera.near = 0.6;
  camera.far = 900;
  renderer.toneMappingExposure = 0.6;
  const bake = new Bakery(renderer, small ? 512 : 1024);
  const day = daylight(renderer, scene, { azimuth: 262, elevation: 40, haze: 3, cloud: 0.7 });
  sunlit(day.sun, day.toSun, [1, 1, 8], 44, 34, small ? 2048 : 4096);
  scene.fog = new THREE.FogExp2(day.horizon(0, -1).multiplyScalar(0.72), 0.0026);

  await breathe();
  /* ---------- The pit ---------- */
  // Everything along the machine's way is measured from where it turns. It faces the camera there.
  const yard = new THREE.Group();
  yard.rotation.y = -PI / 2;
  scene.add(yard);
  /** Turns with a leg's straight end, so that x is the distance along the machine's way and z is beside it. */
  const straight = (side: number) => {
    const g = new THREE.Group();
    const arc = TURN.angle * TURN.radius;
    const from = way(arc, side);
    g.rotation.y = from.turn;
    g.position.set(from.x - Math.cos(from.turn) * (head.turn + arc), 0, from.z + Math.sin(from.turn) * (head.turn + arc));
    yard.add(g);
    return g;
  };
  const [pit, feed] = [straight(-1), straight(1)];
  scene.add(await floor(bake, 190, 190, { tint: "#cdbfa8", grid: small ? 100 : 190, seed: 21 }));
  const step = small ? 0.5 : 0.28;
  // The bench the shot came from: the wall runs across the machine's way, and the broken rock lies against it.
  const wall = await face(bake, { path: [[-6, -60], [2.5, -34], [0.3, -16], [0, -6], [0, 3], [0.6, 8], [6, 14], [22, 24], [44, 34]], foot: 0, high: 12.2, seed: 8, shelf: 16, step });
  const rock = (wall.children[0] as THREE.Mesh).geometry.getAttribute("position");
  let nearest = Infinity;
  for (let i = 0; i < rock.count; i++) if (rock.getY(i) < PIT.high && Math.abs(rock.getZ(i) + PIT.half) < 2 * PIT.half) nearest = Math.min(nearest, rock.getX(i));
  wall.position.x = PIT.back - 0.3 - nearest;
  pit.add(wall);
  const land = field(31);
  scene.add(await face(bake, { path: [[-84, 36], [-58, -2], [-40, -30], [-8, -46], [30, -44], [58, -30]], foot: 0, high: 12.4, seed: 13, shelf: 20, step: small ? 0.8 : 0.5 }));
  scene.add(await face(bake, { path: [[-108, 40], [-80, -14], [-54, -46], [-12, -66], [36, -62], [70, -44]], foot: 12.2, high: 11, seed: 17, shelf: 60, soil: true, step: small ? 0.9 : 0.6 }));
  const lots = rng(77);
  const planted: Planted[] = [];
  for (let i = 0; i < 1400 && planted.length < (small ? 70 : 170); i++) {
    const a = mix(0.62, 1.42, lots()) * PI;
    const r = 84 + lots() * 60;
    const [x, z] = [Math.cos(a) * r * 1.15, -Math.abs(Math.sin(a)) * r - 4];
    if (land.fbm(x * 0.03, z * 0.03, 3) < 0.42) continue;
    if (planted.some((t) => Math.hypot(t.x - x, t.z - z) < 4.2)) continue;
    planted.push({ species: lots() < 0.4 ? "pine" : "oak", x, y: 23, z, size: 0.45 + lots() * 0.45 });
  }

  await breathe();
  /* ---------- Stones ---------- */
  const { solids } = rocks();
  const skins = solids.map(skin);
  const stoneSkin = clad(bake.get("stone", small ? 512 : 1024), { color: "#b3a896", tiles: 0.55, fixed: false, dust: 0.4, dustColour: "#a4957d" });
  const slot = head.stones.map(() => 0);
  const count = solids.map(() => 0);
  head.stones.forEach(([shape], id) => (slot[id] = count[shape]!++));
  const tones = head.stones.map(() => new THREE.Color().setHSL(0.085 + lots() * 0.03, 0.05 + lots() * 0.12, 0.42 + lots() * 0.24));
  const make = () =>
    skins.map((g, shape) => {
      const mesh = new THREE.InstancedMesh(g, stoneSkin, Math.max(1, count[shape]!));
      mesh.castShadow = mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      return mesh;
    });
  const [live, far] = [make(), make()];
  for (const m of live) yard.add(m);
  // The muckpile goes on along the bench: the same stones the other way round, beyond the lane that is dug.
  const beyond = new THREE.Group();
  beyond.scale.z = -1;
  beyond.position.z = -2 * PIT.half;
  beyond.add(...far);
  pit.add(beyond);
  const [p, p2, q, q2, m4, big, up] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Quaternion(), new THREE.Quaternion(), new THREE.Matrix4(), new THREE.Vector3(), new THREE.Vector3(0, 1, 0)];
  const [turnY, tip, lean] = [new THREE.Quaternion(), new THREE.Quaternion(), new THREE.Vector3(0, 0, 1)];
  head.stones.forEach(([shape, size], id) => {
    const k = keys[id]![0]!.p;
    far[shape]!.setMatrixAt(slot[id]!, m4.compose(p.set(k[0], k[1], k[2]), q.set(k[3], k[4], k[5], k[6]), big.setScalar(size / 1000)));
    for (const set of [live, far]) set[shape]!.setColorAt(slot[id]!, tones[id]!);
  });

  await breathe();
  /* ---------- Hopper and loader ---------- */
  const parts = new Kit<Finish>();
  hopper(parts);
  const steel = finishes(bake, small);
  const bin = parts.build(steel);
  bin.position.x = head.hopper;
  feed.add(bin);
  // Pans of the feeder, which move as fast as the ones the stones stood on.
  const PAN = 0.24;
  const pans = Math.round((HOPPER.wide + 2.35) / PAN);
  const pan = new THREE.InstancedMesh(slab(HOPPER.neck + 0.1, 0.05, PAN - 0.012, 0, 0, 0, 0.004), steel.worn, pans);
  pan.receiveShadow = true;
  pan.frustumCulled = false;
  bin.add(pan);
  await breathe();
  const machine = await loader(rigFinishes(bake, "#e0a31a", small), bake);
  yard.add(machine.group);
  const trees = await forest(renderer, bake, planted, true, small ? 2 : 3);
  scene.add(trees.group);
  let blown = 0;

  /* ---------- Playing it ---------- */
  const at = new Uint16Array(keys.length);
  let last = -1;
  type Bucket = ReturnType<typeof held> & { way: ReturnType<typeof way> };
  /** Puts a stone's place at one look into `to` and `spin`, in the yard. */
  const place = (k: Key, b: Bucket, to: THREE.Vector3, spin: THREE.Quaternion) => {
    let [x, y, z] = k.p;
    spin.set(k.p[3], k.p[4], k.p[5], k.p[6]);
    let w = b.way;
    if (k.rides) {
      const [c, d] = [Math.cos(b.a), Math.sin(b.a)];
      [x, y] = [b.x + x * c - y * d, b.y + x * d + y * c];
      spin.premultiply(tip.setFromAxisAngle(lean, b.a));
    } else {
      w = way(x - head.turn, k.k < head.change ? -1 : 1);
      x = 0;
    }
    const [c, d] = [Math.cos(w.turn), Math.sin(w.turn)];
    to.set(w.x + x * c + z * d, y, w.z - x * d + z * c);
    spin.premultiply(turnY.setFromAxisAngle(up, w.turn));
  };
  const look = { at: [0, 1.6, 0] as [number, number, number], far: 14, yaw: 0, tilt: 0.2 };
  const view = orbit(canvas, s, { ...look, at: [...look.at] }, { yaw: 1.1, low: 0.03, high: 0.75, near: 0.5, away: 1.7 });
  const focus = new THREE.Vector3();
  let begun = false;
  const pose = (dt: number) => {
    trees.sway(0.16, 0.06, (blown += dt));
    const now = Math.min(f, head.frames - 1);
    const seen = round.at(now);
    const side = now < head.change ? -1 : 1;
    const gone = seen.x - head.turn;
    const front = way(gone, side);
    // The rear axle follows the same way, and the machine bends where its two halves meet.
    const rear = way(gone - LOADER_FACTS.base.value, side);
    const hitch = [front.x - (Math.cos(front.turn) * LOADER_FACTS.base.value) / 2, front.z + (Math.sin(front.turn) * LOADER_FACTS.base.value) / 2] as const;
    const behind = Math.atan2(-(hitch[1] - rear.z), hitch[0] - rear.x);
    machine.group.position.set(front.x, 0, front.z);
    machine.group.rotation.y = front.turn;
    machine.pose({ gone: seen.wheels * LOADER_FACTS.roll.value, bend: Math.atan2(Math.sin(behind - front.turn), Math.cos(behind - front.turn)), rise: seen.y, pitch: seen.pitch, lift: seen.lift, curl: seen.curl, full: 0 });

    const bucket: Bucket = { ...held(seen), way: front };
    if (now < last) at.fill(0);
    const fresh = now < last || last < 0;
    const touched = new Set<number>();
    for (let id = 0; id < keys.length; id++) {
      const list = keys[id]!;
      let i = at[id]!;
      const was = i;
      while (i + 1 < list.length && list[i + 1]!.k <= now) i++;
      at[id] = i;
      const [a, b] = [list[i]!, list[i + 1]];
      const lies = !b || b.p[1] < -20 || (!a.rides && !b.rides && a.p.every((v, n) => v === b.p[n]));
      const t = lies ? 0 : clamp((now - a.k) / (b.k - a.k), 0, 1);
      if (!fresh && i === was && !a.rides && t === 0) continue;
      const [shape, size] = head.stones[id]!;
      place(a, bucket, p, q);
      if (t > 0) {
        place(b!, bucket, p2, q2);
        p.lerp(p2, t);
        q.slerp(q2, t);
      }
      live[shape]!.setMatrixAt(slot[id]!, m4.compose(p, q, big.setScalar(p.y < -20 ? 0 : size / 1000)));
      touched.add(shape);
    }
    for (const shape of touched) live[shape]!.instanceMatrix.needsUpdate = true;
    last = now;
    const on = (now * head.each * HOPPER.speed) % PAN;
    for (let i = 0; i < pans; i++) pan.setMatrixAt(i, m4.makeTranslation(0, HOPPER.floor - 0.03, -HOPPER.wide / 2 - 0.12 + i * PAN + on));
    pan.instanceMatrix.needsUpdate = true;

    // The camera turns after a point between the front axle and the bucket, and steps back as the bucket goes up.
    const lead = PINS.reach * 0.55;
    focus.set(front.x + Math.cos(front.turn) * lead, 0, front.z - Math.sin(front.turn) * lead).applyMatrix4(yard.matrixWorld);
    const raised = smooth((bucket.y - 0.6) / 3);
    focus.y = mix(1.25, 3, raised);
    const [dx, dy, dz] = [STAND[0] - focus.x, STAND[1] - focus.y, STAND[2] - focus.z];
    look.far = Math.hypot(dx, dy, dz);
    look.yaw = Math.atan2(dx, dz);
    look.tilt = Math.asin(dy / look.far);
    look.far *= mix(1, 1.3, raised);
    look.at = [focus.x, focus.y, focus.z];
    if (begun) view.follow(look);
    else view.go(look, true);
    begun = true;
    view.pose(dt, reach);
    const end = head.frames - 1;
    canvas.style.opacity = String(clamp(Math.min((f + 1) * head.each, (end - f) * head.each + FADE) / FADE, 0, 1));
  };
  yard.updateMatrixWorld(true);
  await s.open();
  return {
    seek(to) {
      f = clamp(to, 0, head.frames - 1);
      if (reduced) begun = false;
      s.frame.poke();
    },
  };
}
