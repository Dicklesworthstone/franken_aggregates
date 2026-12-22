/** The quarry face behind the yard: benches cut in rock, with strata across them and broken stone at their feet. */
import * as THREE from "three";
import { mix, smooth } from "./lib";

const BENCH = 3.7;
const DEPTH = 8.5;

export function quarryFace(noise: (x: number, y: number) => number, grain: THREE.Texture) {
  const rough = (x: number, y: number) => noise(x, y) * 0.62 + noise(x * 2.3 + 5, y * 2.3 + 2) * 0.38;
  const [benches, segs, rows] = [4, 460, 9];
  const [from, to] = [Math.PI * 0.985, Math.PI * 2.015];
  const beds = ["#a08d74", "#8b7a66", "#b39d7e", "#7c7063", "#a7957c", "#8f8070"].map((c) => new THREE.Color(c));
  const at: number[] = [];
  const colours: number[] = [];
  const uv: number[] = [];
  const index: number[] = [];
  const tint = new THREE.Color();
  // Rows run up each face and then back across the bench above it.
  const profile: [out: number, up: number, floor: number][] = [];
  for (let b = 0; b < benches; b++) {
    for (let r = 0; r <= rows; r++) profile.push([b * DEPTH + (r / rows) * 1.3, b + r / rows, 0]);
    profile.push([b * DEPTH + 1.3 + DEPTH * 0.5, b + 1, 1]);
  }
  for (const [out, up, floor] of profile) {
    for (let s = 0; s <= segs; s++) {
      const a = mix(from, to, s / segs);
      const along = s * 0.11;
      const bench = Math.min(benches - 1, Math.floor(up - 1e-6));
      // The whole wall wanders; each face is chipped; the top edge crumbles.
      const wander = (noise(along * 0.32, bench * 7 + 1) - 0.5) * 9;
      const chip = floor ? 0 : (rough(along * 1.05, up * 0.75 + 3) - 0.5) * 5.4;
      const within = up - bench;
      const spill = floor ? 0 : -smooth(1 - within * 3.2) * (0.6 + noise(along * 1.7, bench) * 2.4);
      const r = 44 + out + wander + chip + spill;
      const edge = within > 0.99 ? (rough(along * 0.9, bench * 5) - 0.5) * 1.5 : 0;
      at.push(Math.cos(a) * r * 1.32, up * BENCH + edge, Math.sin(a) * r * 0.86 + 1);
      uv.push(s * 0.16, up * 1.1 + floor * 0.4);
      const bed = beds[Math.floor(up * 2.2 + noise(along * 0.22, bench) * 2.2) % beds.length]!;
      const stain = 0.42 + rough(along * 0.5, up * 0.9) * 0.62;
      tint.copy(bed).multiplyScalar(floor ? 0.46 : stain * (0.72 + within * 0.28));
      colours.push(tint.r, tint.g, tint.b);
    }
  }
  for (let r = 0; r + 1 < profile.length; r++) {
    for (let s = 0; s < segs; s++) {
      const a = r * (segs + 1) + s;
      const b = a + segs + 1;
      index.push(a, b, a + 1, b, b + 1, a + 1);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colours, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(index);
  g.computeVertexNormals();
  return new THREE.Mesh(g, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, side: THREE.DoubleSide, bumpMap: grain, bumpScale: 4 }));
}
