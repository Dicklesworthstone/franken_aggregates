/**
 * A truck on a bridge at dusk. One unit is one foot. Under the deck there is an arch for every group
 * of neighbouring axles the bridge rule weighs, as wide as the group and coloured by how near it is
 * to its limit.
 */
import * as THREE from "three";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import type { Rig } from "../client/open";
import type { Truck } from "../client/ops";
import { clamp, fmt, mix, reduced, rng, smooth } from "./lib";
import { box, fbm, glowTexture, speckle, studio, tag } from "./_studio";

export interface Bridge {
  rig(r: Rig, gap: number): void;
  set(t: Truck, gap: number, full: number): void;
}
const [DECK, FRONT, WATER] = [1.15, 8.6, -17.5];
const ROLL_IN = 74;

export function bridge(root: HTMLElement, canvas: HTMLCanvasElement, onDrag: (feet: number) => void): Bridge {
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
  camera.far = 900;
  renderer.toneMappingExposure = 1.12;
  const env = new THREE.PMREMGenerator(renderer);
  scene.environment = env.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.34;

  /* ---------- Sky, hills and water ---------- */
  const sky = document.createElement("canvas");
  [sky.width, sky.height] = [16, 512];
  const paint = sky.getContext("2d")!;
  const fade = paint.createLinearGradient(0, 0, 0, 512);
  for (const [at, colour] of [[0, "#0a0a08"], [0.3, "#14141a"], [0.44, "#2c2430"], [0.53, "#6b3c33"], [0.585, "#d9793f"], [0.615, "#f5b465"], [0.63, "#3a2418"], [1, "#0b0a08"]] as const) fade.addColorStop(at, colour);
  paint.fillStyle = fade;
  paint.fillRect(0, 0, 16, 512);
  const dusk = new THREE.CanvasTexture(sky);
  dusk.colorSpace = THREE.SRGBColorSpace;
  const dome = new THREE.Mesh(new THREE.PlaneGeometry(1400, 260), new THREE.MeshBasicMaterial({ map: dusk, fog: false, toneMapped: false }));
  dome.position.set(20, 13, -190);
  scene.add(dome);
  for (const [z, high, seed, colour] of [[-170, 15, 3, "#2a1d1c"], [-130, 10, 9, "#1b1512"], [-96, 6, 17, "#110e0b"]] as const) {
    const shape = new THREE.Shape();
    shape.moveTo(-320, -40);
    for (let x = -320; x <= 360; x += 5) shape.lineTo(x, WATER + 13 + fbm(x * 0.022 + seed, seed) * high * 2.1 - (z === -96 ? 6 : 0));
    shape.lineTo(360, -40);
    const hill = new THREE.Mesh(new THREE.ShapeGeometry(shape), new THREE.MeshBasicMaterial({ color: colour, fog: false }));
    hill.position.z = z;
    scene.add(hill);
  }
  const lots = rng(5);
  const lamps: number[] = [];
  for (let i = 0; i < 90; i++) lamps.push(-150 + lots() * 330, WATER + 8 + lots() * 5.5, -93);
  const town = new THREE.Points(
    new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(lamps, 3)),
    new THREE.PointsMaterial({ color: "#ffcf8a", size: 1.5, map: glowTexture(), transparent: true, blending: THREE.AdditiveBlending, depthWrite: false, fog: false }),
  );
  scene.add(town);
  const lake = new THREE.Mesh(
    new THREE.PlaneGeometry(900, 230),
    new THREE.ShaderMaterial({
      transparent: true,
      uniforms: { t: { value: 0 } },
      vertexShader: "varying vec3 v; void main(){ v=(modelMatrix*vec4(position,1.)).xyz; gl_Position=projectionMatrix*viewMatrix*vec4(v,1.); }",
      fragmentShader: `varying vec3 v; uniform float t;
        void main(){
          float w=sin(v.x*.55+v.z*1.1+t*1.1)+sin(v.x*-.31+v.z*1.7+t*.8)+sin(v.x*1.3-v.z*2.3-t*1.4)*.6;
          float far=smoothstep(30.,-95.,v.z);
          vec3 c=mix(vec3(.006,.007,.009),vec3(.52,.23,.10),far*far*far*.75);
          c+=vec3(.9,.5,.24)*smoothstep(1.9,2.6,w)*(.012+far*far*.4);
          gl_FragColor=vec4(pow(c,vec3(1./2.2)),mix(.62,1.,far));
        }`,
    }),
  );
  lake.rotation.x = -Math.PI / 2;
  lake.position.set(20, WATER, -20);
  lake.renderOrder = 3;
  scene.add(lake);

  /* ---------- Light ---------- */
  scene.add(new THREE.HemisphereLight("#ffd3a8", "#20242c", 0.7));
  const sun = new THREE.DirectionalLight("#ffc48a", 2.7);
  sun.position.set(-34, 34, 44);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 1024);
  Object.assign(sun.shadow.camera, { left: -46, right: 46, top: 26, bottom: -20, near: 5, far: 130 });
  sun.shadow.bias = -0.0006;
  sun.shadow.normalBias = 0.05;
  scene.add(sun);
  const back = new THREE.DirectionalLight("#ff8a4c", 3);
  back.position.set(26, 12, -50);
  scene.add(back);

  /* ---------- The bridge ---------- */
  const grit = speckle(256, 150, 1);
  const road = new THREE.MeshStandardMaterial({ color: "#33302b", roughness: 0.95, bumpMap: grit, bumpScale: 0.7 });
  const concrete = new THREE.MeshStandardMaterial({ color: "#8b8375", roughness: 0.92, bumpMap: grit, bumpScale: 1.4 });
  const steel = new THREE.MeshStandardMaterial({ color: "#5d6268", roughness: 0.42, metalness: 0.75 });
  const solid = (g: THREE.BufferGeometry, m: THREE.Material, to: THREE.Object3D = scene) => {
    const mesh = new THREE.Mesh(g, m);
    mesh.castShadow = mesh.receiveShadow = true;
    to.add(mesh);
    return mesh;
  };
  solid(box(320, DECK * 0.5, FRONT * 2, 30, -DECK * 0.25, 0), road);
  solid(box(320, DECK * 0.62, 0.9, 30, -DECK * 0.62, FRONT - 0.2), concrete);
  solid(box(320, 0.55, 0.7, 30, 0.2, FRONT - 0.4), concrete);
  solid(box(320, 0.8, 0.8, 30, 0.35, -FRONT + 0.4), concrete);
  const posts: THREE.BufferGeometry[] = [];
  for (let x = -128; x <= 188; x += 8) posts.push(box(0.36, 2.7, 0.36, x, 1.7, -FRONT + 0.4));
  for (const y of [1.35, 2.15, 2.95]) posts.push(box(320, 0.2, 0.26, 30, y, -FRONT + 0.4));
  solid(mergeGeometries(posts), steel);
  const dashes: THREE.BufferGeometry[] = [];
  for (let x = -124; x < 188; x += 14) dashes.push(box(6, 0.02, 0.34, x, 0.015, 5.4));
  scene.add(new THREE.Mesh(mergeGeometries(dashes), new THREE.MeshBasicMaterial({ color: "#c9a545" })));

  /* ---------- Truck materials ---------- */
  const paintwork = new THREE.MeshPhysicalMaterial({ color: "#e9e2d2", roughness: 0.32, metalness: 0.1, clearcoat: 0.9, clearcoatRoughness: 0.16 });
  const stripe = new THREE.MeshPhysicalMaterial({ color: "#b9dc22", roughness: 0.35, clearcoat: 0.8 });
  const chrome = new THREE.MeshStandardMaterial({ color: "#dfe3e6", roughness: 0.14, metalness: 1, envMapIntensity: 2.4 });
  const alloy = new THREE.MeshStandardMaterial({ color: "#c6cbce", roughness: 0.36, metalness: 0.82, side: THREE.DoubleSide, envMapIntensity: 1.9 });
  const rib = new THREE.MeshStandardMaterial({ color: "#c9cdcf", roughness: 0.3, metalness: 0.85, envMapIntensity: 1.9 });
  const black = new THREE.MeshStandardMaterial({ color: "#16161a", roughness: 0.6, metalness: 0.3 });
  const glass = new THREE.MeshPhysicalMaterial({ color: "#0f1a22", roughness: 0.06, metalness: 0.3, clearcoat: 1, envMapIntensity: 2.6 });
  const rubber = new THREE.MeshStandardMaterial({ color: "#1a1917", roughness: 0.92 });
  const lamp = new THREE.MeshBasicMaterial({ color: "#fff2cf", toneMapped: false });
  const amber = new THREE.MeshBasicMaterial({ color: "#ffa53d", toneMapped: false });
  const rock = new THREE.MeshStandardMaterial({ color: "#b7a88f", roughness: 1, flatShading: true });

  // A tyre and its rim, turned on a lathe, the axle along z.
  const tyre = new THREE.LatheGeometry([[0.98, -0.4], [1.42, -0.45], [1.66, -0.37], [1.72, -0.2], [1.72, 0.2], [1.66, 0.37], [1.42, 0.45], [0.98, 0.4]].map(([r, y]) => new THREE.Vector2(r, y)), 40).rotateX(Math.PI / 2);
  const spots: THREE.BufferGeometry[] = [new THREE.LatheGeometry([[0, 0.3], [0.34, 0.34], [0.4, 0.12], [0.72, 0.06], [0.9, 0.3], [1.02, 0.42], [1, -0.4]].map(([r, y]) => new THREE.Vector2(r, y)), 32).rotateX(Math.PI / 2)];
  for (let i = 0; i < 10; i++) spots.push(new THREE.CylinderGeometry(0.055, 0.055, 0.14, 6).rotateX(Math.PI / 2).translate(Math.cos((i / 10) * 6.283) * 0.56, Math.sin((i / 10) * 6.283) * 0.56, 0.15));
  const rim = mergeGeometries(spots.map((g) => (g.index ? g.toNonIndexed() : g)));

  /** A side view, given depth across the truck. */
  const slab = (points: [number, number][], width: number, bevel = 0.18) => {
    const g = new THREE.ExtrudeGeometry(new THREE.Shape(points.map(([x, y]) => new THREE.Vector2(x, y))), { depth: width - bevel * 2, bevelEnabled: bevel > 0, bevelSize: bevel, bevelThickness: bevel, bevelSegments: 4, curveSegments: 8 });
    return g.translate(0, 0, -(width - bevel * 2) / 2);
  };
  function tractor(rear: number) {
    const g = new THREE.Group();
    solid(slab([[-3.3, 2.5], [-3.35, 5.35], [-2.6, 5.75], [2.3, 6.5], [2.3, 2.5]], 6.3, 0.3), paintwork, g);
    solid(slab([[1.9, 2.3], [1.9, 6.55], [3.35, 9.75], [4, 10.2], [7.7, 10.45], [8, 10.1], [8, 2.3]], 7.6, 0.26), paintwork, g);
    solid(slab([[2.75, 6.75], [3.85, 9.3], [6.3, 9.45], [6.3, 6.75]], 7.68, 0.02), glass, g);
    const screen = solid(new THREE.BoxGeometry(0.1, 3.1, 6.6).rotateZ(-0.42).translate(2.55, 8.25, 0), glass, g);
    screen.castShadow = false;
    solid(mergeGeometries([box(10.8, 0.34, 7.72, 2.45, 4.15, 0), box(10.8, 0.12, 7.72, 2.45, 3.75, 0)]), stripe, g).scale.set(0.985, 1, 0.985);
    // Bumper, grille, tanks, stacks and mirrors
    const bright = [
      box(0.7, 1.15, 7.7, -3.9, 2.05, 0),
      box(0.16, 2.7, 3.5, -3.62, 4.05, 0),
      ...[-2.7, 2.7].map((z) => new THREE.CylinderGeometry(0.26, 0.26, 8.2, 18).translate(8.7, 8.6, z * 1.2)),
      ...[-3.35, 3.35].map((z) => new THREE.CylinderGeometry(0.95, 0.95, 4.1, 26).rotateZ(Math.PI / 2).translate(5.4, 2.55, z)),
      ...[-4.4, 4.4].map((z) => box(0.28, 1.7, 0.75, 2.5, 7.6, z)),
      box(0.5, 0.5, 6.7, 3.9, 10.35, 0),
    ];
    solid(mergeGeometries(bright.map((b) => b.toNonIndexed())), chrome, g);
    const slots: THREE.BufferGeometry[] = [];
    for (let i = 0; i < 9; i++) slots.push(box(0.05, 2.4, 0.16, -3.73, 4.05, -1.45 + i * 0.362));
    solid(mergeGeometries(slots), black, g);
    for (const z of [-2.65, 2.65]) {
      const bulb = new THREE.Mesh(new THREE.BoxGeometry(0.14, 0.62, 1).translate(-3.62, 3.55, z), lamp);
      g.add(bulb);
    }
    g.add(new THREE.Mesh(mergeGeometries([-2.6, -1.3, 0, 1.3, 2.6].map((z) => new THREE.SphereGeometry(0.15, 10, 8).translate(3.75, 10.72, z))), amber));
    // Fenders over the steering wheels
    const arc = new THREE.TorusGeometry(2.05, 0.2, 8, 22, Math.PI * 0.94).scale(1, 1, 1);
    for (const z of [-3.35, 3.35]) {
      const f = solid(arc.clone().rotateZ(0.09).scale(1, 1, 4.6).translate(0, 1.72, z), paintwork, g);
      f.castShadow = false;
    }
    solid(mergeGeometries([box(rear + 6, 0.7, 1, rear / 2, 2.95, -1.5), box(rear + 6, 0.7, 1, rear / 2, 2.95, 1.5)]), black, g);
    return g;
  }
  /** The box, one unit long for every foot of `long`, open at the top. */
  function tub(long: number, semi: boolean) {
    const g = new THREE.Group();
    const [low, high] = semi ? [3.9, 9.4] : [4, 9];
    const side: [number, number][] = semi ? [[1.6, low + 0.9], [4, low], [long - 2.6, low], [long, high - 0.6], [long, high], [0, high], [0, low + 2.6]] : [[0.5, low], [long - 1.4, low], [long, low + 1.6], [long, high], [0, high], [0, low + 0.6]];
    for (const z of [-4.1, 4.1]) solid(slab(side, 0.2, 0.03).translate(0, 0, z), alloy, g);
    const ribs: THREE.BufferGeometry[] = [box(long + 0.3, 0.42, 0.5, long / 2, high, 4.15), box(long + 0.3, 0.42, 0.5, long / 2, high, -4.15), box(0.42, 0.42, 8.4, 0, high, 0), box(0.42, 0.42, 8.4, long, high, 0)];
    const count = Math.round(long / 3);
    for (let i = 1; i < count; i++) {
      const x = (i / count) * long;
      const foot = semi ? low + Math.max(0, 1.4 - x * 0.35) + Math.max(0, x - long + 2.6) * 2 : low + 0.15;
      ribs.push(box(0.3, high - foot, 0.3, x, (high + foot) / 2, 4.3), box(0.3, high - foot, 0.3, x, (high + foot) / 2, -4.3));
    }
    solid(mergeGeometries(ribs), rib, g);
    solid(box(long - 3.4, 0.25, 8.2, long / 2, low + 0.05, 0), alloy, g);
    solid(box(0.2, high - low - 1.4, 8.2, 0.1, (high + low + 1.4) / 2, 0), alloy, g);
    solid(box(0.2, high - low - 1.2, 8.2, long - 0.1, (high + low + 1.2) / 2, 0), alloy, g);
    const beads: THREE.BufferGeometry[] = [];
    for (let i = 0; i < 6; i++) beads.push(box(0.4, 0.2, 0.1, 1.5 + (i / 5) * (long - 3), high - 0.75, 4.48));
    g.add(new THREE.Mesh(mergeGeometries(beads), amber));
    // Stone, heaped along the middle
    const [nx, nz] = [90, 26];
    const heap = new THREE.PlaneGeometry(long - 0.8, 7.9, nx, nz).rotateX(-Math.PI / 2);
    const p = heap.attributes.position as THREE.BufferAttribute;
    for (let i = 0; i < p.count; i++) {
      const [x, z] = [p.getX(i), p.getZ(i)];
      const u = Math.abs(x) / (long / 2 - 0.4);
      const v = Math.abs(z) / 3.95;
      const crown = (1 - v ** 1.7) * (1 - u ** 5) * (0.72 + 0.28 * Math.cos((x / long) * Math.PI * 4));
      p.setY(i, crown * 1.7 + (fbm(x * 1.5 + 20, z * 1.5 + 9) - 0.5) * 0.9);
    }
    heap.computeVertexNormals();
    const load = new THREE.Group();
    solid(heap, new THREE.MeshStandardMaterial({ color: "#a89a82", roughness: 1, bumpMap: speckle(128, 220, 6), bumpScale: 4 }), load);
    const stones = new THREE.InstancedMesh(new THREE.DodecahedronGeometry(0.3, 0), rock, 420);
    const [m, q, e] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Euler()];
    const tone = new THREE.Color();
    const toss = rng(31);
    for (let i = 0; i < 420; i++) {
      const k = Math.floor(toss() * p.count);
      e.set(toss() * 6, toss() * 6, toss() * 6);
      const size = 0.45 + toss() * 1.1;
      m.compose(new THREE.Vector3(p.getX(k) + (toss() - 0.5) * 0.3, p.getY(k) + 0.05, p.getZ(k)), q.setFromEuler(e), new THREE.Vector3(size, size * 0.8, size));
      stones.setMatrixAt(i, m);
      stones.setColorAt(i, tone.set("#b7a88f").multiplyScalar(0.72 + toss() * 0.6));
    }
    stones.castShadow = stones.receiveShadow = true;
    load.add(stones);
    load.position.set(long / 2, high - 0.7, 0);
    g.add(load);
    return { group: g, load, low, high };
  }

  /* ---------- One truck at a time ---------- */
  const truck = new THREE.Group();
  scene.add(truck);
  let body: THREE.Group | undefined;
  let bed: ReturnType<typeof tub> | undefined;
  let bedAt = 0;
  let bedLong = 1;
  let sprung = new THREE.Group();
  const tyres = new THREE.InstancedMesh(tyre, rubber, 24);
  const rims = new THREE.InstancedMesh(rim, chrome, 24);
  tyres.castShadow = rims.castShadow = true;
  tyres.frustumCulled = rims.frustumCulled = false;
  truck.add(tyres, rims);
  // The name on the side of the box.
  const board = document.createElement("canvas");
  [board.width, board.height] = [1400, 170];
  const ink = board.getContext("2d")!;
  ink.fillStyle = "#1c1d17";
  ink.font = "800 128px Inter, sans-serif";
  ink.letterSpacing = "-6px";
  ink.textBaseline = "middle";
  ink.fillText("FrankenAggregates", 176, 92);
  for (const [x0, x1, y, colour] of [[52, 88, 30, "#6c7f13"], [36, 104, 66, "#4c5a0c"], [18, 122, 102, "#323c06"], [0, 140, 138, "#1c1d17"]] as const) {
    ink.fillStyle = colour;
    ink.beginPath();
    ink.moveTo(x0 + 14, y - 12);
    ink.lineTo(x1 - 14, y - 12);
    ink.lineTo(x1, y + 14);
    ink.lineTo(x0, y + 14);
    ink.fill();
  }
  const lettering = new THREE.CanvasTexture(board);
  lettering.colorSpace = THREE.SRGBColorSpace;
  lettering.anisotropy = 8;
  const sign = new THREE.Mesh(new THREE.PlaneGeometry(1, 170 / 1400), new THREE.MeshStandardMaterial({ map: lettering, transparent: true, roughness: 0.6, polygonOffset: true, polygonOffsetFactor: -2 }));
  truck.add(sign);
  let shape: Rig | undefined;
  const now = { gap: 32, full: 1, roll: 1, long: 51 };
  const goal = { gap: 32, full: 1 };
  let reply: Truck | undefined;

  /** Feet back from the steering axle to each axle. */
  const places = (gap: number) => {
    const at = [0];
    shape!.gaps.forEach((g, i) => at.push(at[i]! + (i === shape!.slide ? gap : g)));
    return at;
  };
  function build(r: Rig, gap: number) {
    shape = r;
    truck.remove(sprung);
    sprung.traverse((o) => o instanceof THREE.Mesh && o.geometry.dispose());
    sprung = new THREE.Group();
    const at = places(gap);
    body = tractor(r.kind === "semi" ? 15 : at.at(-1)!);
    bedAt = r.kind === "semi" ? 10.4 : 8.3;
    bedLong = at.at(-1)! + 3 - bedAt;
    bed = tub(bedLong, r.kind === "semi");
    bed.group.position.x = bedAt;
    sprung.add(body, bed.group);
    truck.add(sprung);
  }

  /* ---------- Arches, their reflections, and labels ---------- */
  const [ALONG, AROUND] = [56, 7];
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
    const twin = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ transparent: true, toneMapped: false, fog: false, side: THREE.DoubleSide, blending: THREE.AdditiveBlending, depthWrite: false }));
    twin.scale.y = -1;
    twin.position.y = WATER * 2;
    twin.renderOrder = 4;
    mesh.renderOrder = 5;
    mesh.frustumCulled = twin.frustumCulled = false;
    scene.add(mesh, twin);
    return { geometry, material, mesh, twin, share: 0, from: 0, to: 0 };
  });
  function arch(a: (typeof arches)[number], x0: number, x1: number, deep: number, fat: number) {
    const p = a.geometry.attributes.position as THREE.BufferAttribute;
    const [mid, half] = [(x0 + x1) / 2, (x1 - x0) / 2];
    let v = 0;
    for (let i = 0; i <= ALONG; i++) {
      const t = (i / ALONG) * Math.PI;
      const [cx, cy] = [mid - Math.cos(t) * half, -DECK - Math.sin(t) * deep];
      const [tx, ty] = [Math.sin(t) * half, -Math.cos(t) * deep];
      const len = Math.hypot(tx, ty) || 1;
      for (let k = 0; k <= AROUND; k++) {
        const u = (k / AROUND) * Math.PI * 2;
        p.setXYZ(v++, cx + (-ty / len) * Math.cos(u) * fat, cy + (tx / len) * Math.cos(u) * fat, FRONT - 0.2 + Math.sin(u) * fat);
      }
    }
    p.needsUpdate = true;
  }
  const [calm, near, tight, over] = ["#4d6a78", "#9ec7d8", "#d7ff3e", "#ff5a4a"].map((c) => new THREE.Color(c)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  const tint = (share: number, into: THREE.Color) => (share > 1.000001 ? into.copy(over) : share > 0.985 ? into.copy(tight) : into.copy(calm).lerp(near, smooth((share - 0.55) / 0.43)));
  const feet = Array.from({ length: 5 }, () => {
    const label = tag(1.75);
    scene.add(label.sprite);
    return label;
  });
  const call = tag(2.2, "#d7ff3e");
  scene.add(call.sprite);
  const flare = new THREE.PointLight("#ff5a4a", 0, 60, 1.4);
  flare.position.set(0, 4, 13);
  scene.add(flare);

  const m = new THREE.Matrix4();
  const spin = new THREE.Quaternion();
  const zAxis = new THREE.Vector3(0, 0, 1);
  const one = new THREE.Vector3(1, 1, 1);
  const flip = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), Math.PI);
  function step(dt: number) {
    if (!shape || !bed) return;
    time += dt;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 8);
    now.gap = mix(now.gap, goal.gap, k);
    now.full = mix(now.full, goal.full, k * 0.6);
    now.roll = reduced ? 0 : Math.max(0, now.roll - dt / 1.9);
    const eased = 1 - (1 - now.roll) ** 3;
    const at = places(now.gap);
    const long = at.at(-1)!;
    now.long = mix(now.long, long, k);
    const off = -now.long / 2 + (now.roll > 0 ? eased * ROLL_IN : 0);
    truck.position.x = off;
    bed.group.scale.x = (long + 3 - bedAt) / bedLong;
    sign.scale.setScalar(Math.min(23, (long + 3 - bedAt) * 0.62));
    sign.position.set(bedAt + (long + 3 - bedAt) / 2, bed.high - 2.6 + sprung.position.y, 4.5);
    bed.load.position.y = mix(bed.low + 0.2, bed.high + 0.45, clamp(now.full, 0, 1) ** 0.5);
    sprung.position.y = -0.24 * now.full + Math.sin(time * 21) * 0.03 * Math.min(1, now.roll * 3);
    let n = 0;
    at.forEach((x, i) => {
      spin.setFromAxisAngle(zAxis, (off + x) / 1.72);
      for (const z of i ? [-3.75, -2.7, 2.7, 3.75] : [-3.45, 3.45]) {
        m.compose(new THREE.Vector3(x, 1.72, z), z < 0 ? spin.clone().multiply(flip) : spin, one);
        tyres.setMatrixAt(n, m);
        rims.setMatrixAt(n++, m);
      }
    });
    tyres.count = rims.count = n;
    tyres.instanceMatrix.needsUpdate = rims.instanceMatrix.needsUpdate = true;

    // Arches open once the truck has stopped.
    const open = smooth(1 - now.roll * 1.6);
    const groups = reply?.groups ?? [];
    const worst = groups.reduce((b, g, i) => (g.load / g.limit > (groups[b]?.load ?? 0) / (groups[b]?.limit ?? 1) + 1e-9 ? i : b), 0);
    arches.forEach((a, i) => {
      const g = groups[i];
      const shown = !!g && open > 0.01;
      a.mesh.visible = a.twin.visible = shown;
      if (!g || !shown) return;
      a.share = mix(a.share, g.load / g.limit, k);
      const [x0, x1] = [off + at[g.from]!, off + at[g.to]!];
      const deep = (1.1 + (x1 - x0) * 0.165) * open;
      const share = Math.abs(a.share - g.load / g.limit) < 0.004 ? g.load / g.limit : a.share;
      const hot = share > 0.985;
      const pulse = share > 1.000001 ? 1 + Math.sin(time * 9) * 0.25 : 1;
      arch(a, x0, x1, deep, (hot ? 0.3 : 0.15) * pulse);
      tint(share, a.material.color);
      a.material.opacity = hot ? 1 : 0.8;
      a.twin.material.color.copy(a.material.color);
      a.twin.material.opacity = (hot ? 0.42 : 0.16) * open;
      if (i === worst) {
        call.sprite.position.set((x0 + x1) / 2, -DECK - deep - 1.7, FRONT + 0.5);
        call.set(`${fmt(g.load)} of ${fmt(g.limit)} lb`, share > 1.000001 ? "#ff8f82" : share > 0.985 ? "#d7ff3e" : "#fffdf6");
      }
    });
    call.sprite.visible = open > 0.9 && groups.length > 0;
    flare.intensity = reply && !reply.legal && open > 0.9 ? 420 + Math.sin(time * 9) * 160 : 0;
    const small = root.clientWidth < 700;
    feet.forEach((label, i) => {
      const load = reply?.axles[i];
      label.sprite.visible = open > 0.6 && load !== undefined && at[i] !== undefined && !small;
      if (!label.sprite.visible) return;
      label.set(fmt(load!));
      label.sprite.position.set(off + at[i]!, -DECK * 0.45, FRONT + 0.6);
    });
    call.grow(small ? 1.7 : 1);
    (lake.material as THREE.ShaderMaterial).uniforms.t!.value = time;

    // Wide enough for the truck, with room under it for its arches.
    const span = Math.max(now.long, small ? 34 : 44) + (small ? 9 : 30);
    const lens = 2 * Math.tan((camera.fov * Math.PI) / 360);
    const dist = Math.max(span / (lens * Math.min(wide, 1.66)), 34 / lens) * (small ? 1 : 1.02);
    const yaw = -0.3 + s.lean.x * 0.06;
    const tilt = 0.105 + s.lean.y * 0.02;
    const aim = small ? -1.6 : -0.9;
    camera.position.set(Math.sin(yaw) * dist * Math.cos(tilt), aim + Math.sin(tilt) * dist, Math.cos(yaw) * dist * Math.cos(tilt));
    camera.lookAt(0, aim, 0);
    perFoot = root.clientWidth / (dist * lens * wide);
  }

  // Dragging along the bridge moves the rear axles.
  let held: number | undefined;
  canvas.addEventListener("pointerdown", (e) => {
    held = e.clientX;
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (held === undefined) return;
    const feet = (e.clientX - held) / perFoot;
    if (Math.abs(feet) < 1) return;
    held = e.clientX;
    onDrag(feet);
  });
  for (const kind of ["pointerup", "pointercancel"]) canvas.addEventListener(kind, () => (held = undefined));

  return {
    rig(r, gap) {
      goal.gap = now.gap = gap;
      build(r, gap);
      now.roll = 1;
      s.frame.poke();
    },
    set(t, gap, full) {
      reply = t;
      goal.gap = gap;
      goal.full = full;
      s.frame.poke();
    },
  };
}
