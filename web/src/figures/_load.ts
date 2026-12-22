/** Stone in a bed: a heap along the middle that slopes to the sides, covered in separate stones. */
import * as THREE from "three";
import { field, REPOSE, strewn } from "./_ground";
import { clamp, rng } from "./lib";
import { clad, type Bakery } from "./_matter";

export function heapOn(bake: Bakery, o: { long: number; wide: number; colour: string; grain?: number; seed?: number }) {
  const { long, wide, colour, grain = 0.055, seed = 6 } = o;
  const n = field(seed);
  const group = new THREE.Group();
  const [nx, nz] = [Math.round(long * 9), 26];
  const g = new THREE.PlaneGeometry(long, wide, nx, nz).rotateX(-Math.PI / 2);
  const at = g.getAttribute("position") as THREE.BufferAttribute;
  // Three passes of the loader leave three peaks that run together.
  const drops = Math.max(2, Math.round(long / 3.3));
  const shape = (x: number, z: number) => {
    let top = 0;
    for (let i = 0; i < drops; i++) {
      const c = -long / 2 + ((i + 0.5) / drops) * long;
      top = Math.max(top, 1 - Math.hypot((x - c) / (long / drops / 1.15), z / (wide / 1.72)));
    }
    return (0.32 * (1 - (2 * Math.abs(z) / wide) ** 3) + 0.72 * Math.max(0, top)) * (wide / 1.72) * Math.tan(REPOSE) + (n.fbm(x * 1.7 + 9, z * 1.7 + 9, 3) - 0.5) * 0.12;
  };
  for (let i = 0; i < at.count; i++) at.setY(i, shape(at.getX(i), at.getZ(i)));
  g.computeVertexNormals();
  const bed = new THREE.Mesh(g, clad(bake.get("gravel", 512), { color: colour, tiles: 0.8 }));
  bed.castShadow = bed.receiveShadow = true;
  group.add(bed);
  const lots = rng(seed + 5);
  const [p, q, s, m] = [new THREE.Vector3(), new THREE.Quaternion(), new THREE.Vector3(), new THREE.Matrix4()];
  const c = new THREE.Color();
  const each = Math.round((long * wide * 95) / 8);
  for (const chip of strewn()) {
    const mesh = new THREE.InstancedMesh(chip, clad(bake.get("stone", 512), { color: colour, tiles: 2, fixed: false }), each);
    for (let i = 0; i < each; i++) {
      const [x, z] = [(lots() - 0.5) * (long - 0.06), (lots() - 0.5) * (wide - 0.06)];
      const size = grain * (0.6 + lots() * 0.9);
      q.set(lots() - 0.5, lots() - 0.5, lots() - 0.5, lots() - 0.5).normalize();
      mesh.setMatrixAt(i, m.compose(p.set(x, shape(x, z) + size * 0.15, z), q, s.setScalar(size)));
      mesh.setColorAt(i, c.setScalar(0.7 + lots() * 0.55));
    }
    mesh.castShadow = mesh.receiveShadow = true;
    group.add(mesh);
  }
  return {
    group,
    /** Sets the heap between the floor and the top rail. */
    fill(full: number, low: number, high: number) {
      const k = clamp(full, 0, 1);
      group.visible = k > 0.01;
      group.position.y = low + (high - low - 0.3) * k;
      group.scale.y = 0.35 + 0.65 * Math.min(1, k * 1.2);
    },
    dispose() {
      group.traverse((x) => x instanceof THREE.InstancedMesh && x.dispose());
      g.dispose();
    },
  };
}
