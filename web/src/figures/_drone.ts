/**
 * A folding survey quadrotor of 1.39 kg at its true size: the machine that `engine/motion/drone.rs`
 * flies, with its rotors on the same centres. x is to its left, y up and z forward.
 */
import * as THREE from "three";
import { bar, bolts, Kit, plain, plate, ring, slab, turned, type G } from "./_parts";
import { loft } from "./_rig";

/** A solid of revolution standing on y, from (radius, height) pairs. */
const post = (profile: [number, number][], sides: number) => turned(profile, sides).rotateX(-Math.PI / 2);

/** Half the distance between rotors across and along, m, the radius of a rotor and its height. */
const [ACROSS, ALONG, RADIUS, TOP] = [0.142, 0.108, 0.115, 0.056];
/** Sideways place, fore-and-aft place and turning sense of each rotor, as the physics numbers them. */
const ROTORS = [[1, 1, 1], [-1, 1, -1], [-1, -1, 1], [1, -1, -1]] as const;
/** Copies of a rotor drawn across the time a camera's shutter is open. */
const [GHOSTS, SHUTTER] = [9, 1 / 640];

type Finish = "shell" | "dark" | "metal" | "glass" | "lens" | "lamp" | "ring";

/** A blade of 4.6 inches of pitch: its angle eases from root to tip, and its section is a thin wing. */
function blade(way: number): G {
  const at: number[] = [];
  const rows = 26;
  const section: [number, number][] = [];
  const n = 9;
  for (let i = 0; i <= n; i++) section.push([i / n, 0.09 * Math.sqrt(i / n) * (1 - i / n) * 2.4 + 0.012]);
  for (let i = n; i >= 0; i--) section.push([i / n, 0.02 * Math.sqrt(i / n) * (1 - i / n) - 0.012]);
  const point = (r: number, [u, v]: [number, number]): [number, number, number] => {
    const t = r / RADIUS;
    const chord = 0.021 * Math.min(1, 0.45 + t * 2.2) * Math.sqrt(Math.max(0.02, 1 - Math.max(0, t - 0.55) ** 2 * 4.6));
    const pitch = Math.atan2(0.117, Math.PI * 2 * Math.max(r, 0.018));
    const [x, y] = [(u - 0.32) * chord, v * chord];
    // Swept back at the tip, and flexed up a little by its own lift.
    const back = 0.012 * t * t;
    return [way * (x * Math.cos(pitch) - y * Math.sin(pitch) + back), -x * Math.sin(pitch) + y * Math.cos(pitch) + 0.006 * t * t, r];
  };
  for (let i = 0; i < rows; i++) {
    const [r0, r1] = [i, i + 1].map((k) => 0.011 + (RADIUS - 0.011) * (k / rows)) as [number, number];
    for (let k = 0; k < section.length; k++) {
      const [p, q] = [section[k]!, section[(k + 1) % section.length]!];
      const [a, b, c, d] = [point(r0, p), point(r0, q), point(r1, q), point(r1, p)];
      at.push(...(way > 0 ? [...a, ...b, ...c, ...a, ...c, ...d] : [...a, ...c, ...b, ...a, ...d, ...c]));
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.computeVertexNormals();
  return plain(g);
}

export interface Craft {
  group: THREE.Group;
  /** Place, turn (x, y, z, w), then angle and speed of each rotor, as the physics reports them. */
  pose(at: THREE.Vector3, turn: THREE.Quaternion, rotors: readonly (readonly [number, number])[]): void;
}
export function craft(): Craft {
  const paint: Record<Finish, THREE.Material> = {
    shell: new THREE.MeshPhysicalMaterial({ color: "#8d9296", roughness: 0.42, metalness: 0.05, clearcoat: 0.35, clearcoatRoughness: 0.4 }),
    dark: new THREE.MeshStandardMaterial({ color: "#1c1e20", roughness: 0.62 }),
    metal: new THREE.MeshStandardMaterial({ color: "#b9bdc0", roughness: 0.28, metalness: 1 }),
    glass: new THREE.MeshPhysicalMaterial({ color: "#07090c", roughness: 0.05, metalness: 0.1, clearcoat: 1 }),
    lens: new THREE.MeshPhysicalMaterial({ color: "#10182c", roughness: 0.02, metalness: 0.55, clearcoat: 1, iridescence: 1, iridescenceIOR: 1.8 }),
    lamp: new THREE.MeshBasicMaterial({ color: "#7dff6a", toneMapped: false }),
    ring: new THREE.MeshStandardMaterial({ color: "#ff8a3d", roughness: 0.5 }),
  };
  const kit = new Kit<Finish>();
  // The hull, lofted along its length: nose, shoulders, waist and tail.
  const hull = loft(
    [
      [-0.114, -0.016, 0.022, 0.018, 0.022, 0.01],
      [-0.108, -0.028, 0.03, 0.034, 0.034, 0.013],
      [-0.07, -0.034, 0.036, 0.042, 0.041, 0.014],
      [0, -0.034, 0.037, 0.044, 0.043, 0.014],
      [0.055, -0.031, 0.035, 0.046, 0.044, 0.014],
      [0.088, -0.026, 0.027, 0.041, 0.038, 0.013],
      [0.106, -0.019, 0.016, 0.033, 0.03, 0.01],
      [0.114, -0.012, 0.007, 0.024, 0.022, 0.007],
    ],
    0.5,
    8,
  );
  kit.add("shell", hull.rotateY(-Math.PI / 2));
  // The battery slides in on top, with its power button and four lamps; vents behind; sensors at the nose and tail.
  kit.add("dark", slab(0.062, 0.012, 0.118, 0, 0.036, -0.03, 0.003), slab(0.05, 0.02, 0.003, 0, 0.004, -0.113, 0.001));
  for (let i = 0; i < 7; i++) kit.add("dark", slab(0.034, 0.0014, 0.002, 0, -0.005 + i * 0.0032, -0.1142, 0.0004));
  kit.add("metal", post([[0, 0], [0.007, 0], [0.007, 0.0016], [0.0055, 0.0022], [0, 0.0022]], 28).translate(0, 0.042, -0.062));
  for (let i = 0; i < 4; i++) kit.add("lamp", slab(0.0042, 0.0012, 0.0024, -0.0095 + i * 0.0063, 0.0424, -0.044, 0.0004));
  for (const s of [-1, 1]) {
    kit.add("dark", bar(0.0088, 0.006, s * 0.021, 0.004, 0.112, 26));
    kit.add("glass", bar(0.0066, 0.0075, s * 0.021, 0.004, 0.1125, 26));
    kit.add("glass", bar(0.0055, 0.004, s * 0.018, 0.008, -0.1135, 22));
    kit.add("dark", bar(0.007, 0.004, s * 0.016, 0, 0, 22).rotateX(Math.PI / 2).translate(0, -0.0355, -0.02));
  }
  kit.add("dark", slab(0.05, 0.004, 0.09, 0, -0.035, -0.045, 0.0015));

  // Gimbal: a yoke on rubber mounts, a roll arm, and the camera with its hood and stacked lens.
  kit.add("dark", slab(0.036, 0.004, 0.03, 0, -0.03, 0.084, 0.001));
  for (const x of [-0.014, 0.014]) for (const z of [0.074, 0.094]) kit.add("ring", post([[0, 0], [0.0032, 0.0008], [0.0024, 0.003], [0.0032, 0.0052], [0, 0.006]], 14).translate(x, -0.0375, z));
  kit.add("metal", bar(0.0085, 0.012, 0, 0, 0, 26).rotateX(Math.PI / 2).translate(0, -0.044, 0.084), slab(0.008, 0.03, 0.012, 0.0275, -0.058, 0.084, 0.002), slab(0.036, 0.007, 0.012, 0.012, -0.0475, 0.084, 0.002));
  const camera = new Kit<Finish>();
  camera.add("dark", slab(0.04, 0.03, 0.034, 0, 0, 0, 0.004), bar(0.0135, 0.012, -0.003, 0, 0.021, 36));
  camera.add("metal", bar(0.0125, 0.0135, -0.003, 0, 0.0212, 36));
  camera.add("lens", turned([[0, 0.0022], [0.004, 0.002], [0.0078, 0.0009], [0.0105, 0], [0, -0.001]], 36).translate(-0.003, 0, 0.0275));
  camera.add("glass", bar(0.0045, 0.004, 0.0142, 0.0085, 0.0168, 20), bar(0.0045, 0.004, 0.0142, -0.007, 0.0168, 20));

  for (const [sx, sz] of ROTORS) {
    const [x, z] = [sx * ACROSS, sz * ALONG];
    const root = [sx * 0.038, sz > 0 ? 0.012 : -0.012, sz > 0 ? 0.066 : -0.052] as const;
    // Hinge, tapering arm, motor mount, leg and landing pad.
    kit.add("dark", bar(0.0135, 0.026, 0, 0, 0, 28).rotateX(Math.PI / 2).translate(root[0], root[1], root[2]));
    const long = Math.hypot(x - root[0], z - root[2]);
    const arm = loft(
      [0, 0.25, 0.7, 1].map((t) => {
        const [half, high] = [0.0115 - 0.0035 * t, 0.0085 - 0.0022 * t];
        return [t * long, -high, high, half, half * 0.92, high * 0.7] as const;
      }),
    );
    const rise = Math.atan2(TOP - 0.034 - root[1], long);
    kit.add("shell", arm.rotateZ(rise).rotateY(Math.atan2(-(z - root[2]), x - root[0])).translate(...root));
    kit.add("dark", post([[0, 0], [0.0125, 0], [0.0142, 0.004], [0.0142, 0.0085], [0, 0.0085]], 32).translate(x, TOP - 0.037, z));
    // The stator's copper shows between the mount and the bell.
    for (let i = 0; i < 12; i++) kit.add("ring", slab(0.0045, 0.0052, 0.003, 0.0098, 0, 0, 0.0006).rotateY((i / 12) * Math.PI * 2).translate(x, TOP - 0.0255, z));
    kit.add("dark", plate([[0, 0], [0.006, 0], [0.0042, -0.052], [0.0012, -0.052]], 0.0065, -0.00325).translate(x - 0.003, TOP - 0.036, z), slab(0.0085, 0.004, 0.012, x, TOP - 0.089, z, 0.0015));
    kit.add("lamp", slab(0.004, 0.0026, 0.0014, x, TOP - 0.041, z + sz * 0.0128, 0.0004));
  }
  const group = kit.build(paint);
  const eye = camera.build(paint);
  eye.position.set(0.0025, -0.0655, 0.084);
  // Looking straight down, as it does to survey.
  eye.rotation.x = 1.2;
  group.add(eye);

  // Bell, hub and two blades of each rotor. Several copies stand for one turning while the shutter is open.
  const rotors = ROTORS.map(([sx, sz, way]) => {
    const bell = new THREE.Group();
    const spin = new Kit<Finish>();
    spin.add("metal", post([[0.0118, 0], [0.0136, 0], [0.0138, 0.0078], [0.012, 0.0106], [0.006, 0.0122], [0, 0.0122]], 36));
    for (let i = 0; i < 6; i++) spin.add("dark", slab(0.0034, 0.0007, 0.0052, 0.0092, 0.0117, 0, 0.0003).rotateY((i / 6) * Math.PI * 2));
    spin.add("dark", post([[0, 0.012], [0.0076, 0.012], [0.0076, 0.0175], [0.0055, 0.019], [0, 0.019]], 26));
    spin.add("metal", ...bolts(0.0022, ring(0.0048, 2), 0.019).map((g) => g.rotateX(-Math.PI / 2)));
    bell.add(spin.build(paint));
    const wing = new THREE.InstancedMesh(blade(way), new THREE.MeshStandardMaterial({ color: "#26282a", roughness: 0.5, transparent: true, opacity: 1, depthWrite: false, side: THREE.DoubleSide }), GHOSTS * 2);
    wing.frustumCulled = false;
    bell.position.set(sx * ACROSS, TOP - 0.021, sz * ALONG);
    group.add(bell);
    const hub = new THREE.Group();
    hub.position.copy(bell.position).y += 0.0155;
    hub.add(wing);
    group.add(hub);
    return { bell, wing, way };
  });
  const m = new THREE.Matrix4();
  return {
    group,
    pose(at, turn, spins) {
      group.position.copy(at);
      group.quaternion.copy(turn);
      // The camera holds level while the hull tilts.
      eye.rotation.x = 1.2 - new THREE.Euler().setFromQuaternion(turn, "YXZ").x;
      rotors.forEach(({ bell, wing }, i) => {
        const [angle, rate] = spins[i]!;
        const way = ROTORS[i]![2];
        bell.rotation.y = angle;
        const sweep = way * Math.min(rate * SHUTTER, Math.PI / 2);
        for (let k = 0; k < GHOSTS; k++) {
          for (const half of [0, 1]) wing.setMatrixAt(k * 2 + half, m.makeRotationY(angle - (sweep * k) / (GHOSTS - 1) + half * Math.PI));
        }
        wing.instanceMatrix.needsUpdate = true;
        const blur = Math.min(1, rate / 90);
        (wing.material as THREE.MeshStandardMaterial).opacity = 1 - 0.8 * blur;
      });
    },
  };
}
