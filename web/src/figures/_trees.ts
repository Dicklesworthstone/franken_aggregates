/**
 * The two trees that stand around a Carolina Piedmont quarry, grown to their field marks.
 *
 * Loblolly pine, Pinus taeda (USDA Silvics of North America, vol. 1): 27 to 34 m on a straight stem,
 * clear for about half its height, an open rounded crown, needles 15 to 23 cm long in bundles of three
 * crowded toward the ends of the shoots.
 * White oak, Quercus alba (vol. 2): 24 to 30 m, a short stout stem, limbs that leave it nearly level,
 * pale scaly bark, leaves 13 to 22 cm long with seven to nine rounded lobes.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { clad, type Bakery } from "./_matter";
import { breathe, rng } from "./lib";

type Species = "pine" | "oak";
const V = THREE.Vector3;

/* ---------- Leaves, drawn from their measurements ---------- */
const drawn = (size: number, draw: (ctx: CanvasRenderingContext2D) => void, lit: THREE.WebGLRenderer) => {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext("2d")!;
  draw(ctx);
  // Colour runs on under the clear parts, so that small copies do not grow a dark rim.
  const image = ctx.getImageData(0, 0, size, size);
  const sum = [0, 0, 0, 0];
  for (let i = 0; i < image.data.length; i += 4) if (image.data[i + 3]! > 128) for (let k = 0; k < 4; k++) sum[k]! += k < 3 ? image.data[i + k]! : 1;
  for (let i = 0; i < image.data.length; i += 4) if (image.data[i + 3]! < 24) for (let k = 0; k < 3; k++) image.data[i + k] = sum[k]! / (sum[3]! || 1);
  ctx.putImageData(image, 0, 0);
  const t = new THREE.CanvasTexture(canvas);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = Math.min(8, lit.capabilities.getMaxAnisotropy());
  t.premultiplyAlpha = false;
  return t;
};

/** The end of a pine shoot, 0.62 m across: bundles of three needles, thickest toward the tip. */
function needles(ctx: CanvasRenderingContext2D) {
  const size = ctx.canvas.width;
  const random = rng(31);
  const cm = size / 62;
  ctx.lineCap = "round";
  // The shoot runs up the card.
  ctx.strokeStyle = "#5d4530";
  ctx.lineWidth = 1.1 * cm;
  ctx.beginPath();
  ctx.moveTo(size / 2, size);
  ctx.lineTo(size / 2, size * 0.42);
  ctx.stroke();
  for (let i = 0; i < 118; i++) {
    // Along the shoot from its base to its tip; needles last two or three years, so the base is thin.
    const u = random() ** 0.62;
    const y = size * (0.96 - 0.54 * u);
    const side = random() < 0.5 ? -1 : 1;
    // Angle from the shoot: wide below, closing toward the tip.
    const open = (1.32 - u * 0.9) * (0.3 + random() * 0.95) * side;
    const long = (15 + random() * 8) * cm * (0.62 + 0.38 * random());
    const old = random() < 0.12 * (1 - u);
    const light = 0.62 + 0.5 * random();
    const tone = old ? [168, 134, 74] : [92 + 40 * u, 122 + 34 * u, 50 + 10 * u];
    for (let n = 0; n < 3; n++) {
      const a = open + (n - 1) * 0.055 + (random() - 0.5) * 0.05;
      const sag = 0.16 * long * Math.abs(Math.sin(a));
      const [dx, dy] = [Math.sin(a) * long, -Math.cos(a) * long];
      ctx.strokeStyle = `rgb(${tone.map((c) => Math.round(c * light)).join()})`;
      ctx.lineWidth = Math.max(1.25, 0.17 * cm);
      ctx.beginPath();
      ctx.moveTo(size / 2, y);
      ctx.quadraticCurveTo(size / 2 + dx * 0.55, y + dy * 0.55, size / 2 + dx, y + dy + sag);
      ctx.stroke();
    }
  }
}

/** One white-oak leaf: tapered at the stalk, widest past the middle, lobes with round tips. */
function oakLeaf(ctx: CanvasRenderingContext2D, long: number, lobes: number, tone: number[], random: () => number) {
  const half = (t: number) => {
    const body = Math.sin(Math.PI * Math.min(1, t * 0.94 + 0.03) ** 1.35) * 0.27;
    // Sinuses cut about half way to the midrib.
    const wave = 0.5 + 0.5 * Math.cos(2 * Math.PI * (t * (lobes / 2) - 0.34));
    return long * body * (0.46 + 0.6 * wave ** 0.62);
  };
  const outline = () => {
    ctx.beginPath();
    ctx.moveTo(0, 0);
    for (let i = 0; i <= 40; i++) ctx.lineTo(half(i / 40), -long * (i / 40) - half(i / 40) * 0.28);
    for (let i = 40; i >= 0; i--) ctx.lineTo(-half(Math.min(1, i / 40 + 0.02)), -long * (i / 40) - half(i / 40) * 0.28);
    ctx.closePath();
  };
  outline();
  const shade = ctx.createLinearGradient(-long * 0.3, 0, long * 0.3, 0);
  const css = (k: number) => `rgb(${tone.map((c) => Math.round(Math.min(255, c * k))).join()})`;
  const lean = random() < 0.5 ? 1 : -1;
  shade.addColorStop(0, css(1 + 0.1 * lean));
  shade.addColorStop(0.49, css(1 + 0.02 * lean));
  shade.addColorStop(0.51, css(1 - 0.12 * lean));
  shade.addColorStop(1, css(1 - 0.05 * lean));
  ctx.fillStyle = shade;
  ctx.fill();
  ctx.strokeStyle = css(1.32);
  ctx.lineWidth = Math.max(0.7, long * 0.012);
  ctx.beginPath();
  ctx.moveTo(0, long * 0.08);
  ctx.lineTo(0, -long);
  for (let i = 1; i <= lobes / 2; i++) {
    const t = (i - 0.1) / (lobes / 2 + 0.4);
    for (const s of [-1, 1]) {
      ctx.moveTo(0, -long * (t - 0.09));
      ctx.lineTo(s * half(t) * 0.82, -long * (t + 0.05));
    }
  }
  ctx.stroke();
}
/** A leafy oak branchlet, 1.15 m across: leaves crowd at the twig ends and leave gaps between twigs. */
function oakSpray(ctx: CanvasRenderingContext2D) {
  const size = ctx.canvas.width;
  const random = rng(77);
  const cm = size / 115;
  ctx.strokeStyle = "#75665a";
  ctx.lineCap = "round";
  const buds: [number, number, number][] = [];
  const grow = (x: number, y: number, a: number, long: number, wide: number, depth: number) => {
    ctx.lineWidth = Math.max(1, wide);
    ctx.beginPath();
    ctx.moveTo(x, y);
    const [ex, ey] = [x + Math.sin(a) * long, y - Math.cos(a) * long];
    ctx.lineTo(ex, ey);
    ctx.stroke();
    if (depth < 2) {
      const forks = depth ? 3 : 7;
      for (let i = 0; i < forks; i++) {
        const t = 0.25 + (0.72 * (i + random() * 0.6)) / forks;
        grow(x + (ex - x) * t, y + (ey - y) * t, a + (i % 2 ? 1 : -1) * (0.55 + random() * 0.55), long * (depth ? 0.42 : 0.52) * (1.1 - t * 0.45), wide * 0.55, depth + 1);
      }
    }
    if (depth) for (let i = 0; i < 4; i++) buds.push([ex - Math.sin(a) * i * 1.6 * cm, ey + Math.cos(a) * i * 1.6 * cm, a + (random() - 0.5) * 2.5]);
  };
  grow(size / 2, size, 0, 78 * cm, 1.2 * cm, 0);
  for (const [i, [x, y, a]] of buds.entries()) {
    ctx.save();
    ctx.translate(x, y);
    ctx.rotate(a);
    // Seen at any tilt, so most look narrower than they are.
    ctx.scale(0.55 + random() * 0.45, 0.7 + random() * 0.3);
    const k = 0.66 + 0.46 * (i / buds.length) * (0.6 + 0.6 * random());
    const turned = random() < 0.06;
    const tone = turned ? [150, 122, 58] : [92 + random() * 24, 122 + random() * 20, 50 + random() * 14];
    oakLeaf(ctx, (12 + random() * 6) * cm, 7 + 2 * Math.floor(random() * 2), tone.map((c) => c * k), random);
    ctx.restore();
  }
}

/* ---------- Wood ---------- */
interface Limb {
  at: THREE.Vector3[];
  r: number[];
}
/** A tapering tube through points, with bark that keeps its scale. */
function tube(limb: Limb, sides: number): THREE.BufferGeometry {
  const { at, r } = limb;
  const n = at.length;
  const [pos, normal, index]: [number[], number[], number[]] = [[], [], []];
  const side = new V(1, 0, 0);
  for (let i = 0; i < n; i++) {
    const along = new V().subVectors(at[Math.min(n - 1, i + 1)]!, at[Math.max(0, i - 1)]!).normalize();
    if (Math.abs(along.dot(side)) > 0.95) side.set(0, 0, 1);
    side.addScaledVector(along, -along.dot(side)).normalize();
    const up = new V().crossVectors(along, side);
    for (let s = 0; s < sides; s++) {
      const a = (s / sides) * Math.PI * 2;
      const out = side.clone().multiplyScalar(Math.cos(a)).addScaledVector(up, Math.sin(a));
      normal.push(out.x, out.y, out.z);
      out.multiplyScalar(r[i]!).add(at[i]!);
      pos.push(out.x, out.y, out.z);
      if (i < n - 1) {
        const [p, q] = [i * sides + s, i * sides + ((s + 1) % sides)];
        index.push(p, q, p + sides, q, q + sides, p + sides);
      }
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  g.setIndex(index);
  return g;
}

interface Tuft {
  at: THREE.Vector3;
  along: THREE.Vector3;
  size: number;
}
interface Grown {
  height: number;
  limbs: { limb: Limb; sides: number }[];
  tufts: Tuft[];
  middle: THREE.Vector3;
}
const level = (a: number, pitch: number) => new V(Math.cos(a) * Math.cos(pitch), Math.sin(pitch), Math.sin(a) * Math.cos(pitch));

function pine(seed: number): Grown {
  const random = rng(seed * 101 + 3);
  const height = 24 + random() * 7;
  const limbs: Grown["limbs"] = [];
  const tufts: Tuft[] = [];
  const base = 0.19 + random() * 0.05;
  // A little sweep, as wind and light give every stem.
  const [bx, bz, bp] = [(random() - 0.5) * 0.7, (random() - 0.5) * 0.7, random() * 6];
  const stem = (t: number) => new V(bx * Math.sin(t * 3.1 + bp) * t, height * t, bz * Math.sin(t * 2.7 + bp) * t);
  const thick = (t: number) => base * (1.55 * Math.exp(-t * 26) + (1 - t) ** 0.72 * 0.98 + 0.02);
  const steps = [0, 0.008, 0.02, 0.045, 0.1, 0.18, 0.28, 0.4, 0.52, 0.64, 0.76, 0.87, 0.95, 1];
  limbs.push({ limb: { at: steps.map(stem), r: steps.map(thick) }, sides: 12 });
  const clear = 0.46 + random() * 0.1;
  // Dead stubs below the live crown.
  for (let i = 0; i < 5; i++) {
    const t = clear - 0.03 - random() * 0.16;
    const d = level(random() * 6.28, 0.1);
    limbs.push({ limb: { at: [stem(t), stem(t).addScaledVector(d, 0.4 + random() * 0.8)], r: [0.028, 0.008] }, sides: 4 });
  }
  let turn = random() * 6.28;
  const count = 58;
  for (let i = 0; i < count; i++) {
    const u = (i + random() * 0.7) / count;
    const t = clear + (0.985 - clear) * u;
    turn += 2.4 + (random() - 0.5) * 0.8;
    // Widest a third of the way up the crown; low limbs level or drooping, high ones reaching up.
    const long = height * 0.17 * (0.34 + 0.66 * Math.sin(Math.PI * Math.min(1, (u + 0.24) * 0.74)) ** 0.8) * (0.65 + random() * 0.55);
    const pitch = -0.12 + u * 0.95 + (random() - 0.5) * 0.25;
    const from = stem(t);
    const at: THREE.Vector3[] = [];
    const r: number[] = [];
    const d = level(turn, pitch);
    for (let k = 0; k <= 5; k++) {
      const s = k / 5;
      const p = from.clone().addScaledVector(d, long * s);
      p.y += (-0.1 * s + 0.2 * s * s) * long;
      p.x += Math.sin(s * 5 + i) * 0.05 * long * s;
      p.z += Math.cos(s * 4.2 + i * 2) * 0.05 * long * s;
      at.push(p);
      r.push(Math.max(0.011, 0.014 * long * (1 - s * 0.86) * (0.8 + 0.4 * (1 - u))));
    }
    limbs.push({ limb: { at, r }, sides: 5 });
    // Shoots along the outer half, turned up at their ends.
    const shoots = Math.round(8 + long * 4.2);
    for (let k = 0; k < shoots; k++) {
      const s = 0.36 + 0.64 * ((k + random()) / shoots);
      const j = Math.min(4, Math.floor(s * 5));
      const p = at[j]!.clone().lerp(at[j + 1]!, s * 5 - j);
      const off = level(turn + (random() - 0.5) * 2.6, 0.15 + random() * 0.6);
      const reach = (0.25 + random() * 0.75) * (1.15 - s * 0.55);
      const tip = p.clone().addScaledVector(off, reach);
      if (reach > 0.4) limbs.push({ limb: { at: [p, tip], r: [0.011, 0.006] }, sides: 3 });
      tufts.push({ at: tip, along: off.clone().add(new V(0, 0.55, 0)).normalize(), size: 0.5 + random() * 0.26 });
      if (random() < 0.75) tufts.push({ at: p.clone().lerp(tip, 0.45), along: level(turn + (random() - 0.5) * 3.4, 0.5), size: 0.46 + random() * 0.22 });
    }
    const end = at[5]!;
    for (let k = 0; k < 3; k++) tufts.push({ at: end, along: level(turn + (k - 1) * 0.8, 0.45 + random() * 0.3), size: 0.6 + random() * 0.3 });
  }
  for (let k = 0; k < 6; k++) tufts.push({ at: stem(1), along: level(k * 1.05, 0.9), size: 0.75 });
  return { height, limbs, tufts, middle: new V(0, height * (clear + 0.34 * (1 - clear)), 0) };
}

function oak(seed: number): Grown {
  const random = rng(seed * 211 + 17);
  const height = 19 + random() * 5;
  const limbs: Grown["limbs"] = [];
  const tufts: Tuft[] = [];
  const middle = new V(0, height * 0.58, 0);
  const [wide, tall] = [height * 0.45, height * 0.44];
  /** How far a point is through the crown's outline: 1 at its skin. */
  const within = (p: THREE.Vector3) => Math.hypot(p.x / wide, (p.y - middle.y) / tall, p.z / wide);
  const grow = (from: THREE.Vector3, dir: THREE.Vector3, long: number, r: number, depth: number) => {
    const at = [from.clone()];
    const rs = [r];
    const d = dir.clone();
    const p = from.clone();
    const n = depth < 2 ? 7 : 4;
    const kids: [THREE.Vector3, THREE.Vector3, number, number][] = [];
    for (let k = 1; k <= n; k++) {
      // White-oak limbs kink where old leaders died back.
      const kink = depth === 0 ? 0.1 : 0.34;
      d.x += (random() - 0.5) * kink;
      d.z += (random() - 0.5) * kink;
      d.y += (random() - 0.45) * kink + (depth === 0 ? 0 : 0.05);
      d.normalize();
      p.addScaledVector(d, long / n);
      const s = k / n;
      const here = r * (1 - s * (depth === 0 ? 0.52 : 0.72));
      at.push(p.clone());
      rs.push(here);
      if (within(p) > 1.02) break;
      const from = depth === 0 ? 0.4 : 0.22;
      if (depth < 3 && s > from) {
        const forks = depth === 0 ? 2 : 1 + (random() < 0.62 ? 1 : 0);
        for (let f = 0; f < forks; f++) {
          const round = random() * 6.28;
          const side = new V(Math.cos(round), 0.2 + (random() - 0.35) * 0.5 + (depth === 0 ? s * 0.75 : 0), Math.sin(round)).normalize();
          const lean = d.clone().multiplyScalar(depth === 0 ? 0.25 : 0.75).add(side).normalize();
          kids.push([p.clone(), lean, long * (depth === 0 ? 0.62 + random() * 0.18 : 0.5 + random() * 0.24), here * (depth === 0 ? 0.62 : 0.6)]);
        }
      }
    }
    limbs.push({ limb: { at, r: rs }, sides: [14, 8, 5, 3][depth]! });
    for (const [a, b, c, e] of kids) grow(a, b, c, Math.max(0.012, e), depth + 1);
    if (depth >= 2) {
      const last = at[at.length - 1]!;
      const many = depth === 3 ? 5 : 3;
      for (let k = 0; k < many; k++) {
        const j = 1 + Math.floor(random() * (at.length - 1));
        const q = k ? at[j]! : last;
        const out = q.clone().sub(middle).normalize();
        tufts.push({ at: q.clone(), along: out.add(new V((random() - 0.5) * 1.7, (random() - 0.25) * 1.1, (random() - 0.5) * 1.7)).normalize(), size: 1.0 + random() * 0.55 });
      }
    }
  };
  const base = 0.36 + random() * 0.09;
  // Root flare, then the stem.
  limbs.push({ limb: { at: [new V(0, -0.15, 0), new V(0, 0.12, 0), new V(0, 0.5, 0), new V(0, 1.2, 0)], r: [base * 1.9, base * 1.5, base * 1.16, base] }, sides: 14 });
  grow(new V(0, 1.1, 0), new V((random() - 0.5) * 0.1, 1, (random() - 0.5) * 0.1).normalize(), height * 0.72, base, 0);
  return { height, limbs, tufts, middle };
}

/** Two crossed cards for each tuft, shaded as part of the whole crown rather than as flat paper. */
function foliage(tree: Grown, species: Species, seed: number): THREE.BufferGeometry {
  const random = rng(seed + 900);
  const [pos, normal, uv, colour, index]: [number[], number[], number[], number[], number[]] = [[], [], [], [], []];
  const crown = Math.max(...tree.tufts.map((t) => t.at.distanceTo(tree.middle)));
  for (const t of tree.tufts) {
    const side = new V(random() - 0.5, random() - 0.5, random() - 0.5).cross(t.along).normalize();
    const out = t.at.clone().sub(tree.middle);
    // Leaves deep in the crown get less sky.
    const deep = Math.min(1, out.length() / crown);
    const shade = 0.5 + 0.5 * deep ** 1.6;
    out.normalize();
    for (let k = 0; k < 2; k++) {
      const s = k ? new V().crossVectors(t.along, side) : side.clone();
      const face = new V().crossVectors(s, t.along);
      const start = pos.length / 3;
      for (const [x, y] of [[-0.5, -0.12], [0.5, -0.12], [0.5, 0.88], [-0.5, 0.88]] as const) {
        const p = t.at.clone().addScaledVector(s, x * t.size).addScaledVector(t.along, y * t.size);
        pos.push(p.x, p.y, p.z);
        const n = out.clone().multiplyScalar(1.1).addScaledVector(face, face.dot(out) < 0 ? -0.5 : 0.5).addScaledVector(s, x * 0.7).normalize();
        normal.push(n.x, n.y, n.z);
        uv.push(x + 0.5, y + 0.12);
        const tint = shade * (0.92 + random() * 0.16);
        colour.push(tint, tint, tint);
      }
      index.push(start, start + 1, start + 2, start, start + 2, start + 3);
    }
  }
  void species;
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colour, 3));
  g.setIndex(index);
  return g;
}

/* ---------- A stand of trees ---------- */
export interface Stand {
  group: THREE.Group;
  /** Bends every crown: the wind's push, in metres at the top of a 25 m tree, and the time. */
  sway(x: number, z: number, time: number): void;
}
export interface Planted {
  species: Species;
  x: number;
  y: number;
  z: number;
  /** Against a full-grown tree. */
  size?: number;
}

const bend = { push: { value: new THREE.Vector2() }, time: { value: 0 } };
const BEND = `
  #ifdef USE_INSTANCING
    vec3 rootAt = instanceMatrix[3].xyz;
  #else
    vec3 rootAt = vec3(0.);
  #endif
  float up = clamp(transformed.y / 25., 0., 1.4);
  float gust = .75 + .45 * sin(time * .9 + rootAt.x * .11 + rootAt.z * .07) + .2 * sin(time * 2.3 + rootAt.x * .37);
  transformed.xz += push * up * up * gust;
  #ifdef FLUTTER
    transformed += normal * .035 * length(push) * sin(time * 5. + dot(position, vec3(2.1, 1.7, 2.9)));
  #endif`;
const breeze = (m: THREE.Material, leaf: boolean) => {
  const before = m.onBeforeCompile.bind(m);
  m.onBeforeCompile = (shader, r) => {
    before(shader, r);
    Object.assign(shader.uniforms, bend);
    shader.vertexShader = `${leaf ? "#define FLUTTER\n" : ""}uniform vec2 push; uniform float time;\n${shader.vertexShader.replace("#include <begin_vertex>", `#include <begin_vertex>\n${BEND}`)}`;
    if (leaf) {
      // Sun through a leaf: warmer and greener than sun off it.
      shader.fragmentShader = shader.fragmentShader.replace(
        "#include <lights_fragment_end>",
        `#include <lights_fragment_end>
        #if NUM_DIR_LIGHTS > 0
          float through = pow(max(0., dot(normalize(vViewPosition), -directionalLights[0].direction)), 3.) * .9 + max(0., -dot(normal, directionalLights[0].direction)) * .45;
          reflectedLight.directDiffuse += through * directionalLights[0].color * diffuseColor.rgb * vec3(1.05, 1.12, .55) * .32 * shadowOf;
        #endif`,
      ).replace(
        "#include <alphatest_fragment>",
        // Averaging a spray of leaves thins it, so smaller copies of the picture are thickened to keep the same cover.
        `vec2 across = vMapUv * vec2(textureSize(map, 0));
        float level = max(0., .5 * log2(max(dot(dFdx(across), dFdx(across)), dot(dFdy(across), dFdy(across)))));
        diffuseColor.a = min(1., diffuseColor.a * (1. + level * .3));
        #include <alphatest_fragment>`,
      ).replace("#include <lights_fragment_begin>", `#include <lights_fragment_begin>
        float shadowOf = 1.;
        #if defined(USE_SHADOWMAP) && NUM_DIR_LIGHT_SHADOWS > 0
          shadowOf = getShadow(directionalShadowMap[0], directionalLightShadows[0].shadowMapSize, directionalLightShadows[0].shadowIntensity, directionalLightShadows[0].shadowBias, directionalLightShadows[0].shadowRadius, vDirectionalShadowCoord[0]);
        #endif`);
    }
  };
  const key = m.customProgramCacheKey.bind(m);
  m.customProgramCacheKey = () => `${key()}-breeze-${leaf}`;
  return m;
};

/** What is grown once and stands in every scene on the page: each renderer sends its own copy to the graphics card. */
const sprays = new Map<string, THREE.Texture>();
const stock = new Map<string, { wood: THREE.BufferGeometry; leaves: THREE.BufferGeometry }>();
function spray(species: Species, light: boolean, renderer: THREE.WebGLRenderer) {
  const key = `${species}-${light}`;
  const known = sprays.get(key) ?? drawn(light ? 512 : 1024, species === "pine" ? needles : oakSpray, renderer);
  sprays.set(key, known);
  return known;
}
async function raise(species: Species, k: number, light: boolean) {
  const key = `${species}-${k}-${light}`;
  const known = stock.get(key);
  if (known) return known;
  const tree = species === "pine" ? pine(k + 1) : oak(k + 1);
  await breathe();
  if (light) tree.tufts = tree.tufts.filter((_, i) => i % 2 === 0).map((t) => ({ ...t, size: t.size * 1.3 }));
  const limbs: THREE.BufferGeometry[] = [];
  for (const { limb, sides } of tree.limbs) {
    limbs.push(tube(limb, sides));
    await breathe();
  }
  const wood = mergeGeometries(limbs)!;
  await breathe();
  const made = { wood, leaves: foliage(tree, species, k) };
  stock.set(key, made);
  await breathe();
  return made;
}

/** Grows a few of each species and plants copies. `light` halves the leaves for small screens. */
export async function forest(renderer: THREE.WebGLRenderer, bake: Bakery, planted: Planted[], light = false, kinds = 3): Promise<Stand> {
  const group = new THREE.Group();
  const bark = {
    pine: breeze(clad(bake.get("bark"), { tiles: 0.55, color: "#c8b19d" }), false),
    oak: breeze(clad(bake.get("scales"), { tiles: 0.9, color: "#8d877c" }), false),
  };
  const leaf = {} as Record<Species, THREE.Material>;
  for (const name of ["pine", "oak"] as const) {
    if (!planted.some((p) => p.species === name)) continue;
    await breathe();
    leaf[name] = breeze(
      new THREE.MeshStandardMaterial({ map: spray(name, light, renderer), alphaTest: 0.36, alphaToCoverage: true, side: THREE.DoubleSide, roughness: 0.72, vertexColors: true, envMapIntensity: 1.35 }),
      true,
    );
  }
  const spin = rng(4242);
  for (const species of ["pine", "oak"] as const) {
    const mine = planted.filter((p) => p.species === species);
    for (let k = 0; k < kinds; k++) {
      const spots = mine.filter((_, i) => i % kinds === k);
      if (!spots.length) continue;
      const { wood, leaves } = await raise(species, k, light);
      const parts = [new THREE.InstancedMesh(wood, bark[species], spots.length), new THREE.InstancedMesh(leaves, leaf[species], spots.length)];
      const m = new THREE.Matrix4();
      const q = new THREE.Quaternion();
      spots.forEach((p, i) => {
        const size = (p.size ?? 1) * (0.88 + spin() * 0.24);
        m.compose(new V(p.x, p.y - 0.1, p.z), q.setFromAxisAngle(new V(0, 1, 0), spin() * 6.28), new V(size, size, size));
        for (const part of parts) part.setMatrixAt(i, m);
      });
      for (const part of parts) {
        part.castShadow = part.receiveShadow = true;
        part.computeBoundingSphere();
        group.add(part);
      }
      // Shadows need the holes between the leaves too.
      parts[1]!.customDepthMaterial = breeze(new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking, map: (leaf[species] as THREE.MeshStandardMaterial).map, alphaTest: 0.36 }), false);
    }
  }
  return {
    group,
    sway(x, z, time) {
      bend.push.value.set(x, z);
      bend.time.value = time;
    },
  };
}
