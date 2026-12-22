/**
 * What a shot does to the ground around it and to a frame house, drawn from the waves worked out in `_shake`.
 * Every point of the ground reads the one-hole answer at its own distance and moment for each hole that has
 * fired, and adds them up. Real movement is a few hundredths of a millimetre, so it is drawn `DRAWN` times
 * larger, and held to about a metre close to the shot. The colour is the ground's true speed.
 */
import * as THREE from "three";
import { type Bakery, clad } from "./_matter";
import { bar, Kit, plate, slab } from "./_parts";
import { KEPT, lean, type Shake } from "./_shake";

export const DRAWN = 10000;
/** Metres of drawn movement past which more of it is held back. */
const MOST = 1.2;
/** Speeds the colours stand for, in/s: just felt, the least that has ever harmed a house, and the federal limit. */
export const SPEEDS = { felt: 0.02, harm: 0.5, limit: 1 } as const;
const held = (v: number[]) => v.map((a) => a / (1 + Math.hypot(...v) / MOST));

/* ---------- The ground ---------- */
const HEAD = `
uniform highp sampler2D shAnswer; uniform vec3 shHoles[SHOTS]; uniform float shDrawn;
varying float vShake;
vec3 shMove=vec3(0.),shSlope=vec3(0.);
void shWork(vec3 at){
  vec3 speed=vec3(0.);
  for(int i=0;i<SHOTS;i++){
    float age=shHoles[i].z; if(age<=0.) continue;
    vec2 way=at.xz-shHoles[i].xy; float far=length(way); way/=max(far,.001);
    vec2 uv=vec2((age/TICK+.5)/MOMENTS,(far/EVERY+.5)/PLACES);
    if(uv.y>1.) continue;
    // Rock this close is being broken, and the record has an end in time and in distance.
    float whole=smoothstep(22.,52.,far)*smoothstep(1.,.92,uv.y)*smoothstep(1.,.9,uv.x);
    vec4 s=textureLod(shAnswer,uv,0.)*whole;
    float next=textureLod(shAnswer,uv+vec2(0.,1./PLACES),0.).g*whole;
    shMove+=vec3(way.x*s.r,s.g,way.y*s.r);
    speed+=vec3(way.x*s.b,s.a,way.y*s.b);
    shSlope+=vec3(way.x,0.,way.y)*(next-s.g)/EVERY;
  }
  vShake=length(speed);
  shMove*=shDrawn; shSlope*=shDrawn;
  float hold=1./(1.+length(shMove)/${MOST.toFixed(1)});
  shMove*=hold; shSlope*=hold;
}`;
const HEAT = `
  float shHot=clamp(log2(max(vShake,1e-5)/${SPEEDS.felt.toFixed(3)})/log2(${(SPEEDS.limit / SPEEDS.felt).toFixed(1)}),0.,1.2);
  vec3 shTone=mix(vec3(.03,.16,.34),vec3(.62,.20,.02),smoothstep(.25,.80,shHot));
  shTone=mix(shTone,vec3(.60,.03,.015),smoothstep(.86,1.05,shHot));
  float shOver=smoothstep(0.,.55,shHot);`;

export class Quaking {
  private readonly answer: THREE.DataTexture;
  private readonly data: Uint16Array;
  private readonly spots: THREE.Vector3[];
  private readonly uniforms;
  private readonly done = new WeakSet<THREE.Material>();
  constructor(
    private readonly shake: Shake,
    private readonly holes: readonly (readonly [number, number])[],
  ) {
    this.data = new Uint16Array(KEPT.places * KEPT.moments * 4);
    this.answer = new THREE.DataTexture(this.data, KEPT.moments, KEPT.places, THREE.RGBAFormat, THREE.HalfFloatType);
    this.answer.minFilter = this.answer.magFilter = THREE.LinearFilter;
    this.spots = holes.map(([x, z]) => new THREE.Vector3(x, z, -1));
    // Movement is stored in millimetres and speed in in/s, which half floats hold well.
    this.uniforms = { shAnswer: { value: this.answer }, shHoles: { value: this.spots }, shDrawn: { value: DRAWN / 1000 } };
  }
  /** Pounds in each hole. */
  charge(pounds: number) {
    this.shake.charge(pounds);
    const { speed, moved } = this.shake;
    const half = THREE.DataUtils.toHalfFloat;
    for (let i = 0; i < KEPT.places * KEPT.moments; i++) {
      this.data[4 * i] = half(moved[0][i]! * 1000);
      this.data[4 * i + 1] = half(moved[1][i]! * 1000);
      this.data[4 * i + 2] = half(speed[0][i]! / 0.0254);
      this.data[4 * i + 3] = half(speed[1][i]! / 0.0254);
    }
    this.answer.needsUpdate = true;
  }
  /** The shot clock, ms, and when each hole fired. */
  at(ms: number, fired: readonly number[]) {
    this.spots.forEach((s, i) => (s.z = (ms - fired[i]!) / 1000));
  }
  /** Makes a surface move with the ground. Copies move whole, about their roots. `tint` colours it by speed. */
  over<M extends THREE.Material>(m: M, tint = false): M {
    // Several meshes may share one material.
    if (this.done.has(m)) return m;
    this.done.add(m);
    const before = m.onBeforeCompile.bind(m);
    const key = m.customProgramCacheKey.bind(m);
    m.onBeforeCompile = (shader, renderer) => {
      before(shader, renderer);
      Object.assign(shader.uniforms, this.uniforms);
      const numbers = `#define SHOTS ${this.holes.length}\n#define TICK ${KEPT.tick}\n#define EVERY ${KEPT.every.toFixed(3)}\n#define MOMENTS ${KEPT.moments}.\n#define PLACES ${KEPT.places}.\n`;
      shader.vertexShader = numbers + shader.vertexShader
        .replace("#include <common>", `#include <common>\n${HEAD}`)
        .replace("#include <beginnormal_vertex>", `#include <beginnormal_vertex>
          #ifdef USE_INSTANCING
            shWork((modelMatrix*instanceMatrix*vec4(0.,0.,0.,1.)).xyz);
          #else
            shWork((modelMatrix*vec4(position,1.)).xyz);
            objectNormal=normalize(objectNormal-shSlope);
          #endif`)
        .replace("#include <project_vertex>", `#include <project_vertex>
          mvPosition.xyz+=mat3(viewMatrix)*shMove; gl_Position=projectionMatrix*mvPosition;`);
      if (tint) {
        shader.fragmentShader = shader.fragmentShader
          .replace("#include <common>", "#include <common>\nvarying float vShake;")
          .replace("#include <emissivemap_fragment>", `#include <emissivemap_fragment>
            ${HEAT}
            diffuseColor.rgb=mix(diffuseColor.rgb,shTone,shOver*.66);
            totalEmissiveRadiance+=shTone*shOver*.42;`);
      }
    };
    m.customProgramCacheKey = () => `${key()}-quake-${tint}`;
    return m;
  }
  dispose() {
    this.answer.dispose();
  }
}

/* ---------- The house ---------- */
/** What a seismograph beside the house would write, and how far the frame leans, a reading a millisecond. */
export interface Felt {
  /** Along x, up and along z, m/s; the same as movement, m; and the lean along x and z, m. */
  speed: readonly Float32Array[];
  moved: readonly Float32Array[];
  leans: readonly Float32Array[];
}
export function felt(shake: Shake, x: number, z: number, holes: readonly (readonly [number, number])[], fired: readonly number[], ms = 900): Felt {
  const speed = shake.at(x, z, holes, fired, ms);
  const moved = speed.map((of) => {
    let far = 0;
    return of.map((v) => (far += v / 1000));
  });
  return { speed, moved, leans: [lean(speed[0]), lean(speed[2])] };
}

type Finish = "wall" | "trim" | "roof" | "brick" | "pane" | "stone";
const [SILL, WALL] = [0.45, 3.1];
/** A frame house: lap siding, a gabled roof, a chimney and a porch. About 12 m by 8 m. */
export function house(bake: Bakery, turn: number) {
  const f: Record<Finish, THREE.Material> = {
    wall: clad(bake.get("paint", 512), { color: "#e9e4d6", tiles: 0.5 }),
    trim: clad(bake.get("paint", 512), { color: "#f6f3ea", tiles: 0.8 }),
    roof: clad(bake.get("asphalt", 512), { color: "#8d7a6d", tiles: 0.7 }),
    brick: clad(bake.get("concrete", 512), { color: "#a65f47", tiles: 1.2 }),
    pane: new THREE.MeshStandardMaterial({ color: "#1d2326", roughness: 0.08, metalness: 0.2, emissive: "#ffc36b", emissiveIntensity: 0.9 }),
    stone: clad(bake.get("concrete", 512), { color: "#b5ada0", tiles: 0.8 }),
  };
  // Three bodies: footings that go with the ground, walls that lean, and a roof that rides on them.
  const [foot, walls, top] = [new Kit<Finish>(), new Kit<Finish>(), new Kit<Finish>()];
  const [w, d, h] = [12, 8, WALL];
  foot.add("stone", slab(w + 0.1, 0.7, d + 0.1, 0, 0.1, 0));
  for (let i = 0; i < 16; i++) walls.add("wall", slab(w, 0.2, d, 0, 0.55 + i * 0.18, 0, 0.004));
  for (const x of [-w / 2, w / 2]) for (const z of [-d / 2, d / 2]) walls.add("trim", slab(0.16, h, 0.16, x, SILL + h / 2, z));
  const peak = h + SILL + 2.9;
  const gable: [number, number][] = [[-d / 2, h + 0.4], [d / 2, h + 0.4], [0, peak]];
  for (const x of [-w / 2 + 0.03, w / 2 - 0.03]) top.add("wall", plate(gable, 0.1, 0).rotateY(Math.PI / 2).translate(x, 0, 0));
  const slope = Math.atan2(2.9, d / 2);
  for (const s of [-1, 1]) top.add("roof", slab(w + 1, 0.14, d / 2 / Math.cos(slope) + 0.7, 0, 0, 0).rotateX(s * slope).translate(0, (h + 0.4 + peak) / 2 + 0.02, (s * (d / 2 + 0.3)) / 2));
  top.add("brick", slab(0.95, 3.4, 0.75, 3.4, peak - 0.4, -0.7), slab(1.1, 0.16, 0.9, 3.4, peak + 1.3, -0.7));
  for (const [x, y] of [[-4.2, 2], [-2, 2], [2.4, 2], [4.5, 2]] as const) {
    walls.add("trim", slab(1.25, 1.6, 0.1, x, y, d / 2 + 0.02));
    for (const [a, b] of [[-0.26, 0.36], [0.26, 0.36], [-0.26, -0.34], [0.26, -0.34]] as const) walls.add("pane", slab(0.46, 0.62, 0.04, x + a, y + b, d / 2 + 0.075));
  }
  for (const z of [-1.8, 1.8]) {
    walls.add("trim", slab(0.1, 1.6, 1.2, -w / 2 - 0.02, 2, z));
    walls.add("pane", slab(0.04, 1.3, 0.95, -w / 2 - 0.08, 2, z));
  }
  walls.add("trim", slab(1.15, 2.3, 0.1, 0.2, 1.6, d / 2 + 0.02));
  walls.add("brick", slab(0.92, 2.1, 0.06, 0.2, 1.52, d / 2 + 0.08));
  // The porch: a floor, four posts, a shed roof and steps.
  foot.add("trim", slab(6.4, 0.16, 2.2, 0.2, 0.44, d / 2 + 1.1));
  walls.add("trim", slab(6.7, 0.12, 2.6, 0, 0, 0).rotateX(0.24).translate(0.2, 3.15, d / 2 + 1.15));
  for (const x of [-2.9, -0.9, 1.3, 3.3]) walls.add("trim", bar(0.08, 2.4, 0, 0, 0, 14).rotateX(Math.PI / 2).translate(x, 1.7, d / 2 + 2.05));
  for (let i = 0; i < 3; i++) foot.add("stone", slab(1.5, 0.16, 0.34, 0.2, 0.32 - i * 0.16, d / 2 + 2.4 + i * 0.32));
  const [low, mid, high] = [foot.build(f), walls.build(f), top.build(f)];
  const group = new THREE.Group().add(low, mid, high);
  group.rotation.y = turn;
  mid.matrixAutoUpdate = false;
  const home = new THREE.Vector3();
  const [cos, sin] = [Math.cos(turn), Math.sin(turn)];
  return {
    group,
    put(x: number, y: number, z: number) {
      home.set(x, y, z);
    },
    /** Moves it as it stood at one moment of the record. */
    pose(is: Felt | undefined, ms: number) {
      const t = is && ms > 0 ? Math.min(Math.floor(ms), is.speed[0]!.length - 1) : -1;
      const read = (of?: readonly Float32Array[]) => (of && t >= 0 ? held(of.map((a) => a[t]! * DRAWN)) : [0, 0, 0]);
      const [x, y, z] = read(is?.moved) as [number, number, number];
      group.position.set(home.x + x, home.y + y, home.z + z);
      const [lx, lz] = read(is?.leans) as [number, number];
      // The lean in the house's own directions.
      const [a, b] = [lx * cos - lz * sin, lx * sin + lz * cos];
      const [p, q] = [a / WALL, b / WALL];
      mid.matrix.set(1, p, 0, -p * SILL, 0, 1, 0, 0, 0, q, 1, -q * SILL, 0, 0, 0, 1);
      high.position.set(a, 0, b);
    },
  };
}
