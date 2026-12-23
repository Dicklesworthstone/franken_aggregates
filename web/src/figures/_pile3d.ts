/**
 * A 100,000-ton stockpile being surveyed, in metres. The shell around it is the survey's error and the
 * cap is the missing tonnage. The shell is drawn eight times too thick; everything else is to scale,
 * the drone included, so a second camera flies beside it. frankensim flies the drone. It maps with a
 * camera: each picture takes in the ground its lens would from wherever it has got to, and a point is
 * put on the map once three pictures have seen it.
 */
import * as THREE from "three";
import type { Flight } from "../client/motion-worker";
import { sunlit } from "./_camera";
import { ROTORS, SPEC, VIEW } from "./_craft";
import { craft } from "./_drone";
import { field, floor, heap, REPOSE, scatter } from "./_ground";
import { loader, round } from "./_loader";
import { Bakery, clad, daylight } from "./_matter";
import { Act } from "./_motion";
import { rigFinishes } from "./_rig";
import type { P3 } from "./_stone";
import { glowTexture, studio, tag } from "./_studio";
import { forest, type Planted } from "./_trees";
import { DRONE_FACTS } from "../measured";
import { breathe, clamp, fmt, mix, reduced, rng, smooth } from "./lib";

export interface Scan {
  /** The survey's error and the gap, both in tons, and whether the gap is too big to be error. */
  set(error: number, gap: number, real: boolean): void;
}
const TONS = 100_000;
/** Foot of a cone of that many short tons at 1.6 t/m3 and the angle crushed stone stands at. */
const R = Math.cbrt((3 * TONS * 0.9072) / (1.6 * Math.PI * Math.tan(REPOSE)));
const PEAK = R * Math.tan(REPOSE);
/** Volume follows the cube of size, so a shell of a given tonnage is a third as thick, in proportion. */
const shell = (tons: number) => (tons / TONS / 3) * 8;
/**
 * The survey is flown in this many lines, this high, at this speed. Over the top of the pile each picture
 * then shares three fifths of its ground with the one before it, and as much with the next line's.
 */
const [LINES, HIGH, CRUISE] = [7, PEAK + 27, 4.2];
const WAY = Array.from({ length: LINES }, (_, i): P3[] => {
  const z = mix(-R * 0.98, R * 0.98, i / (LINES - 1));
  const far = R * 1.12 * (i % 2 ? 1 : -1);
  return [[far, HIGH, z], [-far, HIGH, z]];
}).flat();
/** Seconds of flight between frames, the points tried in each picture, and how many must have seen one to place it. */
const [EVERY, TRIED, SEEN] = [1 / 60, 900, 3];

export async function scan(root: HTMLElement, canvas: HTMLCanvasElement): Promise<Scan> {
  const small = innerWidth < 760;
  const goal = { error: shell(3000), cap: Math.cbrt(0.02), real: 0 };
  const now = { ...goal };
  let clock = 0;
  let box = { w: 1, h: 1 };
  const s = studio(
    root,
    canvas,
    27,
    (dt) => {
      const step = Math.min(dt, 0.1);
      if (!reduced) clock += step;
      const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
      for (const key of ["error", "cap", "real"] as const) now[key] = mix(now[key], goal[key], k);
      pose(step);
    },
    (w, h) => (box = { w, h }),
  );
  const { scene, camera, renderer } = s;
  camera.near = 2;
  camera.far = 2400;
  renderer.toneMappingExposure = 0.55;
  const bake = new Bakery(renderer, small ? 512 : 1024);
  const day = daylight(renderer, scene, { azimuth: 242, elevation: 23, haze: 3, cloud: 0.55 });
  sunlit(day.sun, day.toSun, [4, 8, 6], small ? 128 : 150, 96, small ? 2048 : 4096);
  day.sun.shadow.normalBias = 0.09;
  day.sun.shadow.camera.far = 420;
  scene.fog = new THREE.FogExp2(day.horizon(0, -1).multiplyScalar(0.75), 0.0011);

  await breathe();
  /* ---------- The yard and the country behind it ---------- */
  const land = field(17);
  scene.add(await floor(bake, 420, 300, { tint: "#e8dfcd", grid: small ? 90 : 170 }));
  const hills = new THREE.PlaneGeometry(2600, 900, 150, 60).rotateX(-Math.PI / 2);
  const at = hills.getAttribute("position") as THREE.BufferAttribute;
  for (let i = 0; i < at.count; i++) {
    const [x, z] = [at.getX(i), at.getZ(i)];
    const t = clamp((440 - z) / 700, 0, 1);
    at.setXYZ(i, x, -0.6 + smooth(t * 5) * 3 + t * (24 + 70 * land.fbm(x * 0.0021 + 5, z * 0.0021, 4)) + 7 * land.fbm(x * 0.03, z * 0.03, 3) * t, z - 545);
  }
  hills.computeVertexNormals();
  const ridge = new THREE.Mesh(hills, clad(bake.get("turf", 512), { color: "#87956a", tiles: 0.05 }));
  ridge.receiveShadow = true;
  scene.add(ridge);
  await breathe();
  const lots = rng(4);
  const planted: Planted[] = [];
  for (let i = 0; i < 4000 && planted.length < (small ? 90 : 290); i++) {
    const [x, z] = [-230 + lots() * 460, -104 - lots() ** 1.6 * 60];
    if (planted.some((t) => Math.hypot(t.x - x, t.z - z) < (z > -113 ? 3 : 5))) continue;
    // Young oak fills the edge of the wood, where there is light.
    const edge = z > -113;
    planted.push({ species: !edge && lots() < 0.55 ? "pine" : "oak", x, y: 0.2, z, size: edge ? 0.16 + lots() * 0.26 : 0.64 + lots() * 0.42 });
  }
  const trees = await forest(renderer, bake, planted, true, small ? 2 : 3);
  scene.add(trees.group);

  await breathe();
  /* ---------- The pile ---------- */
  const STONE = "#cdb489";
  const pile = heap(bake, { grain: 0.05, stones: 0, colour: STONE, seed: 12 });
  pile.size(R);
  scene.add(pile.group);
  const form = (pile.group.children[0] as THREE.Mesh).geometry;
  // What has rolled to the foot.
  scene.add(
    scatter(
      bake,
      small ? 500 : 1700,
      9,
      (r) => {
        const a = r() * Math.PI * 2;
        const out = R * (0.97 + r() ** 2 * 0.09);
        const [x, z] = [Math.cos(a) * out, Math.sin(a) * out];
        return { x, y: pile.height(x, z), z, size: 0.05 + r() ** 3 * 0.22 };
      },
      STONE,
    ),
  );
  // A 30 t loader at work on the near side, for scale.
  await breathe();
  const digger = await loader(rigFinishes(bake, "#d79a1c", true), bake, STONE);
  scene.add(digger.group);
  const DIG = -26;
  const plan = round(DIG, Math.sqrt(R * R - DIG * DIG) + 1.5, Math.sqrt(R * R - DIG * DIG) + 22);

  await breathe();
  /* ---------- What the survey can't settle, and what's missing ---------- */
  const film = new THREE.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    uniforms: { c: { value: new THREE.Color("#ffd873") } },
    vertexShader:
      "varying vec3 n; varying vec3 v; varying vec3 p; void main(){ p = position; vec4 m = modelViewMatrix * vec4(position, 1.); n = normalize(normalMatrix * normal); v = normalize(-m.xyz); gl_Position = projectionMatrix * m; }",
    fragmentShader: `varying vec3 n; varying vec3 v; varying vec3 p; uniform vec3 c;
      void main(){
        float rim = pow(1. - abs(dot(normalize(n), v)), 2.2);
        // Contours, one for each two metres of height.
        float k = p.y / 2.; float edge = fwidth(k);
        float ring = 1. - smoothstep(edge * .7, edge * 1.7, abs(fract(k) - .5));
        gl_FragColor = vec4(c, (.05 + rim * .5 + ring * .34) * smoothstep(0., .4, p.y));
      }`,
  });
  const outer = new THREE.Mesh(form, film);
  outer.renderOrder = 4;
  scene.add(outer);
  const [pale, red] = [new THREE.Color("#ffe9b8"), new THREE.Color("#ff5a4a")];
  // The missing tons, as the top of the pile they would have made. Drawn over the shell.
  const capSkin = new THREE.MeshLambertMaterial({ color: red, transparent: true, opacity: 0.78, depthWrite: false, depthTest: false, emissive: red, emissiveIntensity: 0.35 });
  const cap = new THREE.Mesh(form, capSkin);
  cap.renderOrder = 5;
  scene.add(cap);
  const missing = tag(1);
  scene.add(missing.sprite);

  await breathe();
  /* ---------- The drone and its camera ---------- */
  const flyer = await craft();
  scene.add(flyer.group);
  const mark = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTexture(), color: "#d7ff3e", blending: THREE.AdditiveBlending, depthWrite: false, transparent: true, sizeAttenuation: false, fog: false }));
  mark.scale.setScalar(0.028);
  scene.add(mark);
  // What its camera takes in: the sides of the view, and its edge on the pile. Both brighten as the shutter opens.
  const SIDE = 11;
  const light = (opacity: number) => ({ color: "#d7ff3e", transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending, toneMapped: false, fog: false });
  const view = new THREE.BufferAttribute(new Float32Array((SIDE * 4 + 1) * 3), 3).setUsage(THREE.DynamicDrawUsage);
  const loop = Array.from({ length: SIDE * 4 }, (_, i) => i + 1);
  const shape = (index: number[]) => new THREE.BufferGeometry().setAttribute("position", view).setIndex(index);
  const walls = new THREE.Mesh(shape(loop.flatMap((i) => [0, i, loop[i % loop.length]!])), new THREE.MeshBasicMaterial({ ...light(0.05), side: THREE.DoubleSide }));
  const lines = new THREE.LineSegments(shape([...loop.flatMap((i) => [i, loop[i % loop.length]!]), ...[0, 1, 2, 3].flatMap((k) => [0, 1 + k * SIDE])]), new THREE.LineBasicMaterial(light(0.7)));
  const stations = new THREE.BufferAttribute(new Float32Array(400 * 3), 3).setUsage(THREE.DynamicDrawUsage);
  const taken = new THREE.Points(new THREE.BufferGeometry().setAttribute("position", stations), new THREE.PointsMaterial({ ...light(0.85), size: 2.4, sizeAttenuation: false }));
  for (const o of [walls, lines, taken]) {
    o.frustumCulled = false;
    scene.add(o);
  }
  // Every point placed so far on this survey, coloured by height as survey software does.
  const KEPT = small ? 26_000 : 52_000;
  const read = new THREE.BufferAttribute(new Float32Array(KEPT * 3), 3).setUsage(THREE.DynamicDrawUsage);
  const cloud = new THREE.BufferGeometry().setAttribute("position", read);
  const ink = new THREE.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    uniforms: { size: { value: 2 }, high: { value: PEAK } },
    vertexShader:
      "varying float up; uniform float size, high; void main(){ up = position.y / high; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); gl_Position.z -= .0006 * gl_Position.w; gl_PointSize = size; }",
    fragmentShader:
      "varying float up; void main(){ vec3 c = mix(vec3(.16,.56,.95), vec3(.35,.9,.5), smoothstep(0.,.4,up)); gl_FragColor = vec4(mix(c, vec3(.92,1.,.25), smoothstep(.35,.85,up)), .85); }",
  });
  const dots = new THREE.Points(cloud, ink);
  dots.frustumCulled = false;
  dots.renderOrder = 3;
  scene.add(dots);
  let [next, laid] = [0, 0];

  const [from, ray, hit] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
  /** Where the camera was and which way the craft was headed. The gimbal keeps the picture level. */
  interface Picture { x: number; y: number; z: number; ahead: readonly [number, number] }
  const nose = new THREE.Vector3();
  const now_ = (): Picture => {
    nose.set(0, 0, 1).applyQuaternion(turn);
    const flat = Math.hypot(nose.x, nose.z);
    return { x: place.x, y: place.y, z: place.z, ahead: [nose.x / flat, nose.z / flat] };
  };
  /** Where the ground is that falls at a place in a picture: `u` along its long side, `v` along its short one, as slopes. */
  function strike({ x, y, z, ahead: [ax, az] }: Picture, u: number, v: number) {
    from.set(x, y, z);
    ray.set(u * az + v * ax, -1, v * az - u * ax);
    const above = (t: number) => y - t > pile.height(x + ray.x * t, z + ray.z * t);
    let near = Math.max(0, y - PEAK * 1.02);
    let far = y;
    const step = (y - near) / 22;
    for (let t = near + step; t < y; t += step) {
      if (!above(t)) {
        far = t;
        break;
      }
      near = t;
    }
    for (let i = 0; i < 9; i++) {
      const t = (near + far) / 2;
      if (above(t)) near = t;
      else far = t;
    }
    return hit.copy(from).addScaledVector(ray, far);
  }
  const sees = ({ x, y, z, ahead: [ax, az] }: Picture, p: THREE.Vector3) => {
    const deep = y - p.y;
    const [dx, dz] = [p.x - x, p.z - z];
    return Math.abs(dx * az - dz * ax) < VIEW[0] * deep && Math.abs(dx * ax + dz * az) < VIEW[1] * deep;
  };
  let pictures: Picture[] = [];
  let [flash, trying] = [0, 0];
  const pick = rng(71);
  function shoot() {
    const p = now_();
    if (pictures.length < 400) stations.setXYZ(pictures.length, p.x, p.y, p.z);
    pictures.push(p);
    stations.needsUpdate = true;
    [flash, trying] = [1, TRIED];
  }
  /** Tries some spots in the newest picture, and keeps those that enough pictures share. */
  function match(some: number) {
    const newest = pictures.at(-1)!;
    for (let i = 0; i < some; i++) {
      const p = strike(newest, (pick() * 2 - 1) * VIEW[0], (pick() * 2 - 1) * VIEW[1]);
      let seen = 1;
      for (let k = pictures.length - 2; k >= 0 && seen < SEEN; k--) if (sees(pictures[k]!, p)) seen++;
      if (seen < SEEN) continue;
      read.setXYZ(next, p.x, p.y, p.z);
      next = (next + 1) % KEPT;
      laid = Math.min(KEPT, laid + 1);
    }
    read.needsUpdate = true;
  }

  const place = new THREE.Vector3(R * 0.2, HIGH, WAY[6]![2]);
  const [turn, turn2] = [new THREE.Quaternion(), new THREE.Quaternion()];
  let spins: [number, number][] = [0.3, 1.2, 0.8, 2.1].map((a) => [a, 0]);
  let [speed, leg, since, told] = [0, -1, 0, 0];
  let act: Act<object> | undefined;
  if (reduced) {
    // Held still for anyone who has asked for less motion, with the lines flown so far on the map.
    const long = R * 1.12;
    const gap = CRUISE * DRONE_FACTS.every.value;
    const at = place.clone();
    for (let i = 0; i < 4; i++) {
      const way = i % 2 ? -1 : 1;
      turn.setFromAxisAngle(new THREE.Vector3(0, 1, 0), (way * Math.PI) / 2);
      for (let along = -long; along <= (i === 3 ? -at.x : long); along += gap) {
        place.set(way * along, HIGH, WAY[i * 2]![2]);
        shoot();
        match(TRIED);
      }
      await breathe();
    }
    place.copy(at);
  } else {
    const flight: Flight = { craft: SPEC(), start: WAY[0]!, way: WAY, cruise: CRUISE, wind: [1.6, 0, -2.4] };
    new Act<object>(EVERY, 5).open("survey", flight).then(
      (a) => (act = a),
      () => {},
    );
  }

  await breathe();
  /* ---------- The second camera ---------- */
  const lens = root.querySelector<HTMLElement>("[data-lens]");
  const readout = root.querySelector<HTMLElement>("[data-flight]");
  const chase = new THREE.PerspectiveCamera(30, 1.5, 0.05, 2400);
  const hidden = [outer, cap, mark, missing.sprite];
  s.after = () => {
    if (!lens?.offsetWidth) return;
    const [w, h] = [lens.offsetWidth, lens.offsetHeight];
    const [x, y] = [lens.offsetLeft, box.h - lens.offsetTop - h];
    chase.aspect = w / h;
    chase.updateProjectionMatrix();
    renderer.setScissorTest(true);
    renderer.setScissor(x, y, w, h);
    renderer.setViewport(x, y, w, h);
    const was = hidden.map((o) => o.visible);
    for (const o of hidden) o.visible = false;
    renderer.shadowMap.autoUpdate = false;
    renderer.render(scene, chase);
    renderer.shadowMap.autoUpdate = true;
    hidden.forEach((o, i) => (o.visible = was[i]!));
    renderer.setScissorTest(false);
    renderer.setViewport(0, 0, box.w, box.h);
  };

  function pose(dt: number) {
    const step = Math.min(dt, 0.1);
    outer.scale.setScalar(1 + now.error);
    cap.visible = missing.sprite.visible = now.cap > 0.02;
    const size = Math.max(now.cap, 0.0001);
    cap.scale.setScalar(size * 1.012);
    cap.position.y = PEAK * (1 - size) * 1.002;
    capSkin.color.copy(pale).lerp(red, 0.55 + now.real * 0.45);
    capSkin.emissive.copy(capSkin.color);

    const play = act?.play(dt, {});
    if (play) {
      const [a, b] = [play.a.drone!, play.b.drone!];
      place.set(mix(a[0]!, b[0]!, play.t), mix(a[1]!, b[1]!, play.t), mix(a[2]!, b[2]!, play.t));
      turn.set(a[3]!, a[4]!, a[5]!, a[6]!).slerp(turn2.set(b[3]!, b[4]!, b[5]!, b[6]!), play.t).normalize();
      // A rotor turns more than once between frames, so its angle is carried on from the last one.
      spins = ROTORS.map(([, , way], i) => [a[7 + i * 2]! - way * a[8 + i * 2]! * EVERY * play.t, a[8 + i * 2]!]);
      speed = Math.hypot(b[0]! - a[0]!, b[2]! - a[2]!) / EVERY;
      if (play.b.leg![0]! < leg) {
        laid = next = 0;
        pictures = [];
      }
      leg = play.b.leg![0]!;
      // Pictures are taken along the lines, and not on the way across to the next one.
      since += step;
      if (leg % 2 && since > DRONE_FACTS.every.value) {
        since = 0;
        shoot();
      }
      const some = Math.min(trying, Math.ceil(step * 700));
      if (some) match(some);
      trying -= some;
    }
    cloud.setDrawRange(0, laid);
    ink.uniforms.size!.value = Math.max(1.5, renderer.getPixelRatio() * (box.w < 520 ? 1 : 1.35));
    flyer.pose(place, turn, spins);
    mark.position.copy(place);
    const live = now_();
    view.setXYZ(0, live.x, live.y - 0.1, live.z);
    for (let k = 0; k < SIDE * 4; k++) {
      const [side, t] = [Math.floor(k / SIDE), ((k % SIDE) / SIDE) * 2 - 1];
      const [u, v] = [[t, -1], [1, t], [-t, 1], [-1, -t]][side]!;
      const p = strike(live, u! * VIEW[0], v! * VIEW[1]);
      view.setXYZ(k + 1, p.x, p.y + 0.15, p.z);
    }
    view.needsUpdate = true;
    flash *= Math.exp(-dt * 5);
    walls.material.opacity = 0.045 + flash * 0.16;
    lines.material.opacity = 0.55 + flash * 0.45;
    taken.geometry.setDrawRange(0, Math.min(400, pictures.length));

    const job = plan.at(reduced ? 1.6 : clock % plan.total);
    digger.group.position.set(job.x, 0, job.z);
    digger.group.rotation.y = job.turn;
    digger.pose(job);
    trees.sway(0.3, 0.12, clock);

    const dist = Math.max((R * 2.5) / (2 * Math.tan((camera.fov * Math.PI) / 360) * camera.aspect), 172);
    const swing = -0.4 + s.lean.x * 0.12 + Math.sin(clock * 0.07) * 0.1;
    const tilt = 0.2 + s.lean.y * 0.04;
    camera.position.set(Math.sin(swing) * dist * Math.cos(tilt), 6 + Math.sin(tilt) * dist, Math.cos(swing) * dist * Math.cos(tilt));
    camera.lookAt(box.w > 900 ? R * 0.3 : 0, PEAK * 0.8, 0);
    missing.grow(dist * (box.w < 700 ? 0.036 : 0.042));
    missing.sprite.position.set(box.w < 480 ? dist * 0.05 : box.w < 900 ? dist * -0.11 : 0, PEAK * (1 + now.error) + dist * 0.028, 0);

    // Beside the drone and a little above it, with the pile beneath.
    const beside = 0.7 + Math.sin(clock * 0.11) * 0.5;
    chase.position.set(Math.sin(beside) * 0.98, 0.42, Math.cos(beside) * 0.98).add(place);
    chase.lookAt(place.x, place.y - 0.035, place.z);
    if (readout && play && (told += dt) > 0.25) {
      told = 0;
      readout.textContent = `${fmt(speed * 2.23694)} mph, ${fmt(place.y * 3.28084)} ft up, ${pictures.length} ${pictures.length === 1 ? "picture" : "pictures"}`;
    }
  }
  void s.open();
  return {
    set(error, gap, real) {
      goal.error = shell(error);
      goal.cap = Math.cbrt(gap / TONS);
      goal.real = real ? 1 : 0;
      missing.set(`${fmt(gap)} tons missing`, real ? "#ff8f82" : "#fffdf6");
      s.frame.poke();
    },
  };
}
