/**
 * The crushing line at work. frankensim moves it, in a worker: the jaw on its eccentric and toggle,
 * the feeder and the screen on their springs, and every stone, which breaks in the jaw when it is
 * squeezed past its strength and falls through the first opening it fits.
 */
import * as THREE from "three";
import { Bed } from "./_bed";
import { orbit, pins, sunlit, type Look } from "./_camera";
import { face, floor, heap, scatter, strewn } from "./_ground";
import { hauler, pad, rise, rubble } from "./_hauler";
import { parts, SPLIT } from "./_fine";
import { $, breathe, reduced } from "./lib";
import { Bakery, clad, daylight } from "./_matter";
import { Act, Stones, swing } from "./_motion";
import { JAW, KIN, MAIN, PRODUCTS, SCREEN, SLOW } from "./_plan";
import { finishes, plant, type Outlines } from "./_plant";
import { family } from "./_stone";
import { studio } from "./_studio";
import { forest } from "./_trees";

export interface Line {
  /** Tons an hour through the line, and what each machine could take. */
  set(flow: number, crusher: number, screen: number): void;
  look(name: string): void;
}
interface First extends Outlines {
  turns: number[][];
}
export const LOOKS: Record<string, Look> = {
  line: { at: [3.5, 5.4, 0], far: 43, yaw: 0.42, tilt: 0.17 },
  truck: { at: [-8.4, 8.6, 0], far: 17.5, yaw: 0.34, tilt: 0.22 },
  jaw: { at: [-0.45, 4.9, 0], far: 9.6, yaw: -0.22, tilt: 0.12 },
  screen: { at: [14.1, 3.7, 0], far: 12, yaw: 0.2, tilt: 0.16 },
  gears: { at: [MAIN.to[0] - 0.12, MAIN.to[1] - 0.12, 0.6], far: 3.6, yaw: 0.1, tilt: 0.08 },
  belts: { at: [16.9, 1.8, -1], far: 13, yaw: 0.75, tilt: 0.24 },
};
const HEAPS = ["#bdb6a9", "#b0a08c", "#a99f90", "#9b978f"];

export async function line(box: HTMLElement, canvas: HTMLCanvasElement, settled: Float32Array | undefined, told: (tph: number[], slow: number) => void): Promise<Line> {
  const small = box.clientWidth < 700;
  const act = new Act<First>(0.008, 4);
  const kin = family(KIN.seed, KIN.whole, SPLIT);
  await act.open("plant", { family: kin, settled });

  let wide = 2;
  const s = studio(box, canvas, 26, (dt) => step(dt), (w, h) => (wide = w / h));
  const { scene, camera, renderer } = s;
  camera.near = 0.2;
  camera.far = 600;
  renderer.toneMappingExposure = 0.66;
  const day = daylight(renderer, scene, { azimuth: 146, elevation: 34, haze: 2.4 });
  sunlit(day.sun, day.toSun, [6.5, 2, -1], 36, 26, small ? 2048 : 4096);
  scene.fog = new THREE.FogExp2(day.horizon(0, -1), 0.0045);
  const bake = new Bakery(renderer, small ? 512 : 1024);
  const cam = orbit(canvas, s, small ? LOOKS.jaw! : LOOKS.line!, { yaw: 0.85, low: 0.02, high: 0.75, near: 0.4, away: 1.35 });

  await breathe();
  /* ---------- The pit behind ---------- */
  scene.add(await floor(bake, 260, 180, { tint: "#cfc3ae", rise, grid: small ? 130 : 210 }));
  const lower = [[-95, -26], [-50, -40], [6, -44], [60, -38], [105, -20]] as const;
  const upper = [[-105, -38], [-54, -52], [6, -56], [64, -50], [115, -32]] as const;
  scene.add(await face(bake, { path: lower, foot: 0, high: 13, seed: 4, shelf: 16, step: 0.35 }));
  scene.add(await face(bake, { path: upper, foot: 11.6, high: 12, seed: 9, shelf: 40, soil: true, step: small ? 0.6 : 0.45 }));
  scene.add(scatter(bake, small ? 400 : 900, 5, (r) => ({ x: (r() - 0.3) * 150, y: 0, z: -35 - 7 * r(), size: 0.12 + r() ** 4 * 1.2 })));
  scene.add(scatter(bake, 500, 8, (r) => ({ x: -8 + r() * 26, y: 0, z: -3 + r() * 6, size: 0.02 + r() ** 3 * 0.09 })));
  const planted = Array.from({ length: small ? 26 : 64 }, (_, i) => {
    const edge = i % 3 === 0;
    const x = -104 + (((i * 61.8) % 100) / 100) * 214;
    if (edge) return { species: "oak" as const, x, y: 23.4, z: -63 - ((i * 7) % 3), size: 0.24 + ((i * 13) % 10) / 40 };
    return { species: i % 5 === 1 ? ("oak" as const) : ("pine" as const), x, y: 23.4, z: -67 - ((i * 37) % 22), size: 0.8 + ((i * 29) % 10) / 30 };
  });
  const wood = await forest(renderer, bake, planted, true);
  scene.add(wood.group);
  const apron = new THREE.Mesh(new THREE.BoxGeometry(29, 0.16, 5.4).translate(6.2, 0.02, 0), clad(bake.get("concrete"), { tiles: 0.22, dust: 0.75 }));
  apron.receiveShadow = true;
  scene.add(apron);

  await breathe();
  /* ---------- The truck that feeds it ---------- */
  scene.add(pad(bake));
  await breathe();
  scene.add(rubble(bake, small ? 260 : 700));
  await breathe();
  scene.add(await hauler(bake, small));
  await breathe();
  /* ---------- The line ---------- */
  const machines = await plant(finishes(bake, small), act.first);
  scene.add(machines.group);
  await breathe();
  const white = new THREE.Color();
  const rock = clad(bake.get("stone"), { tiles: 1.5, fixed: false, color: "#c4bbad" });
  const stones = new Stones(kin, act.first.turns, rock, small ? 2600 : 4000, (i) => white.setScalar(0.78 + ((i * 0.618) % 1) * 0.44));
  scene.add(stones.mesh);
  // What is too fine to follow stone by stone lies on the belts as deep as its mass makes it.
  const sand = clad(bake.get("sand"), { tiles: 1.6, fixed: false, color: "#b3aa9b" });
  const beds = [MAIN, ...PRODUCTS].map((b, i) => new Bed(b, strewn()[2]!, rock, sand, i ? 1.6 : 0.6, small ? 0.02 : 0.01, small ? 1500 : 6000));
  for (const b of beds) scene.add(b.group);
  PRODUCTS.forEach((b, i) => {
    const h = heap(bake, { grain: [0.12, 0.09, 0.07, 0.05][i]!, stones: small ? 500 : 1300, colour: HEAPS[i]!, seed: 20 + i });
    h.size(1.95);
    h.group.position.set(b.to[0], 0, b.to[2] - 0.75);
    h.group.scale.x = 0.6;
    scene.add(h.group);
  });

  const chips = pins(box, camera);
  const labels = { crusher: $(box, '[data-pin="crusher"]'), screen: $(box, '[data-pin="screen"]') };
  const words = { crusher: "", screen: "" };
  const goal = { flow: 520, crusher: 750, screen: 520 };
  let view = small ? "jaw" : "line";
  let since = 0;
  let air = 0;
  /** How many times slower than life it runs: more on a device that can't work it out that fast. */
  let slow = SLOW;

  function step(dt: number) {
    const shown = act.play(reduced ? 0 : dt / slow, { feed: goal.flow });
    cam.pose(dt, Math.max(1, (view === "line" ? 1.72 : 1.5) / wide));
    if (shown) {
      const { a, b, t } = shown;
      const at = (name: string, i: number) => swing(a[name]![i]!, b[name]![i]!, t);
      const plain = (i: number) => a.shakes![i]! + (b.shakes![i]! - a.shakes![i]!) * t;
      const time = a.time[0]! + (b.time[0]! - a.time[0]!) * t;
      machines.pose({
        jaw: [at("jaw", 0), at("jaw", 2)],
        feeder: [plain(0), plain(1), plain(2), at("shakes", 3), at("shakes", 4)],
        screen: [plain(6), plain(7), plain(8), at("shakes", 9), at("shakes", 10)],
        time,
      });
      stones.show([[a.front!, b.front!], [a.back!, b.back!]], t);
      parts(a.fine!).forEach((load, i) => beds[i]!.show(load, (time - a.time[0]!) * [MAIN, ...PRODUCTS][i]!.speed, time));
      wood.sway(0.5, 0.2, (air += dt));
      since += dt;
      if (since > 0.5) {
        since = 0;
        const need = Math.ceil(act.cost / 850);
        if (need > slow) slow = need;
        else if (need < slow - 1) slow = Math.max(SLOW, slow - 1);
        told([...b.weighed!.subarray(0, PRODUCTS.length)], slow);
      }
    }
    chips.put(labels.crusher, JAW.shaft[0] + 0.25, JAW.shaft[1] + 1.05, 0, view === "line" || view === "jaw");
    chips.put(labels.screen, SCREEN.rest[0] + 0.6, SCREEN.rest[1] + 1.75, 0, view === "line" || view === "screen");
  }
  void s.open();
  return {
    set(flow, crusher, screen) {
      Object.assign(goal, { flow, crusher, screen });
      for (const key of ["crusher", "screen"] as const) {
        const spare = goal[key] - flow;
        const text = spare < 1 ? "running full" : `${Math.round(spare / 10) * 10} t/h idle`;
        if (words[key] === text) continue;
        words[key] = text;
        labels[key].classList.toggle("full", spare < 1);
        $(labels[key], "span").textContent = text;
      }
      s.frame.poke();
    },
    look(name) {
      view = name;
      cam.go(LOOKS[name]!);
    },
  };
}
