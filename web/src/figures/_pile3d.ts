/**
 * A stockpile being surveyed. The shell around it is the survey's error and the cap is the missing
 * tonnage, both on a 100,000-ton pile. The shell is drawn eight times too thick; the cap is to scale.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { fmt, mix, reduced, rng } from "./lib";
import { box, glowTexture, pileGeometry, SLOPE, speckle, studio, tag } from "./_studio";

export interface Scan {
  /** The survey's error and the gap, both in tons, and whether the gap is too big to be error. */
  set(error: number, gap: number, real: boolean): void;
}
const TONS = 100_000;
const R = 6;
/** Volume follows the cube of size, so a shell of a given tonnage is a third as thick, in proportion. */
const shell = (tons: number) => (tons / TONS / 3) * 8;

export function scan(root: HTMLElement, canvas: HTMLCanvasElement): Scan {
  const goal = { error: shell(3000), cap: Math.cbrt(0.02), real: 0 };
  const now = { ...goal };
  let clock = 0.6;
  let wide = 1.6;
  const s = studio(
    root,
    canvas,
    27,
    (dt) => {
      if (!reduced) clock += dt;
      const k = reduced ? 1 : 1 - Math.exp(-dt * 7);
      for (const key of ["error", "cap", "real"] as const) now[key] = mix(now[key], goal[key], k);
      pose();
    },
    (w, h) => {
      wide = w / h;
    },
  );
  const { scene, camera } = s;
  scene.background = new THREE.Color("#110f0c");
  scene.fog = new THREE.Fog("#231a13", 30, 72);
  scene.add(new THREE.HemisphereLight("#9db2dc", "#4b3b2e", 0.9));
  const sun = new THREE.DirectionalLight("#ffe0b0", 3.2);
  sun.position.set(-13, 15, 11);
  sun.castShadow = true;
  sun.shadow.mapSize.set(1024, 1024);
  Object.assign(sun.shadow.camera, { left: -13, right: 13, top: 11, bottom: -11, near: 2, far: 50 });
  sun.shadow.normalBias = 0.05;
  scene.add(sun);
  const rim = new THREE.DirectionalLight("#ff8a3a", 1.8);
  rim.position.set(14, 5, -12);
  scene.add(rim);

  const dirt = speckle(256, 150, 14);
  const ground = new THREE.Mesh(new THREE.PlaneGeometry(160, 160).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: "#5f5448", roughness: 1, map: dirt, bumpMap: dirt, bumpScale: 1.4 }));
  ground.receiveShadow = true;
  scene.add(ground);

  /* ---------- The pile, with the scanner's line on it ---------- */
  const sand = new THREE.Color("#d8b266");
  const line = { value: 0 };
  const skin = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, bumpMap: speckle(128, 230, 2), bumpScale: 1.6 });
  skin.onBeforeCompile = (shader) => {
    shader.uniforms.line = line;
    shader.vertexShader = shader.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vAt;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvAt = position;");
    shader.fragmentShader = shader.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vAt;\nuniform float line;")
      .replace("#include <emissivemap_fragment>", "#include <emissivemap_fragment>\nfloat off = (vAt.x - line) * 26.;\ntotalEmissiveRadiance += vec3(.84, 1., .24) * exp(-off * off) * 1.5;");
  };
  const pile = new THREE.Mesh(pileGeometry(15, 0.03, sand), skin);
  pile.scale.setScalar(R);
  pile.castShadow = pile.receiveShadow = true;
  scene.add(pile);
  const stones = new THREE.InstancedMesh(new THREE.IcosahedronGeometry(1, 0), new THREE.MeshStandardMaterial({ roughness: 1, flatShading: true }), 900);
  const lots = rng(4);
  const dummy = new THREE.Object3D();
  const tint = new THREE.Color();
  for (let i = 0; i < 900; i++) {
    const a = lots() * Math.PI * 2;
    const t = lots() ** 0.45 * 1.05;
    const size = 0.05 + lots() * 0.09;
    dummy.position.set(Math.cos(a) * t * R, Math.max(0, SLOPE * (1 - t)) * R + size * 0.2, Math.sin(a) * t * R);
    dummy.rotation.set(lots() * 6, lots() * 6, lots() * 6);
    dummy.scale.set(size, size * 0.7, size);
    dummy.updateMatrix();
    stones.setMatrixAt(i, dummy.matrix);
    stones.setColorAt(i, tint.copy(sand).multiplyScalar(0.55 + lots() * 0.6));
  }
  stones.castShadow = stones.receiveShadow = true;
  scene.add(stones);

  /* ---------- What the survey can't settle, and what's missing ---------- */
  const film = new THREE.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    side: THREE.DoubleSide,
    uniforms: { c: { value: new THREE.Color("#ffd873") } },
    vertexShader:
      "varying vec3 n; varying vec3 v; varying vec3 p; void main(){ p = position; vec4 m = modelViewMatrix * vec4(position, 1.); n = normalize(normalMatrix * normal); v = normalize(-m.xyz); gl_Position = projectionMatrix * m; }",
    fragmentShader:
      "varying vec3 n; varying vec3 v; varying vec3 p; uniform vec3 c; void main(){ float rim = pow(1. - abs(dot(normalize(n), v)), 1.6); float ring = 1. - smoothstep(.02, .06, abs(fract(p.y * 13.) - .5)); gl_FragColor = vec4(c, .08 + rim * .42 + ring * .2); }",
  });
  const outer = new THREE.Mesh(new THREE.ConeGeometry(1, SLOPE, 96, 14, true).translate(0, SLOPE / 2, 0), film);
  outer.renderOrder = 4;
  scene.add(outer);
  const [pale, red] = [new THREE.Color("#ffe9b8"), new THREE.Color("#ff6f61")];
  const capSkin = new THREE.MeshBasicMaterial({ color: red, transparent: true, opacity: 0.62, depthWrite: false, depthTest: false, toneMapped: false });
  const cap = new THREE.Mesh(new THREE.ConeGeometry(1.03, SLOPE * 1.03, 64).translate(0, (SLOPE * 1.03) / 2, 0), capSkin);
  cap.renderOrder = 5;
  scene.add(cap);
  const missing = tag(0.86);
  scene.add(missing.sprite);

  /* ---------- The drone ---------- */
  const drone = new THREE.Group();
  const arms = new THREE.Mesh(
    mergeGeometries([box(0.62, 0.18, 0.44, 0, 0, 0), box(1.5, 0.06, 0.08, 0, 0.04, 0).rotateY(0.72), box(1.5, 0.06, 0.08, 0, 0.04, 0).rotateY(-0.72)]),
    new THREE.MeshStandardMaterial({ color: "#e8e4d8", roughness: 0.4, metalness: 0.2 }),
  );
  arms.castShadow = true;
  drone.add(arms);
  const blade = new THREE.CircleGeometry(0.34, 24).rotateX(-Math.PI / 2);
  const blur = new THREE.MeshBasicMaterial({ color: "#fffdf6", transparent: true, opacity: 0.26, side: THREE.DoubleSide, depthWrite: false });
  for (const a of [0.72, -0.72, Math.PI + 0.72, Math.PI - 0.72]) {
    const m = new THREE.Mesh(blade, blur);
    m.position.set(Math.cos(a) * 0.75, 0.13, -Math.sin(a) * 0.75);
    drone.add(m);
  }
  const eye = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTexture(), color: "#d7ff3e", blending: THREE.AdditiveBlending, depthWrite: false, transparent: true }));
  eye.scale.setScalar(1.1);
  eye.position.y = -0.14;
  drone.add(eye);
  scene.add(drone);
  const FAN = 40;
  const fan = new THREE.Mesh(
    new THREE.BufferGeometry(),
    new THREE.MeshBasicMaterial({ color: "#d7ff3e", transparent: true, opacity: 0.11, side: THREE.DoubleSide, depthWrite: false, blending: THREE.AdditiveBlending, toneMapped: false }),
  );
  fan.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array((FAN + 2) * 3), 3));
  fan.geometry.setIndex(Array.from({ length: FAN }, (_, i) => [0, i + 1, i + 2]).flat());
  fan.frustumCulled = false;
  scene.add(fan);

  function pose() {
    outer.scale.setScalar(R * (1 + now.error));
    cap.visible = missing.sprite.visible = now.cap > 0.02;
    const size = Math.max(now.cap, 0.0001) * R;
    cap.scale.setScalar(size);
    cap.position.y = SLOPE * (R - size) + 0.04;
    capSkin.color.copy(pale).lerp(red, 0.55 + now.real * 0.45);
    missing.sprite.position.set(0, SLOPE * R * (1 + now.error) + 0.95, 0);
    // Back and forth over the pile, a pass at a time.
    const x = (reduced ? 0.35 : Math.sin(clock * 0.5)) * R * 1.02;
    const y = SLOPE * R + 3 + Math.sin(clock * 1.7) * 0.07;
    line.value = x / R;
    drone.position.set(x, y, 0);
    drone.rotation.z = reduced ? 0 : -Math.cos(clock * 0.5) * 0.12;
    const at = fan.geometry.attributes.position as THREE.BufferAttribute;
    at.setXYZ(0, x, y - 0.12, 0);
    for (let i = 0; i <= FAN; i++) {
      const z = mix(-R * 1.05, R * 1.05, i / FAN);
      at.setXYZ(i + 1, x, Math.max(0, SLOPE * (R - Math.hypot(x, z))), z);
    }
    at.needsUpdate = true;
    const dist = Math.max(20.5 / (2 * Math.tan((camera.fov * Math.PI) / 360) * wide), 25);
    const turn = -0.42 + s.lean.x * 0.2 + (reduced ? 0 : Math.sin(clock * 0.13) * 0.08);
    const tilt = 0.27 + s.lean.y * 0.05;
    camera.position.set(Math.sin(turn) * dist * Math.cos(tilt), Math.sin(tilt) * dist, Math.cos(turn) * dist * Math.cos(tilt));
    camera.lookAt(0, 3.5, 0);
  }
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
