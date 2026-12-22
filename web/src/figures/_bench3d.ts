/**
 * A bench of rock with eight loaded holes, and the nearest house at its true distance, in metres. The
 * bench is cut into the pieces it will break into. As each hole goes off, a ring of ground motion
 * leaves it at the speed surface waves have in sound rock, and its burden is thrown with a share of the
 * charge's energy. frankensim carries the pieces from there until they lie still.
 */
import * as THREE from "three";
import type { Blast } from "../client/motion-worker";
import { sunlit } from "./_camera";
import { face, field, floor, scatter } from "./_ground";
import { Bakery, clad, daylight } from "./_matter";
import { Act } from "./_motion";
import { bar, Kit, plate, slab } from "./_parts";
import { block, rubble, shift, skin, sorted, trim, type P3 } from "./_stone";
import { fbm, glowTexture, studio, tag } from "./_studio";
import { forest, type Planted } from "./_trees";
import { breathe, clamp, mix, reduced, rng, smooth } from "./lib";

export interface Bench {
  /** Pounds in each hole, feet to the house, and whether the plan is over the limit. */
  set(charge: number, distance: number, over: boolean): void;
  /** The shot clock in milliseconds, when each hole really fired this time round, and which round it is. */
  at(ms: number, fired: number[], round: number): void;
}
const FT = 0.3048;
const HIGH = 8;
/** Holes 1, 3, 5, 7 stand in the front row and 2, 4, 6, 8 behind them: 3 m of burden, 4.6 m apart. */
const HOLES = Array.from({ length: 8 }, (_, i) => [-15 + Math.floor(i / 2) * 4.6 + (i % 2) * 2.3, i % 2 ? -6.1 : -3] as [number, number]);
const [LEFT, RIGHT, BACK, BETWEEN] = [-17.3, 3.4, -6.7, -3.1];
/** Speed of a surface wave in sound limestone, m/s, and where the clock starts, ms. */
const [WAVE, FROM] = [1800, -9];

/** A frame house: lap siding, a gabled roof, a chimney and a porch. About 12 m by 8 m. */
type Finish = "wall" | "trim" | "roof" | "brick" | "pane" | "stone";
function house(bake: Bakery) {
  const f: Record<Finish, THREE.Material> = {
    wall: clad(bake.get("paint", 512), { color: "#e9e4d6", tiles: 0.5 }),
    trim: clad(bake.get("paint", 512), { color: "#f6f3ea", tiles: 0.8 }),
    roof: clad(bake.get("asphalt", 512), { color: "#8d7a6d", tiles: 0.7 }),
    brick: clad(bake.get("concrete", 512), { color: "#a65f47", tiles: 1.2 }),
    pane: new THREE.MeshStandardMaterial({ color: "#1d2326", roughness: 0.08, metalness: 0.2, emissive: "#ffc36b", emissiveIntensity: 0.9 }),
    stone: clad(bake.get("concrete", 512), { color: "#b5ada0", tiles: 0.8 }),
  };
  const kit = new Kit<Finish>();
  const [w, d, h] = [12, 8, 3.1];
  kit.add("stone", slab(w + 0.1, 0.7, d + 0.1, 0, 0.1, 0));
  // Siding, one board over the next, and corner boards.
  for (let i = 0; i < 16; i++) kit.add("wall", slab(w, 0.2, d, 0, 0.55 + i * 0.18, 0, 0.004).rotateX(0));
  for (const x of [-w / 2, w / 2]) for (const z of [-d / 2, d / 2]) kit.add("trim", slab(0.16, h, 0.16, x, 0.45 + h / 2, z));
  const peak = h + 0.45 + 2.9;
  const gable: [number, number][] = [[-d / 2, h + 0.4], [d / 2, h + 0.4], [0, peak]];
  for (const x of [-w / 2 + 0.03, w / 2 - 0.03]) kit.add("wall", plate(gable, 0.1, 0).rotateY(Math.PI / 2).translate(x, 0, 0));
  const slope = Math.atan2(2.9, d / 2);
  for (const s of [-1, 1]) kit.add("roof", slab(w + 1, 0.14, d / 2 / Math.cos(slope) + 0.7, 0, 0, 0).rotateX(s * slope).translate(0, (h + 0.4 + peak) / 2 + 0.02, (s * (d / 2 + 0.3)) / 2));
  kit.add("brick", slab(0.95, 3.4, 0.75, 3.4, peak - 0.4, -0.7), slab(1.1, 0.16, 0.9, 3.4, peak + 1.3, -0.7));
  for (const [x, y] of [[-4.2, 2], [-2, 2], [2.4, 2], [4.5, 2]] as const) {
    kit.add("trim", slab(1.25, 1.6, 0.1, x, y, d / 2 + 0.02));
    kit.add("pane", slab(0.46, 0.62, 0.04, x - 0.26, y + 0.36, d / 2 + 0.075), slab(0.46, 0.62, 0.04, x + 0.26, y + 0.36, d / 2 + 0.075), slab(0.46, 0.62, 0.04, x - 0.26, y - 0.34, d / 2 + 0.075), slab(0.46, 0.62, 0.04, x + 0.26, y - 0.34, d / 2 + 0.075));
  }
  for (const z of [-1.8, 1.8]) kit.add("trim", slab(0.1, 1.6, 1.2, -w / 2 - 0.02, 2, z)), kit.add("pane", slab(0.04, 1.3, 0.95, -w / 2 - 0.08, 2, z));
  kit.add("trim", slab(1.15, 2.3, 0.1, 0.2, 1.6, d / 2 + 0.02));
  kit.add("brick", slab(0.92, 2.1, 0.06, 0.2, 1.52, d / 2 + 0.08));
  // Porch: a floor, four posts, a shed roof and steps.
  kit.add("trim", slab(6.4, 0.16, 2.2, 0.2, 0.44, d / 2 + 1.1), slab(6.7, 0.12, 2.6, 0, 0, 0).rotateX(0.24).translate(0.2, 3.15, d / 2 + 1.15));
  for (const x of [-2.9, -0.9, 1.3, 3.3]) kit.add("trim", bar(0.08, 2.4, 0, 0, 0, 14).rotateX(Math.PI / 2).translate(x, 1.7, d / 2 + 2.05));
  for (let i = 0; i < 3; i++) kit.add("stone", slab(1.5, 0.16, 0.34, 0.2, 0.32 - i * 0.16, d / 2 + 2.4 + i * 0.32));
  return kit.build(f);
}

const land = field(41);
/** The ground above the bench: a field that swells gently toward the house. */
const height = (x: number, z: number) => HIGH - 0.12 + smooth((-z - 14) / 60) * ((land.fbm(x * 0.012, z * 0.012, 3) - 0.42) * 9 + (land.fbm(x * 0.07, z * 0.07, 3) - 0.5) * 1.1);

export async function bench(root: HTMLElement, canvas: HTMLCanvasElement): Promise<Bench> {
  const small = innerWidth < 760;
  let clock = FROM;
  let round = -1;
  let fired: number[] = HOLES.map(() => 1e9);
  const goal = { charge: 60, far: 152, over: 0 };
  const now = { ...goal };
  let wide = 2.4;
  let time = 0;
  /** 1 once the camera has drawn back to take in the fallen rock. */
  let drawn = 0;
  const s = studio(root, canvas, 27, (dt) => {
    time += dt;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
    for (const key of ["charge", "far", "over"] as const) now[key] = mix(now[key], goal[key], k);
    drawn = mix(drawn, clock > 170 ? 1 : 0, reduced ? 1 : 1 - Math.exp(-dt * 1.7));
    pose();
  }, (w, h) => (wide = w / h));
  s.hold = true;
  const { scene, camera, renderer } = s;
  camera.far = 1600;
  renderer.toneMappingExposure = 0.56;
  const bake = new Bakery(renderer, small ? 512 : 1024);
  const day = daylight(renderer, scene, { azimuth: 236, elevation: 20, haze: 3, cloud: 0.6 });
  sunlit(day.sun, day.toSun, [-4, 6, -24], small ? 90 : 176, small ? 60 : 108, small ? 2048 : 4096);
  scene.fog = new THREE.FogExp2(day.horizon(0, -1).multiplyScalar(0.75), 0.0016);

  await breathe();
  /* ---------- Ground ---------- */
  scene.add(floor(bake, 260, 120, { tint: "#ddd3c0", grid: small ? 70 : 130 }).translateZ(58));
  const cut: [number, number][] = [[-95, -9], [-55, 2], [-30, 0.4], [LEFT - 0.6, 0], [LEFT - 0.5, BACK - 0.4], [RIGHT + 0.5, BACK - 0.4], [RIGHT + 0.6, 0], [22, 0.6], [52, 2.4], [98, -10]];
  scene.add(face(bake, { path: cut, foot: 0, high: HIGH, seed: 6, shelf: 13, step: small ? 0.5 : 0.3 }));
  const g = new THREE.PlaneGeometry(760, 520, small ? 100 : 190, small ? 80 : 150).rotateX(-Math.PI / 2).translate(60, 0, -268.5);
  const p = g.getAttribute("position") as THREE.BufferAttribute;
  const tint = new Float32Array(p.count * 3);
  const [grass, straw, dirt, c] = ["#aab573", "#d3c389", "#b3a287", "#000"].map((v) => new THREE.Color(v)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  for (let i = 0; i < p.count; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    p.setY(i, height(x, z));
    c.copy(grass).lerp(straw, smooth(land.fbm(x * 0.03 + 20, z * 0.03, 3) * 2.6 - 0.8)).lerp(dirt, smooth((z + 24 + (land.fbm(x * 0.09, z * 0.09, 3) - 0.5) * 16) / 7)).toArray(tint, i * 3);
  }
  g.setAttribute("color", new THREE.BufferAttribute(tint, 3));
  g.computeVertexNormals();
  const field3 = new THREE.Mesh(g, clad(bake.get("turf"), { tiles: 0.2, vertexColors: true }));
  field3.receiveShadow = true;
  scene.add(field3);
  // The drill pad: crushed stone over the whole pattern, and level behind it.
  const pad = floor(bake, RIGHT - LEFT + 34, 18, { tint: "#cfc4b0", grid: 60, seed: 12 });
  pad.position.set((LEFT + RIGHT) / 2, HIGH + 0.1, BACK - 8.7);
  scene.add(pad);
  // And along the crest on either side of the shot.
  for (const [from, to] of [[-92, LEFT - 0.9], [RIGHT + 0.9, 96]] as const) {
    const side = floor(bake, to - from, 12, { tint: "#cfc4b0", grid: 60, seed: 12 });
    side.position.set((from + to) / 2, HIGH + 0.12, -8.2);
    scene.add(side);
  }
  scene.add(scatter(bake, small ? 260 : 900, 8, (r) => ({ x: -34 + r() * 56, y: HIGH + 0.04, z: -7.4 - r() * 9, size: 0.05 + r() ** 4 * 0.34 }), "#a89f90"));
  scene.add(scatter(bake, small ? 160 : 520, 15, (r) => ({ x: -44 + r() * 80, y: 0, z: 1.4 + r() ** 2 * 6, size: 0.12 + r() ** 5 * 0.9 }), "#a89f90"));

  // The rings run over the same ground, drawn on top of it.
  const shots = HOLES.map(([x, z]) => new THREE.Vector4(x, z, -1, 1));
  const hot = { value: 0 };
  const rings = new THREE.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    polygonOffset: true,
    polygonOffsetFactor: -4,
    uniforms: { shots: { value: shots }, hot },
    vertexShader: "varying vec3 at; void main(){ at=(modelMatrix*vec4(position,1.)).xyz; gl_Position=projectionMatrix*viewMatrix*vec4(at,1.); }",
    fragmentShader: `varying vec3 at; uniform vec4 shots[8]; uniform float hot;
      void main(){
        float wave=0.;
        for(int i=0;i<8;i++){ if(shots[i].z<0.) continue;
          float d=length(at.xz-shots[i].xy); float r=(d-shots[i].z*${(WAVE / 1000).toFixed(2)})/(1.1+d*.011);
          wave+=shots[i].w*exp(-r*r)*(1.-.62*smoothstep(0.,300.,d))*smoothstep(1.,6.,d); }
        vec3 c=mix(vec3(1.,.42,.10),vec3(1.,.16,.07),hot*smoothstep(.8,1.6,wave));
        gl_FragColor=vec4(c*wave*.95,1.);
      }`,
  });
  scene.add(new THREE.Mesh(g, rings));
  const near = new THREE.Mesh(new THREE.PlaneGeometry(120, 13, 1, 1).rotateX(-Math.PI / 2).translate(0, HIGH + 0.3, -7), rings);
  scene.add(near);

  await breathe();
  /* ---------- The rock, in the pieces it will break into ---------- */
  const lots = rng(63);
  const solids = (() => {
    const [w, d] = [RIGHT - LEFT, -BACK];
    const whole = shift(block(w, HIGH, d), [(LEFT + RIGHT) / 2, HIGH / 2, BACK / 2]);
    // Rock beside a hole is crushed finer than rock between holes.
    const beside = (at: P3) => 1 + 3.2 * HOLES.reduce((most, [x, z]) => Math.max(most, Math.exp(-(((at[0] - x) ** 2 + (at[2] - z) ** 2) / 1.6))), 0) * (at[1] < HIGH * 0.72 ? 1 : 0.2);
    return rubble(whole, small ? 330 : 720, 5, beside).map((piece) => {
      // The old face is not a plane: each piece on it broke back to a plane of its own.
      const front = Math.max(...piece.flat().map((q) => q[2]));
      if (front < -0.02) return piece;
      const n: P3 = [(lots() - 0.5) * 0.7, (lots() - 0.42) * 0.6, 1];
      const reach = Math.max(...piece.flat().map((q) => q[0] * n[0] + q[1] * n[1] + q[2] * n[2]));
      return trim(piece, n, reach - 0.06 - lots() ** 2 * 0.7);
    });
  })();
  const rock = sorted(solids);
  const hole = rock.at.map(([x, , z]) => {
    const row = z > BETWEEN ? 0 : 1;
    return HOLES.reduce((best, [hx], i) => (i % 2 === row && Math.abs(hx - x) < Math.abs(HOLES[best]![0] - x) ? i : best), row);
  });
  const skins = rock.family.solids.map(skin);
  const pieces = new THREE.BatchedMesh(skins.length, skins.reduce((n, k) => n + k.getAttribute("position").count, 0), 0, clad(bake.get("stone"), { tiles: 0.42, fixed: false, dust: 0.5, dustColour: "#a99a83" }));
  pieces.castShadow = pieces.receiveShadow = true;
  pieces.sortObjects = pieces.perObjectFrustumCulled = pieces.frustumCulled = false;
  const tones = ["#8f8a80", "#a49b8c", "#77736c", "#938778"].map((v) => new THREE.Color(v));
  const rust = new THREE.Color("#8a6242");
  const [pos, quat, one, m4] = [new THREE.Vector3(), new THREE.Quaternion(), new THREE.Vector3(), new THREE.Matrix4()];
  const [pos2, quat2] = [new THREE.Vector3(), new THREE.Quaternion()];
  const home = (i: number) => pieces.setMatrixAt(i, m4.makeScale(rock.size[i]!, rock.size[i]!, rock.size[i]!).setPosition(...rock.at[i]!));
  skins.forEach((k, i) => {
    pieces.addInstance(pieces.addGeometry(k));
    // Water has stained the joints that reach the face.
    const stained = rock.at[i]![2] > -1.1 && lots() < 0.4 ? 0.2 + lots() * 0.45 : 0;
    pieces.setColorAt(i, c.copy(tones[Math.floor(lots() * 4)]!).lerp(rust, stained).multiplyScalar(0.74 + lots() * 0.46));
    home(i);
    k.dispose();
  });
  scene.add(pieces);

  await breathe();
  /* ---------- Holes ---------- */
  const glow = glowTexture();
  const through = { transparent: true, depthTest: false, depthWrite: false, toneMapped: false, fog: false } as const;
  const bore = new THREE.CylinderGeometry(0.09, 0.09, 1, 16).translate(0, -0.5, 0);
  const cuttings = new THREE.ConeGeometry(0.62, 0.36, 26).translate(0, 0.14, 0);
  const holes = HOLES.map(([x, z], i) => {
    const pipe = new THREE.Mesh(bore, new THREE.MeshBasicMaterial({ color: "#0c0a08", opacity: 0.5, ...through }));
    pipe.scale.y = HIGH - 0.4;
    const charge = new THREE.Mesh(bore, new THREE.MeshBasicMaterial({ color: "#ff8a3d", opacity: 0.95, ...through }));
    const collar = new THREE.Mesh(cuttings, clad(bake.get("gravel", 512), { color: "#c9bfae", tiles: 1.4 }));
    collar.castShadow = collar.receiveShadow = true;
    const flash = new THREE.Sprite(new THREE.SpriteMaterial({ map: glow, color: "#ffb45e", blending: THREE.AdditiveBlending, opacity: 0, ...through }));
    const name = tag(0.92);
    name.set(String(i + 1));
    [pipe.renderOrder, charge.renderOrder, flash.renderOrder] = [5, 6, 7];
    pipe.position.set(x, HIGH, z);
    collar.position.set(x, HIGH, z);
    name.sprite.position.set(x, HIGH + 1.35, z);
    scene.add(pipe, charge, collar, flash, name.sprite);
    return { x, z, pipe, charge, collar, flash, name };
  });

  await breathe();
  /* ---------- Dust and gas ---------- */
  const smoke = (() => {
    const canvas2 = document.createElement("canvas");
    canvas2.width = canvas2.height = 128;
    const ctx = canvas2.getContext("2d")!;
    const image = ctx.createImageData(128, 128);
    for (let y = 0; y < 128; y++) {
      for (let x = 0; x < 128; x++) {
        const r = Math.hypot(x - 63.5, y - 63.5) / 63.5;
        const puff = clamp((1 - r) * 1.5 + (fbm(x * 0.055, y * 0.055) - 0.5) * 1.7 - 0.12, 0, 1);
        const lit = 200 + 55 * clamp(0.5 + (63 - y) / 110 + (fbm(x * 0.08 + 9, y * 0.08) - 0.5), 0, 1);
        image.data.set([lit, lit * 0.95, lit * 0.87, puff * smooth((1 - r) * 3) * 255], (y * 128 + x) * 4);
      }
    }
    ctx.putImageData(image, 0, 0);
    const map = new THREE.CanvasTexture(canvas2);
    map.colorSpace = THREE.SRGBColorSpace;
    return map;
  })();
  const puffs = Array.from({ length: small ? 40 : 88 }, (_, k) => {
    const sprite = new THREE.Sprite(new THREE.SpriteMaterial({ map: smoke, color: "#d8c8ae", transparent: true, depthWrite: false, opacity: 0, rotation: lots() * 6.28 }));
    scene.add(sprite);
    const up = k % 11 === 0;
    // Most leaves the face with the rock; some of it comes up the hole as the stemming goes.
    return { sprite, hole: k % 8, up, x: (lots() - 0.5) * 4.4, y: up ? HIGH : 0.6 + lots() * 6.4, vx: (lots() - 0.5) * 5, vy: up ? 14 + lots() * 8 : lots() * 4.5, vz: up ? (lots() - 0.5) * 3 : 9 + lots() * 13, size: 0.7 + lots() * 0.7 };
  });

  await breathe();
  /* ---------- The house, the wood, and the tape between ---------- */
  const home3 = house(bake);
  const toward = 0.42;
  home3.rotation.y = -0.35;
  scene.add(home3);
  const feet = tag(1);
  scene.add(feet.sprite);
  const planted: Planted[] = [];
  const pick = rng(19);
  for (let i = 0; i < 9000 && planted.length < (small ? 90 : 300); i++) {
    // A clearing runs from the bench to the house and past it, with a wood on either hand and beyond.
    const beyond = i % 3 === 0;
    const z = beyond ? -338 - pick() * 60 : -52 - pick() ** 0.8 * 300;
    const middle = 6 - z * toward;
    const half = 34 - z * 0.13;
    const into = pick() ** 1.7 * 46;
    const x = beyond ? middle - 190 + pick() * 380 : middle + (i % 2 ? 1 : -1) * (half + into);
    if (planted.some((t) => Math.hypot(t.x - x, t.z - z) < 5.5)) continue;
    const young = !beyond && into < 6;
    planted.push({ species: !young && pick() < 0.5 ? "pine" : "oak", x, y: height(x, z) - 0.15, z, size: young ? 0.24 + pick() * 0.3 : 0.64 + pick() * 0.42 });
  }
  const trees = forest(renderer, bake, planted, true, small ? 2 : 3);
  scene.add(trees.group);
  const TAPE = 60;
  const tape = new THREE.Line(new THREE.BufferGeometry(), new THREE.LineDashedMaterial({ color: "#fffdf6", dashSize: 2.4, gapSize: 1.8, transparent: true, opacity: 0.75, depthTest: false, fog: false, toneMapped: false }));
  tape.geometry.setAttribute("position", new THREE.Float32BufferAttribute(new Float32Array((TAPE + 1) * 3), 3));
  tape.frustumCulled = false;
  tape.renderOrder = 4;
  scene.add(tape);
  const pop = new THREE.PointLight("#ff9a4a", 0, 40, 1.7);
  scene.add(pop);

  await breathe();
  /* ---------- One shot after another ---------- */
  let act: Act<{ turns: number[][] }> | undefined;
  let back: THREE.Quaternion[] = [];
  let shown = 0;
  function load() {
    act?.close();
    act = undefined;
    shown = 0;
    for (let i = 0; i < skins.length; i++) home(i);
    if (reduced) return;
    // Far enough ahead that the worker can work through the fall while the shot clock is still slow.
    const mine = new Act<{ turns: number[][] }>(1 / 120, 330);
    const spec: Blast = { family: { ...rock.family, solids: [] }, at: rock.at, size: rock.size, hole, holes: HOLES, high: HIGH, walls: [LEFT, RIGHT, BACK], charge: goal.charge, fired: fired.map((t) => (t - FROM) / 1000) };
    mine.open("blast", spec).then(
      () => {
        back = mine.first.turns.map(([w, x, y, z]) => new THREE.Quaternion(x!, y!, z!, w!).invert());
        if (round >= 0) act = mine;
      },
      () => {},
    );
    pending = mine;
  }
  let pending: Act<{ turns: number[][] }> | undefined;
  const spots = new Map<number, number>();
  function fly() {
    if (!act || act !== pending) return;
    const want = (clock - FROM) / 1000;
    const play = act.play(Math.max(0, want - shown), {});
    if (!play) return;
    shown = Math.max(shown, want);
    const [a, b] = [play.a.stones!, play.b.stones!];
    spots.clear();
    for (let i = 0; i < a.length; i += 11) spots.set(a[i + 1]!, i);
    for (let i = 0; i < b.length; i += 11) {
      const k = b[i + 1]!;
      const j = spots.get(k);
      pos.set(b[i + 3]!, b[i + 4]!, b[i + 5]!);
      quat.set(b[i + 6]!, b[i + 7]!, b[i + 8]!, b[i + 9]!).multiply(back[k]!);
      if (j === undefined) {
        pos2.set(...rock.at[k]!);
        quat2.identity();
      } else {
        pos2.set(a[j + 3]!, a[j + 4]!, a[j + 5]!);
        quat2.set(a[j + 6]!, a[j + 7]!, a[j + 8]!, a[j + 9]!).multiply(back[k]!);
      }
      pieces.setMatrixAt(k, m4.compose(pos.lerpVectors(pos2, pos, play.t), quat.slerpQuaternions(quat2, quat.clone(), play.t), one.setScalar(b[i + 2]!)));
    }
  }

  const [orange, white] = ["#ff8a3d", "#fff3d6"].map((v) => new THREE.Color(v)) as [THREE.Color, THREE.Color];
  function pose() {
    fly();
    let best = 0;
    pop.intensity = 0;
    holes.forEach((h, i) => {
      const age = clock - fired[i]!;
      const lit = age >= 0 ? Math.exp(-age / 5) : 0;
      const gone = clamp(age / 60, 0, 1);
      const tall = (HIGH - 1.6) * clamp(0.14 + (now.charge / 120) * 0.72, 0, 0.92);
      const top = 0.4 + tall;
      h.charge.scale.set(1.5 + lit * 2, tall, 1.5 + lit * 2);
      h.charge.position.set(h.x, top, h.z);
      h.charge.material.color.copy(orange).lerp(white, lit);
      h.charge.material.opacity = 0.95 * (1 - gone);
      h.pipe.material.opacity = 0.5 * (1 - gone);
      h.collar.visible = age < 3;
      h.name.sprite.material.opacity = 1 - 0.75 * gone * clamp((clock - 124) / 300, 0, 1);
      h.flash.position.set(h.x, top - tall / 2, h.z);
      h.flash.scale.setScalar(6 + (now.charge / 120) * 7);
      h.flash.material.opacity = lit;
      if (lit > best) {
        best = lit;
        pop.position.set(h.x, HIGH + 1.2, h.z + 0.6);
        pop.intensity = lit * 500;
      }
      shots[i]!.set(h.x, h.z, age, 0.35 + now.charge / 110);
    });
    hot.value = now.over;
    // Dust slows in the air within a third of a second, then hangs and spreads.
    for (const d of puffs) {
      const h = HOLES[d.hole]!;
      const t = (clock - fired[d.hole]! - 9) / 1000;
      const m = d.sprite.material;
      if (t <= 0 || reduced) {
        m.opacity = 0;
        continue;
      }
      const run = 0.34 * (1 - Math.exp(-t / 0.34)) * Math.sqrt(goal.charge / 60);
      d.sprite.position.set(h[0] + d.x + d.vx * run + t * 0.8, d.y + d.vy * run + t * 0.5, (d.up ? h[1] : 0.2) + d.vz * run);
      d.sprite.scale.setScalar(d.size * (1 + 10.5 * (1 - Math.exp(-t / 0.7))));
      m.opacity = clamp(t / 0.05, 0, 1) * Math.exp(-t / 1.5) * 0.52;
    }

    /* The house stands where the slider puts it. */
    const [hx, hz] = [RIGHT + now.far * Math.sin(toward), -6 - now.far * Math.cos(toward)];
    const base = Math.min(height(hx - 5, hz + 4), height(hx + 5, hz + 4), height(hx, hz - 4));
    home3.position.set(hx, base + 0.1, hz);
    const line = tape.geometry.attributes.position as THREE.BufferAttribute;
    const last = HOLES[7]!;
    for (let i = 0; i <= TAPE; i++) {
      const u = i / TAPE;
      const [x, z] = [mix(last[0] + 1, hx - 2, u), mix(last[1] - 0.5, hz + 7, u)];
      line.setXYZ(i, x, Math.max(HIGH + 0.15, height(x, z) + 0.25), z);
    }
    line.needsUpdate = true;
    tape.computeLineDistances();

    /* Framed on the bench from in front of it, looking up the line to the house. */
    const narrow = wide < 1.7;
    const dist = Math.max(33 / (2 * Math.tan((camera.fov * Math.PI) / 360) * wide), narrow ? 34 : 40) * (1.02 + 0.36 * drawn);
    const swing = -0.3 + s.lean.x * 0.07;
    const tilt = 0.27 + s.lean.y * 0.03;
    camera.position.set(-4 + Math.sin(swing) * dist * Math.cos(tilt), 5.6 + Math.sin(tilt) * dist, Math.cos(swing) * dist * Math.cos(tilt));
    camera.lookAt(mix(-3, 3, clamp((wide - 1) / 1.4, 0, 1)), 6.2 - 0.9 * drawn, -6 + 2 * drawn);
    const away = camera.position.distanceTo(home3.position);
    feet.grow((away / dist) * (narrow ? 1.5 : 0.95));
    feet.sprite.position.set(hx, base + 9 + away * 0.012, hz);
    for (const h of holes) h.name.grow(narrow ? 1.5 : 1);
    trees.sway(0.25, 0.1, time);
  }
  s.hold = false;
  s.frame.poke();
  return {
    set(charge, distance, over) {
      goal.charge = charge;
      goal.far = distance * FT;
      goal.over = over ? 1 : 0;
      feet.set(`${distance.toLocaleString("en-US")} ft`, over ? "#ff8f82" : "#fffdf6");
      s.frame.poke();
    },
    at(ms, when, pass) {
      clock = ms;
      fired = when;
      if (pass !== round) {
        round = pass;
        load();
      }
    },
  };
}
