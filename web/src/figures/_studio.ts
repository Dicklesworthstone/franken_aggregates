/** What the 3D figures share: stone, light, labels, and a stage that sleeps off screen. */
import * as THREE from "three";
import { clamp, loop, mix, reduced, rng, type Loop } from "./lib";

const lots = rng(7);
const grid = Array.from({ length: 64 * 64 }, lots);
export function noise(x: number, y: number) {
  const [xi, yi] = [Math.floor(x), Math.floor(y)];
  const [fx, fy] = [x - xi, y - yi];
  const [u, v] = [fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)];
  const at = (a: number, b: number) => grid[(a & 63) + (b & 63) * 64]!;
  return mix(mix(at(xi, yi), at(xi + 1, yi), u), mix(at(xi, yi + 1), at(xi + 1, yi + 1), u), v);
}
export const fbm = (x: number, y: number) => noise(x, y) * 0.55 + noise(x * 2.1 + 7, y * 2.1 + 3) * 0.3 + noise(x * 4.3 + 1, y * 4.3 + 9) * 0.15;

export function speckle(size: number, contrast: number, repeat: number) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext("2d")!;
  const image = ctx.createImageData(size, size);
  const grain = rng(11);
  for (let i = 0; i < size * size; i++) {
    const v = clamp(128 + (grain() - 0.5) * contrast + (fbm((i % size) / 16, Math.floor(i / size) / 16) - 0.5) * contrast, 0, 255);
    image.data.set([v, v, v, 255], i * 4);
  }
  ctx.putImageData(image, 0, 0);
  const t = new THREE.CanvasTexture(canvas);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(repeat, repeat);
  t.anisotropy = 4;
  return t;
}
export function glowTexture() {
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
export function box(w: number, h: number, d: number, x: number, y: number, z: number, tilt = 0) {
  const g = new THREE.BoxGeometry(w, h, d);
  if (tilt) g.rotateX(tilt);
  return g.translate(x, y, z);
}

/** How steeply a pile stands: its height for each unit of radius. */
export const SLOPE = 0.76;
/** A pile of unit radius: straight sides at the angle of repose, a blunt top and an uneven skin. */
export function pileGeometry(seed: number, rough: number, tint: THREE.Color) {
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

/** A small dark label that always faces the reader. `size` is its height in scene units. */
export function tag(size: number, colour = "#fffdf6", long = 512) {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [long, 96];
  const ctx = canvas.getContext("2d")!;
  const map = new THREE.CanvasTexture(canvas);
  map.colorSpace = THREE.SRGBColorSpace;
  const sprite = new THREE.Sprite(new THREE.SpriteMaterial({ map, transparent: true, depthTest: false, depthWrite: false, toneMapped: false, fog: false }));
  sprite.scale.set((size * long) / 96, size, 1);
  sprite.renderOrder = 20;
  let last = "";
  return {
    sprite,
    /** Larger on a small screen, where the same label would be too small to read. */
    grow(k: number) {
      sprite.scale.set((size * k * long) / 96, size * k, 1);
    },
    set(text: string, tone = colour) {
      if (last === text + tone) return;
      last = text + tone;
      ctx.clearRect(0, 0, long, 96);
      ctx.font = "700 52px Inter, sans-serif";
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      const wide = ctx.measureText(text).width + 52;
      ctx.fillStyle = "rgba(12,11,8,0.86)";
      ctx.beginPath();
      ctx.roundRect(long / 2 - wide / 2, 6, wide, 84, 28);
      ctx.fill();
      ctx.fillStyle = tone;
      ctx.fillText(text, long / 2, 51);
      map.needsUpdate = true;
    },
  };
}

export interface Studio {
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  renderer: THREE.WebGLRenderer;
  /** Where the pointer is over the figure, eased, from -1 to 1. */
  lean: { x: number; y: number };
  frame: Loop;
  /** Drawn over the finished picture, such as a view from a second camera. */
  after?: () => void;
  /** Set while the scene is still being put together, when there is nothing to draw. */
  hold?: boolean;
  /** Settles once the first picture is on the canvas. */
  first: Promise<void>;
}
/** Compiles a scene's shaders in the background and says when a frame can be drawn without a stall. */
export function warm(renderer: THREE.WebGLRenderer, scene: THREE.Scene, camera: THREE.Camera, poke: () => void): () => boolean {
  let at: "cold" | "warming" | "ready" = "cold";
  return () => {
    if (at === "cold") {
      at = "warming";
      const done = () => ((at = "ready"), poke());
      renderer.compileAsync(scene, camera).then(done, done);
    }
    return at === "ready";
  };
}
/** Sets up a renderer that follows its box, draws only on screen, and survives a lost context. */
export function studio(box: HTMLElement, canvas: HTMLCanvasElement, fov: number, draw: (dt: number, s: Studio) => void, size: (w: number, h: number) => void): Studio {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.1;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  const lean = { x: 0, y: 0 };
  const to = { x: 0, y: 0 };
  let [w, h] = [0, 0];
  let drawn = () => {};
  const s: Studio = {
    first: new Promise((done) => (drawn = done)),
    scene: new THREE.Scene(),
    camera: new THREE.PerspectiveCamera(fov, 1, 0.5, 400),
    renderer,
    lean,
    frame: loop(box, (dt) => {
      if (!w || s.hold || !ready()) return;
      const k = Math.min(1, dt * 3);
      lean.x = mix(lean.x, to.x, k);
      lean.y = mix(lean.y, to.y, k);
      draw(dt, s);
      renderer.render(s.scene, s.camera);
      s.after?.();
      drawn();
    }),
  };
  const ready = warm(renderer, s.scene, s.camera, () => s.frame.poke());
  new ResizeObserver(() => {
    [w, h] = [box.clientWidth, box.clientHeight];
    if (!w || !h) return;
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 2));
    renderer.setSize(w, h, false);
    s.camera.aspect = w / h;
    size(w, h);
    s.camera.updateProjectionMatrix();
    s.frame.poke();
  }).observe(box);
  if (!reduced && matchMedia("(hover: hover)").matches) {
    box.addEventListener("pointermove", (e) => {
      const r = box.getBoundingClientRect();
      to.x = ((e.clientX - r.left) / r.width) * 2 - 1;
      to.y = ((e.clientY - r.top) / r.height) * 2 - 1;
    });
    box.addEventListener("pointerleave", () => (to.x = to.y = 0));
  }
  canvas.addEventListener("webglcontextlost", (e) => {
    e.preventDefault();
    box.classList.add("dark");
  });
  canvas.addEventListener("webglcontextrestored", () => {
    box.classList.remove("dark");
    s.frame.poke();
  });
  return s;
}
