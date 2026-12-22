/**
 * The bench before a shot: two rows of loaded holes behind the face, and the nearest house on the
 * ground above. As each hole fires, a ring of ground motion leaves it, and rings that leave close
 * together add up on their way to the house.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { clamp, mix, reduced } from "./lib";
import { box, fbm, glowTexture, noise, speckle, studio, tag } from "./_studio";

export interface Bench {
  /** Pounds in each hole, feet to the house, and whether the plan is over the limit. */
  set(charge: number, distance: number, over: boolean): void;
  /** The shot clock in milliseconds, and when each hole really fired this time round. */
  at(ms: number, fired: number[]): void;
}
const HIGH = 7.5;
/** Holes 1, 3, 5, 7 stand in the front row and 2, 4, 6, 8 behind them. */
const HOLES = Array.from({ length: 8 }, (_, i) => new THREE.Vector3(-15 + Math.floor(i / 2) * 4.6 + (i % 2) * 2.3, 0, i % 2 ? -6 : -2.6));

export function bench(root: HTMLElement, canvas: HTMLCanvasElement): Bench {
  let clock = -10;
  let fired: number[] = HOLES.map(() => 1e9);
  const goal = { charge: 60, house: 13, over: 0 };
  const now = { ...goal };
  let wide = 2.4;
  const s = studio(
    root,
    canvas,
    26,
    (dt) => {
      const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
      for (const key of ["charge", "house", "over"] as const) now[key] = mix(now[key], goal[key], k);
      pose();
    },
    (w, h) => {
      wide = w / h;
    },
  );
  const { scene, camera, renderer } = s;
  renderer.toneMappingExposure = 1.2;
  scene.background = new THREE.Color("#120f0d");
  scene.fog = new THREE.Fog("#2a1d17", 62, 130);

  scene.add(new THREE.HemisphereLight("#93a9d8", "#4b3527", 0.95));
  const sun = new THREE.DirectionalLight("#ffd9a8", 3.3);
  sun.position.set(-26, 26, 24);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -36, right: 36, top: 24, bottom: -24, near: 5, far: 100 });
  sun.shadow.bias = -0.0008;
  sun.shadow.normalBias = 0.08;
  scene.add(sun);
  const rim = new THREE.DirectionalLight("#ff8438", 1.5);
  rim.position.set(30, 9, -26);
  scene.add(rim);

  /* ---------- Ground, face and floor in one skin ---------- */
  const shots = HOLES.map((h) => new THREE.Vector4(h.x, h.z, -1, 1));
  const hot = { value: 0 };
  const [cols, from, to] = [300, -52, 62];
  // Rows run from far behind the bench to its edge, down the face, and out across the floor.
  const rows: [z: number, y: number, part: 0 | 1 | 2][] = [];
  for (let i = 0; i <= 34; i++) rows.push([mix(-60, -0.35, (i / 34) ** 0.55), 0, 0]);
  for (let i = 0; i <= 26; i++) rows.push([mix(0, 1.7, i / 26), -HIGH * (i / 26), 1]);
  for (let i = 1; i <= 14; i++) rows.push([mix(1.7, 26, i / 14), -HIGH, 2]);
  const beds = ["#a48d70", "#8a755f", "#b8a07e", "#77695b", "#a8927a"].map((c) => new THREE.Color(c));
  const [grass, dirt, floor] = [new THREE.Color("#4c4a30"), new THREE.Color("#7a6a54"), new THREE.Color("#6e6153")];
  const at: number[] = [];
  const colours: number[] = [];
  const uv: number[] = [];
  const index: number[] = [];
  const c = new THREE.Color();
  for (const [z, y, part] of rows) {
    for (let k = 0; k <= cols; k++) {
      const x = mix(from, to, k / cols);
      const wander = (noise(x * 0.16 + 3, 1) - 0.5) * 2.6;
      const chip = part === 1 ? (fbm(x * 0.7, y * 0.75 + 4) - 0.5) * 2.7 : 0;
      const toe = part === 1 ? Math.max(0, -y / HIGH - 0.72) * 5 * noise(x * 0.8, 9) : 0;
      const swell = part === 0 ? (fbm(x * 0.09, z * 0.09) - 0.5) * clamp(-z - 9, 0, 14) * 0.16 : part === 2 ? (fbm(x * 0.5, z * 0.5) - 0.5) * 0.5 : 0;
      at.push(x, y + swell, z + (part === 0 ? wander * clamp(1 + z / 6, 0, 1) : wander) + chip + toe);
      uv.push(x * 0.12, (z - y) * 0.12);
      const v = 0.72 + fbm(x * 0.6 + 1, (z - y) * 0.6) * 0.6;
      if (part === 1) c.copy(beds[Math.floor((-y / HIGH) * 7 + noise(x * 0.12, 2) * 1.6) % beds.length]!).multiplyScalar(v);
      else if (part === 2) c.copy(floor).multiplyScalar(v * 0.8);
      else c.copy(dirt).lerp(grass, clamp((-z - 9) / 5 + fbm(x * 0.3, z * 0.3) - 0.5, 0, 1)).multiplyScalar(v);
      colours.push(c.r, c.g, c.b);
    }
  }
  for (let r = 0; r + 1 < rows.length; r++) {
    for (let k = 0; k < cols; k++) {
      const a = r * (cols + 1) + k;
      const b = a + cols + 1;
      index.push(a, b, a + 1, b, b + 1, a + 1);
    }
  }
  const skin = new THREE.BufferGeometry();
  skin.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  skin.setAttribute("color", new THREE.Float32BufferAttribute(colours, 3));
  skin.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  skin.setIndex(index);
  skin.computeVertexNormals();
  const stone = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, bumpMap: speckle(256, 230, 3), bumpScale: 3 });
  stone.onBeforeCompile = (shader) => {
    shader.uniforms.shots = { value: shots };
    shader.uniforms.hot = hot;
    shader.vertexShader = shader.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vAt;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvAt = position;");
    shader.fragmentShader = shader.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vAt;\nuniform vec4 shots[8];\nuniform float hot;")
      .replace(
        "#include <emissivemap_fragment>",
        `#include <emissivemap_fragment>
        float wave = 0.;
        for (int i = 0; i < 8; i++) {
          if (shots[i].z < 0.) continue;
          float d = length(vAt - vec3(shots[i].x, -4.5, shots[i].y));
          float r = d - shots[i].z * 1.05 - 3.;
          wave += shots[i].w * exp(-r * r * .9) * exp(-d * .035) * (1. - smoothstep(20., 48., shots[i].z));
        }
        totalEmissiveRadiance += mix(vec3(1.,.50,.16), vec3(1.,.22,.12), hot * smoothstep(.75, 1.5, wave)) * wave * .85;`,
      );
  };
  const rock = new THREE.Mesh(skin, stone);
  rock.receiveShadow = rock.castShadow = true;
  scene.add(rock);

  /* ---------- Holes ---------- */
  const glow = glowTexture();
  const through = { transparent: true, depthTest: false, depthWrite: false, toneMapped: false } as const;
  const bore = new THREE.CylinderGeometry(0.17, 0.17, 1, 14).translate(0, -0.5, 0);
  const cone = new THREE.ConeGeometry(0.62, 0.5, 18).translate(0, 0.2, 0);
  const holes = HOLES.map((spot, i) => {
    const pipe = new THREE.Mesh(bore, new THREE.MeshBasicMaterial({ color: "#0c0a08", opacity: 0.6, ...through }));
    pipe.scale.y = HIGH - 0.3;
    const charge = new THREE.Mesh(bore, new THREE.MeshBasicMaterial({ color: "#ff8a3d", opacity: 0.95, ...through }));
    const collar = new THREE.Mesh(cone, new THREE.MeshStandardMaterial({ color: "#b3a68e", roughness: 1 }));
    collar.castShadow = true;
    const flash = new THREE.Sprite(new THREE.SpriteMaterial({ map: glow, color: "#ffb45e", blending: THREE.AdditiveBlending, opacity: 0, ...through }));
    const name = tag(0.98);
    name.set(String(i + 1));
    [pipe.renderOrder, charge.renderOrder, flash.renderOrder] = [5, 6, 7];
    pipe.position.copy(spot);
    collar.position.copy(spot);
    name.sprite.position.set(spot.x, 1.55, spot.z);
    scene.add(pipe, charge, collar, flash, name.sprite);
    return { spot, charge, flash, name };
  });

  /* ---------- The house ---------- */
  const house = new THREE.Group();
  const add = (g: THREE.BufferGeometry, m: THREE.Material) => {
    const mesh = new THREE.Mesh(g, m);
    mesh.castShadow = mesh.receiveShadow = true;
    house.add(mesh);
    return mesh;
  };
  const pane = new THREE.MeshBasicMaterial({ color: "#ffd590", toneMapped: false });
  add(box(3.6, 2.4, 2.8, 0, 1.2, 0), new THREE.MeshStandardMaterial({ color: "#d8cdb8", roughness: 0.9 }));
  add(new THREE.CylinderGeometry(0.01, 2.65, 1.7, 4, 1).rotateY(Math.PI / 4).scale(1.12, 1, 0.86).translate(0, 3.2, 0), new THREE.MeshStandardMaterial({ color: "#6b4a3a", roughness: 0.9, flatShading: true }));
  add(box(0.42, 1.2, 0.42, 1, 3.5, -0.4), new THREE.MeshStandardMaterial({ color: "#7d5a49" }));
  add(mergeGeometries([box(0.72, 0.8, 0.06, -1.05, 1.4, 1.42), box(0.72, 0.8, 0.06, 1.05, 1.4, 1.42), box(0.06, 0.8, 0.8, -1.82, 1.4, 0)]), pane).castShadow = false;
  add(box(0.62, 1.45, 0.06, 0, 0.72, 1.42), new THREE.MeshStandardMaterial({ color: "#4b3529" }));
  const feet = tag(1.15);
  scene.add(house, feet.sprite);
  const leaf = new THREE.MeshStandardMaterial({ color: "#38432a", roughness: 1, flatShading: true });
  for (let i = 0; i < 26; i++) {
    const tall = 2.2 + noise(i * 1.7, 8) * 2.6;
    const tree = new THREE.Mesh(new THREE.ConeGeometry(tall * 0.34, tall, 7), leaf);
    tree.position.set(-44 + i * 4 + noise(i * 3.1, 5) * 4, tall / 2, -19 - noise(i * 2.3, 2) * 9);
    tree.castShadow = true;
    scene.add(tree);
  }
  const tape = new THREE.Line(
    new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(), new THREE.Vector3(1, 0, 0)]),
    new THREE.LineDashedMaterial({ color: "#fffdf6", dashSize: 0.7, gapSize: 0.5, transparent: true, opacity: 0.55, depthTest: false }),
  );
  tape.frustumCulled = false;
  scene.add(tape);

  const pop = new THREE.PointLight("#ff9a4a", 0, 26, 1.7);
  scene.add(pop);
  const [orange, white, amber, red] = ["#ff8a3d", "#fff3d6", "#ffd590", "#ff6f61"].map((v) => new THREE.Color(v)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  function pose() {
    let best = 0;
    pop.intensity = 0;
    holes.forEach((h, i) => {
      const age = clock - fired[i]!;
      const lit = age >= 0 ? Math.exp(-age / 5) : 0;
      const tall = (HIGH - 1.2) * clamp(0.14 + (now.charge / 120) * 0.72, 0, 0.9);
      const top = -(HIGH - 0.4) + tall;
      h.charge.scale.set(1.25 + lit, tall, 1.25 + lit);
      h.charge.position.set(h.spot.x, top, h.spot.z);
      h.charge.material.color.copy(orange).lerp(white, lit);
      h.charge.material.opacity = age > 0 ? mix(0.32, 1, lit) : 0.95;
      h.flash.position.set(h.spot.x, top - tall / 2, h.spot.z);
      h.flash.scale.setScalar(6 + (now.charge / 120) * 7);
      h.flash.material.opacity = lit;
      if (lit > best) {
        best = lit;
        pop.position.set(h.spot.x, 1.4, h.spot.z + 0.6);
        pop.intensity = lit * 240;
      }
      shots[i]!.set(h.spot.x, h.spot.z, age, 0.35 + now.charge / 110);
    });
    hot.value = now.over;
    // The ground moves the house a little as each ring goes by.
    let shake = 0;
    for (const v of shots) {
      if (v.z < 0) continue;
      const r = Math.hypot(now.house - v.x, -7.5 - v.y, 4.5) - v.z * 1.05 - 3;
      shake += v.w * Math.exp(-r * r * 0.5);
    }
    house.position.set(now.house + Math.sin(clock * 5) * shake * 0.07, 0, -7.5);
    house.rotation.z = Math.sin(clock * 4) * shake * 0.012;
    pane.color.copy(amber).lerp(red, now.over);
    const line = tape.geometry.attributes.position as THREE.BufferAttribute;
    line.setXYZ(0, HOLES[7]!.x + 1.4, 0.1, -7.5);
    line.setXYZ(1, now.house - 2.4, 0.1, -7.5);
    feet.sprite.position.set((HOLES[7]!.x + now.house - 1) / 2, 1.1, -7.5);
    line.needsUpdate = true;
    tape.computeLineDistances();
    // Framed on the bench and the house, wherever the house stands.
    const span = Math.max(34, now.house + 24) * (wide < 1.7 ? 1.02 : 1.1);
    const dist = Math.max(span / (2 * Math.tan((camera.fov * Math.PI) / 360) * wide), 34);
    const mid = (now.house - 17) / 2;
    const k = wide < 1.7 ? 1.75 : 1;
    feet.grow(k);
    for (const h of holes) h.name.grow(k);
    const swing = 0.2 + s.lean.x * 0.07;
    const tilt = 0.4 + s.lean.y * 0.04;
    camera.position.set(mid + Math.sin(swing) * dist * Math.cos(tilt), Math.sin(tilt) * dist - 1, Math.cos(swing) * dist * Math.cos(tilt));
    camera.lookAt(mid, -1.6, -2);
  }
  return {
    set(charge, distance, over) {
      goal.charge = charge;
      goal.house = mix(7.5, 27, (distance - 300) / 700);
      goal.over = over ? 1 : 0;
      feet.set(`${distance.toLocaleString("en-US")} ft`, over ? "#ff8f82" : "#fffdf6");
      s.frame.poke();
    },
    at(ms, when) {
      clock = ms;
      fired = when;
    },
  };
}
