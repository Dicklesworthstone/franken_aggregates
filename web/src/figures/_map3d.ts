/**
 * The states as blocks of stone: the taller the block, the more a mile of road base costs there.
 * Outlines are read back from the flat map in the page, so both views show the same thing.
 */
import * as THREE from "three";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { clamp, mix, reduced, smooth } from "./lib";
import { speckle, studio, tag } from "./_studio";

export interface State {
  code: string;
  d: string;
  at: [number, number];
  /** Block height from 0 to 1; null where no price is published. */
  tall: number | null;
}
export interface Relief {
  pick(code: string, label: string, reach: number): void;
}
const [LOW, HIGH] = [3, 86];

export function relief(root: HTMLElement, canvas: HTMLCanvasElement, states: State[], onPick: (code: string) => void): Relief {
  let wide = 1.6;
  let desk = false;
  let time = 0;
  let picked = "";
  let over = "";
  let grown = reduced ? 1 : 0;
  const s = studio(root, canvas, 24, (dt) => step(dt), (w, h) => {
    wide = w / h;
    // On a wide screen the words stand to the left of the map.
    desk = innerWidth >= 1000;
    if (desk) s.camera.setViewOffset(w, h, w * -0.185, h * -0.035, w, h);
    else s.camera.clearViewOffset();
  });
  const { scene, camera, renderer } = s;
  renderer.toneMappingExposure = 0.92;
  renderer.setClearColor("#07090c", 0);
  camera.near = 60;
  camera.far = 5000;
  scene.environment = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.3;
  scene.background = new THREE.Color("#0a0d11");
  scene.add(new THREE.HemisphereLight("#bcdcff", "#1a1410", 0.75));
  const sun = new THREE.DirectionalLight("#fff0d8", 3.2);
  sun.position.set(-420, 520, 160);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -560, right: 560, top: 420, bottom: -420, near: 50, far: 1500 });
  sun.shadow.bias = -0.0006;
  sun.shadow.normalBias = 0.9;
  scene.add(sun);
  const rim = new THREE.DirectionalLight("#4aa8ff", 2.2);
  rim.position.set(500, 160, -420);
  scene.add(rim);

  // The drawing is 975 by 610 with y down; here it lies flat, centred, with north away from the reader.
  const land = new THREE.Group();
  land.position.set(-487, 0, -305);
  scene.add(land);
  const floor = new THREE.Mesh(new THREE.PlaneGeometry(4000, 3000).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: "#0d1217", roughness: 0.85, metalness: 0.2 }));
  floor.position.y = -0.4;
  floor.receiveShadow = true;
  scene.add(floor);
  const lines: number[] = [];
  for (let x = -1200; x <= 1200; x += 60) lines.push(x, 0, -800, x, 0, 800);
  for (let z = -780; z <= 780; z += 60) lines.push(-1200, 0, z, 1200, 0, z);
  scene.add(new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(lines, 3)), new THREE.LineBasicMaterial({ color: "#5aa9d6", transparent: true, opacity: 0.07 })));

  const scale = [
    [0, "#12304a"],
    [0.22, "#1c5f93"],
    [0.45, "#3aa0e6"],
    [0.62, "#a9c9d8"],
    [0.8, "#f0b04e"],
    [1, "#f0641e"],
  ] as const;
  const ramp = (t: number) => {
    const i = Math.max(1, scale.findIndex(([at]) => at >= t));
    const [[a, from], [b, to]] = [scale[i - 1]!, scale[i]!];
    return new THREE.Color(from).lerp(new THREE.Color(to), clamp((t - a) / (b - a), 0, 1));
  };
  const lime = new THREE.Color("#c4f000");
  const grain = speckle(256, 170, 1 / 60);
  const edge = new THREE.LineBasicMaterial({ color: "#eaf6ff", transparent: true, opacity: 0.32 });
  const blocks = states.map((state, i) => {
    const shapes = state.d
      .split("Z")
      .filter(Boolean)
      .map((ring) => new THREE.Shape(ring.slice(1).split("L").map((p) => new THREE.Vector2(...(p.split(" ").map(Number) as [number, number])))));
    // Drawn in x and y, one unit deep, then laid down so that depth is height.
    const g = new THREE.ExtrudeGeometry(shapes, { depth: 1, bevelEnabled: false, curveSegments: 1 }).rotateX(Math.PI / 2).translate(0, 1, 0);
    const colour = state.tall === null ? new THREE.Color("#23282d") : ramp(state.tall);
    const top = new THREE.MeshStandardMaterial({ color: colour, roughness: 0.62, metalness: 0.12, bumpMap: grain, bumpScale: 1.2, emissive: colour, emissiveIntensity: 0.06, side: THREE.DoubleSide });
    const side = new THREE.MeshStandardMaterial({ color: colour.clone().multiplyScalar(0.42), roughness: 0.85, side: THREE.DoubleSide });
    const mesh = new THREE.Mesh(g, [top, side]);
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.userData.code = state.code;
    const outline: number[] = [];
    for (const shape of shapes) {
      const p = shape.getPoints();
      p.forEach((a, k) => {
        const b = p[(k + 1) % p.length]!;
        outline.push(a.x, 1.02, a.y, b.x, 1.02, b.y);
      });
    }
    const own = colour.clone();
    const rimline = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(outline, 3)), edge);
    mesh.add(rimline);
    land.add(mesh);
    const h = state.tall === null ? LOW * 0.5 : mix(LOW, HIGH, state.tall);
    return { state, mesh, top, own, h, lift: 0, late: 0.35 + (state.at[0] / 975) * 0.9 + (i % 5) * 0.03 };
  });
  const by = new Map(blocks.map((b) => [b.state.code, b]));

  // The ring: how far a ton can go before the truck has cost more than the stone.
  const ringColour = "#d7ff3e";
  const ring = new THREE.Mesh(new THREE.RingGeometry(0.985, 1, 160).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: ringColour, transparent: true, depthTest: false, toneMapped: false, side: THREE.DoubleSide }));
  const disc = new THREE.Mesh(new THREE.CircleGeometry(1, 120).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: ringColour, transparent: true, opacity: 0.12, depthTest: false, depthWrite: false, toneMapped: false }));
  const pulse = new THREE.Mesh(ring.geometry, new THREE.MeshBasicMaterial({ color: ringColour, transparent: true, depthTest: false, toneMapped: false, side: THREE.DoubleSide }));
  [disc.renderOrder, ring.renderOrder, pulse.renderOrder] = [8, 9, 9];
  land.add(disc, ring, pulse);
  const flag = tag(27, "#fffdf6", 900);
  land.add(flag.sprite);
  const pole = new THREE.Mesh(new THREE.CylinderGeometry(0.8, 0.8, 1, 8).translate(0, 0.5, 0), new THREE.MeshBasicMaterial({ color: "#fffdf6", depthTest: false, transparent: true, toneMapped: false }));
  pole.renderOrder = 10;
  land.add(pole);
  const spot = { x: 487, z: 305, r: 0, h: 0 };
  const goal = { x: 487, z: 305, r: 0 };

  function step(dt: number) {
    time += dt;
    grown = reduced ? 1 : Math.min(1, grown + dt / 2.1);
    const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
    for (const b of blocks) {
      const up = smooth((grown * 2.1 - b.late) / 0.8);
      const hot = b.state.code === picked;
      b.lift = mix(b.lift, hot ? 9 : b.state.code === over ? 5 : 0, k);
      b.mesh.scale.y = Math.max(0.4, b.h * up + b.lift);
      b.top.color.lerp(hot ? lime : b.own, k);
      b.top.emissive.copy(b.top.color);
      b.top.emissiveIntensity = mix(b.top.emissiveIntensity, hot ? 0.35 : b.state.code === over ? 0.26 : 0.06, k);
    }
    const at = by.get(picked);
    for (const key of ["x", "z", "r"] as const) spot[key] = mix(spot[key], goal[key], k);
    spot.h = mix(spot.h, at ? at.mesh.scale.y : 0, k);
    const y = spot.h + 1.5;
    ring.position.set(spot.x, y, spot.z);
    disc.position.set(spot.x, y - 0.4, spot.z);
    pulse.position.copy(ring.position);
    const r = Math.max(0.01, spot.r * smooth(grown * 2 - 1));
    ring.scale.set(r, 1, r);
    disc.scale.set(r, 1, r);
    const beat = reduced ? 1 : (time * 0.45) % 1;
    pulse.scale.set(r * beat, 1, r * beat);
    (pulse.material as THREE.MeshBasicMaterial).opacity = 0.6 * (1 - beat);
    pole.position.set(spot.x, spot.h, spot.z);
    pole.scale.y = 40;
    const small = root.clientWidth < 700;
    const size = small ? 1.7 : 1;
    flag.grow(size);
    flag.sprite.position.set(spot.x, spot.h + 40 + 13 * size, spot.z);
    flag.sprite.visible = pole.visible = grown > 0.75 && !!at;
    // Framed on the lower 48, from the south and a little above.
    const lens = 2 * Math.tan((camera.fov * Math.PI) / 360);
    const dist = Math.max((desk ? 1560 : small ? 930 : 1010) / (lens * (desk ? Math.min(wide, 1.92) : wide)), (small ? 560 : 640) / lens) * (reduced ? 1 : mix(1.16, 1, smooth(grown)));
    const yaw = s.lean.x * 0.13 + (reduced ? 0 : Math.sin(time * 0.16) * 0.03);
    const tilt = 0.86 + s.lean.y * 0.06;
    camera.position.set(Math.sin(yaw) * dist * Math.cos(tilt), Math.sin(tilt) * dist, Math.cos(yaw) * dist * Math.cos(tilt));
    camera.lookAt(0, 0, small ? 0 : 12);
  }

  const ray = new THREE.Raycaster();
  const at = new THREE.Vector2();
  const find = (e: PointerEvent | MouseEvent) => {
    const r = canvas.getBoundingClientRect();
    at.set(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2);
    ray.setFromCamera(at, camera);
    return (ray.intersectObjects(blocks.map((b) => b.mesh), false)[0]?.object.userData.code as string | undefined) ?? "";
  };
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    over = find(e);
    canvas.style.cursor = by.get(over)?.state.tall != null ? "pointer" : "";
    s.frame.poke();
  });
  canvas.addEventListener("pointerleave", () => (over = ""));
  canvas.addEventListener("click", (e) => {
    const code = find(e);
    if (code) onPick(code);
  });

  return {
    pick(code, label, reach) {
      const b = by.get(code);
      if (!b) return;
      picked = code;
      [goal.x, goal.z] = b.state.at;
      goal.r = reach;
      flag.set(label);
      s.frame.poke();
    },
  };
}
