/**
 * A truck on a steel girder bridge over a river. Under the deck there is an arch for every group of
 * neighbouring axles the bridge rule weighs, as wide as the group and coloured by how near it is to
 * its limit. Metres, with x running back along the truck and the road surface at zero.
 *
 * frankensim drives the truck: it brakes to the mark, dips, and rocks on its springs. The loads its
 * axles carry there are the ones the engine worked out.
 */
import * as THREE from "three";
import type { Rig } from "../client/open";
import type { Truck } from "../client/ops";
import type { Ride } from "../client/motion-worker";
import { sunlit } from "./_camera";
import { field, scatter } from "./_ground";
import { Bakery, clad, daylight } from "./_matter";
import { Act } from "./_motion";
import { bar, beam, bolts, Kit, plate, slab } from "./_parts";
import { ready, rig as model, rigFinishes, type RigModel } from "./_rig";
import { axleMass, axles, engine, stance, under } from "./_tractor";
import { studio, tag } from "./_studio";
import { forest, type Planted } from "./_trees";
import { water } from "./_water";
import { breathe, clamp, fmt, mix, reduced, rng, smooth } from "./lib";

export interface Bridge {
  rig(r: Rig, gap: number): void;
  set(t: Truck, gap: number, full: number): void;
}
const FT = 0.3048;
const LB = 0.45359237;
/** The deck: its near and far edges, and its thickness. The truck runs along z = 0. */
const [NEAR, FAR, SLAB, GIRDER] = [2.35, -8.4, 0.24, 1.45];
const WATER = -9.4;
/** Where the truck comes from, and how fast. */
const [AWAY, SPEED] = [27, 13];

/* ---------- The bridge ---------- */
type Finish = "road" | "concrete" | "steel" | "rail" | "white" | "yellow" | "rubber";
function overpass(bake: Bakery, small: boolean) {
  const size = small ? 512 : 1024;
  const f: Record<Finish, THREE.Material> = {
    road: clad(bake.get("asphalt", size), { color: "#77736d", tiles: 0.42, dust: 0.25, dustColour: "#8f8674" }),
    concrete: clad(bake.get("concrete", size), { color: "#c3c0b8", tiles: 0.34, dust: 0.3, dustColour: "#7d776c" }),
    // Weathering steel: bare, and brown with its own tight rust.
    steel: clad(bake.get("patina", size), { color: "#b9a9a0", metalness: 0.1, tiles: 0.42, dust: 0.18, dustColour: "#5d5146" }),
    rail: clad(bake.get("machined", 512), { color: "#b3b9bb", metalness: 0.85, tiles: 0.8, dust: 0.25 }),
    white: new THREE.MeshStandardMaterial({ color: "#dedbd0", roughness: 0.7, polygonOffset: true, polygonOffsetFactor: -2 }),
    yellow: new THREE.MeshStandardMaterial({ color: "#d79e1e", roughness: 0.7, polygonOffset: true, polygonOffsetFactor: -2 }),
    rubber: clad(bake.get("rubber", 512), { color: "#bbb8b2", tiles: 1 }),
  };
  const kit = new Kit<Finish>();
  const [from, to] = [-78, 92];
  const mid = (from + to) / 2;
  const long = to - from;
  const wide = NEAR - FAR;
  const zc = (NEAR + FAR) / 2;
  kit.add("road", slab(long, 0.07, wide - 0.7, mid, -0.035, zc - 0.02, 0.002));
  kit.add("concrete", slab(long, SLAB, wide, mid, -0.07 - SLAB / 2, zc, 0.02));
  // Kerb with a two-tube steel rail on the near side; a safety-shape barrier on the far one.
  kit.add("concrete", slab(long, 0.2, 0.34, mid, 0.1, NEAR - 0.17, 0.02));
  const barrier: [number, number][] = [[-0.21, 0], [0.21, 0], [0.21, 0.08], [0.09, 0.33], [0.075, 0.82], [-0.075, 0.82], [-0.09, 0.33], [-0.21, 0.08]];
  kit.add("concrete", plate(barrier, long, 0, [], 0.012).rotateY(Math.PI / 2).translate(mid, 0, FAR + 0.24));
  for (let x = from; x < to; x += 2.44) {
    kit.add("rail", slab(0.09, 0.62, 0.09, x, 0.5, NEAR - 0.13, 0.008), slab(0.24, 0.02, 0.24, x, 0.21, NEAR - 0.15, 0.004));
    kit.add("rail", ...bolts(0.014, [[-0.08, -0.08], [0.08, -0.08], [0.08, 0.08], [-0.08, 0.08]], 0).map((b) => b.rotateX(-Math.PI / 2).translate(x, 0.22, NEAR - 0.15)));
  }
  for (const y of [0.48, 0.76]) kit.add("rail", bar(0.042, long, 0, 0, 0, 14).rotateY(Math.PI / 2).translate(mid, y, NEAR - 0.2));
  // Four plate girders under the slab, with stiffeners where the webs need them.
  const girders = [NEAR - 0.75, NEAR - 3.85, NEAR - 6.95, FAR + 0.75];
  const top = -0.07 - SLAB;
  for (const [i, z] of girders.entries()) {
    kit.add("steel", slab(long, GIRDER, 0.016, mid, top - GIRDER / 2, z, 0.002), slab(long, 0.032, 0.42, mid, top - 0.016, z, 0.004), slab(long, 0.045, 0.5, mid, top - GIRDER, z, 0.006));
    if (i === 0) {
      for (let x = from; x < to; x += 1.52) kit.add("steel", slab(0.014, GIRDER - 0.08, 0.17, x, top - GIRDER / 2, z + 0.093, 0.002));
      // Field splices, bolted.
      for (const x of [-34, -9.5, 15, 39.5]) {
        kit.add("steel", slab(0.62, GIRDER - 0.2, 0.014, x + 0.7, top - GIRDER / 2, z + 0.015, 0.002));
        const holes: [number, number][] = [];
        for (let r = 0; r < 14; r++) for (const c of [-0.24, -0.16, -0.08, 0.08, 0.16, 0.24]) holes.push([x + 0.7 + c, top - 0.17 - r * 0.0855]);
        kit.add("steel", ...bolts(0.022, holes, z + 0.022));
      }
    }
  }
  for (let x = from + 2; x < to; x += 7.6) {
    for (let i = 0; i < 3; i++) {
      const [a, b] = [girders[i]! - 0.05, girders[i + 1]! + 0.05];
      kit.add("steel", beam([x, top - 0.2, a], [x, top - GIRDER + 0.2, b], 0.09, "L"), beam([x, top - GIRDER + 0.2, a], [x, top - 0.2, b], 0.09, "L"), beam([x, top - GIRDER + 0.16, a], [x, top - GIRDER + 0.16, b], 0.09, "L"));
    }
  }
  // Drains, bearings, and piers of three columns under a cap.
  for (let x = from + 6; x < to; x += 12.2) kit.add("rail", bar(0.075, 1.75, 0, 0, 0, 14).rotateX(Math.PI / 2).translate(x, top - 0.75, NEAR - 0.28));
  for (const x of [-22, 27, 70, -65]) {
    const cap = top - GIRDER - 0.16;
    kit.add("concrete", slab(1.35, 1.15, wide - 0.5, x, cap - 0.575, zc, 0.03));
    for (const z of girders) kit.add("rubber", slab(0.46, 0.1, 0.42, x, cap + 0.06, z)), kit.add("steel", slab(0.6, 0.035, 0.52, x, cap + 0.125, z));
    for (const z of [NEAR - 1.5, zc, FAR + 1.5]) kit.add("concrete", bar(0.56, 12, 0, 0, 0, 36).rotateX(Math.PI / 2).translate(x, cap - 7.1, z));
  }
  // Paint: an edge line each side and a double yellow between the lanes.
  kit.add("white", slab(long, 0.004, 0.1, mid, 0.002, NEAR - 0.62, 0), slab(long, 0.004, 0.1, mid, 0.002, FAR + 0.78, 0));
  for (const z of [-3.0, -3.2]) kit.add("yellow", slab(long, 0.004, 0.1, mid, 0.002, z, 0));
  return kit.build(f);
}

/** The valley floor: a river between banks that climb to the road. */
const land = field(12);
const course = (z: number) => 3 + Math.sin(z * 0.021 + 0.8) * 13 - Math.sin(0.8) * 13;
function height(x: number, z: number) {
  const off = Math.abs(x - course(z)) - 12.5 - (land.fbm(z * 0.05, 3, 2) - 0.5) * 7;
  const bank = off < 0 ? -1.6 * smooth(-off / 5) : 2.1 * smooth(off / 3.2) + smooth((off - 6) / 62) * 8.4;
  const back = Math.max(0, -z - 120) / 150;
  return WATER + bank + (land.fbm(x * 0.045, z * 0.045, 4) - 0.5) * 2.6 * smooth((off + 2) / 14) + back * back * 30 * (0.35 + land.fbm(x * 0.011, 7, 2));
}

export async function bridge(root: HTMLElement, canvas: HTMLCanvasElement, onDrag: (feet: number) => void): Promise<Bridge> {
  const small = innerWidth < 760;
  let wide = 2;
  let time = 0;
  let perFoot = 10;
  const s = studio(root, canvas, 20, (dt) => step(dt), (w, h) => {
    wide = w / h;
    // On a wide screen the words are above the truck, so the deck sits below the middle.
    if (innerWidth >= 1000) s.camera.setViewOffset(w, h, 0, h * -0.15, w, h);
    else s.camera.clearViewOffset();
  });
  const { scene, camera, renderer } = s;
  camera.near = 1;
  camera.far = 1500;
  renderer.toneMappingExposure = 0.5;
  const bake = new Bakery(renderer);
  const day = daylight(renderer, scene, { azimuth: 222, elevation: 13, haze: 3.4, cloud: 0.75 });
  sunlit(day.sun, day.toSun, [2, 0, small ? -4 : -14], small ? 60 : 104, small ? 40 : 70, small ? 2048 : 4096);
  scene.fog = new THREE.FogExp2(day.horizon(0, -1).multiplyScalar(0.7), 0.0034);
  scene.add(overpass(bake, small));

  await breathe();
  /* ---------- The valley ---------- */
  const g = new THREE.PlaneGeometry(420, 330, small ? 110 : 210, small ? 90 : 170).rotateX(-Math.PI / 2).translate(10, 0, -130);
  const p = g.getAttribute("position") as THREE.BufferAttribute;
  const tint = new Float32Array(p.count * 3);
  const [grass, dry, mud, c] = ["#8c9a5c", "#b3a56c", "#6c5d48", "#000"].map((v) => new THREE.Color(v)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  for (let i = 0; i < p.count; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    const y = height(x, z);
    p.setY(i, y);
    c.copy(grass).lerp(dry, smooth(land.fbm(x * 0.06 + 20, z * 0.06, 3) * 2.4 - 0.75)).lerp(mud, smooth((WATER + 1.5 - y) / 1.1)).toArray(tint, i * 3);
  }
  g.setAttribute("color", new THREE.BufferAttribute(tint, 3));
  g.computeVertexNormals();
  const ground = new THREE.Mesh(g, clad(bake.get("turf", small ? 512 : 1024), { tiles: 0.22, vertexColors: true }));
  ground.receiveShadow = true;
  scene.add(ground);
  const river = water(150, 330, { flow: [0.05, 0.55], chop: 0.75, mirror: small ? undefined : renderer });
  river.mesh.position.set(3, WATER, -130);
  scene.add(river.mesh);
  scene.add(
    scatter(bake, small ? 420 : 1900, 31, (lots) => {
      const z = 14 - lots() ** 1.6 * 90;
      const x = course(z) + (lots() < 0.5 ? -1 : 1) * (10.6 + lots() * 5);
      const size = 0.12 + lots() ** 2.4 * 0.62;
      return { x, y: height(x, z) - size * 0.3, z, size };
    }, "#8d877c"),
  );
  const plant = rng(91);
  const planted: Planted[] = [];
  for (let i = 0; i < 4000 && planted.length < (small ? 22 : 74); i++) {
    const near = planted.length < (small ? 5 : 12);
    const [x, z] = near ? [-46 + plant() * 104, -17 - plant() * 24] : [-95 + plant() * 210, -40 - plant() * 118];
    const off = Math.abs(x - course(z));
    if (off < 19 || planted.some((t) => Math.hypot(t.x - x, t.z - z) < (near ? 7 : 5.5))) continue;
    // Oaks keep to the damp ground by the river and pines take the slope.
    planted.push({ species: off < 30 ? (plant() < 0.8 ? "oak" : "pine") : plant() < 0.72 ? "pine" : "oak", x, y: height(x, z) - 0.1, z, size: 0.62 + plant() * 0.42 });
  }
  const trees = await forest(renderer, bake, planted, small, small ? 2 : 3);
  scene.add(trees.group);

  await breathe();
  /* ---------- One truck at a time ---------- */
  const paint = rigFinishes(bake, "#ece7db", small);
  const truck = new THREE.Group();
  scene.add(truck);
  // The name on the side of the box, on a painted panel.
  const board = document.createElement("canvas");
  [board.width, board.height] = [1400, 190];
  const ink = board.getContext("2d")!;
  ink.fillStyle = "#f0ecdf";
  ink.fillRect(0, 0, 1400, 190);
  ink.fillStyle = "#1c1d17";
  ink.font = "800 128px Inter, sans-serif";
  ink.letterSpacing = "-6px";
  ink.textBaseline = "middle";
  ink.fillText("FrankenAggregates", 196, 102);
  for (const [x0, x1, y, colour] of [[52, 88, 40, "#6c7f13"], [36, 104, 76, "#4c5a0c"], [18, 122, 112, "#323c06"], [0, 140, 148, "#1c1d17"]] as const) {
    ink.fillStyle = colour;
    ink.beginPath();
    ink.moveTo(x0 + 34, y - 12);
    ink.lineTo(x1 + 6, y - 12);
    ink.lineTo(x1 + 20, y + 14);
    ink.lineTo(x0 + 20, y + 14);
    ink.fill();
  }
  const lettering = new THREE.CanvasTexture(board);
  lettering.colorSpace = THREE.SRGBColorSpace;
  lettering.anisotropy = 8;
  const sign = new THREE.Mesh(new THREE.BoxGeometry(1, 190 / 1400, 0.004), new THREE.MeshPhysicalMaterial({ map: lettering, roughness: 0.4, clearcoat: 0.6 }));
  sign.castShadow = sign.receiveShadow = true;
  // The truck that comes first is ready before the scene opens.
  await ready({ kind: "semi", axles: [0, 11 * FT, 15 * FT, 47 * FT, 51 * FT] });

  let shape: Rig | undefined;
  let body: RigModel | undefined;
  let builtAt = 0;
  let ride: Act<object> | undefined;
  const now = { gap: 32, full: 1, long: 15.5 };
  const goal = { gap: 32, full: 1 };
  let changed = 0;
  let reply: Truck | undefined;
  /** Metres still to go, as last shown. */
  let left = 0;
  /** Metres back from the steering axle to each axle. */
  const places = (gap: number) => {
    const at = [0];
    shape!.gaps.forEach((v, i) => at.push(at[i]! + (i === shape!.slide ? gap : v) * FT));
    return at;
  };
  function build() {
    const at = places(goal.gap);
    body?.group.removeFromParent();
    body?.dispose();
    body = model(paint, bake, { kind: shape!.kind, axles: at });
    builtAt = goal.gap;
    const { from, to, low, high, half } = body.bed;
    const size = Math.min(6.4, (to - from) * 0.52);
    sign.scale.setScalar(size);
    sign.position.set((from + to) / 2 - (shape!.kind === "semi" ? body.fifth : 0), (low + high) / 2 + 0.12, half + 0.078);
    // It rides on whatever carries the bed.
    body.group.children[shape!.kind === "semi" ? 1 : 0]!.add(sign);
    truck.add(body.group);
  }
  /** Sprung masses and their centres, worked back from the load the engine puts on every axle. */
  function bodies(at: readonly number[], t: Truck): number[] {
    const semi = shape!.kind === "semi";
    const own = under(shape!.kind, at).map((a) => axleMass(a.kind));
    const load = at.map((_, i) => t.axles[i]! * LB - own[i]!);
    const sum = (list: number[]) => list.reduce((a, b) => a + b, 0);
    const cargo = t.carried * LB;
    if (!semi) return [sum(load), sum(load.map((l, i) => l * at[i]!)) / sum(load), 1.5 + 0.25 * goal.full, 1.25 + at.at(-1)! * 0.12];
    const fifth = body!.fifth;
    const rear = 4050 + cargo;
    const tail = sum(load.slice(3));
    const centre = sum(load.slice(3).map((l, i) => l * (at[i + 3]! - fifth))) / rear;
    const front = sum(load) - rear;
    const pin = rear - tail;
    const mid = (sum(load.slice(0, 3).map((l, i) => l * at[i]!)) - pin * fifth) / front;
    return [front, mid, 1.15, 1.5, rear, centre, 1.45 + 0.5 * goal.full, 0.29 * (at.at(-1)! - fifth + 1.7)];
  }
  const inputs = () => {
    const at = places(now.gap);
    const list = reply ? bodies(at, reply) : [];
    return Object.fromEntries([...at.map((v, i) => [`axle${i}`, v] as const), ...list.map((v, i) => [`body${i}`, v] as const)]);
  };
  /** Sends a new truck down the road, once its loads are known. */
  function start() {
    if (reduced || ride || !reply || !shape || !body) return;
    const at = places(goal.gap);
    left = AWAY;
    const spec: Ride = { axles: axles(under(shape.kind, at)), engine: engine(), fifth: shape.kind === "semi" ? body.fifth : 0, bodies: bodies(at, reply), mark: AWAY, speed: SPEED };
    const mine = new Act<object>(1 / 60, 5);
    ride = mine;
    mine.open("truck", spec).catch(() => {
      // Without the program the truck simply stands on its mark.
      if (ride === mine) left = 0;
    });
  }

  await breathe();
  /* ---------- Arches and labels ---------- */
  const [ALONG, AROUND] = [64, 9];
  const index: number[] = [];
  for (let i = 0; i < ALONG; i++) {
    for (let k = 0; k < AROUND; k++) {
      const [a, b] = [i * (AROUND + 1) + k, (i + 1) * (AROUND + 1) + k];
      index.push(a, b, a + 1, b, b + 1, a + 1);
    }
  }
  const arches = Array.from({ length: 10 }, () => {
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.Float32BufferAttribute(new Float32Array((ALONG + 1) * (AROUND + 1) * 3), 3));
    geometry.setIndex(index);
    const material = new THREE.MeshBasicMaterial({ transparent: true, toneMapped: false, fog: false, side: THREE.DoubleSide });
    const mesh = new THREE.Mesh(geometry, material);
    mesh.renderOrder = 5;
    mesh.frustumCulled = false;
    scene.add(mesh);
    return { geometry, material, mesh, share: 0 };
  });
  const BASE = -0.07 - SLAB - 0.04;
  function arch(a: (typeof arches)[number], x0: number, x1: number, deep: number, fat: number) {
    const at = a.geometry.attributes.position as THREE.BufferAttribute;
    const [mid, half] = [(x0 + x1) / 2, (x1 - x0) / 2];
    let v = 0;
    for (let i = 0; i <= ALONG; i++) {
      const t = (i / ALONG) * Math.PI;
      const [cx, cy] = [mid - Math.cos(t) * half, BASE - Math.sin(t) * deep];
      const [tx, ty] = [Math.sin(t) * half, -Math.cos(t) * deep];
      const len = Math.hypot(tx, ty) || 1;
      for (let k = 0; k <= AROUND; k++) {
        const u = (k / AROUND) * Math.PI * 2;
        at.setXYZ(v++, cx + (-ty / len) * Math.cos(u) * fat, cy + (tx / len) * Math.cos(u) * fat, NEAR + 0.14 + Math.sin(u) * fat);
      }
    }
    at.needsUpdate = true;
  }
  const [calm, near, tight, over] = ["#7fa3b5", "#c5e6f4", "#d7ff3e", "#ff5a4a"].map((v) => new THREE.Color(v)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  const hue = (share: number, into: THREE.Color) => (share > 1.000001 ? into.copy(over) : share > 0.985 ? into.copy(tight) : into.copy(calm).lerp(near, smooth((share - 0.55) / 0.43)));
  const feet = Array.from({ length: 5 }, () => {
    const label = tag(0.54);
    scene.add(label.sprite);
    return label;
  });
  const call = tag(0.68, "#d7ff3e");
  scene.add(call.sprite);

  let open = 0;
  let frames = 0;
  function step(dt: number) {
    if (!shape || !body) return;
    time += dt;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 8);
    now.gap = mix(now.gap, goal.gap, k);
    now.full = mix(now.full, goal.full, k * 0.6);
    // The bed stretches while the axles are dragged, and is built afresh once they stop.
    changed += dt;
    if (builtAt !== goal.gap && changed > 0.4 && Math.abs(now.gap - goal.gap) < 0.05) build();
    const at = places(now.gap);
    const long = at.at(-1)!;
    now.long = mix(now.long, long, k);
    body.slide(at);
    body.load(now.full);

    const play = ride?.play(dt, inputs());
    const still = { bounce: 0, pitch: 0, trailer: 0, hops: at.map(() => -0.02), gone: AWAY };
    if (play) {
      const [a, b] = [play.a.ride!, play.b.ride!];
      const v = (i: number) => mix(a[i]!, b[i]!, play.t);
      left = AWAY - v(0);
      body.pose(stance(v, at.length));
    } else body.pose({ ...still, gone: AWAY - left });
    const off = -now.long / 2 + (reduced ? 0 : left);
    truck.position.x = off;

    // Arches open once the truck has stopped.
    const parked = reduced || (left < 0.4 && !!reply);
    open = reduced ? 1 : clamp(open + (parked ? dt / 0.7 : -dt / 0.2), 0, 1);
    const wideOpen = smooth(open);
    // For whoever photographs it.
    root.toggleAttribute("data-parked", open === 1);
    const groups = reply?.groups ?? [];
    const worst = groups.reduce((b, v, i) => (v.load / v.limit > (groups[b]?.load ?? 0) / (groups[b]?.limit ?? 1) + 1e-9 ? i : b), 0);
    const narrow = root.clientWidth < 700;
    arches.forEach((a, i) => {
      const v = groups[i];
      const shown = !!v && wideOpen > 0.01 && at[v.to] !== undefined;
      a.mesh.visible = shown;
      if (!v || !shown) return;
      a.share = mix(a.share, v.load / v.limit, k);
      const [x0, x1] = [off + at[v.from]!, off + at[v.to]!];
      const deep = (0.34 + (x1 - x0) * 0.165) * wideOpen;
      const share = Math.abs(a.share - v.load / v.limit) < 0.004 ? v.load / v.limit : a.share;
      const hot = share > 0.985;
      const pulse = share > 1.000001 ? 1 + Math.sin(time * 9) * 0.25 : 1;
      arch(a, x0, x1, deep, (hot ? 0.085 : 0.042) * pulse);
      hue(share, a.material.color);
      a.material.opacity = hot ? 1 : 0.88;
      if (i === worst) {
        call.sprite.position.set((x0 + x1) / 2, BASE - deep - 0.55, NEAR + 0.3);
        call.set(`${fmt(v.load)} of ${fmt(v.limit)} lb`, share > 1.000001 ? "#ff8f82" : share > 0.985 ? "#d7ff3e" : "#fffdf6");
      }
    });
    call.sprite.visible = wideOpen > 0.9 && groups.length > 0;
    feet.forEach((label, i) => {
      const load = reply?.axles[i];
      label.sprite.visible = wideOpen > 0.6 && load !== undefined && at[i] !== undefined && !narrow;
      if (!label.sprite.visible) return;
      label.set(fmt(load!));
      label.sprite.position.set(off + at[i]!, -0.16, NEAR + 0.35);
    });
    call.grow(narrow ? 1.7 : 1);
    trees.sway(0.35, 0.12, time);

    // Wide enough for the truck, with room under it for its arches.
    const span = Math.max(now.long, narrow ? 10.4 : 13.4) + (narrow ? 2.7 : 9.1);
    const lens = 2 * Math.tan((camera.fov * Math.PI) / 360);
    const dist = Math.max(span / (lens * Math.min(wide, 1.66)), 10.4 / lens) * (narrow ? 1 : 1.02);
    const yaw = -0.3 + s.lean.x * 0.06;
    const tilt = 0.1 + s.lean.y * 0.02;
    const aim = narrow ? -0.5 : -0.28;
    camera.position.set(Math.sin(yaw) * dist * Math.cos(tilt), aim + Math.sin(tilt) * dist, Math.cos(yaw) * dist * Math.cos(tilt));
    camera.lookAt(0, aim, 0);
    perFoot = (root.clientWidth / (dist * lens * wide)) * FT;
    river.time.value = time;
    if (frames++ % 2 === 0) river.reflect(scene, camera);
  }

  // Dragging along the bridge moves the rear axles.
  let held: number | undefined;
  canvas.style.touchAction = "pan-y";
  canvas.addEventListener("pointerdown", (e) => {
    held = e.clientX;
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (held === undefined) return;
    const moved = (e.clientX - held) / perFoot;
    if (Math.abs(moved) < 1) return;
    held = e.clientX;
    onDrag(moved);
  });
  for (const kind of ["pointerup", "pointercancel"]) canvas.addEventListener(kind, () => (held = undefined));

  if (river.target) s.mirror = { target: river.target, without: river.mesh };
  void s.open();
  return {
    rig(r, gap) {
      shape = r;
      goal.gap = now.gap = gap;
      build();
      // The engine's answer for this truck sends it down the road.
      reply = undefined;
      ride?.close();
      ride = undefined;
      left = reduced ? 0 : AWAY;
      open = 0;
      s.frame.poke();
    },
    set(t, gap, full) {
      if (t.axles.length !== (shape?.gaps.length ?? 0) + 1) return;
      reply = t;
      if (goal.gap !== gap) changed = 0;
      goal.gap = gap;
      goal.full = full;
      start();
      s.frame.poke();
    },
  };
}
