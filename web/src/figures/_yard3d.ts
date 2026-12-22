/**
 * The quarry yard at dusk: a screening tower, four stackers and four stockpiles. A pile's volume is
 * the tons the best plan makes, the ring around it is what its market will take, and stone runs up
 * each belt at the rate the plan makes it.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { quarryFace } from "./_face";
import { clamp, loop, mix, PRODUCT, reduced, rng } from "./lib";

export interface Yard {
  /** Tons made and tons the market takes, by product. */
  set(made: number[], caps: number[]): void;
}
/** Where each pin belongs, in CSS pixels, with the length of its stem. */
export type Place = (i: number, x: number, y: number, stem: number) => void;

const SPOTS = [
  [-14.6, 1.2],
  [-4.9, 5.6],
  [4.9, 5.6],
  [14.6, 1.2],
] as const;
/** Volume follows tons, so the radius follows their cube root. */
const radius = (tons: number) => 4.35 * Math.cbrt(Math.max(tons, 400) / 300_000);
const SLOPE = 0.76;

const random = rng(7);
const grid = Array.from({ length: 64 * 64 }, random);
function noise(x: number, y: number) {
  const [xi, yi] = [Math.floor(x), Math.floor(y)];
  const [fx, fy] = [x - xi, y - yi];
  const [u, v] = [fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)];
  const at = (a: number, b: number) => grid[(a & 63) + (b & 63) * 64]!;
  return mix(mix(at(xi, yi), at(xi + 1, yi), u), mix(at(xi, yi + 1), at(xi + 1, yi + 1), u), v);
}
const fbm = (x: number, y: number) => noise(x, y) * 0.55 + noise(x * 2.1 + 7, y * 2.1 + 3) * 0.3 + noise(x * 4.3 + 1, y * 4.3 + 9) * 0.15;

function speckle(size: number, contrast: number, repeat: number) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext("2d")!;
  const image = ctx.createImageData(size, size);
  const lots = rng(11);
  for (let i = 0; i < size * size; i++) {
    const v = clamp(128 + (lots() - 0.5) * contrast + (fbm((i % size) / 16, Math.floor(i / size) / 16) - 0.5) * contrast, 0, 255);
    image.data.set([v, v, v, 255], i * 4);
  }
  ctx.putImageData(image, 0, 0);
  const t = new THREE.CanvasTexture(canvas);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(repeat, repeat);
  t.anisotropy = 4;
  return t;
}
function glowTexture() {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 64;
  const ctx = canvas.getContext("2d")!;
  const g = ctx.createRadialGradient(32, 32, 0, 32, 32, 32);
  g.addColorStop(0, "rgba(255,255,255,1)");
  g.addColorStop(0.25, "rgba(255,255,255,0.42)");
  g.addColorStop(1, "rgba(255,255,255,0)");
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 64, 64);
  return new THREE.CanvasTexture(canvas);
}

/** A box, optionally tilted, ready to merge with others. */
function box(w: number, h: number, d: number, x: number, y: number, z: number, tilt = 0) {
  const g = new THREE.BoxGeometry(w, h, d);
  if (tilt) g.rotateX(tilt);
  return g.translate(x, y, z);
}

/** A pile of unit radius: straight sides at the angle of repose, a blunt top and an uneven skin. */
function pileGeometry(seed: number, rough: number, tint: THREE.Color) {
  const [rings, segs] = [34, 110];
  const at: number[] = [];
  const colours: number[] = [];
  const index: number[] = [];
  for (let r = 0; r <= rings; r++) {
    const t = r / rings;
    for (let s = 0; s <= segs; s++) {
      const a = ((s % segs) / segs) * Math.PI * 2;
      const [cx, cz] = [Math.cos(a), Math.sin(a)];
      const lump = fbm(cx * t * 5 + seed, cz * t * 5 + seed) - 0.5;
      const gully = noise(a * 7 + seed, t * 2) - 0.5;
      const reach = t * (1 + (noise(cx * 2 + seed, cz * 2) - 0.5) * 0.09 * t);
      const body = SLOPE * (1 - Math.sqrt(t * t + 0.0025) + 0.05 * 0.5);
      const y = Math.max(t > 0.985 ? -0.03 : 0, body + (lump * rough + gully * rough * 0.5) * (t < 0.96 ? 1 : 0.2));
      at.push(cx * reach, y, cz * reach);
      const shade = 0.8 + lump * 0.5 + (1 - t) * 0.12;
      colours.push(tint.r * shade, tint.g * shade, tint.b * shade);
    }
  }
  for (let r = 0; r < rings; r++) {
    for (let s = 0; s < segs; s++) {
      const a = r * (segs + 1) + s;
      const b = a + segs + 1;
      index.push(a, a + 1, b, b, a + 1, b + 1);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colours, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(at.flatMap((_, i) => (i % 3 === 1 ? [] : [at[i]! * 3])), 2));
  g.setIndex(index);
  g.computeVertexNormals();
  return g;
}

export function yard(root: HTMLElement, canvas: HTMLCanvasElement, place: Place, onFirst: () => void): Yard {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.12;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  renderer.shadowMap.autoUpdate = false;

  const scene = new THREE.Scene();
  const haze = new THREE.Color("#4b3a36");
  scene.background = new THREE.Color("#17120f");
  const fog = new THREE.Fog(haze, 70, 180);
  scene.fog = fog;
  const camera = new THREE.PerspectiveCamera(27, 1, 1, 600);

  /* ---------- Sky and ground ---------- */
  const sky = new THREE.Mesh(
    new THREE.SphereGeometry(400, 40, 24),
    new THREE.ShaderMaterial({
      side: THREE.BackSide,
      depthWrite: false,
      fog: false,
      vertexShader: "varying vec3 d; void main(){ d = normalize(position); gl_Position = projectionMatrix * modelViewMatrix * vec4(position,1.); }",
      fragmentShader: `varying vec3 d;
        float h(vec2 p){ return fract(sin(dot(p, vec2(127.1,311.7))) * 43758.5453); }
        void main(){
          float y = max(d.y, 0.);
          vec3 c = mix(vec3(.60,.27,.11), vec3(.30,.17,.17), smoothstep(0., .040, y));
          c = mix(c, vec3(.065,.080,.135), smoothstep(.022, .085, y));
          c = mix(c, vec3(.016,.021,.040), smoothstep(.07, .30, y));
          c += vec3(.55,.25,.07) * pow(max(dot(normalize(vec3(d.x, 0., d.z)), normalize(vec3(.62,0.,-.78))), 0.), 14.) * exp(-y * 26.);
          vec2 g = vec2(atan(d.z, d.x) * 150., d.y * 170.);
          vec2 cell = floor(g);
          float star = step(.988, h(cell)) * smoothstep(.2, .0, length(fract(g) - .5)) * h(cell + 7.);
          c += star * smoothstep(.05, .12, y) * .55;
          gl_FragColor = vec4(c, 1.);
          #include <colorspace_fragment>
        }`,
    }),
  );
  scene.add(sky);

  const dirt = speckle(256, 150, 46);
  const ground = new THREE.Mesh(
    new THREE.PlaneGeometry(420, 420),
    new THREE.MeshStandardMaterial({ color: "#6a5f54", roughness: 1, bumpMap: dirt, bumpScale: 1.6, map: dirt }),
  );
  ground.rotation.x = -Math.PI / 2;
  ground.receiveShadow = true;
  scene.add(ground);

  scene.add(quarryFace(noise, speckle(256, 240, 1)));

  /* ---------- Light ---------- */
  scene.add(new THREE.HemisphereLight("#8ea8d6", "#4b3b2e", 1.05));
  const key = new THREE.DirectionalLight("#ffe3bd", 3.1);
  key.position.set(-30, 34, 30);
  key.castShadow = true;
  key.shadow.mapSize.set(2048, 2048);
  Object.assign(key.shadow.camera, { left: -34, right: 34, top: 26, bottom: -26, near: 10, far: 110 });
  key.shadow.bias = -0.0006;
  key.shadow.normalBias = 0.06;
  scene.add(key);
  const rim = new THREE.DirectionalLight("#ff7b2e", 2.4);
  rim.position.set(34, 12, -30);
  scene.add(rim);

  /* ---------- Plant ---------- */
  const steel = new THREE.MeshStandardMaterial({ color: "#7d8285", roughness: 0.55, metalness: 0.35 });
  const dark = new THREE.MeshStandardMaterial({ color: "#33332f", roughness: 0.8, metalness: 0.2 });
  const paint = new THREE.MeshStandardMaterial({ color: "#d9a21f", roughness: 0.55, metalness: 0.1 });
  const vest = new THREE.MeshStandardMaterial({ color: "#c9ee38", roughness: 0.6, emissive: "#8fb000", emissiveIntensity: 0.22 });
  const solid = (parts: THREE.BufferGeometry[], material: THREE.Material, shadow = true) => {
    const m = new THREE.Mesh(mergeGeometries(parts), material);
    m.castShadow = shadow;
    m.receiveShadow = true;
    return m;
  };
  const tower = new THREE.Group();
  tower.position.set(0, 0, -11);
  const legs: THREE.BufferGeometry[] = [];
  const rails: THREE.BufferGeometry[] = [];
  for (const x of [-3, 3]) for (const z of [-2.4, 2.4]) legs.push(box(0.36, 11, 0.36, x, 5.5, z));
  for (const y of [3.4, 6.8, 10.2]) {
    legs.push(box(7.4, 0.22, 6, 0, y, 0));
    for (const x of [-3.7, 3.7]) rails.push(box(0.07, 0.07, 6, x, y + 1, 0), box(0.07, 0.07, 6, x, y + 0.55, 0));
    for (const z of [-3, 3]) rails.push(box(7.4, 0.07, 0.07, 0, y + 1, z), box(7.4, 0.07, 0.07, 0, y + 0.55, z));
    for (let k = 0; k < 6; k++) for (const z of [-3, 3]) rails.push(box(0.06, 1, 0.06, -3.7 + k * 1.48, y + 0.5, z));
  }
  tower.add(solid(legs, steel), solid(rails, vest, false));
  tower.add(
    solid([box(4.6, 1.5, 5, 0, 5.2, 0, 0.22), box(4.6, 1.5, 5, 0, 8.6, 0, 0.22), box(3.4, 1.8, 3.4, 0, 11.6, 0), box(2.2, 1.3, 2.2, 0, 1.9, 0)], dark),
  );
  scene.add(tower);

  /** A belt on a truss, one unit long, from the origin along +z. */
  const beltParts = () => {
    const parts = [box(1.0, 0.1, 1, 0, 0, 0.5)];
    const frame: THREE.BufferGeometry[] = [];
    for (const x of [-0.58, 0.58]) frame.push(box(0.09, 0.09, 1, x, 0.12, 0.5), box(0.09, 0.09, 1, x, -0.62, 0.5));
    for (let k = 0; k <= 14; k++) {
      const z = k / 14;
      for (const x of [-0.58, 0.58]) frame.push(box(0.05, 0.74, 0.004, x, -0.25, z));
      frame.push(box(1.16, 0.05, 0.004, 0, -0.62, z));
    }
    return [mergeGeometries(parts), mergeGeometries(frame)] as const;
  };
  const [beltG, frameG] = beltParts();
  const conveyor = () => {
    const g = new THREE.Group();
    const belt = new THREE.Mesh(beltG, dark);
    const frame = new THREE.Mesh(frameG, steel);
    belt.castShadow = frame.castShadow = true;
    g.add(belt, frame);
    scene.add(g);
    return g;
  };
  const span = (g: THREE.Group, a: THREE.Vector3, b: THREE.Vector3) => {
    g.position.copy(a);
    g.lookAt(b);
    g.scale.set(1, 1, a.distanceTo(b));
  };
  span(conveyor(), new THREE.Vector3(-19, 1.2, -15), new THREE.Vector3(-1.2, 12.8, -11));

  const trestleG = mergeGeometries([box(0.16, 1, 0.16, -0.7, 0.5, 0), box(0.16, 1, 0.16, 0.7, 0.5, 0)]);
  const glow = glowTexture();
  const lamp = (x: number, y: number, z: number, size: number, colour = "#ffe9c4", opacity = 0.9) => {
    const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: glow, color: colour, blending: THREE.AdditiveBlending, depthWrite: false, transparent: true, opacity, fog: false }));
    s.position.set(x, y, z);
    s.scale.setScalar(size);
    return s;
  };
  for (const [x, z] of [[-24, -7], [24, -7], [9.4, -14]] as const) {
    scene.add(solid([box(0.24, 11, 0.24, x, 5.5, z), box(1.9, 0.5, 0.4, x, 11.1, z)], steel), lamp(x, 11.1, z + 0.4, 6.5));
    const pool = new THREE.PointLight("#ffdca6", 190, 34, 1.8);
    pool.position.set(x * 0.94, 10.4, z + 1.6);
    scene.add(pool);
  }
  for (const y of [4.6, 8, 11.4]) scene.add(lamp(2.9, y, -7.8, 1.9), lamp(-2.9, y, -7.8, 1.9));

  /* ---------- Stockpiles ---------- */
  const skin = speckle(128, 230, 2);
  const chip = new THREE.IcosahedronGeometry(1, 0);
  const dummy = new THREE.Object3D();
  /** Stone size by product: sand is a skin, large stone shows as separate rocks. */
  const GRAIN = [
    { rough: 0.05, stones: 1500, size: 0.036 },
    { rough: 0.04, stones: 1700, size: 0.025 },
    { rough: 0.02, stones: 0, size: 0 },
    { rough: 0.05, stones: 1200, size: 0.024 },
  ];
  const dash = (() => {
    const parts: THREE.BufferGeometry[] = [];
    for (let k = 0; k < 60; k++) parts.push(new THREE.RingGeometry(0.978, 1.022, 4, 1, (k / 60) * Math.PI * 2, (Math.PI * 2) / 60 / 1.65));
    return mergeGeometries(parts).rotateX(-Math.PI / 2);
  })();
  const piles = SPOTS.map(([x, z], i) => {
    const colour = new THREE.Color(PRODUCT[i]!).lerp(new THREE.Color("#8d8478"), i === 1 ? 0.26 : i === 2 ? 0.14 : 0.06);
    const group = new THREE.Group();
    group.position.set(x, 0, z);
    const { rough, stones, size } = GRAIN[i]!;
    const body = new THREE.Mesh(pileGeometry(i * 13 + 2, rough, colour), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, bumpMap: skin, bumpScale: i === 2 ? 0.8 : 2.4 }));
    body.castShadow = body.receiveShadow = true;
    group.add(body);
    if (stones) {
      const rocks = new THREE.InstancedMesh(chip, new THREE.MeshStandardMaterial({ roughness: 1, flatShading: true }), stones);
      const tint = new THREE.Color();
      for (let k = 0; k < stones; k++) {
        const a = random() * Math.PI * 2;
        // Big pieces roll: more of them, and larger ones, lie near the foot.
        const t = Math.pow(random(), 0.42) * 1.04;
        const big = size * (0.55 + random() * 0.9) * (0.6 + t * 0.7);
        dummy.position.set(Math.cos(a) * t, Math.max(0, SLOPE * (1 - t)) + big * 0.1, Math.sin(a) * t);
        dummy.rotation.set(random() * 6, random() * 6, random() * 6);
        dummy.scale.set(big, big * (0.6 + random() * 0.4), big);
        dummy.updateMatrix();
        rocks.setMatrixAt(k, dummy.matrix);
        rocks.setColorAt(k, tint.copy(colour).multiplyScalar(0.62 + random() * 0.5));
      }
      rocks.receiveShadow = true;
      rocks.castShadow = true;
      group.add(rocks);
    }
    scene.add(group);
    const ringMaterial = new THREE.MeshBasicMaterial({ color: "#d7ff3e", transparent: true, opacity: 0.95, toneMapped: false, depthWrite: false });
    const ring = new THREE.Mesh(dash, ringMaterial);
    ring.position.set(x, 0.05, z);
    scene.add(ring);
    const belt = conveyor();
    const trestle = new THREE.Mesh(trestleG, steel);
    trestle.castShadow = true;
    scene.add(trestle);
    const light = lamp(0, 0, 0, 2.4);
    scene.add(light);
    const from = new THREE.Vector3(clamp(x * 0.23, -2.6, 2.6), 2.4, -8.6);
    return { x, z, group, ring, ringMaterial, belt, trestle, light, from, head: new THREE.Vector3(), r: radius(1000), goal: radius(1000), cap: 1, capGoal: 1, rate: 0, over: 0 };
  });
  // Blasted rock waits in a surge pile behind the tower, and the long belt lifts it to the top deck.
  const surge = new THREE.Mesh(pileGeometry(91, 0.09, new THREE.Color("#8a7a68")), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, bumpMap: skin, bumpScale: 4 }));
  surge.position.set(-21, 0, -16);
  surge.scale.setScalar(6.4);
  surge.castShadow = surge.receiveShadow = true;
  scene.add(surge);
  // Trestles turn to stand square under their belts.
  const up = new THREE.Vector3();
  const mid = new THREE.Vector3();
  const seat = (p: (typeof piles)[number]) => {
    p.group.scale.setScalar(p.r);
    p.ring.scale.setScalar(p.cap);
    up.set(p.x - p.from.x, 0, p.z - p.from.z).normalize();
    p.head.set(p.x - up.x * 0.5, Math.max(p.r, 1.6) * SLOPE + 1.5, p.z - up.z * 0.5);
    span(p.belt, p.from, p.head);
    mid.lerpVectors(p.from, p.head, 0.52);
    p.trestle.position.set(mid.x, 0, mid.z);
    p.trestle.scale.y = mid.y - 0.55;
    p.trestle.rotation.y = Math.atan2(up.x, up.z);
    p.light.position.set(p.head.x, p.head.y + 0.5, p.head.z);
    p.ringMaterial.color.set(p.over > 0.5 ? "#ff8a3d" : "#d7ff3e");
  };

  /* ---------- Stone on the belts ---------- */
  const EACH = 90;
  const flow = new THREE.InstancedMesh(chip, new THREE.MeshStandardMaterial({ roughness: 1, flatShading: true }), EACH * 4);
  flow.frustumCulled = false;
  const jitter = Array.from({ length: EACH * 4 }, () => [random(), random(), random()] as const);
  for (let i = 0; i < 4; i++) for (let k = 0; k < EACH; k++) flow.setColorAt(i * EACH + k, new THREE.Color(PRODUCT[i]!).multiplyScalar(0.75 + random() * 0.4));
  scene.add(flow);
  let clock = 0;
  const pour = () => {
    const belt = 0.8;
    piles.forEach((p, i) => {
      for (let k = 0; k < EACH; k++) {
        const id = i * EACH + k;
        const [a, b, c] = jitter[id]!;
        const u = (clock * 0.11 + (k + a * 0.8) / EACH) % 1;
        const size = k / EACH < p.rate ? (i === 2 ? 0.1 : i === 1 ? 0.14 : 0.18) * (0.7 + c * 0.6) : 0;
        if (u < belt) {
          dummy.position.lerpVectors(p.from, p.head, u / belt);
          dummy.position.x += (b - 0.5) * 0.7;
          dummy.position.y += 0.18;
        } else {
          const f = (u - belt) / (1 - belt);
          const top = p.r * SLOPE * 0.96;
          dummy.position.set(p.head.x + (p.x - p.head.x) * f + (b - 0.5) * (0.3 + f * 0.8), p.head.y + 0.2 - (p.head.y - top) * f * f, p.head.z + (p.z - p.head.z) * f + (c - 0.5) * (0.3 + f * 0.8));
        }
        dummy.rotation.set(u * 30 + a * 6, b * 6, u * 21);
        dummy.scale.setScalar(size);
        dummy.updateMatrix();
        flow.setMatrixAt(id, dummy.matrix);
      }
    });
    flow.instanceMatrix.needsUpdate = true;
  };

  /* ---------- Trucks ---------- */
  // In from the right, along the front of the piles, round at the end and out again.
  const road = new THREE.CatmullRomCurve3(
    [[-10.5, 15], [-3, 12.7], [10, 12.7], [23, 9], [34, -1], [42, -3], [40, 6], [26, 14.6], [10, 17.4], [-3, 17.4]].map(([x, z]) => new THREE.Vector3(x, 0, z)),
    true,
  );
  const wheel = new THREE.CylinderGeometry(0.62, 0.62, 0.5, 14).rotateZ(Math.PI / 2);
  const trucks = [0.02, 0.36, 0.7].map((at) => {
    const t = new THREE.Group();
    t.add(
      solid([box(2.2, 1.1, 5, 0, 1.75, -0.7), box(2.4, 0.2, 5.2, 0, 2.35, -0.7), box(2, 0.3, 7.2, 0, 1, 0)], paint),
      solid([box(2.1, 1.9, 1.7, 0, 1.95, 2.9)], steel),
      solid([box(1.9, 0.8, 0.1, 0, 2.35, 3.78), box(1.9, 0.5, 4.4, 0, 2.5, -0.7)], dark),
      solid([-1.05, 1.05].flatMap((x) => [2.7, -0.9, -2.4].map((z) => wheel.clone().translate(x, 0.62, z))), dark),
    );
    t.add(lamp(-0.7, 1.5, 3.9, 2.6), lamp(0.7, 1.5, 3.9, 2.6), lamp(-0.8, 1.4, -3.4, 0.9, "#ff3b20"), lamp(0.8, 1.4, -3.4, 0.9, "#ff3b20"));
    const beam = new THREE.Mesh(
      new THREE.PlaneGeometry(9, 15).rotateX(-Math.PI / 2),
      new THREE.MeshBasicMaterial({ map: glow, color: "#ffdf9e", transparent: true, opacity: 0.32, blending: THREE.AdditiveBlending, depthWrite: false, fog: false }),
    );
    beam.position.set(0, 0.06, 8);
    t.add(beam);
    // The shadow map is only redrawn when a pile changes, so a truck carries its own.
    t.traverse((o) => (o.castShadow = false));
    const under = new THREE.Mesh(new THREE.PlaneGeometry(5.4, 11).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ map: glow, color: "#000000", transparent: true, opacity: 0.8, depthWrite: false }));
    under.position.y = 0.05;
    t.add(under);
    t.scale.setScalar(0.58);
    scene.add(t);
    return { t, at };
  });
  const ahead = new THREE.Vector3();
  const drive = (dt: number) => {
    for (const k of trucks) {
      k.at = (k.at + dt * 0.02) % 1;
      road.getPointAt(k.at, k.t.position);
      road.getPointAt((k.at + 0.012) % 1, ahead);
      k.t.lookAt(ahead);
    }
  };

  /* ---------- Dust ---------- */
  const dust = Array.from({ length: 14 }, (_, k) => {
    const s = lamp(0, 0, 0, 5, "#d9b48a", 0);
    (s.material as THREE.SpriteMaterial).blending = THREE.NormalBlending;
    scene.add(s);
    return { s, pile: k % 4, phase: random(), drift: random() - 0.5 };
  });
  const puff = () => {
    for (const d of dust) {
      const p = piles[d.pile]!;
      const f = (clock * 0.09 + d.phase) % 1;
      d.s.position.set(p.x + d.drift * 3 + f * 3.4, p.r * SLOPE + 0.4 + f * 1.8, p.z + d.drift * 2);
      d.s.scale.setScalar(2 + f * 5);
      d.s.material.opacity = Math.sin(f * Math.PI) * 0.1 * Math.min(1, p.rate * 2);
    }
  };

  /* ---------- Camera ---------- */
  let [w, h] = [0, 0];
  let dist = 80;
  let lean = 0;
  let lift = 0;
  let [px, py] = [0, 0];
  const wide = () => w >= 1000;
  const resize = () => {
    const stage = canvas.parentElement!;
    [w, h] = [stage.clientWidth, stage.clientHeight];
    if (!w || !h) return;
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, w * h > 1_400_000 ? 1.5 : 2));
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    // The yard is about 40 m across. On a wide screen it fills the room beside the copy; on a phone, all of it.
    const copy = root.querySelector(".hero-copy .lede")?.getBoundingClientRect().right ?? w * 0.4;
    const room = wide() ? clamp((w - copy) / w, 0.4, 0.62) : 1;
    const across = wide() ? 42.5 / room : 40.5;
    dist = across / (2 * Math.tan((camera.fov * Math.PI) / 360) * camera.aspect);
    dist = Math.max(dist, 62);
    fog.near = dist * 0.92;
    fog.far = dist * 2.15;
    if (wide()) camera.setViewOffset(w, h, -w * (0.5 - room / 2), h * 0.075, w, h);
    else camera.clearViewOffset();
    camera.updateProjectionMatrix();
    frame.poke();
  };
  const aim = new THREE.Vector3();
  const look = (dt: number) => {
    lean = mix(lean, px, Math.min(1, dt * 2.2));
    lift = mix(lift, py, Math.min(1, dt * 2.2));
    const swing = (reduced ? 0 : Math.sin(clock * 0.09) * 0.055) + lean * 0.075;
    const tilt = 0.168 + lift * 0.02;
    camera.position.set(Math.sin(swing) * dist * Math.cos(tilt), Math.sin(tilt) * dist, Math.cos(swing) * dist * Math.cos(tilt));
    camera.lookAt(aim.set(0, wide() ? 3.2 : 3.4, 0));
  };
  const spot = new THREE.Vector3();
  const pins = () => {
    piles.forEach((p, i) => {
      spot.set(p.x, p.head.y + 0.9, p.z).project(camera);
      const x = (spot.x * 0.5 + 0.5) * w;
      const y = (-spot.y * 0.5 + 0.5) * h;
      place(i, x, y, h * (i === 1 || i === 2 ? 0.035 : 0.055));
    });
  };

  let first = true;
  let moved = true;
  const frame = loop(root, (dt) => {
    if (!w) return;
    if (!reduced) clock += dt;
    let going = false;
    for (const p of piles) {
      const k = reduced ? 1 : 1 - Math.exp(-dt * 4.5);
      p.r = mix(p.r, p.goal, k);
      p.cap = mix(p.cap, p.capGoal, k);
      if (Math.abs(p.r - p.goal) + Math.abs(p.cap - p.capGoal) > 0.004) going = true;
      seat(p);
    }
    pour();
    puff();
    drive(reduced ? 0 : dt);
    look(dt);
    // Shadows are redrawn only while something that casts one is moving.
    renderer.shadowMap.needsUpdate = going || moved;
    moved = going;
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
    moved = true;
    frame.poke();
  });

  return {
    set(made, caps) {
      const top = Math.max(...made, 1);
      piles.forEach((p, i) => {
        p.goal = radius(made[i]!);
        p.capGoal = radius(caps[i]!) * 1.07;
        p.over = Math.max(0, made[i]! - caps[i]!);
        p.rate = made[i]! < 1 ? 0 : 0.2 + 0.8 * (made[i]! / top);
        if (first) {
          p.r = p.goal;
          p.cap = p.capGoal;
        }
      });
      moved = true;
      frame.poke();
    },
  };
}
