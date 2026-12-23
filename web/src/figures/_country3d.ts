/**
 * The country at night with every quarry standing on it: one column to a site, as tall as the square root of
 * the hours worked there. Taps give back a point of the drawing, and a job brings the camera down to it.
 */
import * as THREE from "three";
import { clamp, mix, reduced, smooth } from "./lib";
import { glowTexture, studio, tag } from "./_studio";

export interface Site {
  x: number;
  z: number;
  /** 0 for crushed stone, 1 for sand and gravel, 2 for cut stone. */
  kind: number;
}
export interface Truck {
  site: number;
  /** What it costs to land a ton, or nothing when that isn't known. */
  label: string;
}
export interface Country {
  /** How tall every column should be, from 0 to 1. `quick` skips the growth. */
  year(tall: Float32Array, seconds: number): void;
  kinds(shown: [number, number, number]): void;
  /** Puts the job at a point of the drawing. `radius` is the ring around it and `scale` how large the ground is drawn there. */
  job(x: number, z: number, scale: number, radius: number, trucks: Truck[]): void;
  /** Close to the job, or back over the whole country. */
  near(on: boolean): void;
  /** Lights one site, as when the reader points at it in the list. */
  light(site: number | null): void;
}
const COLOURS = ["#ffa94a", "#4fb2f7", "#c9a0ff"];
const [LAND, GO] = ["#16222c", "#d7ff3e"];
/** The height of the tallest column, and the width of every one, with the whole country in view. */
const [TALL, WIDE] = [118, 1.15];
/** The size of every label on a phone, next to a desktop. */
const PHONE = 2.2;

export function country(
  root: HTMLElement,
  canvas: HTMLCanvasElement,
  outlines: string[],
  counties: number[][],
  cities: [name: string, x: number, z: number][],
  sites: Site[],
  onPick: (x: number, z: number) => void,
  onOver: (site: number | null, x: number, y: number) => void,
): Country {
  let [wide, desk] = [1.6, false];
  let time = 0;
  let zoom = 1;
  let close_up = false;
  /** How much of the country the job needs in view: its ring, and every quarry that prices it. */
  let tight = 0.08;
  let scale = 1;
  let grown = reduced ? 1 : 0;
  let turn = { t: 1, over: 0.001 };
  const s = studio(root, canvas, 24, (dt) => step(dt), (w, h) => {
    wide = w / h;
    // On a wide screen the words stand to the left of the map.
    desk = innerWidth >= 1000;
    if (desk) s.camera.setViewOffset(w, h, w * -0.185, h * 0.01, w, h);
    else s.camera.clearViewOffset();
  });
  const { scene, camera, renderer } = s;
  renderer.shadowMap.enabled = false;
  renderer.toneMappingExposure = 1;
  [camera.near, camera.far] = [4, 6000];
  scene.background = new THREE.Color("#070b10");
  const fog = (scene.fog = new THREE.Fog("#070b10"));
  scene.add(new THREE.HemisphereLight("#a9d4ff", "#0b0d10", 1.5));
  const sun = new THREE.DirectionalLight("#ffe2b8", 2.4);
  sun.position.set(-500, 420, 260);
  const rim = new THREE.DirectionalLight("#3f9fe8", 3);
  rim.position.set(420, 180, -520);
  scene.add(sun, rim);

  // The drawing is 975 by 610 with y down; here it lies flat, centred, with north away from the reader.
  const land = new THREE.Group();
  land.position.set(-487, 0, -305);
  scene.add(land);
  const rings = outlines.flatMap((d) => d.split("Z").filter(Boolean).map((r) => r.slice(1).split("L").map((p) => p.split(" ").map(Number) as [number, number])));
  const slab = new THREE.ExtrudeGeometry(rings.map((r) => new THREE.Shape(r.map(([x, y]) => new THREE.Vector2(x, y)))), { depth: 9, bevelEnabled: true, bevelSize: 0.3, bevelThickness: 0.3, bevelOffset: -0.3, bevelSegments: 1, curveSegments: 1 });
  slab.rotateX(Math.PI / 2).translate(0, -0.35, 0);
  land.add(new THREE.Mesh(slab, new THREE.MeshStandardMaterial({ color: LAND, roughness: 0.82, metalness: 0.15, side: THREE.DoubleSide })));
  const wires = (lines: Iterable<number[][]>, y: number, colour: string, opacity: number, closed: boolean) => {
    const at: number[] = [];
    for (const line of lines) {
      for (let i = closed ? 0 : 1; i < line.length; i++) {
        const [a, b] = [line[(i || line.length) - 1]!, line[i]!];
        at.push(a[0]!, y, a[1]!, b[0]!, y, b[1]!);
      }
    }
    const lines3 = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(at, 3)), new THREE.LineBasicMaterial({ color: colour, transparent: true, opacity }));
    land.add(lines3);
    return lines3.material as THREE.LineBasicMaterial;
  };
  wires(rings, 0.12, "#6fb7e6", 0.42, true);
  const lanes = wires(counties.map((c) => Array.from({ length: c.length / 2 }, (_, i) => [c[2 * i]!, c[2 * i + 1]!])), 0.06, "#4d86ad", 0, false);

  /* ---------- Every site ---------- */
  const count = sites.length;
  const spot = new Float32Array(count * 3);
  const tint = new Float32Array(count * 3);
  const which = new Float32Array(count * 3);
  sites.forEach(({ x, z, kind }, i) => {
    spot.set([x, 0, z], i * 3);
    new THREE.Color(COLOURS[kind]).toArray(tint, i * 3);
    which[i * 3 + kind] = 1;
  });
  let [was, now] = [new Float32Array(count), new Float32Array(count)];
  const shared = {
    uT: { value: 1 },
    uTall: { value: TALL },
    uWide: { value: WIDE },
    uShow: { value: new THREE.Vector3(1, 1, 1) },
    uRise: { value: 0 },
    uJob: { value: new THREE.Vector3(0, 0, 1) },
    uClose: { value: 0 },
    uDots: { value: 1 },
  };
  /** The height of a column: between two years, for the kinds on show, rising from west to east as the scene opens. */
  const HEIGHT = `
    uniform float uT, uTall, uRise; uniform vec3 uShow;
    float height(float a, float b, vec3 kind, float x) {
      return mix(a, b, uT) * dot(kind, uShow) * uTall * smoothstep(0.0, 1.0, uRise * 2.2 - x / 975.0 * 1.2);
    }`;
  const body = new THREE.CylinderGeometry(0.5, 0.5, 1, 6, 1, false).translate(0, 0.5, 0);
  const columns = new THREE.InstancedBufferGeometry();
  columns.index = body.index;
  columns.setAttribute("position", body.getAttribute("position"));
  columns.setAttribute("normal", body.getAttribute("normal"));
  const per = { spot: new THREE.InstancedBufferAttribute(spot, 3), tint: new THREE.InstancedBufferAttribute(tint, 3), kind: new THREE.InstancedBufferAttribute(which, 3), was: new THREE.InstancedBufferAttribute(was, 1), now: new THREE.InstancedBufferAttribute(now, 1) };
  for (const [name, attribute] of Object.entries(per)) columns.setAttribute(name, attribute);
  columns.instanceCount = count;
  const pillars = new THREE.Mesh(
    columns,
    new THREE.ShaderMaterial({
      uniforms: shared,
      vertexShader: `
        attribute vec3 spot, tint, kind; attribute float was, now;
        uniform float uWide, uClose; uniform vec3 uJob;
        varying vec3 vTint; varying float vUp, vLit, vH;
        ${HEIGHT}
        void main() {
          float h = height(was, now, kind, spot.x);
          vec3 p = vec3(position.x * uWide, position.y * h, position.z * uWide) * step(0.001, h) + spot;
          vH = h / uTall;
          vUp = position.y;
          float far = distance(spot.xz, uJob.xy) / uJob.z;
          vLit = mix(1.0, mix(1.15, 0.34, smoothstep(0.85, 1.35, far)), uClose);
          vec3 sun = normalize(vec3(-0.6, 0.5, 0.65));
          vTint = tint * (0.42 + 0.62 * max(0.0, dot(normal, sun)) + 0.5 * step(0.5, normal.y));
          gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
        }`,
      fragmentShader: `
        varying vec3 vTint; varying float vUp, vLit, vH;
        void main() {
          vec3 c = vTint * mix(0.28, 1.0, vUp * vUp) * vLit * (1.0 + 1.1 * vH);
          gl_FragColor = vec4(c, 1.0);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    }),
  );
  pillars.frustumCulled = false;
  land.add(pillars);
  // The light each site throws on the ground, which is what shows of the small ones from far off.
  const pool = new THREE.BufferGeometry();
  pool.setAttribute("position", new THREE.BufferAttribute(spot, 3));
  const flatWas = new THREE.BufferAttribute(was, 1);
  const flatNow = new THREE.BufferAttribute(now, 1);
  pool.setAttribute("tint", new THREE.BufferAttribute(tint, 3));
  pool.setAttribute("kind", new THREE.BufferAttribute(which, 3));
  pool.setAttribute("was", flatWas);
  pool.setAttribute("now", flatNow);
  const glow = new THREE.Points(
    pool,
    new THREE.ShaderMaterial({
      uniforms: { ...shared, uMap: { value: glowTexture() } },
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      vertexShader: `
        attribute vec3 tint, kind; attribute float was, now;
        uniform float uDots, uClose; uniform vec3 uJob;
        varying vec3 vTint;
        ${HEIGHT}
        void main() {
          float h = height(was, now, kind, position.x) / uTall;
          float far = distance(position.xz, uJob.xy) / uJob.z;
          vTint = tint * (0.2 + 0.75 * h) * mix(1.0, mix(1.0, 0.25, smoothstep(0.85, 1.35, far)), uClose);
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position + vec3(0.0, 0.3, 0.0), 1.0);
          gl_PointSize = step(0.0001, h) * uDots * (0.55 + 2.4 * h);
        }`,
      fragmentShader: `
        uniform sampler2D uMap; varying vec3 vTint;
        void main() {
          gl_FragColor = vec4(vTint * texture2D(uMap, gl_PointCoord).a, 1.0);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    }),
  );
  glow.frustumCulled = false;
  land.add(glow);

  /* ---------- The job ---------- */
  const flat = (colour: string, opacity = 1) => new THREE.MeshBasicMaterial({ color: colour, transparent: true, opacity, depthWrite: false, toneMapped: false, side: THREE.DoubleSide });
  const ring = new THREE.Mesh(new THREE.RingGeometry(0.985, 1, 128).rotateX(-Math.PI / 2), flat(GO, 0.9));
  const disc = new THREE.Mesh(new THREE.CircleGeometry(1, 96).rotateX(-Math.PI / 2), flat(GO, 0.055));
  const pulse = new THREE.Mesh(ring.geometry, flat(GO));
  const pole = new THREE.Mesh(new THREE.CylinderGeometry(0.5, 0.5, 1, 8).translate(0, 0.5, 0), flat("#ffffff"));
  const flag = tag(1, "#fffdf6", 420);
  flag.set("Your job");
  const beam = new THREE.Mesh(new THREE.CylinderGeometry(0.5, 0.5, 1, 6).translate(0, 0.5, 0), flat(GO));
  const mark = { x: 0, z: 0 };
  land.add(ring, disc, pulse, pole, flag.sprite, beam);
  beam.visible = false;
  interface Run { curve: THREE.QuadraticBezierCurve3; tube: THREE.Mesh; cabs: THREE.Mesh[]; label: ReturnType<typeof tag>; site: number; from: number }
  let runs: Run[] = [];
  let radius = 16;
  let lit: number | null = null;
  const names = cities.map(([name, x, z]) => {
    const t = tag(1, "#b9d3e4", 640);
    t.set(name);
    t.sprite.position.set(x, 0, z);
    t.sprite.renderOrder = 6;
    land.add(t.sprite);
    return t.sprite;
  });

  const tallOf = (i: number) => mix(was[i]!, now[i]!, shared.uT.value) * shared.uTall.value;
  const seen = new THREE.Vector3();
  function step(dt: number) {
    time += dt;
    grown = reduced ? 1 : Math.min(1, grown + dt / 2.6);
    turn.t = Math.min(1, turn.t + dt / turn.over);
    shared.uT.value = smooth(turn.t);
    shared.uRise.value = grown;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 3.2);
    zoom = Math.exp(mix(Math.log(zoom), close_up ? Math.log(tight) : 0, k));
    mark.x = mix(mark.x, shared.uJob.value.x, reduced ? 1 : 1 - Math.exp(-dt * 6));
    mark.z = mix(mark.z, shared.uJob.value.y, reduced ? 1 : 1 - Math.exp(-dt * 6));
    // How close the camera is, from 0 over the whole country to 1 at the job.
    const close = clamp(Math.log(zoom) / Math.log(tight), 0, 1);
    shared.uClose.value = close;
    shared.uWide.value = WIDE * mix(zoom, Math.pow(zoom, 0.8), close);
    shared.uTall.value = TALL * Math.pow(zoom, 0.86);
    lanes.opacity = 0.34 * smooth(close * 1.6 - 0.3);
    const small = root.clientWidth < 700;
    const lens = 2 * Math.tan((camera.fov * Math.PI) / 360);
    const dist = Math.max((desk ? 1540 : small ? 930 : 1010) / (lens * (desk ? Math.min(wide, 1.92) : wide)), (small ? 560 : 640) / lens) * zoom * (reduced ? 1 : mix(1.14, 1, smooth(grown)));
    shared.uDots.value = ((root.clientHeight * renderer.getPixelRatio()) / (lens * dist)) * mix(7.5, 3.4, close) * Math.pow(zoom, 0.9);

    const y = 0.4 * zoom;
    ring.position.set(mark.x, y, mark.z);
    disc.position.set(mark.x, y * 0.7, mark.z);
    pulse.position.set(mark.x, y, mark.z);
    ring.scale.setScalar(radius);
    disc.scale.setScalar(radius);
    const beat = reduced ? 1 : (time * 0.4) % 1;
    pulse.scale.setScalar(Math.max(0.01, radius * beat));
    (pulse.material as THREE.MeshBasicMaterial).opacity = 0.55 * (1 - beat);
    const big = (small ? PHONE : 1) * zoom;
    pole.position.set(mark.x, 0, mark.z);
    pole.scale.set(1.3 * big, 42 * big, 1.3 * big);
    flag.grow(30 * big);
    flag.sprite.position.set(mark.x, 56 * big, mark.z);

    // Trucks run from each quarry to the job, and stop being drawn from far away.
    for (const r of runs) {
      const on = smooth((time - r.from) / 0.9) * smooth(close * 2);
      r.tube.visible = r.label.sprite.visible = on > 0.02;
      (r.tube.material as THREE.MeshBasicMaterial).opacity = (r === runs[0] ? 0.95 : 0.42) * on;
      r.cabs.forEach((cab, i) => {
        r.curve.getPoint(reduced ? 0.5 : (time * 0.16 + i / r.cabs.length + r.site * 0.37) % 1, cab.position);
        cab.scale.setScalar((r === runs[0] ? 5.2 : 3.6) * zoom * on);
      });
      r.label.grow((r === runs[0] ? 34 : 27) * big);
      r.label.sprite.position.set(spot[r.site * 3]!, tallOf(r.site) + 21 * big, spot[r.site * 3 + 2]!);
    }
    // The site pointed at stands out, or else the one with the best offer.
    const marked = lit ?? (close > 0.5 ? runs[0]?.site : undefined);
    beam.visible = marked !== undefined;
    if (marked !== undefined) {
      beam.position.set(spot[marked * 3]!, 0, spot[marked * 3 + 2]!);
      beam.scale.set(shared.uWide.value * 1.5, tallOf(marked) + 0.6 * zoom, shared.uWide.value * 1.5);
    }
    for (const n of names) {
      const off = Math.hypot(n.position.x - mark.x, n.position.z - mark.z);
      n.visible = close > 0.55 && off > radius * 0.3 && off < 90 * scale;
      n.position.y = 4 * zoom;
      n.scale.set(((21 * 640) / 96) * big, 21 * big, 1);
      (n.material as THREE.SpriteMaterial).opacity = 0.75 * smooth(close * 2 - 1);
    }

    const sway = reduced ? 0 : Math.sin(time * 0.13) * 0.035;
    const yaw = s.lean.x * 0.13 + sway;
    const tilt = mix(0.9, 0.74, close) + s.lean.y * 0.06;
    const [tx, tz] = [mix(0, mark.x - 487, smooth(close * 1.15)), mix(small ? 0 : 10, mark.z - 305, smooth(close * 1.15))];
    camera.position.set(tx + Math.sin(yaw) * dist * Math.cos(tilt), Math.sin(tilt) * dist, tz + Math.cos(yaw) * dist * Math.cos(tilt));
    camera.lookAt(tx, 0, tz);
    [fog.near, fog.far] = [dist * 1.15, dist * 2.3];
    camera.near = Math.max(0.5, dist * 0.05);
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();

    // A label never covers one that matters more: the best offer, then the job, then the other offers.
    const boxes: [number, number, number, number][] = [];
    const [w, h] = [root.clientWidth, root.clientHeight];
    const claim = (sprite: THREE.Sprite, long: number) => {
      sprite.getWorldPosition(seen).project(camera);
      const tall = (sprite.scale.y / (lens * dist)) * h;
      const half = (tall * long) / 2;
      const [x, yy] = [((seen.x + 1) / 2) * w, ((1 - seen.y) / 2) * h];
      const box: [number, number, number, number] = [x - half, yy - tall / 2, x + half, yy + tall / 2];
      const free = boxes.every((b) => box[0] > b[2] || box[2] < b[0] || box[1] > b[3] || box[3] < b[1]);
      if (free) boxes.push(box);
      return free;
    };
    // One in the way climbs a little before it gives up.
    const climb = (sprite: THREE.Sprite, long: number, most: number) => {
      const foot = sprite.position.y;
      for (let i = 0; i <= most; i++) {
        sprite.position.y = foot + i * 17 * big;
        if (claim(sprite, long)) return true;
      }
      return false;
    };
    const [winner, ...others] = runs.filter((r) => r.label.sprite.visible);
    if (winner) climb(winner.label.sprite, 2.6, 0);
    climb(flag.sprite, 3.1, 6);
    pole.scale.y = flag.sprite.position.y - 14 * big;
    for (const r of others) r.label.sprite.visible = climb(r.label.sprite, 2.6, 2);
    for (const n of names) if (n.visible) n.visible = claim(n, 4.4);
  }

  /* ---------- Pointing ---------- */
  const ray = new THREE.Raycaster();
  const at = new THREE.Vector2();
  const aim = (e: PointerEvent | MouseEvent) => {
    const r = canvas.getBoundingClientRect();
    at.set(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2);
    ray.setFromCamera(at, camera);
    const { origin: o, direction: d } = ray.ray;
    return { o: { x: o.x + 487, y: o.y, z: o.z + 305 }, d, px: e.clientX - r.left, py: e.clientY - r.top };
  };
  /** The column the pointer passes closest to, if it's near enough to mean it. */
  const over = (e: PointerEvent) => {
    const { o, d, px, py } = aim(e);
    const flat2 = d.x * d.x + d.z * d.z;
    let [best, found] = [4.2 * zoom, null as number | null];
    for (let i = 0; i < count; i++) {
      const tall = tallOf(i);
      if (tall <= 0 || !shared.uShow.value.getComponent(sites[i]!.kind)) continue;
      const t = ((spot[i * 3]! - o.x) * d.x + (spot[i * 3 + 2]! - o.z) * d.z) / flat2;
      const up = o.y + t * d.y;
      const off = Math.hypot(o.x + t * d.x - spot[i * 3]!, o.z + t * d.z - spot[i * 3 + 2]!, up - clamp(up, 0, tall));
      if (off < best) [best, found] = [off, i];
    }
    return { found, px, py };
  };
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    const { found, px, py } = over(e);
    lit = found;
    onOver(found, px, py);
    s.frame.poke();
  });
  canvas.addEventListener("pointerleave", () => {
    lit = null;
    onOver(null, 0, 0);
    s.frame.poke();
  });
  canvas.addEventListener("click", (e) => {
    const { o, d } = aim(e);
    if (d.y < -0.01) onPick(o.x - (o.y / d.y) * d.x, o.z - (o.y / d.y) * d.z);
  });

  const cabShape = new THREE.SphereGeometry(0.5, 10, 8);
  void s.open();
  return {
    year(tall, seconds) {
      const shown = shared.uT.value;
      for (let i = 0; i < count; i++) was[i] = mix(was[i]!, now[i]!, shown);
      now.set(tall);
      turn = { t: reduced ? 1 : 0, over: Math.max(0.001, seconds) };
      shared.uT.value = turn.t;
      per.was.needsUpdate = per.now.needsUpdate = flatWas.needsUpdate = flatNow.needsUpdate = true;
      s.frame.poke();
    },
    kinds(shown) {
      shared.uShow.value.set(...shown);
      s.frame.poke();
    },
    job(x, z, drawn, reach, trucks) {
      const first = shared.uJob.value.x === 0;
      scale = drawn;
      radius = reach;
      const far = Math.max(reach * 0.62, ...trucks.map(({ site }) => Math.hypot(spot[site * 3]! - x, spot[site * 3 + 2]! - z) * 1.25));
      tight = clamp(far * (root.clientWidth < 700 ? 0.0031 : 0.0042), 0.012, 0.6);
      shared.uJob.value.set(x, z, reach);
      if (first) [mark.x, mark.z] = [x, z];
      for (const r of runs) {
        land.remove(r.tube, r.label.sprite, ...r.cabs);
        r.tube.geometry.dispose();
        (r.tube.material as THREE.Material).dispose();
        r.label.sprite.material.map!.dispose();
        r.label.sprite.material.dispose();
      }
      runs = trucks.map(({ site, label }, n): Run => {
        const from = new THREE.Vector3(spot[site * 3]!, 0.5 * tight, spot[site * 3 + 2]!);
        const to = new THREE.Vector3(x, 0.5 * tight, z);
        const top = from.clone().lerp(to, 0.5).setY(from.distanceTo(to) * 0.42);
        const curve = new THREE.QuadraticBezierCurve3(from, top, to);
        const thick = (n ? 0.8 : 1.5) * tight;
        const tube = new THREE.Mesh(new THREE.TubeGeometry(curve, 48, thick, 6), flat(n ? "#ffffff" : GO, 0));
        const cabs = Array.from({ length: n ? 2 : 4 }, () => new THREE.Mesh(cabShape, flat(n ? "#ffffff" : "#f6ffd0")));
        const text = tag(1, n ? "#ffffff" : GO, 360);
        text.set(label);
        land.add(tube, text.sprite, ...cabs);
        return { curve, tube, cabs, label: text, site, from: reduced ? -9 : time + 0.25 + n * 0.18 };
      });
      s.frame.poke();
    },
    near(on) {
      close_up = on;
      s.frame.poke();
    },
    light(site) {
      lit = site;
      s.frame.poke();
    },
  };
}
