/**
 * The quarry yard late in the day, in metres: the crushing plant, four radial stackers, four
 * stockpiles, and a loader filling trucks. A pile holds a hundredth of the tons the best plan makes in
 * the season, the ring around it is what its market will take, and each belt carries stone at the rate
 * the plan makes it.
 *
 * frankensim drives the trucks: they brake, squat and settle on their springs as the stone goes in.
 */
import * as THREE from "three";
import type { Trip } from "../client/motion-worker";
import { sunlit } from "./_camera";
import { face, field, floor, heap, REPOSE, scatter, strewn } from "./_ground";
import { lip, loader, round, type Work } from "./_loader";
import { Bakery, clad, daylight } from "./_matter";
import { Act } from "./_motion";
import { bar, beam, involute, Kit, slab } from "./_parts";
import { AWAY, PRODUCTS, type Belt, type P3 } from "./_plan";
import { conveyor, DRIVE, finishes, plant, turning, type Finish } from "./_plant";
import { rig, rigFinishes, type RigModel } from "./_rig";
import { axles, engine, stance, under } from "./_tractor";
import { HASTE, stacker } from "./_stacker";
import { glowTexture, warm } from "./_studio";
import { forest, type Planted } from "./_trees";
import { breathe, clamp, loop, mix, reduced, rng } from "./lib";

export interface Yard {
  /** Tons made and tons the market takes, by product. */
  set(made: number[], caps: number[]): void;
}
/** Where each pin belongs, in CSS pixels, with the length of its stem. */
export type Place = (i: number, x: number, y: number, stem: number) => void;

const SPOTS = [
  [-39.5, 5],
  [-13.2, 16],
  [13.2, 16],
  [39.5, 5],
] as const;
/** A hundredth of the season's tons, at 1.6 t/m3 and the angle broken stone stands at. */
const radius = (tons: number) => Math.cbrt((3 * (Math.max(tons, 400) / 100) * 0.9072) / (1.6 * Math.PI * Math.tan(REPOSE)));
const STONE = [
  { colour: "#c9c3b6", grain: 0.17, stones: 2600, sand: false },
  { colour: "#a9927c", grain: 0.12, stones: 2600, sand: false },
  { colour: "#cdb489", grain: 0.03, stones: 0, sand: true },
  { colour: "#9a9a96", grain: 0.08, stones: 1800, sand: false },
] as const;
/** The plant stands with its open side away from the reader, so its belts run this way. */
const PLANT = [21.5, -46] as const;
/** A plant of the next size up from the one in the cutaway: the same machines, 1.6 times as large. */
const SIZE = 1.6;
const local = (x: number, y: number, z: number): P3 => [(PLANT[0] - x) / SIZE, y / SIZE, (PLANT[1] - z) / SIZE];
const FEET = [
  [-14, -33],
  [-5.2, -29.6],
  [5.4, -29.6],
  [15, -33],
] as const;
const FAN: Belt[] = PRODUCTS.map(({ from }, i) => ({ ...AWAY, name: `fan${i}`, from, to: local(FEET[i]![0], 3.4, FEET[i]![1]) }));
/** Roads run right to left along the front: the near lane passes, the far one stops at the loader. */
const [LOAD, PASS, ENTER] = [49.5, 57, 175];
/** The plant stands on a pad, and the stackers' tails along its edge. */
const PAD = 4;
const TAIL = PAD + 1.5;
const rise = (x: number, z: number) => PAD * clamp(1 - Math.max(Math.abs(x - 10) - 42, z + 27, -z - 72) / (PAD * 1.4), 0, 1);

export async function yard(root: HTMLElement, canvas: HTMLCanvasElement, place: Place, onFirst: () => void): Promise<Yard> {
  const small = innerWidth < 760;
  const lots = rng(7);
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 0.6;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  renderer.shadowMap.autoUpdate = false;
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(33, 1, 5, 2500);
  const bake = new Bakery(renderer, small ? 512 : 1024);
  const day = daylight(renderer, scene, { azimuth: 243, elevation: 12, haze: 3, cloud: 0.9 });
  sunlit(day.sun, day.toSun, [0, 4, 4], small ? 150 : 176, small ? 84 : 104, small ? 2048 : 4096);
  day.sun.shadow.normalBias = 0.07;
  day.sun.shadow.camera.far = 420;
  scene.fog = new THREE.FogExp2(day.horizon(0, -1).multiplyScalar(0.75), 0.0011);

  await breathe();
  /* ---------- The pit ---------- */
  scene.add(floor(bake, 460, 340, { tint: "#e8dfcd", grid: small ? 150 : 260, rise }));
  const step = small ? 0.55 : 0.45;
  scene.add(face(bake, { path: [[-190, -30], [-110, -78], [-30, -96], [50, -94], [120, -74], [195, -20]], foot: 0, high: 13.5, seed: 4, shelf: 16, step }));
  const crest: [number, number][] = [[-206, -45], [-118, -94], [-32, -113], [52, -111], [130, -90], [212, -34]];
  scene.add(face(bake, { path: crest, foot: 13, high: 14, seed: 9, shelf: 90, soil: true, step }));
  const back = (x: number) => {
    const i = clamp(crest.findIndex(([a]) => a > x), 1, crest.length - 1);
    const [[x0, z0], [x1, z1]] = [crest[i - 1]!, crest[i]!];
    return mix(z0, z1, (x - x0) / (x1 - x0));
  };
  // The wood behind the cut: young oak at its edge, where there is light, and pine over oak within.
  const planted: Planted[] = [];
  for (let i = 0; i < (small ? 110 : 330); i++) {
    const x = -175 + ((i * 61.803) % 100) * 3.5 + lots() * 3;
    const edge = i % 5 < 2;
    const deep = edge ? 5 + lots() * 9 : 11 + lots() ** 1.4 * 46;
    const pine = !edge && lots() < 0.62;
    planted.push({ species: pine ? "pine" : "oak", x, y: 26.4, z: back(x) - deep, size: edge ? 0.2 + lots() * 0.26 : 0.6 + lots() * 0.42 });
  }
  const trees = forest(renderer, bake, planted, true, small ? 2 : 3);
  scene.add(trees.group);
  scene.add(
    scatter(bake, small ? 300 : 1100, 5, (r) => {
      const x = -150 + r() * 300;
      return { x, y: 0, z: back(x) + 17.5 - r() * 3 + r() ** 3 * 9, size: 0.3 + r() ** 4 * 2.1 };
    }),
  );

  // Wooded hills beyond, and the brush at the foot of the trees.
  const hills = new THREE.PlaneGeometry(2600, 900, 150, 26).rotateX(-Math.PI / 2);
  const land = hills.getAttribute("position") as THREE.BufferAttribute;
  const n = field(33);
  for (let i = 0; i < land.count; i++) {
    const [x, z] = [land.getX(i), land.getZ(i)];
    const t = clamp((330 - z) / 520, 0, 1);
    land.setXYZ(i, x, 22 + t * (34 + 78 * n.fbm(x * 0.0021 + 5, z * 0.0021, 4)) + 9 * n.fbm(x * 0.03, z * 0.03, 3) * t, z - 640);
  }
  hills.computeVertexNormals();
  const ridge = new THREE.Mesh(hills, clad(bake.get("turf", 512), { color: "#7c8a5e", tiles: 0.035 }));
  scene.add(ridge);

  // The haul road: rolled stone, darker where wheels run, and the berm that keeps trucks on it.
  const road = new THREE.PlaneGeometry(460, 21, small ? 90 : 230, 84).rotateX(-Math.PI / 2);
  const at = road.getAttribute("position") as THREE.BufferAttribute;
  const shade = new Float32Array(at.count * 4);
  for (let i = 0; i < at.count; i++) {
    const [x, z] = [at.getX(i), at.getZ(i) + 53.5];
    const wander = Math.sin(x * 0.021) * 0.3 + Math.sin(x * 0.067 + 1) * 0.14;
    let rut = 0;
    for (const lane of [LOAD, PASS]) for (const side of [-0.95, 0.95]) rut = Math.max(rut, Math.exp(-(((z - lane - side - wander) / 0.42) ** 2)));
    const edge = clamp((10.5 - Math.abs(z - 53.5 + Math.sin(x * 0.09) * 0.7)) / 2.6, 0, 1);
    at.setXYZ(i, x, 0.14 - rut * 0.05, z);
    shade.set([1 - rut * 0.34, 1 - rut * 0.35, 1 - rut * 0.36, edge], i * 4);
  }
  road.setAttribute("color", new THREE.BufferAttribute(shade, 4));
  road.computeVertexNormals();
  const way = new THREE.Mesh(road, clad(bake.get("gravel", 512), { color: "#cfc6b6", tiles: 0.3, vertexColors: true, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2 }));
  way.receiveShadow = true;
  scene.add(way);
  const berm = new THREE.PlaneGeometry(460, 5, 230, 12).rotateX(-Math.PI / 2);
  const crown = berm.getAttribute("position") as THREE.BufferAttribute;
  for (let i = 0; i < crown.count; i++) {
    const [x, z] = [crown.getX(i), crown.getZ(i)];
    const lump = 0.86 + 0.16 * Math.sin(x * 0.61) * Math.sin(x * 0.23 + 2) + 0.07 * Math.sin(x * 1.9 + z);
    crown.setXYZ(i, x, 1.15 * lump * Math.max(0, 1 - (Math.abs(z) / 2.3) ** 1.5) - 0.05, z + 67 + Math.sin(x * 0.05));
  }
  berm.computeVertexNormals();
  const guard = new THREE.Mesh(berm, clad(bake.get("floor", 512), { color: "#d2c4ab", tiles: 0.35 }));
  guard.castShadow = guard.receiveShadow = true;
  scene.add(guard);
  scene.add(
    scatter(bake, small ? 400 : 1500, 23, (r) => {
      const x = -130 + r() * 260;
      const u = r() + r() - 1;
      return { x, y: 1.05 * (1 - Math.abs(u) ** 1.4), z: 67 + u * 2.1 + Math.sin(x * 0.05), size: 0.1 + r() ** 4 * 0.75 };
    }, "#a3947f"),
  );

  await breathe();
  /* ---------- The plant and what feeds it ---------- */
  const steel = finishes(bake, true);
  steel.body = clad(bake.get("paint", 512), { color: "#d8cfb4", tiles: 0.7, dust: 0.45, clearcoat: 0.2, clearcoatRoughness: 0.5 });
  const works = plant(steel, { timing: involute(24, 0.01), pinion: involute(DRIVE.pinion, DRIVE.module), wheel: involute(DRIVE.wheel, DRIVE.module) }, FAN);
  works.group.position.set(PLANT[0], PAD, PLANT[1]);
  works.group.rotation.y = Math.PI;
  works.group.scale.setScalar(SIZE);
  scene.add(works.group);
  const kit = new Kit<Finish>();
  const trestle = (at: THREE.Vector3, across: THREE.Vector3, half: number) => {
    const [ax, az] = [across.x * half, across.z * half];
    const wide = 1 + at.y * 0.16;
    const low = rise(at.x, at.z);
    for (const s of [-1, 1]) kit.add("galv", beam([at.x + s * ax * wide, low, at.z + s * az * wide], [at.x + s * ax, at.y, at.z + s * az], 0.18)), kit.add("concrete", slab(0.8, 0.4, 0.8, at.x + s * ax * wide, low + 0.1, at.z + s * az * wide, 0.03));
    for (let y = low + 1.6; y < at.y; y += 2.2) {
      const [a, b] = [mix(wide, 1, (y - 1.6) / at.y), mix(wide, 1, Math.min(1, (y + 0.6) / at.y))];
      kit.add("galv", beam([at.x - ax * a, y - 1.3, at.z - az * a], [at.x + ax * b, Math.min(at.y, y + 0.8), at.z + az * b], 0.09, "L"));
    }
  };
  const feed = conveyor(steel, { ...AWAY, flat: 0.26, wing: 0.4, pulley: 0.32, speed: 2, name: "feed", from: [92, 1.6, -72], to: [PLANT[0] + 5.1 * SIZE, PAD + 15.1, PLANT[1]] });
  scene.add(feed.group);
  for (let x = 8; x < feed.long - 3; x += 11.4) trestle(feed.at(x, -0.98), feed.across, 0.85);
  const shot = heap(bake, { grain: 0.5, stones: small ? 700 : 2200, colour: "#a89f90", seed: 91 });
  shot.size(17);
  shot.group.position.set(98, 0, -76);
  scene.add(shot.group);
  // Lamp masts, and the cabin the plant is run from.
  const lamps: P3[] = [];
  for (const [x, z] of [[-27, -24], [40, -20], [66, -8], [-62, -8]] as const) {
    kit.add("galv", bar(0.11, 14, 0, 0, 0, 14).rotateX(Math.PI / 2).translate(x, 7, z), slab(2.3, 0.12, 0.12, x, 13.8, z));
    kit.add("concrete", slab(1, 0.7, 1, x, 0.3, z, 0.04));
    for (const s of [-0.85, 0, 0.85]) kit.add("dark", slab(0.56, 0.36, 0.2, x + s, 13.6, z + 0.12, 0.02).rotateX(0));
    lamps.push([x, 13.6, z + 0.5]);
  }
  kit.add("body", slab(4.6, 2.6, 2.6, 33, PAD + 4.7, -31.5, 0.04), slab(4.9, 0.12, 3, 33, PAD + 6.06, -31.5, 0.03));
  kit.add("dark", slab(3.8, 1.0, 0.04, 33, PAD + 5, -30.18), slab(0.04, 1.0, 1.9, 30.68, PAD + 5, -31.5));
  for (const x of [30.9, 35.1]) for (const z of [-32.6, -30.4]) kit.add("galv", beam([x, PAD - 0.2, z], [x, PAD + 3.4, z], 0.16));
  scene.add(kit.build(steel));
  const glow = glowTexture();
  const bulb = (x: number, y: number, z: number, size: number, colour: string, opacity: number, blending: THREE.Blending = THREE.AdditiveBlending) => {
    const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: glow, color: colour, blending, depthWrite: false, transparent: true, opacity, fog: false }));
    s.position.set(x, y, z);
    s.scale.setScalar(size);
    scene.add(s);
    return s;
  };
  for (const [x, y, z] of lamps) for (const s of [-0.85, 0, 0.85]) bulb(x + s, y, z, 1.5, "#fff1d0", 0.85);

  await breathe();
  /* ---------- Stackers and piles ---------- */
  const dash = (() => {
    const g = new THREE.RingGeometry(0.985, 1.015, 180, 1).rotateX(-Math.PI / 2);
    // Dashes: two of every three segments are kept.
    const index = Array.from(g.index!.array);
    g.setIndex(index.filter((_, i) => Math.floor(i / 6) % 3 < 2));
    return g;
  })();
  const piles = SPOTS.map(([x, z], i) => {
    const { colour, grain, stones, sand } = STONE[i]!;
    const pile = heap(bake, { grain, stones: small ? stones >> 1 : stones, colour, seed: i * 5 + 2, sand });
    pile.group.position.set(x, 0, z);
    const ringMaterial = new THREE.MeshBasicMaterial({ color: "#d7ff3e", transparent: true, opacity: 0.95, toneMapped: false, depthWrite: false, fog: false });
    const ring = new THREE.Mesh(dash, ringMaterial);
    ring.position.set(x, 0.12, z);
    const arm = stacker(steel, `stacker${i}`, [FEET[i]![0], TAIL, FEET[i]![1]], [x, z]);
    scene.add(pile.group, ring, arm.group);
    return { i, x, z, pile, ring, ringMaterial, arm, long: arm.long, head: arm.head, shown: 0, r: radius(1000), goal: radius(1000), cap: 1, capGoal: 1, rate: 0, over: 0 };
  });
  type Pile = (typeof piles)[number];
  const seat = (p: Pile) => {
    if (Math.abs(p.r - p.shown) > 0.004) {
      p.pile.size(p.r);
      p.shown = p.r;
    }
    p.ring.scale.setScalar(p.cap);
    p.ringMaterial.color.set(p.over > 0.5 ? "#ff8a3d" : "#d7ff3e");
    // The head stays a little over the peak, and no lower than its legs go.
    p.arm.raise(Math.max(10.4, p.pile.top + 1.7));
  };

  await breathe();
  /* ---------- Stone on the belts, and in the air past their ends ---------- */
  const EACH = small ? 90 : 260;
  const shapes = strewn().slice(0, 4);
  const pieces = shapes.map((shape, k) => {
    const m = new THREE.InstancedMesh(shape, clad(bake.get("stone", 512), { color: "#ffffff", tiles: 1.2, fixed: false }), EACH);
    m.frustumCulled = false;
    m.castShadow = true;
    const c = new THREE.Color();
    for (let i = 0; i < EACH; i++) m.setColorAt(i, c.set(STONE[(i * 4 + k) % 4]!.colour).multiplyScalar(0.8 + lots() * 0.4));
    scene.add(m);
    return m;
  });
  const luck = Array.from({ length: EACH * 4 }, () => ({ a: lots(), b: lots(), c: lots(), q: new THREE.Quaternion(lots() - 0.5, lots() - 0.5, lots() - 0.5, lots() - 0.5).normalize() }));
  const [pos, siz, mat] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Matrix4()];
  const pour = (time: number) => {
    // Stone k of the i-th belt is in mesh k, so every belt has some of each shape.
    for (let n = 0; n < EACH * 4; n++) {
      const [slot, k] = [n >> 2, n & 3];
      const p = piles[(slot * 4 + k) % 4]!;
      const { a, b, c, q } = luck[n]!;
      const all = p.long + 2.6;
      const s = (time * HASTE + ((slot + a * 0.9) / EACH) * all) % all;
      const size = c < 0.15 + p.rate * 0.85 ? (0.16 + 0.16 * b) * (STONE[p.i]!.sand ? 0.55 : 1) : 0;
      if (s < p.long) p.arm.on(s, 0.08 + a * 0.08, (b - 0.5) * 0.46, pos);
      else {
        // Off the head pulley at the belt's speed, and falling freely.
        const t = (s - p.long) / HASTE;
        p.arm.on(s, 0.08, (b - 0.5) * 0.46, pos);
        pos.y -= 4.905 * t * t;
      }
      pieces[k]!.setMatrixAt(slot, mat.compose(pos, q, siz.setScalar(pos.y < p.pile.top - 0.2 ? 0 : size)));
    }
    for (const m of pieces) m.instanceMatrix.needsUpdate = true;
  };

  await breathe();
  /* ---------- Trucks and the loader ---------- */
  const semiAxles = [0, 3.35, 4.57, 14.33, 15.55];
  const dumpAxles = [0, 4.27, 5.59];
  const semi = rig(rigFinishes(bake, "#e9e4d8", true), bake, { kind: "semi", axles: semiAxles }, STONE[1]!.colour);
  const passer: RigModel | undefined = small ? undefined : rig(rigFinishes(bake, "#a33a26", true), bake, { kind: "dump", axles: dumpAxles }, STONE[0]!.colour);
  scene.add(semi.group);
  if (passer) scene.add(passer.group);
  const stopAt = ENTER - (SPOTS[1][0] - (semi.bed.from + semi.bed.to) / 2);
  const trips: Trip[] = [
    { axles: axles(under("semi", semiAxles)), engine: engine(), fifth: semi.fifth, light: [5700, 0.95, 1.2, 1.5, 4050, 6, 1.45, 3.7], heavy: [5700, 0.95, 1.2, 1.5, 26700, 5.85, 1.95, 3.7], stop: stopAt, out: ENTER + 150, speed: 8, start: stopAt - 46 },
    ...(passer ? [{ axles: axles(under("dump", dumpAxles)), engine: engine(), fifth: 0, light: [9000, 2.4, 1.4, 1.9], heavy: [22000, 3.6, 1.75, 1.9], out: ENTER + 190, speed: 9, start: 90 }] : []),
  ];
  const digger = loader(rigFinishes(bake, "#d79a1c", true), bake, STONE[1]!.colour);
  scene.add(digger.group);
  const SPILL = 90;
  const spill = new THREE.InstancedMesh(strewn()[2]!, clad(bake.get("stone", 512), { color: STONE[1]!.colour, tiles: 1.2, fixed: false }), SPILL);
  spill.frustumCulled = false;
  scene.add(spill);
  let drive: Act<object> | undefined;
  if (!reduced) {
    const act = new Act<object>(1 / 60, 5);
    act.open("traffic", trips).then(() => (drive = act)).catch(() => {});
  }
  const PASSES = 3;
  const job = { pass: 0, time: 0, full: 0, leave: false };
  let plan = round(SPOTS[1][0], 34, LOAD - 2.35);
  let doing: Work = plan.at(0);
  let gone = stopAt - 46;
  let carried = 0;
  const work = (dt: number) => {
    const play = drive?.play(dt, { full0: job.full, go0: job.leave ? 1 : 0 });
    if (play) {
      [semi, passer].forEach((car, i) => {
        const [a, b] = [play.a[`truck${i}`], play.b[`truck${i}`]];
        if (!car || !a || !b) return;
        const n = i ? 3 : 5;
        // A truck that has just come back round is not carried across the yard to get there.
        const t = b[0]! < a[0]! - 5 ? 0 : play.t;
        const v = (k: number) => mix(a[k]!, b[k]!, t);
        car.group.position.set(ENTER - v(0), 0, i ? PASS : LOAD);
        car.pose(stance(v, n));
        if (!i) gone = v(0);
      });
    } else {
      gone = stopAt;
      semi.group.position.set(ENTER - stopAt, 0, LOAD);
      semi.pose({ gone, bounce: 0, pitch: 0, trailer: 0, hops: semiAxles.map(() => -0.02) });
      if (passer) {
        passer.group.position.set(62, 0, PASS);
        passer.pose({ gone: 0, bounce: 0, pitch: 0, trailer: 0, hops: dumpAxles.map(() => -0.02) });
      }
    }
    const waiting = Math.abs(gone - stopAt) < 0.05;
    if (job.leave && gone < stopAt - 5) Object.assign(job, { leave: false, full: 0, pass: 0 });
    // It goes to the truck only while one stands there, and to the pile only while there is one.
    const next = job.time + dt;
    const crossing = plan.at(next);
    const stay = (crossing.full > 0.9 && !crossing.pouring && crossing.lift > -0.4 && (!waiting || job.leave)) || (piles[1]!.r < 5 && next < 0.2);
    if (!stay && !reduced) job.time = next;
    doing = plan.at(job.time);
    job.full = Math.max(job.full, Math.min(1, (job.pass + doing.given) / PASSES));
    if (job.time >= plan.total) {
      job.time = 0;
      job.pass++;
      if (job.pass >= PASSES) job.leave = true;
      const at = SPOTS[1][0] + ((job.pass % PASSES) - 1) * 3.3;
      plan = round(at, SPOTS[1][1] + Math.sqrt(Math.max(4, piles[1]!.r ** 2 - (at - SPOTS[1][0]) ** 2)) + 1.5, LOAD - 2.35);
      doing = plan.at(0);
    }
    carried = mix(carried, job.full, Math.min(1, dt * 5));
    if (job.full < carried - 0.5) carried = 0;
    semi.load(carried * 0.86);
    passer?.load(0.8);
    digger.group.position.set(doing.x, 0, doing.z);
    digger.group.rotation.y = doing.turn;
    digger.pose(doing);
    const [out, high] = lip(doing.lift, doing.curl);
    for (let k = 0; k < SPILL; k++) {
      const { a, b, q } = luck[k]!;
      const t = doing.pouring - (k / SPILL) * 1.15;
      const y = high - 0.5 * t - 4.905 * t * t;
      const seen = doing.pouring > 0 && t > 0 && y > 1.9;
      pos.set(doing.x + (a - 0.5) * 2.7, y, doing.z + out + t * 0.8 + (b - 0.5) * 0.4);
      spill.setMatrixAt(k, mat.compose(pos, q, siz.setScalar(seen ? 0.12 + b * 0.14 : 0)));
    }
    spill.instanceMatrix.needsUpdate = true;
  };

  await breathe();
  /* ---------- Dust: where stone falls, drifting with the wind ---------- */
  const dust = Array.from({ length: small ? 10 : 22 }, (_, k) => ({ s: bulb(0, 0, 0, 5, "#e2b98c", 0, THREE.NormalBlending), pile: k % 4, phase: lots(), off: lots() - 0.5 }));
  const drift = (time: number) => {
    for (const d of dust) {
      const p = piles[d.pile]!;
      const f = (time * 0.07 + d.phase) % 1;
      d.s.position.set(p.x + d.off * 3 + f * 11, p.pile.top + 0.4 + f * 3.2, p.z + d.off * 5);
      d.s.scale.setScalar(2.5 + f * 12);
      d.s.material.opacity = Math.sin(f * Math.PI) * 0.075 * Math.min(1, p.rate * 2);
    }
  };

  await breathe();
  /* ---------- Camera ---------- */
  let [w, h] = [0, 0];
  let dist = 240;
  let lean = 0;
  let lift = 0;
  let [px, py] = [0, 0];
  let clock = 3;
  const wide = () => w >= 1000;
  const resize = () => {
    const stage = canvas.parentElement!;
    [w, h] = [stage.clientWidth, stage.clientHeight];
    if (!w || !h) return;
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, w * h > 1_400_000 ? 1.5 : 2));
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    // The yard is about 120 m across. On a wide screen it fills the room beside the copy; on a phone, all of it.
    const words = document.createRange();
    words.selectNodeContents(root.querySelector("h1")!);
    const room = wide() ? clamp((w - words.getBoundingClientRect().right) / w, 0.46, 0.62) : 1;
    const across = wide() ? 108 / room : 106;
    dist = Math.max(across / (2 * Math.tan((camera.fov * Math.PI) / 360) * camera.aspect), 128);
    if (wide()) camera.setViewOffset(w, h, -w * (0.5 - room / 2), h * 0.012, w, h);
    else camera.clearViewOffset();
    camera.updateProjectionMatrix();
    frame.poke();
  };
  const aim = new THREE.Vector3();
  const look = (dt: number) => {
    lean = mix(lean, px, Math.min(1, dt * 2.2));
    lift = mix(lift, py, Math.min(1, dt * 2.2));
    const swing = (reduced ? 0 : Math.sin(clock * 0.07) * 0.05) + lean * 0.07;
    const tilt = 0.165 + lift * 0.018;
    camera.position.set(Math.sin(swing) * dist * Math.cos(tilt), Math.sin(tilt) * dist, Math.cos(swing) * dist * Math.cos(tilt));
    camera.lookAt(aim.set(0, wide() ? 8 : 10, 0));
  };
  const spot = new THREE.Vector3();
  const pins = () => {
    piles.forEach((p, i) => {
      spot.set(p.x, p.head.y + 2.6, p.z).project(camera);
      place(i, (spot.x * 0.5 + 0.5) * w, (-spot.y * 0.5 + 0.5) * h, h * (i === 1 || i === 2 ? 0.035 : 0.055));
    });
  };

  let first = true;
  let count = 0;
  const ready = warm(renderer, scene, camera, () => frame.poke());
  const frame = loop(root, (dt) => {
    if (!w || !ready()) return;
    if (!reduced) clock += dt;
    for (const p of piles) {
      const k = reduced ? 1 : 1 - Math.exp(-dt * 4.5);
      p.r = mix(p.r, p.goal, k);
      p.cap = mix(p.cap, p.capGoal, k);
      seat(p);
      p.arm.run(clock * HASTE * (p.rate ? 1 : 0));
    }
    works.pose(turning(clock));
    feed.pose(clock * 2);
    pour(clock);
    drift(clock);
    work(Math.min(dt, 0.1));
    trees.sway(0.3, 0.1, clock);
    look(dt);
    renderer.shadowMap.needsUpdate = first || count++ % (small ? 3 : 2) === 0;
    renderer.render(scene, camera);
    pins();
    if (first) {
      first = false;
      onFirst();
    }
  });
  new ResizeObserver(resize).observe(canvas.parentElement!);
  if (!reduced && matchMedia("(hover: hover)").matches) {
    root.addEventListener("pointermove", (e) => {
      px = (e.clientX / innerWidth) * 2 - 1;
      py = (e.clientY / innerHeight) * 2 - 1;
    });
  }
  canvas.addEventListener("webglcontextlost", (e) => {
    e.preventDefault();
    root.classList.remove("lit");
  });
  canvas.addEventListener("webglcontextrestored", () => {
    root.classList.add("lit");
    frame.poke();
  });

  return {
    set(made, caps) {
      const top = Math.max(...made, 1);
      piles.forEach((p, i) => {
        p.goal = radius(made[i]!);
        p.capGoal = radius(caps[i]!) * 1.05;
        p.over = Math.max(0, made[i]! - caps[i]!);
        p.rate = made[i]! < 1 ? 0 : 0.2 + 0.8 * (made[i]! / top);
        if (first) {
          p.r = p.goal;
          p.cap = p.capGoal;
        }
      });
      if (first) plan = round(SPOTS[1][0] - 3.3, SPOTS[1][1] + Math.sqrt(Math.max(4, piles[1]!.goal ** 2 - 10.9)) + 1.5, LOAD - 2.35);
      frame.poke();
    },
  };
}
