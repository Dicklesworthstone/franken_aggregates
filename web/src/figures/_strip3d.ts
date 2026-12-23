/**
 * Rock to road in one long view, in metres: the face with a drill on it, a loader, the crushing plant,
 * four stackers and their piles, a truck scale, the road, and a bridge going up. Seen from far off
 * through a long lens, so that everything keeps its true size against everything else.
 *
 * frankensim drives the trucks.
 */
import * as THREE from "three";
import type { Trip } from "../client/motion-worker";
import { sunlit } from "./_camera";
import { face, field, floor, heap, scatter, strewn } from "./_ground";
import { loader, round } from "./_loader";
import { Bakery, clad, daylight } from "./_matter";
import { Act } from "./_motion";
import { bar, beam, involute, Kit, slab } from "./_parts";
import { AWAY, PRODUCTS, type Belt, type P3 } from "./_plan";
import { conveyor, DRIVE, finishes, plant, turning, type Finish } from "./_plant";
import { raise, rigFinishes } from "./_rig";
import { axles, engine, stance, under } from "./_tractor";
import { crane, drill, truckScale } from "./_site";
import { HASTE, stacker } from "./_stacker";
import { studio } from "./_studio";
import { forest, type Planted } from "./_trees";
import { breathe, clamp, mix, reduced, rng, smooth } from "./lib";

/** What the picture spans from left to right, and the middle of the truck scale. */
export const SPAN = [-5, 171] as const;
const SCALE = 128;
/** The plant's own origin and size, the lane that crosses the scale, and the lane that comes back. */
const [PX, PZ, BIG, OUT, HOME] = [40, -14, 1.6, 13, 19] as const;
const STONE = [
  { colour: "#c9c3b6", grain: 0.17, stones: 1300, sand: false, r: 7.4 },
  { colour: "#a9927c", grain: 0.12, stones: 1300, sand: false, r: 6.6 },
  { colour: "#cdb489", grain: 0.03, stones: 0, sand: true, r: 7.2 },
  { colour: "#9a9a96", grain: 0.08, stones: 900, sand: false, r: 6.4 },
] as const;
const FEET = [[70, -10], [69, -6.5], [68, -3], [66, 1]] as const;
const PILES = [[81, -23], [90.5, -14.5], [101, -6], [111.5, 3]] as const;
const local = (x: number, y: number, z: number): P3 => [(x - PX) / BIG, y / BIG, (z - PZ) / BIG];
const FAN: Belt[] = PRODUCTS.map(({ from }, i) => ({ ...AWAY, name: `fan${i}`, from, to: local(FEET[i]![0], 3, FEET[i]![1]) }));

export async function strip(root: HTMLElement, canvas: HTMLCanvasElement): Promise<void> {
  const small = innerWidth < 760;
  let clock = 4;
  const s = studio(root, canvas, 10, (dt) => {
    const step = Math.min(dt, 0.1);
    if (!reduced) clock += step;
    pose(step);
  }, () => {});
  const { scene, camera, renderer } = s;
  camera.near = 60;
  camera.far = 2600;
  renderer.toneMappingExposure = 0.6;
  const bake = new Bakery(renderer, small ? 512 : 1024);
  const day = daylight(renderer, scene, { azimuth: 232, elevation: 24, haze: 3, cloud: 0.75 });
  sunlit(day.sun, day.toSun, [84, 8, -8], 204, 84, 4096);
  day.sun.shadow.normalBias = 0.09;
  day.sun.shadow.camera.far = 620;
  scene.fog = new THREE.FogExp2(day.horizon(0, -1).multiplyScalar(0.75), 0.0009);
  const lots = rng(15);

  await breathe();
  /* ---------- Ground, face and woods ---------- */
  const flat = await floor(bake, 420, 250, { tint: "#e8dfcd", grid: small ? 110 : 220 });
  flat.position.set(84, 0, -20);
  scene.add(flat);
  const step = small ? 0.5 : 0.45;
  scene.add(await face(bake, { path: [[-80, -28], [-30, -26], [4, -26], [22, -31], [36, -48], [42, -96]], foot: 0, high: 12, seed: 4, shelf: 17, step }));
  scene.add(await face(bake, { path: [[-86, -44], [-30, -42], [-2, -43], [14, -51], [24, -68], [28, -110]], foot: 11.6, high: 11.5, seed: 9, shelf: 60, soil: true, step }));
  scene.add(scatter(bake, small ? 200 : 700, 5, (r) => ({ x: -30 + r() * 52, y: 0, z: -24 + r() ** 2.4 * 9, size: 0.25 + r() ** 4 * 1.7 })));
  await breathe();
  const land = field(27);
  const hills = new THREE.PlaneGeometry(1500, 700, 130, 46).rotateX(-Math.PI / 2);
  const at = hills.getAttribute("position") as THREE.BufferAttribute;
  for (let i = 0; i < at.count; i++) {
    const [x, z] = [at.getX(i), at.getZ(i)];
    const t = clamp((330 - z) / 560, 0, 1);
    at.setXYZ(i, x + 84, -0.5 + smooth(t * 5) * 3 + t * (5 + 27 * land.fbm(x * 0.0034 + 5, z * 0.0034, 4)) + 5 * land.fbm(x * 0.03, z * 0.03, 3) * t, z - 412);
  }
  hills.computeVertexNormals();
  scene.add(new THREE.Mesh(hills, clad(bake.get("turf", 512), { color: "#87956a", tiles: 0.05 })));
  await breathe();
  const planted: Planted[] = [];
  for (let i = 0; i < 3000 && planted.length < (small ? 110 : 300); i++) {
    const onTop = i % 4 === 0;
    const x = onTop ? -44 + lots() * 72 : 36 + lots() * 180;
    const deep = lots() ** 1.6 * 46;
    const z = onTop ? -48 - Math.max(0, x + 4) * 0.8 - deep : -70 - deep;
    const edge = deep < 7;
    if (planted.some((t) => Math.hypot(t.x - x, t.z - z) < (edge ? 2.6 : 4.6))) continue;
    planted.push({ species: !edge && lots() < 0.55 ? "pine" : "oak", x, y: onTop ? 22.6 : 0.2, z, size: edge ? 0.17 + lots() * 0.24 : 0.58 + lots() * 0.42 });
  }
  const trees = await forest(renderer, bake, planted, true, small ? 2 : 3);
  scene.add(trees.group);

  await breathe();
  /* ---------- Drill, loader, plant ---------- */
  const steel = finishes(bake, true);
  steel.body = clad(bake.get("paint", 512), { color: "#d8cfb4", tiles: 0.7, dust: 0.45, clearcoat: 0.2, clearcoatRoughness: 0.5 });
  const orange = { ...steel, body: clad(bake.get("paint", 512), { color: "#d9791c", tiles: 0.8, dust: 0.4, clearcoat: 0.3, clearcoatRoughness: 0.4 }) };
  const boring = drill(orange);
  boring.group.position.set(3, 12, -30.5);
  boring.group.rotation.y = 0.25;
  scene.add(boring.group);
  for (let i = 0; i < 5; i++) {
    const cone = new THREE.Mesh(new THREE.ConeGeometry(0.7, 0.45, 24).translate(0, 0.2, 0), clad(bake.get("gravel", 512), { color: "#c9bfae", tiles: 1.4 }));
    cone.position.set(-1 - i * 4.2, 12, -29.8 - (i % 2) * 2.4);
    cone.castShadow = true;
    scene.add(cone);
  }
  await breathe();
  const works = await plant(steel, { timing: involute(24, 0.01), pinion: involute(DRIVE.pinion, DRIVE.module), wheel: involute(DRIVE.wheel, DRIVE.module) }, FAN);
  works.group.position.set(PX, 0, PZ);
  works.group.scale.setScalar(BIG);
  scene.add(works.group);
  // A belt from where the loader tips to the plant's hopper.
  const feed = await conveyor(steel, { ...AWAY, flat: 0.26, wing: 0.4, pulley: 0.32, speed: 2, name: "feed", from: [2, 1.5, 11], to: [PX - 5.1 * BIG, 14.5, PZ] });
  scene.add(feed.group);
  const kit = new Kit<Finish>();
  for (let x = 9; x < feed.long - 3; x += 10.4) {
    const [p, a] = [feed.at(x, -0.98), feed.across];
    const wide = 0.85 * (1 + p.y * 0.16);
    for (const k of [-1, 1]) kit.add("galv", beam([p.x + k * a.x * wide, 0, p.z + k * a.z * wide], [p.x + k * a.x * 0.85, p.y, p.z + k * a.z * 0.85], 0.18)), kit.add("concrete", slab(0.8, 0.4, 0.8, p.x + k * a.x * wide, 0.1, p.z + k * a.z * wide, 0.03));
    for (let y = 1.6; y < p.y; y += 2.2) {
      const [u, v] = [mix(wide, 0.85, (y - 1.6) / p.y), mix(wide, 0.85, Math.min(1, (y + 0.6) / p.y))];
      kit.add("galv", beam([p.x - a.x * u, Math.max(0, y - 1.3), p.z - a.z * u], [p.x + a.x * v, Math.min(p.y, y + 0.8), p.z + a.z * v], 0.09, "L"));
    }
  }
  // The hopper it tips into, on four legs, with a grizzly over it.
  for (const k of [-1, 1]) {
    kit.add("body", slab(3.4, 1.5, 0.08, 0, 0, 0).rotateX(k * 0.62).translate(2.4, 2.35, 10.8 + k * 1.15), slab(0.08, 1.5, 3, 0, 0, 0).rotateZ(-k * 0.5).translate(2.4 + k * 1.7, 2.35, 10.8));
    for (const x of [0.8, 4]) kit.add("body", beam([x, 0, 10.8 + k * 1.6], [x, 2.7, 10.8 + k * 1.6], 0.2));
  }
  for (let i = -5; i <= 5; i++) kit.add("worn", slab(0.06, 0.12, 3.2, 2.4 + i * 0.3, 3, 10.8, 0.004));

  await breathe();
  /* ---------- Stackers and piles ---------- */
  const stand = async (i: number) => {
    await breathe();
    const over = PILES[i]!;
    const { colour, grain, stones, sand, r } = STONE[i]!;
    const pile = heap(bake, { grain, stones: small ? stones >> 1 : stones, colour, seed: i * 5 + 2, sand });
    pile.group.position.set(over[0], 0, over[1]);
    pile.size(r);
    const arm = await stacker(steel, `strip${i}`, [FEET[i]![0], 1.5, FEET[i]![1]], over);
    arm.raise(Math.max(7.6, pile.top + 1.6));
    scene.add(pile.group, arm.group);
    return { pile, arm };
  };
  const stands: Awaited<ReturnType<typeof stand>>[] = [];
  for (let i = 0; i < PILES.length; i++) stands.push(await stand(i));
  const EACH = small ? 60 : 150;
  const riding = strewn().slice(0, 4).map((shape, k) => {
    const mesh = new THREE.InstancedMesh(shape, clad(bake.get("stone", 512), { color: "#ffffff", tiles: 1.2, fixed: false }), EACH);
    const c = new THREE.Color();
    for (let i = 0; i < EACH; i++) mesh.setColorAt(i, c.set(STONE[(i * 4 + k) % 4]!.colour).multiplyScalar(0.8 + lots() * 0.4));
    mesh.frustumCulled = false;
    mesh.castShadow = true;
    scene.add(mesh);
    return mesh;
  });
  const luck = Array.from({ length: EACH * 4 }, () => ({ a: lots(), b: lots(), c: lots(), q: new THREE.Quaternion(lots() - 0.5, lots() - 0.5, lots() - 0.5, lots() - 0.5).normalize() }));
  const [pos, siz, mat] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Matrix4()];
  function ride(time: number) {
    for (let n = 0; n < EACH * 4; n++) {
      const [slot, k] = [n >> 2, n & 3];
      const i = (slot * 4 + k) % 4;
      const { arm, pile } = stands[i]!;
      const { a, b, c, q } = luck[n]!;
      const gone = (time * HASTE + ((slot + a * 0.9) / EACH) * (arm.long + 2.6)) % (arm.long + 2.6);
      arm.on(gone, 0.1 + a * 0.08, (b - 0.5) * 0.46, pos);
      // Past the head it leaves at the belt's speed and falls freely.
      if (gone > arm.long) pos.y -= 4.905 * ((gone - arm.long) / HASTE) ** 2;
      const seen = c < 0.9 && pos.y > pile.top - 0.2;
      riding[k]!.setMatrixAt(slot, mat.compose(pos, q, siz.setScalar(seen ? (0.16 + 0.16 * b) * (STONE[i]!.sand ? 0.55 : 1) : 0)));
    }
    for (const mesh of riding) mesh.instanceMatrix.needsUpdate = true;
  }

  await breathe();
  /* ---------- Scale and road ---------- */
  const weigh = truckScale(steel);
  weigh.position.set(SCALE, -0.4, OUT);
  scene.add(weigh);
  const tar = clad(bake.get("asphalt"), { color: "#b9b4aa", tiles: 0.3, dust: 0.25 });
  const road = new THREE.Mesh(new THREE.BoxGeometry(210, 0.1, 10.4).translate(245, 0, (OUT + HOME) / 2), tar);
  road.receiveShadow = true;
  scene.add(road);
  const [white, yellow] = ["#e9e6dc", "#e0ab2c"].map((c) => new THREE.MeshStandardMaterial({ color: c, roughness: 0.8 }));
  const paint = (m: THREE.Material | undefined, z: number) => {
    const mesh = new THREE.Mesh(new THREE.BoxGeometry(210, 0.012, 0.13).translate(245, 0.056, z), m);
    mesh.receiveShadow = true;
    scene.add(mesh);
  };
  for (const z of [OUT - 2, HOME + 2]) paint(white, z);
  for (const z of [(OUT + HOME) / 2 - 0.14, (OUT + HOME) / 2 + 0.14]) paint(yellow, z);
  // A guide sign on two posts, green as they are.
  const board = document.createElement("canvas");
  [board.width, board.height] = [512, 192];
  const ink = board.getContext("2d")!;
  ink.fillStyle = "#0a5c3a";
  ink.fillRect(0, 0, 512, 192);
  ink.strokeStyle = ink.fillStyle = "#fbfbf4";
  ink.lineWidth = 9;
  ink.beginPath();
  ink.roundRect(12, 12, 488, 168, 20);
  ink.stroke();
  ink.font = "700 104px Inter, Helvetica, sans-serif";
  ink.textAlign = "center";
  ink.textBaseline = "middle";
  ink.fillText("Job  20", 256, 102);
  const map = new THREE.CanvasTexture(board);
  map.colorSpace = THREE.SRGBColorSpace;
  map.anisotropy = 8;
  const sign = new THREE.Mesh(new THREE.BoxGeometry(5.4, 2.02, 0.06), new THREE.MeshStandardMaterial({ map, roughness: 0.45 }));
  sign.position.set(155.5, 3.9, OUT - 5);
  sign.castShadow = true;
  scene.add(sign);
  for (const x of [153.8, 157.2]) kit.add("galv", beam([x, 0, OUT - 5.08], [x, 4.9, OUT - 5.08], 0.14));

  await breathe();
  /* ---------- The bridge going up ---------- */
  const [LOW, NEXT, FAR] = [151, 165, 183];
  for (const x of [LOW, NEXT, FAR]) {
    for (const z of [-15.4, -10.6]) kit.add("concrete", bar(0.6, 6.6, 0, 0, 0, 40).rotateX(Math.PI / 2).translate(x, 3.3, z), slab(3, 0.7, 3, x, 0.2, z, 0.04));
    kit.add("concrete", slab(1.5, 1.3, 8, x, 7.2, -13, 0.05));
    for (const z of [-15.8, -13.9, -12.1, -10.2]) kit.add("dark", slab(0.5, 0.1, 0.5, x, 7.9, z, 0.01));
  }
  // The first span has its girders, its cross frames and half of its forms and steel.
  for (const z of [-15.8, -13.9, -12.1, -10.2]) kit.add("worn", beam([LOW - 0.4, 8.7, z], [NEXT + 0.1, 8.7, z], 1.5, "I"));
  for (let x = LOW + 1; x < NEXT; x += 3) for (const z of [-15.8, -13.9, -12.1]) kit.add("steel", beam([x, 8.2, z], [x, 9.2, z + 1.8], 0.1, "L"), beam([x, 9.2, z], [x, 8.2, z + 1.8], 0.1, "L"));
  kit.add("yellow", slab(9, 0.08, 7.6, LOW + 4.1, 9.52, -13, 0.01));
  for (let x = LOW; x < LOW + 8.6; x += 0.3) kit.add("dark", bar(0.012, 7.4, x, 9.66, -13, 6));
  for (let z = -16.6; z < -9.4; z += 0.36) kit.add("dark", bar(0.012, 8.8, 0, 0, 0, 6).rotateY(Math.PI / 2).translate(LOW + 4.2, 9.69, z));
  for (const z of [-15.8, -13.9, -12.1, -10.2]) for (let y = 7.85; y < 9; y += 0.4) kit.add("dark", bar(0.014, 1.1, 0, 0, 0, 6).rotateX(Math.PI / 2).translate(FAR + 0.4, y, z));
  scene.add(kit.build(steel));
  await breathe();
  const lifter = await crane({ ...steel, body: orange.body }, 24.6, 31, 17.6, 12.4);
  lifter.group.position.set(147, 0, -24);
  lifter.group.rotation.y = -0.22;
  scene.add(lifter.group);

  await breathe();
  /* ---------- What drives ---------- */
  const digger = await loader(rigFinishes(bake, "#d79a1c", true), bake, "#a89f90");
  scene.add(digger.group);
  await breathe();
  const plan = round(2.4, -6.5, 7.2);
  const muck = heap(bake, { grain: 0.5, stones: small ? 200 : 520, colour: "#a89f90", seed: 91 });
  muck.size(6.4);
  muck.group.position.set(1, 0, -13.4);
  scene.add(muck.group);
  const [long, tri] = [[0, 3.35, 4.57, 14.33, 15.55], [0, 4.27, 5.59]];
  const semi = await raise(rigFinishes(bake, "#e9e4d8", true), bake, { kind: "semi", axles: long }, STONE[0].colour);
  const dump = await raise(rigFinishes(bake, "#a33a26", true), bake, { kind: "dump", axles: tri }, STONE[1].colour);
  semi.group.rotation.y = Math.PI;
  semi.load(0.86);
  dump.load(0);
  scene.add(semi.group, dump.group);
  // Both come from beyond one edge of the picture and leave by the other.
  const [FROM, BACK] = [-28, 204];
  const stop = SCALE + 7.8 - FROM;
  const trips: Trip[] = [
    { axles: axles(under("semi", long)), engine: engine(), fifth: semi.fifth, light: [5700, 0.95, 1.2, 1.5, 4050, 6, 1.45, 3.7], heavy: [5700, 0.95, 1.2, 1.5, 26700, 5.85, 1.95, 3.7], stop, out: 236, speed: 8, start: stop - 26 },
    { axles: axles(under("dump", tri)), engine: engine(), fifth: 0, light: [9000, 2.4, 1.4, 1.9], heavy: [22000, 3.6, 1.75, 1.9], out: 250, speed: 9, start: 60 },
  ];
  let drive: Act<object> | undefined;
  if (!reduced) {
    new Act<object>(1 / 60, 5).open("traffic", trips).then(
      (a) => (drive = a),
      () => {},
    );
  }
  let waited = 0;
  const cars = [
    { car: semi, n: 5, put: (gone: number) => semi.group.position.set(FROM + gone, 0.02, OUT) },
    { car: dump, n: 3, put: (gone: number) => dump.group.position.set(BACK - gone, 0.05, HOME) },
  ];
  function traffic(dt: number) {
    const play = drive?.play(dt, { full0: 1, full1: 0, go0: waited > 5 ? 1 : 0 });
    cars.forEach(({ car, n, put }, i) => {
      const [a, b] = [play?.a[`truck${i}`], play?.b[`truck${i}`]];
      if (!play || !a || !b) {
        put(i ? 60 : stop);
        return car.pose({ gone: 0, bounce: 0, pitch: 0, trailer: 0, hops: Array.from({ length: n }, () => -0.02) });
      }
      const t = b[0]! < a[0]! - 5 ? 0 : play.t;
      const v = (k: number) => mix(a[k]!, b[k]!, t);
      put(v(0));
      car.pose(stance(v, n));
      if (!i) waited = Math.abs(v(0) - stop) < 0.05 ? waited + dt : v(0) < stop - 1 ? 0 : waited;
    });
  }

  const middle = (SPAN[0] + SPAN[1]) / 2;
  function pose(dt: number) {
    works.pose(turning(clock));
    feed.pose(clock * 2);
    for (const { arm } of stands) arm.run(clock * HASTE);
    ride(clock);
    // A metre a minute, with a stop to add a rod.
    boring.pose(clamp(((clock * 0.09) % 8.4) - 0.4, 0, 7.4), clock * 7);
    lifter.step(reduced ? 0 : dt, clock);
    const job = plan.at(reduced ? 2 : clock % plan.total);
    digger.group.position.set(job.x, 0, job.z);
    digger.group.rotation.y = job.turn;
    digger.pose(job);
    traffic(dt);
    trees.sway(0.25, 0.1, clock);
    // Wide enough for all of it, with the ground low in the frame.
    const wide = SPAN[1] - SPAN[0];
    const lens = 2 * Math.tan((camera.fov * Math.PI) / 360);
    const dist = wide / (lens * camera.aspect);
    const tilt = 0.075 + s.lean.y * 0.01;
    const swing = s.lean.x * 0.03;
    const aim = (wide / camera.aspect) * 0.285;
    camera.position.set(middle + Math.sin(swing) * dist, aim + Math.sin(tilt) * dist, Math.cos(swing) * Math.cos(tilt) * dist);
    camera.lookAt(middle, aim, 0);
  }
  return s.open();
}
