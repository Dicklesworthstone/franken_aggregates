/** Cameras that glide and turn, labels that keep to places in a scene, and the sun's shadow. */
import * as THREE from "three";
import { clamp, mix, reduced } from "./lib";
import type { Studio } from "./_studio";

/** Where a camera looks and from where: metres and radians. */
export interface Look {
  at: readonly [number, number, number];
  far: number;
  yaw: number;
  tilt: number;
}
const LIMITS = { yaw: 0.9, low: 0.02, high: 0.7, near: 0.45, away: 1.6 };
/** A camera that glides between looks and turns with a drag. Up and down swipes still scroll the page. */
export function orbit(canvas: HTMLCanvasElement, s: Studio, first: Look, limits = LIMITS) {
  const now = { at: new THREE.Vector3(...first.at), far: first.far, yaw: first.yaw, tilt: first.tilt };
  let goal = first;
  const add = { yaw: 0, tilt: 0, zoom: 1 };
  const eased = { yaw: 0, tilt: 0, zoom: 1 };
  const held = new Map<number, [number, number]>();
  let spread = 0;
  canvas.style.touchAction = "pan-y";
  canvas.style.cursor = "grab";
  canvas.addEventListener("pointerdown", (e) => {
    held.set(e.pointerId, [e.clientX, e.clientY]);
    canvas.setPointerCapture(e.pointerId);
    canvas.style.cursor = "grabbing";
  });
  canvas.addEventListener("pointermove", (e) => {
    const was = held.get(e.pointerId);
    if (!was) return;
    held.set(e.pointerId, [e.clientX, e.clientY]);
    if (held.size === 2) {
      const [a, b] = [...held.values()] as [[number, number], [number, number]];
      const d = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (spread) add.zoom = clamp((add.zoom * spread) / d, limits.near, limits.away);
      spread = d;
    } else {
      add.yaw = clamp(add.yaw - (e.clientX - was[0]) * 0.005, -limits.yaw, limits.yaw);
      if (e.pointerType === "mouse") add.tilt = clamp(add.tilt + (e.clientY - was[1]) * 0.004, limits.low - goal.tilt, limits.high - goal.tilt);
    }
    s.frame.poke();
  });
  const drop = (e: PointerEvent) => {
    held.delete(e.pointerId);
    spread = 0;
    canvas.style.cursor = "grab";
  };
  canvas.addEventListener("pointerup", drop);
  canvas.addEventListener("pointercancel", drop);
  const to = new THREE.Vector3();
  return {
    go(look: Look, jump = reduced) {
      goal = look;
      add.yaw = add.tilt = 0;
      add.zoom = 1;
      if (jump) {
        now.at.set(...look.at);
        Object.assign(now, { far: look.far, yaw: look.yaw, tilt: look.tilt });
        Object.assign(eased, add);
      }
      s.frame.poke();
    },
    /** Keeps to a place that moves, and leaves the turn a drag gave it. */
    follow(look: Look) {
      goal = look;
    },
    /** `reach` stretches the distance, for a narrow screen. */
    pose(dt: number, reach = 1) {
      const k = reduced ? 1 : 1 - Math.exp(-dt * 3.2);
      const quick = reduced ? 1 : 1 - Math.exp(-dt * 9);
      now.at.lerp(to.set(...goal.at), k);
      for (const key of ["far", "yaw", "tilt"] as const) now[key] = mix(now[key], goal[key], k);
      for (const key of ["yaw", "tilt", "zoom"] as const) eased[key] = mix(eased[key], add[key], quick);
      const yaw = now.yaw + eased.yaw + s.lean.x * 0.03;
      const tilt = clamp(now.tilt + eased.tilt + s.lean.y * 0.012, limits.low, limits.high);
      const far = now.far * eased.zoom * reach;
      s.camera.position.set(now.at.x + Math.sin(yaw) * Math.cos(tilt) * far, now.at.y + Math.sin(tilt) * far, now.at.z + Math.cos(yaw) * Math.cos(tilt) * far);
      s.camera.lookAt(now.at);
    },
  };
}

/** Labels in the page that keep to places in the scene. */
export function pins(box: HTMLElement, camera: THREE.Camera) {
  const p = new THREE.Vector3();
  return {
    put(el: HTMLElement, x: number, y: number, z: number, shown = true) {
      p.set(x, y, z).project(camera);
      const seen = shown && Math.abs(p.x) < 1.02 && Math.abs(p.y) < 1.02 && p.z < 1;
      el.style.opacity = seen ? "1" : "0";
      if (!seen) return;
      const [left, top] = [(p.x * 0.5 + 0.5) * box.clientWidth, (-p.y * 0.5 + 0.5) * box.clientHeight];
      el.style.transform = `translate(${left.toFixed(1)}px, ${top.toFixed(1)}px) translate(-50%, -100%)`;
    },
  };
}

/** Sunlight with a shadow over a box `wide` by `high` metres around a place. */
export function sunlit(sun: THREE.DirectionalLight, toSun: THREE.Vector3, at: readonly [number, number, number], wide: number, high: number, size = 2048) {
  sun.castShadow = true;
  sun.shadow.mapSize.set(size, size);
  Object.assign(sun.shadow.camera, { left: -wide / 2, right: wide / 2, top: high / 2, bottom: -high / 2, near: 1, far: 320 });
  sun.target.position.set(...at);
  sun.position.copy(toSun).multiplyScalar(140).add(sun.target.position);
  sun.shadow.normalBias = 0.025;
  sun.shadow.bias = -0.0002;
  sun.shadow.camera.updateProjectionMatrix();
}
