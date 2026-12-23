/**
 * Open water. Its ripples run at the speed real ones do, since gravity and surface tension both pull
 * on them, and it mirrors the scene by drawing it again from below the surface.
 */
import * as THREE from "three";
import { rng } from "./lib";

const WAVES = 18;
interface Options {
  colour?: string;
  /** The current, m/s, along x and z. */
  flow?: readonly [number, number];
  /** Scales the slopes of the waves. */
  chop?: number;
  /** Where the wind blows, in radians from x. */
  wind?: number;
  /** Mirrors the scene with this renderer; without it the water reflects the sky alone. */
  mirror?: THREE.WebGLRenderer;
}
export function water(wide: number, deep: number, o: Options = {}) {
  const { colour = "#1d2a22", flow = [0, 0.5], chop = 1, wind = 0.6, mirror } = o;
  const lots = rng(77);
  const waves: THREE.Vector4[] = [];
  for (let i = 0; i < WAVES; i++) {
    // Lengths from 5 m down to 5 cm, spread about the wind.
    const long = 5 * (0.05 / 5) ** (i / (WAVES - 1));
    const k = (2 * Math.PI) / long;
    const a = wind + (((i * 0.618) % 1) - 0.5) * 3.4;
    waves.push(new THREE.Vector4(Math.cos(a) * k, Math.sin(a) * k, Math.sqrt(9.81 * k + 7.4e-5 * k ** 3), (0.01 + 0.016 * lots()) * chop));
  }
  const time = { value: 0 };
  const m = new THREE.MeshPhysicalMaterial({ color: colour, roughness: 0.07, envMapIntensity: 1.25, ior: 1.33 });
  const target = mirror && new THREE.WebGLRenderTarget(1024, 576, { type: THREE.HalfFloatType, samples: 2 });
  const seen = { value: target?.texture ?? null };
  const lay = { value: new THREE.Matrix4() };
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, { time, waves: { value: waves }, flow: { value: new THREE.Vector2(...flow) }, seen, lay });
    shader.vertexShader = `varying vec3 atWorld;\n${shader.vertexShader.replace("#include <project_vertex>", "#include <project_vertex>\natWorld = (modelMatrix * vec4(transformed, 1.)).xyz;")}`;
    shader.fragmentShader = `varying vec3 atWorld; uniform float time; uniform vec4 waves[${WAVES}]; uniform vec2 flow; uniform sampler2D seen; uniform mat4 lay; vec2 tilt = vec2(0.);\n${shader.fragmentShader
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
        {
          vec2 p = atWorld.xz - flow * time; float dist = length(cameraPosition - atWorld);
          for (int i = 0; i < ${WAVES}; i++) {
            vec4 w = waves[i];
            // Waves finer than a pixel blur away with distance, and gusts leave some water smooth.
            float kept = exp(-pow(length(w.xy) * dist * .0011, 2.));
            float gust = .5 + .5 * sin(dot(p, w.yx) * .021 + float(i) * 2.4) * sin(dot(p, w.xy) * .013 + float(i));
            tilt += normalize(w.xy) * w.w * kept * gust * cos(dot(w.xy, p) - w.z * time + float(i) * 1.7);
          }
          normal = normalize((viewMatrix * vec4(normalize(vec3(-tilt.x, 1., -tilt.y)), 0.)).xyz);
        }`,
      )
      .replace(
        "#include <opaque_fragment>",
        `${
          mirror
            ? `{
          float face = max(dot(normalize(vViewPosition), normal), 0.);
          float bounce = .02 + .98 * pow(1. - face, 5.);
          vec4 q = lay * vec4(atWorld, 1.); vec2 at2 = q.xy / q.w;
          vec3 back = texture2D(seen, clamp(at2 + tilt * vec2(.55, 1.5), .002, .998)).rgb;
          outgoingLight = diffuseColor.rgb * .55 + back * bounce + reflectedLight.directSpecular;
        }`
            : ""
        }
        #include <opaque_fragment>`,
      )}`;
  };
  const mesh = new THREE.Mesh(new THREE.PlaneGeometry(wide, deep).rotateX(-Math.PI / 2), m);
  mesh.receiveShadow = true;

  /* The camera's twin under the water, with everything below the surface cut away. */
  const eye = new THREE.PerspectiveCamera();
  const [flip, up, cut, corner] = [new THREE.Matrix4(), new THREE.Vector3(), new THREE.Vector4(), new THREE.Vector4()];
  const plane = new THREE.Plane();
  function reflect(scene: THREE.Scene, camera: THREE.PerspectiveCamera) {
    if (!mirror || !target) return;
    const y = mesh.position.y;
    camera.updateMatrixWorld();
    flip.set(1, 0, 0, 0, 0, -1, 0, 2 * y, 0, 0, 1, 0, 0, 0, 0, 1);
    // A mirrored view turns triangles inside out, so the twin is turned over again about its own x.
    eye.matrixAutoUpdate = false;
    eye.matrix.copy(flip).multiply(camera.matrixWorld).multiply(new THREE.Matrix4().makeScale(1, -1, 1));
    eye.matrixWorld.copy(eye.matrix);
    eye.matrixWorldInverse.copy(eye.matrixWorld).invert();
    eye.projectionMatrix.copy(camera.projectionMatrix);
    lay.value.set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1).multiply(eye.projectionMatrix).multiply(eye.matrixWorldInverse);
    plane.setFromNormalAndCoplanarPoint(up.set(0, 1, 0), mesh.position).applyMatrix4(eye.matrixWorldInverse);
    const e = eye.projectionMatrix.elements;
    cut.set(plane.normal.x, plane.normal.y, plane.normal.z, plane.constant);
    corner.set((Math.sign(cut.x) + e[8]!) / e[0]!, (Math.sign(cut.y) + e[9]!) / e[5]!, -1, (1 + e[10]!) / e[14]!);
    cut.multiplyScalar(2 / cut.dot(corner));
    [e[2], e[6], e[10], e[14]] = [cut.x, cut.y, cut.z + 1, cut.w];
    eye.projectionMatrixInverse.copy(eye.projectionMatrix).invert();
    const auto = mirror.shadowMap.autoUpdate;
    mesh.visible = false;
    mirror.shadowMap.autoUpdate = false;
    mirror.setRenderTarget(target);
    mirror.clear();
    mirror.render(scene, eye);
    mirror.setRenderTarget(null);
    mirror.shadowMap.autoUpdate = auto;
    mesh.visible = true;
  }
  return { mesh, time, reflect, target };
}
