/** What the 3D figures share: stone, light, labels, and a stage that sleeps off screen. */
import * as THREE from "three";
import { away, breathe, finish, frame as nextFrame, idly, loop, mix, reduced, rng, watched, yields, type Loop } from "./lib";
import { resurface, surfaced } from "./_matter";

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

const FACE = "700 52px Inter";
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
  let [words, hue] = ["", ""];
  const paint = () => {
    ctx.clearRect(0, 0, long, 96);
    ctx.font = `${FACE}, sans-serif`;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    const wide = ctx.measureText(words).width + 52;
    ctx.fillStyle = "rgba(12,11,8,0.86)";
    ctx.beginPath();
    ctx.roundRect(long / 2 - wide / 2, 6, wide, 84, 28);
    ctx.fill();
    ctx.fillStyle = hue;
    ctx.fillText(words, long / 2, 51);
    map.needsUpdate = true;
  };
  // Words set before the page's own type has loaded are set again in it.
  if (!document.fonts.check(FACE)) document.fonts.load(FACE).then(() => words && paint(), () => {});
  return {
    sprite,
    /** Larger on a small screen, where the same label would be too small to read. */
    grow(k: number) {
      sprite.scale.set((size * k * long) / 96, size * k, 1);
    },
    set(text: string, tone = colour) {
      if (words === text && hue === tone) return;
      [words, hue] = [text, tone];
      paint();
    },
  };
}

/* ---------- A stage ---------- */
/** A texture the scene is also drawn into, such as a reflection, and the part that shows it. */
interface Mirror {
  target: THREE.WebGLRenderTarget;
  without: THREE.Object3D;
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
  mirror?: Mirror;
  /** Says that the scene is complete. Settles once it is on the graphics card and its first picture is drawn. */
  open(): Promise<void>;
}

type Part = THREE.Mesh | THREE.Points | THREE.Line | THREE.Sprite;
/** What a part's shader depends on besides the scene's lights. */
const kind = (p: Part, m: THREE.Material) => {
  const i = p as THREE.InstancedMesh;
  return [m.uuid, !!i.isInstancedMesh, !!i.instanceColor, !!(p as unknown as THREE.BatchedMesh).isBatchedMesh, ...Object.keys(p.geometry.attributes)].join();
};
/**
 * Puts a finished scene on the graphics card a little at a time, so that no frame of the page waits for
 * it: shaders compile in the background, and then a few parts go up in each frame, drawn into one pixel.
 */
async function prepare({ renderer, scene, camera, mirror }: Studio) {
  await surfaced(renderer);
  const parts: Part[] = [];
  scene.traverse((o) => {
    if ("material" in o && "geometry" in o) parts.push(o as Part);
  });
  // The screen's own shaders go last, so that they are the ones each material has in hand.
  const targets = mirror ? [mirror.target, null] : [null];
  for (const target of targets) {
    const compiling: Promise<unknown>[] = [];
    const seen = new Set<string>();
    for (const part of parts) {
      const mine = [part.material].flat().map((m) => kind(part, m));
      if (mine.every((k) => seen.has(k)) || (target && part === mirror!.without)) continue;
      for (const k of mine) seen.add(k);
      renderer.setRenderTarget(target);
      compiling.push(renderer.compileAsync(part, camera, scene));
      renderer.setRenderTarget(null);
      await breathe();
    }
    await Promise.all(compiling);
  }

  const { shadowMap } = renderer;
  const auto = shadowMap.autoUpdate;
  const was = parts.map((p) => [p.layers.mask, p.frustumCulled] as const);
  for (const p of parts) p.layers.mask = 0;
  shadowMap.autoUpdate = false;
  renderer.setScissorTest(true);
  renderer.setScissor(0, 0, 1, 1);
  try {
    for (let i = 0; i < parts.length; ) {
      const some: Part[] = [];
      const materials = new Set<THREE.Material>();
      // In larger steps when the reader is waiting for it: nothing moves there yet that could stutter.
      const [most, kinds] = watched(renderer.domElement) ? [250_000, 14] : [60_000, 3];
      for (let points = 0; i < parts.length && points < most && materials.size < kinds; i++) {
        const part = parts[i]!;
        some.push(part);
        for (const m of [part.material].flat()) materials.add(m);
        points += part.geometry.getAttribute("position")?.count ?? 0;
        part.layers.mask = 1;
        part.frustumCulled = false;
      }
      const hidden: THREE.Object3D[] = [];
      for (const part of some) {
        for (let o: THREE.Object3D | null = part; o; o = o.parent) {
          if (o.visible) continue;
          hidden.push(o);
          o.visible = true;
        }
      }
      for (const target of targets) {
        shadowMap.needsUpdate = !target && some.some((p) => p.castShadow);
        if (target) mirror!.without.layers.mask = 0;
        renderer.setRenderTarget(target);
        renderer.render(scene, camera);
        if (target && some.includes(mirror!.without as Part)) mirror!.without.layers.mask = 1;
      }
      for (const o of hidden) o.visible = false;
      for (const p of some) p.layers.mask = 0;
      do await nextFrame();
      while (yields(renderer.domElement));
    }
  } finally {
    parts.forEach((p, i) => ([p.layers.mask, p.frustumCulled] = was[i]!));
    renderer.setRenderTarget(null);
    renderer.setScissorTest(false);
    shadowMap.autoUpdate = auto;
  }
}

/** Scenes that gave back their screen memory. A jump down the page has to find them drawn. */
const asleep = new Set<() => void>();
addEventListener("scroll", () => asleep.forEach((look) => look()), { passive: true });
/**
 * Off screen by more than `FAR` heights of the window, a scene keeps its geometry and gives back its screen
 * memory. It takes it again within `SOON`, so that reading back and forth over a scene costs nothing. A
 * computer with memory to spare keeps what it has once taken, since giving it back holds up the page.
 */
const [FAR, SOON] = [4, 1.5];
const roomy = typeof matchMedia === "function" && matchMedia("(min-width: 1000px) and (hover: hover)").matches && ((navigator as { deviceMemory?: number }).deviceMemory ?? 8) >= 8;

/**
 * Sets up a renderer that follows its box, draws only on screen, and survives a lost context.
 * `sharp` is the most pixels to draw across one of the page's.
 */
export function studio(
  box: HTMLElement,
  canvas: HTMLCanvasElement,
  fov: number,
  draw: (dt: number, s: Studio) => void,
  size: (w: number, h: number) => void,
  sharp: (w: number, h: number) => number = () => 2,
): Studio {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.1;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  // Asking after errors makes the page wait for each shader.
  renderer.debug.checkShaderErrors = false;
  // Asked for while the card is at rest. Later on the page would have to wait for its answer.
  for (const name of ["KHR_parallel_shader_compile", "WEBGL_multi_draw", "EXT_texture_filter_anisotropic"]) renderer.extensions.has(name);
  const lean = { x: 0, y: 0 };
  const to = { x: 0, y: 0 };
  let [w, h, ratio] = [0, 0, 0];
  let [ready, sleeping, stale, seen] = [false, false, false, false];
  // Nothing to look at until there is a whole picture.
  canvas.style.visibility = "hidden";

  const picture = (dt: number) => {
    if (!w || !ready || sleeping) return;
    draw(dt, s);
    renderer.render(s.scene, s.camera);
    s.after?.();
    if (seen) return;
    seen = true;
    canvas.style.visibility = "";
    if (!reduced && box.classList.contains("scene")) canvas.animate([{ opacity: 0 }, {}], { duration: 700, easing: "ease-out" });
  };
  const fit = () => {
    const [nw, nh] = [box.clientWidth, box.clientHeight];
    if (!nw || !nh) return;
    const nr = Math.min(devicePixelRatio || 1, sharp(nw, nh));
    if (nw === w && nh === h && nr === ratio && !stale) return;
    // Off screen, the last picture stays until the next one is wanted.
    if (seen && !stale && !frame.shown) return void (stale = true);
    [w, h, ratio, stale] = [nw, nh, nr, false];
    if (!sleeping) renderer.setDrawingBufferSize(w, h, ratio);
    s.camera.aspect = w / h;
    size(w, h);
    s.camera.updateProjectionMatrix();
    // A canvas goes blank when its size changes, so it is drawn again before the page shows it.
    picture(0);
    frame.poke();
  };
  /** Lets go of the shadow maps. The next picture makes them again. */
  const dim = () =>
    s.scene.traverse((o) => {
      const { shadow } = o as THREE.DirectionalLight;
      if (!shadow) return;
      shadow.map?.dispose();
      shadow.map = null;
    });
  const sleep = () => {
    if (sleeping || away(box) < innerHeight * FAR) return;
    sleeping = true;
    renderer.setDrawingBufferSize(1, 1, 1);
    dim();
    asleep.add(look);
  };
  const wake = () => {
    if (!sleeping) return;
    sleeping = false;
    asleep.delete(look);
    stale = true;
    renderer.shadowMap.needsUpdate = true;
    fit();
    // A mirror shows the shadows of the picture before.
    if (s.mirror) picture(0);
  };
  const look = () => {
    if (away(box) < innerHeight * SOON) wake();
  };
  const frame = loop(box, (dt) => {
    // Frames are only asked for on screen, and there it is never asleep.
    if (sleeping) wake();
    if (stale) fit();
    const k = Math.min(1, dt * 3);
    lean.x = mix(lean.x, to.x, k);
    lean.y = mix(lean.y, to.y, k);
    picture(dt);
  });
  const load = async () => {
    // Whoever built the scene may still have something to set.
    await nextFrame();
    try {
      await prepare(s);
    } catch (error) {
      console.warn("This scene was not made ready ahead", error);
    }
    ready = true;
    renderer.shadowMap.needsUpdate = true;
    if (sleeping) dim();
    fit();
    picture(0);
    frame.poke();
  };
  const s: Studio = {
    scene: new THREE.Scene(),
    camera: new THREE.PerspectiveCamera(fov, 1, 0.5, 400),
    renderer,
    lean,
    frame,
    open: () => finish(box, load()),
  };
  // One that is built far ahead of the reader starts without any.
  sleep();
  new ResizeObserver(fit).observe(box);
  new IntersectionObserver(([e]) => e!.isIntersecting && wake(), { rootMargin: `${SOON * 100}% 0px` }).observe(box);
  if (!roomy) new IntersectionObserver(([e]) => e!.isIntersecting || idly(sleep), { rootMargin: `${FAR * 100}% 0px` }).observe(box);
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
    ready = false;
    box.classList.add("dark");
  });
  canvas.addEventListener("webglcontextrestored", () => {
    resurface(renderer);
    void load().then(() => box.classList.remove("dark"));
  });
  return s;
}
