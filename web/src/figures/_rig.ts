/**
 * Highway trucks, part by part: a conventional day cab with a set-forward steer axle, and either an
 * aluminium end-dump trailer or a steel dump body. Metres; x runs back from the steer axle, y up
 * from the road, z toward the driver's side. 11R22.5 tyres on ten-stud hub-piloted wheels, frame
 * rails 34 inches apart, 102 inches over the tyres.
 *
 * Nothing here decides how the truck rides. `pose` takes the body and axle movement that
 * frankensim's vehicle model works out, and the springs, bags and tyres are drawn to match it.
 */
import * as THREE from "three";
import { breathe } from "./lib";
import { heapOn } from "./_load";
import { clad, type Bakery } from "./_matter";
import { bar, beam, bolt, creased, join, Kit, plain, plate, ring, slab, turned, type G } from "./_parts";

type P2 = readonly [number, number];
export type RigFinish = "paint" | "trim" | "chrome" | "alloy" | "frame" | "glass" | "rubber" | "black" | "lamp" | "amber" | "red" | "stop" | "tape" | "grey";
export type RigFinishes = Record<RigFinish, THREE.Material>;
const { PI } = Math;
export const TYRE = 0.522;

export function rigFinishes(bake: Bakery, colour = "#e8e4da", small = false): RigFinishes {
  const s = small ? 512 : 1024;
  const glow = (c: string, k: number) => new THREE.MeshStandardMaterial({ color: c, emissive: c, emissiveIntensity: k, roughness: 0.3 });
  return {
    paint: new THREE.MeshPhysicalMaterial({ color: colour, roughness: 0.34, clearcoat: 1, clearcoatRoughness: 0.08, envMapIntensity: 1.1 }),
    trim: new THREE.MeshPhysicalMaterial({ color: "#22423a", roughness: 0.36, clearcoat: 1, clearcoatRoughness: 0.1 }),
    chrome: new THREE.MeshStandardMaterial({ color: "#f1f3f5", metalness: 1, roughness: 0.07 }),
    alloy: clad(bake.get("machined", s), { color: "#dfe3e6", metalness: 1, tiles: 0.55, dust: 0.22, dustColour: "#9c9181" }),
    frame: clad(bake.get("paint", s), { color: "#191a1c", tiles: 0.8, dust: 0.5, dustColour: "#8d8271" }),
    glass: new THREE.MeshPhysicalMaterial({ color: "#0c1418", metalness: 0.1, roughness: 0.04, clearcoat: 1, envMapIntensity: 1.5 }),
    rubber: clad(bake.get("rubber", s), { tiles: 1.4, dust: 0.18, dustColour: "#7f7565", fixed: false, color: "#c9c6c2" }),
    black: new THREE.MeshStandardMaterial({ color: "#141416", roughness: 0.62, metalness: 0.15 }),
    grey: clad(bake.get("steel", s), { color: "#6f7274", metalness: 0.6, tiles: 1.2, dust: 0.35, fixed: false }),
    lamp: glow("#fff1d2", 1.1),
    amber: glow("#ff9a24", 1.2),
    red: glow("#d3140c", 0.7),
    stop: glow("#d3140c", 0.7),
    tape: new THREE.MeshStandardMaterial({ color: "#e9e9ea", roughness: 0.35, metalness: 0.2 }),
  };
}

/** A skin through rounded frames set along x. Each frame: x, bottom, top, half widths there, corner radius. */
export type Station = readonly [x: number, y0: number, y1: number, w0: number, w1: number, r: number];
export function loft(stations: readonly Station[], crease = 0.6, around = 6): G {
  const frame = ([x, y0, y1, w0, w1, r]: Station) => {
    const out: [number, number, number][] = [];
    const corner = (cy: number, cz: number, from: number) => {
      for (let i = 0; i <= around; i++) {
        const a = from + (i / around) * (PI / 2);
        out.push([x, cy + Math.sin(a) * r, cz + Math.cos(a) * r]);
      }
    };
    corner(y1 - r, w1 - r, 0);
    corner(y1 - r, -w1 + r, PI / 2);
    corner(y0 + r, -w0 + r, PI);
    corner(y0 + r, w0 - r, PI * 1.5);
    return out;
  };
  const rows = stations.map(frame);
  const at: number[] = [];
  const n = rows[0]!.length;
  for (let i = 0; i + 1 < rows.length; i++) {
    for (let k = 0; k < n; k++) {
      const [a, b, c, d] = [rows[i]![k]!, rows[i + 1]![k]!, rows[i + 1]![(k + 1) % n]!, rows[i]![(k + 1) % n]!];
      at.push(...a, ...c, ...d, ...a, ...b, ...c);
    }
  }
  for (const [row, way] of [[rows[0]!, 1], [rows.at(-1)!, -1]] as const) {
    for (let k = 1; k + 1 < n; k++) at.push(...row[0]!, ...(way > 0 ? row[k]! : row[k + 1]!), ...(way > 0 ? row[k + 1]! : row[k]!));
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.computeVertexNormals();
  return plain(creased(g, crease));
}
/** A tube through points. */
export const tube = (points: readonly (readonly [number, number, number])[], r: number, round = 10): G =>
  plain(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(points.map((p) => new THREE.Vector3(...p)), false, "catmullrom", 0.12), Math.max(8, points.length * 10), r, round));
const both = (make: (s: 1 | -1) => G | G[]): G[] => [make(1), make(-1)].flat();
/** A panel on the side of the truck: an outline in x and y, at a distance from the middle. */
const panel = (outline: readonly P2[], z: number, thick: number) => plate(outline, thick, z, [], Math.min(0.004, thick * 0.3));

/* ---------- Wheels ---------- */
/** Tyre with ribs or lugs, its wheel and hub, about z, its outer face toward +z. */
function wheel(kind: "steer" | "dual"): { rubber: G; metal: G; dark: G } {
  const [R, w] = [TYRE, 0.14];
  // Tread ribs, shoulder, sidewall with its bead.
  const p: P2[] = [[0.292, -0.105], [0.31, -0.118], [0.36, -0.134], [0.43, -w], [0.478, -0.128], [0.507, -0.112]];
  for (const z of [-0.066, -0.022, 0.022, 0.066]) p.push([R, z - 0.018 - 0.004], [R, z + 0.018 + 0.004 - 0.008], [R - 0.014, z + 0.02], [R - 0.014, z + 0.024]);
  p.push([0.507, 0.112], [0.478, 0.128], [0.43, w], [0.36, 0.134], [0.31, 0.118], [0.292, 0.105]);
  const rubber: G[] = [turned(p, 72)];
  const lugs = kind === "dual" ? 46 : 0;
  for (let i = 0; i < lugs; i++) {
    for (const s of [-1, 1]) rubber.push(new THREE.BoxGeometry(0.02, 0.042, 0.052).rotateX(0.18 * s).translate(R - 0.004, 0, s * 0.088).rotateZ(((i + (s > 0 ? 0.5 : 0)) / lugs) * PI * 2));
  }
  // Rim and disc: the outer dual is dished in, the steer wheel stands out.
  const face = kind === "steer" ? 0.095 : -0.052;
  const metal: G[] = [
    turned([[0.27, -0.108], [0.302, -0.116], [0.302, -0.104], [0.276, -0.09], [0.262, 0], [0.276, 0.09], [0.302, 0.104], [0.302, 0.116], [0.286, 0.118], [0.268, 0.104], [0.25, 0.02], [0.262, -0.09], [0.27, -0.108]], 64),
  ];
  const holes = ring(0.206, 10).map(([x, y]) => [x, y, 0.029] as [number, number, number]);
  metal.push(plate(ring(0.258, 64), 0.022, face, [...holes, [0, 0, 0.11]]));
  metal.push(turned([[0.11, face - 0.012], [0.158, face - 0.012], [0.158, face + 0.016], [0.11, face + 0.016]], 48));
  // Studs, nuts, and the hub with its cap and sight glass.
  metal.push(...ring(0.1428, 10, 0, 0, PI / 10).map(([x, y]) => bolt(0.022, x, y, face + 0.013)));
  const hub = kind === "steer" ? 0.075 : 0.15;
  metal.push(turned([[0, face + hub + 0.012], [0.062, face + hub + 0.012], [0.07, face + hub], [0.074, face + 0.02], [0.112, face + 0.016], [0.112, face - 0.03]], 40));
  metal.push(...ring(0.058, 6).map(([x, y]) => bolt(0.009, x, y, face + hub + 0.004)));
  const dark: G[] = [turned([[0.09, -0.1], [0.205, -0.1], [0.21, face - 0.03], [0.09, face - 0.03]], 40)];
  return { rubber: join(rubber), metal: join(metal), dark: join(dark) };
}

/* ---------- Tractor ---------- */
/** Everything ahead of the bed that rides on the springs. */
function tractor(kit: Kit<RigFinish>, rear: number) {
  // Frame rails, crossmembers and what hangs on them.
  kit.add("frame", ...both((s) => beam([-0.72, 0.885, s * 0.405], [rear + 0.95, 0.885, s * 0.405], 0.27, "C", s > 0 ? PI : 0)));
  for (let x = 0.2; x < rear + 0.9; x += 0.85) kit.add("frame", beam([x, 0.885, -0.39], [x, 0.885, 0.39], 0.2, "C"));

  // Hood: narrow at the grille, full at the cowl.
  kit.add("paint", loft([[-0.86, 1.02, 1.62, 0.5, 0.46, 0.07], [-0.8, 0.98, 1.72, 0.52, 0.5, 0.11], [-0.3, 0.98, 1.83, 0.56, 0.55, 0.15], [0.5, 1.0, 1.935, 0.68, 0.65, 0.17], [0.94, 1.0, 1.985, 0.79, 0.76, 0.17]]));
  // Hood side vents and latches.
  for (const s of [1, -1]) {
    for (let i = 0; i < 6; i++) kit.add("black", slab(0.016, 0.24, 0.012, 0.36 + i * 0.055, 1.52, s * 0.655));
    kit.add("chrome", slab(0.05, 0.12, 0.02, 0.86, 1.3, s * 0.79), bar(0.012, 0.03, 0.86, 1.38, s * 0.79));
  }
  // Fenders: a sweep round each steer tyre, rounded over at the outer edge.
  const fender = (s: 1 | -1) => {
    const at: number[] = [];
    const rib = (a: number) => {
      const reach = 0.655 + 0.03 * Math.cos(a * 2);
      const section: [number, number][] = [[0.52, 0.0], [1.02, 0.0], [1.14, -0.015], [1.205, -0.055], [1.228, -0.11], [1.21, -0.125], [1.18, -0.07], [1.0, -0.03], [0.52, -0.03]];
      return section.map(([z, d]) => [-Math.cos(a) * (reach + d) * (a > PI / 2 ? 1.02 : 1.06), TYRE + Math.sin(a) * (reach + d), s * z]);
    };
    const steps = 34;
    const rows = Array.from({ length: steps + 1 }, (_, i) => rib(0.02 + (i / steps) * (PI * 0.97)));
    for (let i = 0; i < steps; i++) {
      for (let k = 0; k + 1 < rows[0]!.length; k++) {
        const [a, b, c, d] = [rows[i]![k]!, rows[i + 1]![k]!, rows[i + 1]![k + 1]!, rows[i]![k + 1]!];
        if (s > 0) at.push(...a, ...c, ...b, ...a, ...d, ...c);
        else at.push(...a, ...b, ...c, ...a, ...c, ...d);
      }
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.computeVertexNormals();
    return plain(creased(g, 0.7));
  };
  kit.add("paint", ...both(fender));
  // Inner wings carry the fenders to the hood, and the headlamps sit in their noses.
  kit.add("paint", ...both((s) => loft([[-0.84, 0.72, 1.2, 0.13, 0.13, 0.05], [-0.5, 0.95, 1.3, 0.17, 0.17, 0.05], [0.0, 1.13, 1.32, 0.2, 0.2, 0.05], [0.5, 1.0, 1.26, 0.2, 0.2, 0.05], [0.72, 0.7, 1.12, 0.2, 0.2, 0.05]]).translate(0, 0, s * 0.68)));
  for (const s of [1, -1]) {
    kit.add("chrome", turned([[0.06, 0], [0.112, 0], [0.118, 0.03], [0.1, 0.04], [0.096, 0.012], [0.06, 0.004]], 36).rotateY(-PI / 2).translate(-0.855, 1.08, s * 0.72), turned([[0.06, 0], [0.112, 0], [0.118, 0.03], [0.1, 0.04], [0.096, 0.012], [0.06, 0.004]], 36).rotateY(-PI / 2).translate(-0.85, 0.84, s * 0.72));
    kit.add("lamp", turned([[0, 0.03], [0.05, 0.027], [0.095, 0.012], [0.095, 0], [0, 0]], 32).rotateY(-PI / 2).translate(-0.86, 1.08, s * 0.72));
    kit.add("glass", turned([[0, 0.03], [0.05, 0.027], [0.095, 0.012], [0.095, 0], [0, 0]], 32).rotateY(-PI / 2).translate(-0.855, 0.84, s * 0.72));
    kit.add("amber", slab(0.05, 0.05, 0.13, -0.6, 1.34, s * 1.02, 0.015));
  }
  // Grille: a surround, upright bars and the badge; then bumper, hooks and plate.
  kit.add("chrome", plate([[-0.47, 1.0], [0.47, 1.0], [0.45, 1.68], [0.38, 1.745], [-0.38, 1.745], [-0.45, 1.68]], 0.05, 0).rotateY(-PI / 2).translate(-0.875, 0, 0));
  kit.add("black", slab(0.02, 0.6, 0.8, -0.905, 1.35, 0));
  for (let i = 0; i < 17; i++) kit.add("chrome", slab(0.022, 0.6, 0.014, -0.918, 1.35, -0.384 + i * 0.048));
  kit.add("chrome", loft([[-1.02, 0.42, 0.8, 1.12, 1.12, 0.03], [-0.99, 0.4, 0.82, 1.16, 1.16, 0.05], [-0.9, 0.4, 0.82, 1.2, 1.2, 0.05]]), slab(0.03, 0.05, 0.16, -0.94, 1.7, 0));
  for (const s of [1, -1]) kit.add("lamp", slab(0.02, 0.07, 0.17, -1.02, 0.6, s * 0.72, 0.012)), kit.add("black", tube([[-0.98, 0.5, s * 0.36], [-1.1, 0.5, s * 0.36], [-1.11, 0.58, s * 0.36], [-1.04, 0.6, s * 0.36]], 0.018));
  kit.add("tape", slab(0.006, 0.15, 0.3, -1.026, 0.62, 0, 0.002));
  // Radiator, seen under the hood line, and the sump.
  kit.add("black", slab(0.1, 0.5, 0.9, -0.74, 0.86, 0), slab(1.5, 0.4, 0.6, 0.3, 0.82, 0));

  // Cab: floor to roof, narrowing upward, with the windshield laid back between two posts.
  const [cowl, wall] = [0.93, 2.32];
  kit.add("paint", loft([[cowl, 0.98, 1.99, 0.93, 0.93, 0.07], [cowl + 0.08, 0.96, 2.02, 0.99, 0.985, 0.06], [wall - 0.05, 0.96, 2.02, 1.01, 1.0, 0.06], [wall, 0.97, 2.0, 0.99, 0.98, 0.06]]));
  const upper: Station[] = [[1.36, 1.95, 2.78, 0.975, 0.86, 0.06], [1.46, 1.95, 2.9, 0.985, 0.88, 0.09], [wall - 0.4, 1.95, 2.96, 0.99, 0.89, 0.11], [wall - 0.05, 1.95, 2.94, 0.99, 0.89, 0.11], [wall, 1.95, 2.9, 0.975, 0.87, 0.1]];
  kit.add("paint", loft(upper));
  const pane = (corners: readonly (readonly [number, number, number])[], finish: RigFinish, out: number) => {
    const [a, b, c] = corners.map((p) => new THREE.Vector3(...p)) as [THREE.Vector3, THREE.Vector3, THREE.Vector3];
    const n = b.clone().sub(a).cross(c.clone().sub(a)).normalize();
    const mid = corners.reduce((m, p) => m.add(new THREE.Vector3(...p)), new THREE.Vector3()).divideScalar(corners.length);
    const at: number[] = [];
    const front = corners.map((p) => new THREE.Vector3(...p).sub(mid).multiplyScalar(finish === "glass" ? 0.955 : 1).add(mid).addScaledVector(n, out));
    for (let i = 1; i + 1 < front.length; i++) at.push(...front[0]!.toArray(), ...front[i]!.toArray(), ...front[i + 1]!.toArray());
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.computeVertexNormals();
    kit.add(finish, g);
  };
  // Two flat windshield halves in their rubber.
  for (const s of [1, -1]) {
    const w: [number, number, number][] = [[0.965, 2.0, s * 0.03], [1.0, 2.0, s * 0.9], [1.37, 2.74, s * 0.8], [1.34, 2.76, s * 0.03]];
    const order = s > 0 ? w : [...w].reverse();
    pane(order, "black", 0.004);
    pane(order, "glass", 0.009);
  }
  // The posts and the filler behind the glass.
  kit.add("paint", loft([[0.98, 1.95, 2.0, 0.93, 0.93, 0.02], [1.36, 1.95, 2.76, 0.965, 0.85, 0.03]]));
  kit.add("black", tube([[1.0, 2.03, 0.18], [1.1, 2.22, 0.5]], 0.008, 6), tube([[1.0, 2.03, -0.62], [1.1, 2.22, -0.3]], 0.008, 6));
  // Doors: glass, vent post, seams, handle, hinge; and a rear window.
  for (const s of [1, -1]) {
    const lean = (y: number) => s * (0.987 - (y - 2.0) * 0.112 + 0.004);
    const win: [number, number, number][] = [[1.34, 2.04, lean(2.04)], [2.0, 2.04, lean(2.04)], [2.0, 2.72, lean(2.72)], [1.5, 2.72, lean(2.72)], [1.33, 2.4, lean(2.4)]];
    const order = s > 0 ? win : [...win].reverse();
    pane(order, "black", 0.004);
    pane(order, "glass", 0.008);
    kit.add("black", slab(0.02, 0.7, 0.008, 1.52, 2.37, lean(2.37) + s * 0.012).rotateX(0));
    const seam = (a: P2, b: P2, z: number) => kit.add("black", slab(Math.hypot(b[0] - a[0], b[1] - a[1]), 0.009, 0.006).rotateZ(Math.atan2(b[1] - a[1], b[0] - a[0])).translate((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, z));
    seam([1.2, 1.08], [2.06, 1.08], s * 1.006);
    seam([1.2, 1.08], [1.2, 2.0], s * 1.003);
    seam([2.06, 1.08], [2.06, 2.0], s * 1.005);
    kit.add("chrome", slab(0.15, 0.035, 0.03, 1.94, 1.86, s * 1.018, 0.01), tube([[2.17, 1.25, s * 1.0], [2.17, 1.3, s * 1.06], [2.17, 2.35, s * 1.04], [2.17, 2.4, s * 0.96]], 0.016));
    kit.add("trim", slab(1.33, 0.2, 0.008, 1.62, 1.52, s * 1.008, 0.003));
    // Mirrors on their arms, with a convex glass below.
    kit.add("chrome", tube([[1.12, 2.62, s * 0.92], [0.98, 2.6, s * 1.2], [0.98, 1.98, s * 1.2], [1.1, 1.93, s * 0.98]], 0.013), slab(0.07, 0.42, 0.19, 0.99, 2.36, s * 1.24, 0.02), slab(0.07, 0.18, 0.19, 0.99, 2.02, s * 1.24, 0.02));
    kit.add("glass", slab(0.008, 0.38, 0.16, 1.029, 2.36, s * 1.24, 0.002), slab(0.008, 0.15, 0.16, 1.029, 2.02, s * 1.24, 0.002));
    // Tank with its straps, and the steps that hang on it.
    kit.add("chrome", turned([[0, -0.6], [0.28, -0.6], [0.305, -0.57], [0.305, 0.57], [0.28, 0.6], [0, 0.6]], 48).rotateY(PI / 2).translate(1.72, 0.72, s * 0.9));
    for (const x of [1.32, 1.72, 2.12]) kit.add("grey", turned([[0.304, -0.03], [0.312, -0.03], [0.312, 0.03], [0.304, 0.03]], 48).rotateY(PI / 2).translate(x, 0.72, s * 0.9));
    for (const [y, z] of [[0.52, 1.215], [0.86, 1.16]] as const) kit.add("alloy", slab(0.66, 0.03, 0.17, 1.62, y, s * z), slab(0.02, 0.18, 0.04, 1.32, y + 0.07, s * (z - 0.05)), slab(0.02, 0.18, 0.04, 1.92, y + 0.07, s * (z - 0.05)));
    kit.add("chrome", bar(0.045, 0.03, 2.02, 1.02, 0).rotateX(0).translate(0, 0.02, s * 0.9));
    // Air cleaner on the cowl.
    kit.add("chrome", turned([[0, -0.3], [0.13, -0.3], [0.172, -0.26], [0.172, 0.18], [0.12, 0.26], [0.12, 0.3], [0, 0.3]], 40).rotateX(-PI / 2).translate(0.76, 1.56, s * 0.93), tube([[0.76, 1.3, s * 0.93], [0.72, 1.2, s * 0.8], [0.6, 1.2, s * 0.6]], 0.06));
    // Stack: guard, muffler, pipe and its turned-out tip.
    kit.add("chrome", bar(0.066, 1.25, 0, 0, 0, 24).rotateX(PI / 2).translate(2.46, 3.05, s * 0.9), tube([[2.46, 3.66, s * 0.9], [2.46, 3.74, s * 0.9], [2.53, 3.83, s * 0.9]], 0.066, 20), bar(0.125, 1.15, 0, 0, 0, 32).rotateX(PI / 2).translate(2.46, 1.86, s * 0.9));
    for (let i = 0; i < 40; i++) kit.add("black", new THREE.SphereGeometry(0.011, 5, 4).scale(1, 1, 0.35).translate(0, 0, 0.126).rotateY(s > 0 ? -0.5 + (i % 5) * 0.25 : PI - 0.5 + (i % 5) * 0.25).translate(2.46, 1.5 + Math.floor(i / 5) * 0.1, s * 0.9));
    kit.add("frame", tube([[2.46, 1.3, s * 0.9], [2.44, 1.05, s * 0.86], [2.3, 0.86, s * 0.6]], 0.06));
  }
  pane([[2.327, 2.12, 0.36], [2.327, 2.12, -0.36], [2.327, 2.56, -0.36], [2.327, 2.56, 0.36]], "black", 0.004);
  pane([[2.327, 2.12, 0.36], [2.327, 2.12, -0.36], [2.327, 2.56, -0.36], [2.327, 2.56, 0.36]], "glass", 0.008);
  // Visor, five clearance lamps, horns.
  kit.add("chrome", loft([[1.12, 2.7, 2.73, 0.86, 0.86, 0.012], [1.4, 2.83, 2.87, 0.85, 0.85, 0.012]], 0.4, 3));
  for (const z of [-0.7, -0.35, 0, 0.35, 0.7]) kit.add("amber", new THREE.SphereGeometry(0.04, 14, 8, 0, PI * 2, 0, PI / 2).scale(1.5, 0.9, 1).translate(1.55, 2.915 - Math.abs(z) * 0.03, z));
  for (const s of [1, -1]) kit.add("chrome", turned([[0.02, 0.5], [0.024, 0.1], [0.075, 0], [0.06, 0], [0.012, 0.1]], 24).rotateY(PI / 2).translate(1.5, 2.985, s * 0.5));

  // Deck plate, air and electric lines, battery and tool boxes.
  kit.add("alloy", slab(0.75, 0.02, 0.84, 2.8, 1.04, 0));
  for (const [z, c] of [[-0.12, "red"], [0, "trim"], [0.12, "black"]] as const) kit.add(c, tube([[2.36, 1.75, z], [2.62, 1.45, z * 1.4], [2.9, 1.42, z * 1.6], [3.05, 1.62, z]], 0.011, 6));
}

/** Axles, springs and brakes: they follow the wheels, not the body. */
function axle(kind: "steer" | "drive" | "trailer"): Kit<RigFinish> {
  const kit = new Kit<RigFinish>();
  if (kind === "steer") {
    kit.add("frame", beam([0, -0.1, -0.62], [0, -0.1, 0.62], 0.11), ...both((s) => tube([[0, -0.1, s * 0.6], [0, -0.03, s * 0.78], [0, 0, s * 0.92]], 0.055)));
  } else {
    kit.add("frame", bar(0.068, 1.86, 0, 0, 0, 24));
    if (kind === "drive") kit.add("frame", new THREE.SphereGeometry(0.24, 28, 20).scale(1, 1, 0.72), turned([[0, 0.3], [0.08, 0.3], [0.11, 0.2], [0.2, 0.08], [0.2, 0]], 28).rotateY(-PI / 2).translate(-0.12, 0.02, 0), ...ring(0.2, 10).map(([x, y]) => bolt(0.014).rotateY(-PI / 2).translate(-0.17, y, x)));
  }
  // Drums, chambers and slack adjusters.
  for (const s of [1, -1]) {
    kit.add("grey", turned([[0.09, -0.1], [0.205, -0.1], [0.212, -0.09], [0.212, 0.09], [0.2, 0.1], [0.09, 0.1]], 40).translate(0, 0, s * (kind === "steer" ? 0.92 : 0.72)));
    kit.add("frame", turned([[0, 0], [0.07, 0], [0.085, 0.03], [0.085, 0.14], [0.06, 0.17], [0, 0.17]], 24).rotateY(PI / 2).translate(0.15, 0.13, s * 0.45), slab(0.03, 0.16, 0.02, 0.12, 0.05, s * 0.5));
  }
  return kit;
}

/* ---------- Beds ---------- */
interface Tub {
  from: number;
  to: number;
  low: number;
  high: number;
  half: number;
}
/** Aluminium end-dump trailer: a ribbed tub on two rails, with its hoist, gate and lamps. */
function trailer(kit: Kit<RigFinish>, t: Tub, axles: readonly number[]) {
  const { from, to, low, high, half } = t;
  const long = to - from;
  // The front wall leans back over the hoist; the floor rises to the gate.
  const profile = (x: number) => Math.max(low, low + (1 - (x - from) / 0.9) * 0.75);
  const outline: P2[] = [[from, high], [from + 0.05, profile(from)], [from + 0.9, low], [to - 0.12, low], [to, high - 0.12], [to, high]];
  kit.add("alloy", ...both((s) => panel(outline, s * half, 0.012)));
  kit.add("alloy", slab(long - 0.9, 0.012, half * 2, from + 0.85 + (long - 0.9) / 2, low, 0), slab(Math.hypot(0.86, 0.75), 0.012, half * 2).rotateZ(-Math.atan2(0.75, 0.86)).translate(from + 0.47, low + 0.375, 0), slab(0.012, high - profile(from), half * 2, from + 0.02, (high + profile(from)) / 2, 0));
  // Top rail, side ribs, bottom rail with its row of rivets.
  kit.add("alloy", ...both((s) => slab(long + 0.04, 0.12, 0.09, from + long / 2, high, s * (half + 0.02), 0.012)), slab(0.09, 0.12, half * 2, from, high, 0, 0.012));
  kit.add("alloy", ...both((s) => slab(long - 1, 0.14, 0.07, from + 0.95 + (long - 1) / 2, low + 0.03, s * (half + 0.02), 0.012)));
  const ribs = Math.round(long / 0.62);
  for (let i = 1; i < ribs; i++) {
    const x = from + (i / ribs) * long;
    const foot = profile(x);
    for (const s of [1, -1]) kit.add("alloy", slab(0.085, high - foot - 0.06, 0.062, x, (high + foot) / 2, s * (half + 0.035), 0.012));
  }
  for (let x = from + 1; x < to - 0.1; x += 0.155) for (const s of [1, -1]) kit.add("grey", new THREE.SphereGeometry(0.008, 6, 4).translate(x, low + 0.06, s * (half + 0.056)));
  // Gate: hung from the top, latched at the foot, ribbed like the sides.
  kit.add("alloy", slab(0.014, high - low - 0.16, half * 2 - 0.02).rotateZ(-Math.atan2(0.12, high - low)).translate(to - 0.05, (high + low) / 2 - 0.02, 0));
  for (const y of [0.18, 0.5, 0.82]) kit.add("alloy", slab(0.07, 0.07, half * 2 - 0.04, to - 0.12 + y * 0.12 + 0.045, low + y * (high - low), 0, 0.012));
  for (const s of [1, -1]) kit.add("grey", bar(0.03, 0.12, to + 0.03, high + 0.06, s * (half - 0.04)), slab(0.14, 0.05, 0.04, to - 0.06, high + 0.06, s * (half - 0.04)), slab(0.05, 0.2, 0.05, to - 0.1, low + 0.03, s * (half + 0.02)));
  // Rails, crossmembers, the hinge at the back.
  kit.add("frame", ...both((s) => beam([from + 1.5, low - 0.16, s * 0.42], [to - 0.1, low - 0.16, s * 0.42], 0.28)));
  for (let x = from + 1.7; x < to; x += 0.9) kit.add("frame", beam([x, low - 0.14, -0.41], [x, low - 0.14, 0.41], 0.18, "C"));
  kit.add("alloy", ...Array.from({ length: Math.round(long / 0.42) }, (_, i) => beam([from + 1.1 + i * 0.42, low - 0.045, -half], [from + 1.1 + i * 0.42, low - 0.045, half], 0.07, "C")).slice(0, -3));
  kit.add("grey", bar(0.05, 1.1, to - 0.2, low - 0.1, 0));
  // Kingpin plate and gooseneck.
  kit.add("frame", slab(1.5, 0.05, 1.1, from + 0.85, low - 0.3, 0), slab(1.6, 0.2, 0.16, from + 0.85, low - 0.2, 0.42), slab(1.6, 0.2, 0.16, from + 0.85, low - 0.2, -0.42));
  // Hoist: a five-stage cylinder standing in the well at the front.
  for (const [r, h0, h1] of [[0.11, 0, 1.15], [0.095, 1.15, 1.24], [0.08, 1.24, 1.32], [0.066, 1.32, 1.4]] as const) kit.add(r === 0.11 ? "black" : "chrome", bar(r, h1 - h0, 0, 0, 0, 28).rotateX(PI / 2).translate(from - 0.17, low - 0.25 + (h0 + h1) / 2, 0));
  kit.add("grey", bar(0.04, 0.34, from - 0.17, low + 1.18, 0), slab(0.2, 0.1, 0.06, from - 0.06, low + 1.18, 0.12), slab(0.2, 0.1, 0.06, from - 0.06, low + 1.18, -0.12));
  // Landing legs, wound up, with their crank.
  const leg = from + 2.35;
  for (const s of [1, -1]) kit.add("grey", slab(0.12, 0.72, 0.12, leg, low - 0.62, s * 0.62), slab(0.09, 0.2, 0.09, leg, low - 1.02, s * 0.62), slab(0.28, 0.025, 0.26, leg, low - 1.12, s * 0.62));
  kit.add("grey", bar(0.02, 1.3, leg, low - 0.45, 0), beam([leg, low - 0.75, 0.55], [leg + 0.7, low - 0.25, 0.42], 0.05, "L"), beam([leg, low - 0.75, -0.55], [leg + 0.7, low - 0.25, -0.42], 0.05, "L"));
  // Ladder, tarp roll and its bows.
  for (const z of [0.72, 1.02]) kit.add("alloy", tube([[from - 0.06, low + 0.3, z], [from - 0.09, low + 0.35, z], [from - 0.09, high - 0.05, z], [from - 0.03, high, z]], 0.014, 8));
  for (let y = low + 0.45; y < high - 0.1; y += 0.3) kit.add("alloy", bar(0.011, 0.3, from - 0.09, y, 0.87, 8));
  kit.add("black", bar(0.075, long - 0.1).rotateY(PI / 2).translate(from + long / 2, high + 0.1, -half - 0.02));
  // Tape, lamps, flaps and guard, where the rules put them.
  for (let x = from + 1; x < to - 0.4; x += 0.92) {
    for (const s of [1, -1]) kit.add("tape", slab(0.27, 0.05, 0.004, x, low + 0.03, s * (half + 0.058), 0.001)), kit.add("red", slab(0.27, 0.05, 0.004, x + 0.28, low + 0.03, s * (half + 0.058), 0.001));
  }
  for (const s of [1, -1]) {
    for (const x of [from + 0.3, from + long / 2]) kit.add("amber", slab(0.09, 0.04, 0.03, x, high - 0.13, s * (half + 0.03), 0.01));
    kit.add("stop", ...[0.62, 0.78].map((z) => turned([[0, 0.02], [0.05, 0.016], [0.055, 0], [0, 0]], 20).rotateY(PI / 2).translate(to - 0.02, low - 0.28, s * z)));
    kit.add("rubber", slab(0.012, 0.62, 0.62, axles.at(-1)! + 0.72, 0.6, s * 0.93));
    kit.add("frame", slab(0.03, 0.04, 0.66, axles.at(-1)! + 0.72, 0.92, s * 0.92));
  }
  kit.add("frame", slab(0.05, 0.12, 0.9, to - 0.05, low - 0.28, 0), beam([to - 0.1, 0.55, -1.1], [to - 0.1, 0.55, 1.1], 0.1, "box"), ...both((s) => beam([to - 0.12, 0.55, s * 0.42], [to - 0.12, low - 0.25, s * 0.42], 0.08, "box")));
}
/** Steel dump body on a straight truck, with a shield over the cab. */
function dumpBody(kit: Kit<RigFinish>, t: Tub, axles: readonly number[]) {
  const { from, to, low, high, half } = t;
  const long = to - from;
  kit.add("paint", ...both((s) => panel([[from, low], [to - 0.05, low], [to, high], [from, high]], s * half, 0.008)));
  kit.add("paint", slab(long, 0.012, half * 2, from + long / 2, low, 0), slab(0.012, high - low, half * 2, from, (high + low) / 2, 0), slab(0.014, high - low - 0.08, half * 2 - 0.02, to - 0.04, (high + low) / 2, 0));
  kit.add("paint", ...both((s) => slab(long, 0.13, 0.1, from + long / 2, high, s * (half + 0.02), 0.014)), ...both((s) => slab(long, 0.16, 0.08, from + long / 2, low + 0.05, s * (half + 0.02), 0.014)), slab(0.1, 0.13, half * 2, from, high, 0, 0.014));
  const ribs = Math.round(long / 0.75);
  for (let i = 0; i <= ribs; i++) for (const s of [1, -1]) kit.add("paint", slab(0.12, high - low, 0.075, from + 0.06 + (i / ribs) * (long - 0.12), (high + low) / 2, s * (half + 0.035), 0.014));
  for (const y of [0.25, 0.7]) kit.add("paint", slab(0.07, 0.09, half * 2, to + 0.005, low + y * (high - low), 0, 0.014));
  // Shield over the cab, on its gussets.
  kit.add("paint", loft([[from - 1.28, high + 0.1, high + 0.16, 1.0, 1.0, 0.02], [from, high - 0.02, high + 0.06, half, half, 0.02]], 0.4, 3));
  for (const z of [-0.8, 0, 0.8]) kit.add("paint", panel([[from, high - 0.35], [from, high], [from - 0.9, high + 0.06]], z, 0.01));
  // Subframe, longsills and the hoist ahead of the body.
  kit.add("frame", ...both((s) => beam([from + 0.05, low - 0.1, s * 0.42], [to - 0.1, low - 0.1, s * 0.42], 0.2)));
  for (let x = from + 0.25; x < to; x += 0.34) kit.add("frame", beam([x, low - 0.05, -half], [x, low - 0.05, half], 0.08, "C"));
  for (const [r, h0, h1] of [[0.1, 0, 0.95], [0.085, 0.95, 1.04], [0.07, 1.04, 1.12]] as const) kit.add(r === 0.1 ? "black" : "chrome", bar(r, h1 - h0, 0, 0, 0, 28).rotateX(PI / 2).translate(from - 0.14, low - 0.1 + (h0 + h1) / 2, 0));
  kit.add("grey", bar(0.045, 1.1, to - 0.25, low - 0.14, 0));
  for (const s of [1, -1]) {
    kit.add("grey", bar(0.03, 0.12, to + 0.02, high + 0.03, s * (half - 0.05)), slab(0.05, 0.16, 0.05, to, low + 0.02, s * (half + 0.03)));
    kit.add("stop", ...[0.55, 0.71].map((z) => turned([[0, 0.02], [0.05, 0.016], [0.055, 0], [0, 0]], 20).rotateY(PI / 2).translate(to + 0.03, low - 0.1, s * z)));
    kit.add("amber", slab(0.09, 0.04, 0.03, from + 0.2, high - 0.13, s * (half + 0.075), 0.01));
    kit.add("rubber", slab(0.012, 0.6, 0.62, axles.at(-1)! + 0.68, 0.56, s * 0.93));
    kit.add("frame", slab(0.03, 0.04, 0.66, axles.at(-1)! + 0.68, 0.87, s * 0.92));
  }
}

/* ---------- The whole truck ---------- */
export interface RigSpec {
  kind: "semi" | "dump";
  /** Axles from the steer axle, m. */
  axles: readonly number[];
}
/** What the vehicle model reports: metres and radians, up and nose-down positive. */
export interface Ride {
  bounce: number;
  pitch: number;
  trailer: number;
  hops: readonly number[];
  gone: number;
  /** Radians each axle's wheels have turned, and how far the brake pedal is down, 0 to 1. */
  turned?: readonly number[];
  brake?: number;
}
export interface RigModel {
  group: THREE.Group;
  /** Place of the fifth wheel, and the ends of the bed, m. */
  fifth: number;
  bed: Tub;
  pose(ride: Ride): void;
  /** Moves the axles while they are being dragged; the bed stretches to suit until it is rebuilt. */
  slide(axles: readonly number[]): void;
  /** How full the bed is, from 0 to 1. */
  load(full: number): void;
  dispose(): void;
}
/* What every truck shares is worked out once: its wheels, and all that is ahead of the bed for a length of frame. */
const KINDS = ["steer", "dual"] as const;
const wheels = new Map<(typeof KINDS)[number], ReturnType<typeof wheel>>();
const cabs = new Map<string, [RigFinish, G][]>();
function wheelOf(kind: (typeof KINDS)[number]) {
  let g = wheels.get(kind);
  if (!g) wheels.set(kind, (g = wheel(kind)));
  return g;
}
function cabOf(rear: number) {
  const key = rear.toFixed(3);
  let parts = cabs.get(key);
  if (!parts) {
    const kit = new Kit<RigFinish>();
    tractor(kit, rear);
    // A reader who drags the axles about asks for many lengths; the last few are enough to keep.
    if (cabs.size > 7) cabs.delete(cabs.keys().next().value!);
    cabs.set(key, (parts = kit.whole()));
  }
  return parts;
}
const rearmost = ({ kind, axles }: RigSpec) => (kind === "semi" ? axles[2]! : axles.at(-1)!);
/** Works out what a truck will need, with pauses, so that `rig` is quick. */
export async function ready(spec: RigSpec) {
  for (const k of KINDS) {
    wheelOf(k);
    await breathe();
  }
  cabOf(rearmost(spec));
  await breathe();
}
export async function raise(f: RigFinishes, bake: Bakery, spec: RigSpec, stone?: string): Promise<RigModel> {
  await ready(spec);
  return rig(f, bake, spec, stone);
}
export function rig(f: RigFinishes, bake: Bakery, spec: RigSpec, stone = "#b9b0a2"): RigModel {
  const { kind, axles } = spec;
  const semi = kind === "semi";
  let places = axles;
  const last = axles.at(-1)!;
  const drives = semi ? axles.slice(1, 3) : axles.slice(1);
  const fifth = semi ? (drives[0]! + drives[1]!) / 2 - 0.13 : 0;
  const group = new THREE.Group();
  const front = new THREE.Group();
  const back = new THREE.Group();
  const made: THREE.BufferGeometry[] = [];
  const keep = (g: THREE.Group) => (g.traverse((o) => o instanceof THREE.Mesh && made.push(o.geometry)), g);

  const head = new Kit<RigFinish>();
  for (const [finish, g] of cabOf(rearmost(spec))) head.add(finish, g);
  if (semi) {
    // Fifth wheel: a greased plate with its throat, on a rocking stand.
    const s = new THREE.Shape();
    s.absarc(0, 0, 0.46, 0.32, PI * 2 - 0.32, false);
    s.lineTo(0.12, -0.05).absarc(0, 0, 0.05, -PI / 4, PI / 4, true).lineTo(0.44, 0.14).closePath();
    head.add("black", new THREE.ExtrudeGeometry(s, { depth: 0.05, bevelEnabled: false, curveSegments: 28 }).rotateX(-PI / 2).translate(fifth, 1.17, 0), slab(0.2, 0.14, 0.86, fifth, 1.09, 0));
    head.add("rubber", ...both((s2) => slab(0.012, 0.6, 0.62, last < 8 ? 9 : drives[1]! + 0.68, 0.58, s2 * 0.93)));
    head.add("frame", ...both((s2) => slab(0.03, 0.04, 0.6, drives[1]! + 0.68, 0.9, s2 * 0.9)));
  }
  front.add(keep(head.build(f)));
  const bed: Tub = semi ? { from: fifth - 0.72, to: last + 0.95, low: 1.52, high: 2.95, half: 1.2 } : { from: 2.72, to: last + 1.0, low: 1.32, high: 2.62, half: 1.18 };
  const body = new Kit<RigFinish>();
  (semi ? trailer : dumpBody)(body, bed, axles);
  const shell = keep(body.build(f));
  const cargo = heapOn(bake, { long: bed.to - bed.from - (semi ? 1.1 : 0.2), wide: bed.half * 2 - 0.06, colour: stone });
  const middle = (bed.from + bed.to) / 2 + (semi ? 0.35 : 0);
  cargo.group.position.x = middle;
  if (semi) {
    // The trailer turns about the kingpin.
    shell.position.x = -fifth;
    cargo.group.position.x -= fifth;
    back.position.x = fifth;
    back.add(shell, cargo.group);
  } else front.add(shell, cargo.group);
  group.add(front, back);

  /* Running gear */
  const kinds = axles.map((_, i) => (i === 0 ? ("steer" as const) : semi && i > 2 ? ("trailer" as const) : ("drive" as const)));
  const beams = axles.map((x, i) => {
    const g = keep(axle(kinds[i]!).build(f));
    g.position.set(x, TYRE, 0);
    group.add(g);
    return g;
  });
  // Springs: leaves in front, air bags on arms behind. Each is drawn between axle and frame.
  const bag = join([turned([[0.05, 0], [0.12, 0], [0.135, 0.05], [0.152, 0.3], [0.158, 0.55], [0.15, 0.8], [0.13, 0.95], [0.12, 1], [0.05, 1]], 32).rotateX(-PI / 2)]);
  const leaf = (() => {
    const parts: G[] = [];
    for (let k = 0; k < 3; k++) {
      const half = 0.72 - k * 0.12;
      const top: P2[] = Array.from({ length: 21 }, (_, i) => {
        const u = (i / 20) * 2 - 1;
        return [u * half, u * u * 0.09 * (half / 0.72) ** 2 - k * 0.024] as const;
      });
      parts.push(plate([...top, ...[...top].reverse().map(([x, y]) => [x, y - 0.019] as const)], 0.09, 0, [], 0.002));
    }
    parts.push(...both((s) => tube([[s * 0.06, -0.08, -0.055], [s * 0.06, 0.04, -0.055], [s * 0.06, 0.05, 0.055], [s * 0.06, -0.08, 0.055]], 0.011, 8)));
    return join(parts);
  })();
  made.push(bag, leaf);
  const springs: { mesh: THREE.Mesh; axle: number; x: number }[] = [];
  const arms: { mesh: THREE.Mesh; axle: number; z: number }[] = [];
  const armG = slab(0.86, 0.09, 0.08, 0.43, 0, 0, 0.012);
  made.push(armG);
  axles.forEach((x, i) => {
    for (const s of [1, -1]) {
      if (kinds[i] === "steer") {
        const m = new THREE.Mesh(leaf, f.frame);
        m.position.set(0, TYRE + 0.05, s * 0.44);
        springs.push({ mesh: m, axle: i, x });
        group.add(m);
      } else {
        const m = new THREE.Mesh(bag, f.black);
        m.position.set(x + 0.28, 0, s * 0.46);
        springs.push({ mesh: m, axle: i, x: x + 0.28 });
        const arm = new THREE.Mesh(armG, f.frame);
        arm.position.set(x - 0.55, 0, s * 0.46);
        arms.push({ mesh: arm, axle: i, z: s });
        group.add(m, arm);
        arm.castShadow = true;
      }
    }
  });
  const spots = axles.flatMap((x, i) => (kinds[i] === "steer" ? [[x, 1.03, i], [x, -1.03, i]] : [[x, 1.085, i], [x, 0.742, i], [x, -0.742, i], [x, -1.085, i]])) as [number, number, number][];
  const sets = KINDS.map((k) => {
    const g = wheelOf(k);
    const mine = spots.filter(([, , i]) => (kinds[i] === "steer") === (k === "steer"));
    const meshes = [new THREE.InstancedMesh(g.rubber, f.rubber, mine.length), new THREE.InstancedMesh(g.metal, k === "steer" ? f.chrome : f.alloy, mine.length), new THREE.InstancedMesh(g.dark, f.grey, mine.length)];
    for (const m of meshes) {
      m.castShadow = m.receiveShadow = true;
      m.frustumCulled = false;
      group.add(m);
    }
    return { mine, meshes };
  });
  const [m4, q, turn, flip] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Quaternion(), new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), PI)];
  const [p, one, z] = [new THREE.Vector3(), new THREE.Vector3(1, 1, 1), new THREE.Vector3(0, 0, 1)];

  return {
    group,
    fifth,
    bed,
    slide(next) {
      places = next;
      const far = next.at(-1)!;
      const from = semi ? fifth : bed.from;
      const k = (far + (bed.to - last) - from) / (bed.to - from);
      shell.scale.x = cargo.group.scale.x = k;
      shell.position.x = semi ? -fifth * k : from * (1 - k);
      cargo.group.position.x = semi ? (middle - fifth) * k : from + (middle - from) * k;
      beams.forEach((b, i) => (b.position.x = next[i]!));
      for (const s of springs) s.mesh.position.x = s.x = next[s.axle]! + (kinds[s.axle] === "steer" ? 0 : 0.28);
      for (const a of arms) a.mesh.position.x = next[a.axle]! - 0.55;
    },
    pose({ bounce, pitch, trailer: rear, hops, gone, turned, brake = 0 }) {
      (f.stop as THREE.MeshStandardMaterial).emissiveIntensity = 0.7 + 2.6 * Math.min(1, brake * 6);
      // The bodies turn in the plane about the steer axle and the kingpin.
      front.position.y = bounce;
      front.rotation.z = pitch;
      back.position.y = bounce + Math.sin(pitch) * fifth;
      back.rotation.z = pitch + rear;
      const floorAt = (x: number, i: number) => (semi && i > 2 ? back.position.y + Math.sin(pitch + rear) * (x - fifth) : bounce + Math.sin(pitch) * x);
      beams.forEach((b, i) => (b.position.y = TYRE + hops[i]!));
      for (const s of springs) {
        const [low, high] = [TYRE + hops[s.axle]!, floorAt(s.x, s.axle)];
        if (kinds[s.axle] === "steer") {
          // Leaves flatten as the body comes down on them.
          s.mesh.position.y = low + 0.075;
          s.mesh.scale.y = Math.max(0.2, 1 + (high - hops[s.axle]!) * 7);
        } else {
          s.mesh.position.y = low - 0.02;
          s.mesh.scale.y = Math.max(0.05, 0.75 + high - 0.0 - (low - 0.02) + (semi && s.axle > 2 ? 0.3 : 0));
        }
      }
      for (const a of arms) {
        const x = places[a.axle]! - 0.55;
        const [from, to] = [0.7 + floorAt(x, a.axle), TYRE + hops[a.axle]! - 0.09];
        a.mesh.position.y = from;
        a.mesh.rotation.z = Math.atan2(to - from, 0.62);
      }
      for (const { mine, meshes } of sets) {
        mine.forEach(([, side, i], k) => {
          // The two tyres of a pair stand back to back.
          q.setFromAxisAngle(z, turned?.[i] ?? gone / TYRE);
          const out = kinds[i] === "steer" ? side > 0 : Math.abs(side) > 1 ? side > 0 : side < 0;
          m4.compose(p.set(places[i]!, TYRE + hops[i]!, side), out ? q : turn.copy(q).multiply(flip), one);
          for (const m of meshes) m.setMatrixAt(k, m4);
        });
        for (const m of meshes) m.instanceMatrix.needsUpdate = true;
      }
    },
    load(full) {
      cargo.fill(full, bed.low + 0.02, bed.high);
    },
    dispose() {
      for (const g of made) g.dispose();
      cargo.dispose();
    },
  };
}
