/**
 * What the scenes are made of: daylight worked out from the atmosphere, surfaces baked on the
 * graphics card, broken stone with its grain, and steel that gathers dust where dust would lie.
 */
import * as THREE from "three";
import { frame, watched, yields } from "./lib";

/* ---------- Pictures drawn on the graphics card, without holding up the page ---------- */
interface Job {
  material: THREE.Material;
  /** Where it is drawn: shaders for a texture differ from shaders for the screen. */
  target: THREE.WebGLRenderTarget;
  draw: () => void;
}
interface Line {
  next: Job[];
  done: Job[];
  work: Promise<void>;
}
const lines = new WeakMap<THREE.WebGLRenderer, Line>();
const QUAD = new THREE.PlaneGeometry(2, 2);
const VIEW = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);

/** Runs something that draws plain colours into a texture, and puts the renderer back as it was. */
function onto<T>(renderer: THREE.WebGLRenderer, target: THREE.WebGLRenderTarget, work: () => T): T {
  const [before, tone, auto] = [renderer.getRenderTarget(), renderer.toneMapping, renderer.shadowMap.autoUpdate];
  renderer.toneMapping = THREE.NoToneMapping;
  renderer.shadowMap.autoUpdate = false;
  renderer.setRenderTarget(target);
  try {
    return work();
  } finally {
    renderer.setRenderTarget(before);
    renderer.toneMapping = tone;
    renderer.shadowMap.autoUpdate = auto;
  }
}
/** Draws what is waiting: the shaders compile side by side in the background, then one picture goes to a frame. */
async function drawWaiting(renderer: THREE.WebGLRenderer, line: Line) {
  const jobs = line.next.splice(0);
  if (!jobs.length) return;
  line.done.push(...jobs);
  const sheet = new THREE.Scene();
  for (const { material } of jobs) sheet.add(new THREE.Mesh(QUAD, material));
  await onto(renderer, jobs[0]!.target, () => renderer.compileAsync(sheet, VIEW));
  let count = 0;
  for (const { target, draw } of jobs) {
    onto(renderer, target, draw);
    // Several to a frame when the reader is waiting for them.
    if (++count % 5 && watched(renderer.domElement)) continue;
    do await frame();
    while (yields(renderer.domElement));
  }
}
function later(renderer: THREE.WebGLRenderer, job: Job) {
  let line = lines.get(renderer);
  if (!line) lines.set(renderer, (line = { next: [], done: [], work: Promise.resolve() }));
  const mine = line;
  if (mine.next.push(job) === 1) mine.work = mine.work.then(() => drawWaiting(renderer, mine));
}
/** Settles once every surface a scene has asked for is drawn. */
export async function surfaced(renderer: THREE.WebGLRenderer) {
  const line = lines.get(renderer);
  for (let seen: Promise<void> | undefined; line && seen !== line.work; ) await (seen = line.work);
}
/** Draws them all again: a graphics context that was lost comes back empty. */
export function resurface(renderer: THREE.WebGLRenderer) {
  const line = lines.get(renderer);
  if (!line) return;
  line.next.unshift(...line.done.splice(0));
  line.work = line.work.catch(() => {}).then(() => drawWaiting(renderer, line));
}

/* ---------- Noise the shaders share ---------- */
const NOISE = `
float h1(vec2 p){ p=fract(p*vec2(123.34,456.21)); p+=dot(p,p+45.32); return fract(p.x*p.y); }
vec2 h2(vec2 p){ return vec2(h1(p),h1(p+17.17)); }
float vn(vec2 p,float per){ vec2 i=floor(p),f=fract(p); f=f*f*f*(f*(f*6.-15.)+10.);
  float a=h1(mod(i,per)),b=h1(mod(i+vec2(1,0),per)),c=h1(mod(i+vec2(0,1),per)),d=h1(mod(i+1.,per));
  return mix(mix(a,b,f.x),mix(c,d,f.x),f.y); }
float fbm(vec2 uv,float per,int oct){ float s=0.,a=.5,t=0.; for(int i=0;i<8;i++){ if(i>=oct)break; s+=a*vn(uv*per+float(i)*per*3.,per); t+=a; a*=.5; per*=2.; } return s/t; }
/* Distance to the nearest and second nearest of scattered points, and which one is nearest. */
vec3 cells(vec2 uv,float per){ vec2 p=uv*per,i=floor(p),f=fract(p); vec3 r=vec3(9.,9.,0.);
  for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){ vec2 g=vec2(x,y); vec2 c=mod(i+g,per); vec2 o=h2(c); float d=length(g+o-f);
    if(d<r.x){ r.y=r.x; r.x=d; r.z=h1(c+3.3);} else if(d<r.y) r.y=d; } return r; }`;

/* ---------- Surfaces ---------- */
export interface Surface {
  map: THREE.Texture;
  normalMap: THREE.Texture;
  /** Roughness in green, as three.js reads it. The red channel is height. */
  roughnessMap: THREE.Texture;
}
/** GLSL for one surface: its height, colour and roughness at a point of a tile. */
interface Recipe {
  high: string;
  tone: string;
  gloss: string;
  relief: number;
}
const RECIPES = {
  /** Fresh broken rock: interlocking crystals, a few dark, over a hackly fracture. */
  stone: {
    high: "float a=fbm(uv,5.,6); vec3 c=cells(uv,26.); return a*.75+c.x*.10+fbm(uv+.3,48.,3)*.15;",
    tone: "vec3 c=cells(uv,34.),d=cells(uv+.37,58.); float k=.84+.30*(h-.5)*2.; k*=mix(.86,1.13,c.z); k*=mix(1.,.52,step(.86,d.z)*smoothstep(.42,.22,d.x)); k*=mix(1.,1.18,step(.90,c.z)); return vec3(k)*mix(vec3(1.02,.99,.95),vec3(.97,1.,1.04),fbm(uv+.7,4.,3));",
    gloss: "return .80+.17*fbm(uv+.1,22.,3)-.12*step(.92,cells(uv,34.).z);",
    relief: 2.6,
  },
  /** Quarry floor: crusher dust packed between stones that traffic has pressed in. */
  floor: {
    high: "vec3 c=cells(uv,30.),d=cells(uv+.21,70.); float s=smoothstep(.42,.12,c.x)*step(.55,c.z); float t=smoothstep(.40,.14,d.x)*step(.45,d.z); return fbm(uv,6.,6)*.55+s*.30+t*.14;",
    tone: "vec3 c=cells(uv,30.); float s=smoothstep(.42,.30,c.x)*step(.55,c.z); vec3 b=mix(vec3(.46,.40,.33),vec3(.66,.59,.50),fbm(uv+.4,5.,5)); return mix(b,vec3(.62,.60,.57)*mix(.7,1.25,c.z),s*.8)*(.72+.5*h);",
    gloss: "return .90+.08*fbm(uv,9.,3);",
    relief: 0.75,
  },
  /** Crushed stone in a pile, seen as many separate pieces. */
  gravel: {
    high: "vec3 c=cells(uv,34.),d=cells(uv+.31,62.); return max((1.-c.x)*mix(.6,1.,c.z),(1.-d.x)*.62*mix(.6,1.,d.z));",
    tone: "vec3 c=cells(uv,34.); return vec3(.80)*mix(.55,1.22,c.z)*smoothstep(-.1,.75,h)*mix(vec3(1.02,.99,.95),vec3(.97,1.,1.04),c.z);",
    gloss: "return .92;",
    relief: 1.1,
  },
  sand: {
    high: "return .7*fbm(uv,7.,5)+.3*fbm(uv+.3,90.,3);",
    tone: "return vec3(.86)*mix(.80,1.12,fbm(uv+.2,6.,5))*mix(.9,1.08,fbm(uv+.6,110.,2));",
    gloss: "return .96;",
    relief: 0.4,
  },
  /** Enamel over primer over steel: scratched through on wear lines, streaked under every bolt. */
  paint: {
    high: "float chip=smoothstep(.0,.02,fbm(uv+.2,24.,5)-.88+.24*fbm(uv+.9,3.,3)); return .5+.004*fbm(uv,90.,2)-chip*.05;",
    tone: "float chip=smoothstep(.0,.02,fbm(uv+.2,24.,5)-.88+.24*fbm(uv+.9,3.,3)); float bare=smoothstep(.02,.04,fbm(uv+.2,24.,5)-.88+.24*fbm(uv+.9,3.,3)); float grime=fbm(vec2(uv.x*1.,uv.y*.25)+.6,14.,5); vec3 c=vec3(1.)*mix(.70,1.08,grime); c=mix(c,vec3(.36,.17,.09),chip); return mix(c,vec3(.42,.36,.31),bare*.8);",
    gloss: "float chip=smoothstep(.0,.02,fbm(uv+.2,24.,5)-.88+.24*fbm(uv+.9,3.,3)); return mix(.40+.24*fbm(uv+.6,14.,4),.88,chip);",
    relief: 0.9,
  },
  /** Cast manganese steel where rock slides over it: long scratches, polished ridges. */
  worn: {
    high: "return .2*fbm(vec2(uv.x*4.,uv.y*.8),30.,3)+.5*fbm(uv,14.,5)+.3*fbm(uv+.5,70.,2);",
    tone: "return vec3(.60,.585,.56)*mix(.90,1.08,fbm(vec2(uv.x*6.,uv.y*.35),24.,4))*mix(.82,1.12,fbm(uv+.2,9.,5))*mix(vec3(1.),vec3(1.02,.90,.78),smoothstep(.55,.8,fbm(uv+.8,6.,4))*.6);",
    gloss: "return .32+.14*fbm(vec2(uv.x*6.,uv.y*.5)+.2,24.,3)+.2*fbm(uv+.6,12.,4);",
    relief: 0.08,
  },
  /** Hot-rolled and galvanised sections. */
  steel: {
    high: "return .5+.25*fbm(uv,30.,4);",
    tone: "vec3 c=cells(uv,18.); return vec3(.78,.80,.82)*mix(.82,1.08,c.z)*mix(.9,1.06,fbm(uv+.4,7.,4))*mix(vec3(1.),vec3(.78,.55,.38),smoothstep(.66,.82,fbm(uv+.9,8.,6))*.55);",
    gloss: "return .42+.28*fbm(uv+.4,12.,4);",
    relief: 0.03,
  },
  /** Turned and ground faces: near flat, with fine tool marks. */
  machined: {
    high: "return .5+.02*fbm(vec2(uv.x*.4,uv.y*9.),40.,2);",
    tone: "return vec3(.80,.81,.82)*mix(.93,1.05,fbm(uv+.3,9.,4))*mix(vec3(1.),vec3(.80,.72,.60),smoothstep(.62,.8,fbm(uv+.7,7.,5))*.35);",
    gloss: "return .24+.20*fbm(uv+.2,14.,4)+.10*fbm(vec2(uv.x*.5,uv.y*8.),40.,2);",
    relief: 0.12,
  },
  rubber: {
    high: "return .5+.3*fbm(uv,60.,3)+.2*fbm(vec2(uv.x*.2,uv.y*8.),32.,3);",
    tone: "return vec3(.115,.112,.108)*mix(.75,1.5,fbm(vec2(uv.x*.3,uv.y*5.),24.,4))+vec3(.10,.09,.075)*smoothstep(.5,.85,fbm(uv+.3,9.,5));",
    gloss: "return .80+.15*fbm(uv,20.,3);",
    relief: 0.12,
  },
  concrete: {
    high: "vec3 c=cells(uv,60.); return .6*fbm(uv,8.,6)+.2*fbm(uv+.4,80.,2)-.35*smoothstep(.16,.05,c.x)*step(.80,c.z);",
    tone: "return vec3(.64,.615,.57)*mix(.74,1.14,fbm(uv,6.,6))*mix(1.,.72,smoothstep(.55,.9,fbm(vec2(uv.x*2.,uv.y*.2),24.,4)));",
    gloss: "return .86+.1*fbm(uv,18.,3);",
    relief: 0.07,
  },
  /** Weathering steel after some years: a tight purple-brown oxide, mottled, with run marks. */
  patina: {
    high: "return .5+.3*fbm(uv,90.,3);",
    tone: "float run=fbm(vec2(uv.x*5.,uv.y*.18)+.3,16.,4); vec3 c=mix(vec3(.125,.075,.056),vec3(.27,.145,.088),fbm(uv,14.,6)); c=mix(c,vec3(.36,.19,.10),smoothstep(.60,.80,fbm(uv+.5,34.,4))*.6); return c*mix(.78,1.16,run)*mix(.86,1.1,fbm(uv+.7,120.,2));",
    gloss: "return .74+.2*fbm(uv,20.,4);",
    relief: 0.05,
  },
  asphalt: {
    high: "vec3 c=cells(uv,90.); return smoothstep(.55,.1,c.x)*.7+.3*fbm(uv,20.,4);",
    tone: "vec3 c=cells(uv,90.); return mix(vec3(.10,.098,.095),vec3(.34,.33,.31)*mix(.6,1.2,c.z),smoothstep(.42,.2,c.x)*.55)*mix(.8,1.15,fbm(uv+.2,5.,5));",
    gloss: "return .78+.16*fbm(uv,14.,3);",
    relief: 0.55,
  },
  /** Loblolly bark: reddish plates a hand wide, longer than broad, with dark furrows between. */
  bark: {
    high: "vec2 q=uv+vec2(fbm(uv+.1,12.,3)-.5,fbm(uv+.6,12.,3)-.5)*.045; vec3 c=cells(vec2(q.x,q.y*.4),10.); return smoothstep(.0,.20,c.y-c.x)*.72+.28*fbm(vec2(uv.x,uv.y*.6),40.,4);",
    tone: "vec2 q=uv+vec2(fbm(uv+.1,12.,3)-.5,fbm(uv+.6,12.,3)-.5)*.045; vec3 c=cells(vec2(q.x,q.y*.4),10.); float p=smoothstep(.0,.17,c.y-c.x); return mix(vec3(.12,.085,.065),mix(vec3(.40,.28,.20),vec3(.50,.38,.30),c.z),p)*mix(.62,1.25,fbm(uv+.4,30.,5));",
    gloss: "return .94;",
    relief: 5.,
  },
  /** White-oak bark: pale grey, in narrow overlapping scales that run up the stem. */
  scales: {
    high: "vec2 q=uv+vec2(fbm(uv+.2,9.,4)-.5,0.)*.07; float a=fbm(vec2(q.x*3.,q.y*.45),20.,5); return .75*(1.-abs(a*2.-1.))+.25*fbm(uv,50.,3);",
    tone: "vec2 q=uv+vec2(fbm(uv+.2,9.,4)-.5,0.)*.07; float a=fbm(vec2(q.x*3.,q.y*.45),20.,5); float r=1.-abs(a*2.-1.); return mix(vec3(.22,.20,.175),vec3(.66,.63,.57),smoothstep(.35,.95,r))*mix(.7,1.2,fbm(uv+.4,16.,5));",
    gloss: "return .95;",
    relief: 4.,
  },
  /** Mown and trampled turf, seen from a distance. */
  turf: {
    high: "return .6*fbm(uv,24.,5)+.4*fbm(vec2(uv.x*3.,uv.y),60.,3);",
    tone: "vec3 g=mix(vec3(.13,.15,.055),vec3(.30,.29,.12),fbm(uv+.3,7.,6)); g=mix(g,vec3(.40,.34,.21),smoothstep(.56,.8,fbm(uv+.8,10.,5))*.75); return g*mix(.6,1.35,fbm(uv,80.,3));",
    gloss: "return .96;",
    relief: 2.4,
  },
} satisfies Record<string, Recipe>;
export type SurfaceName = keyof typeof RECIPES;

/** Bakes tiles on the graphics card, once for each renderer. */
export class Bakery {
  private made = new Map<string, Surface>();
  private deep: number;
  constructor(
    private renderer: THREE.WebGLRenderer,
    private size = 1024,
  ) {
    this.deep = Math.min(8, renderer.capabilities.getMaxAnisotropy());
  }
  /** A texture that `main`, the body of a function from a tile's uv to a colour, is about to be drawn into. */
  draw(body: string, size: number, srgb = false): THREE.Texture {
    const target = new THREE.WebGLRenderTarget(size, size, { generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, depthBuffer: false });
    target.texture.wrapS = target.texture.wrapT = THREE.RepeatWrapping;
    target.texture.anisotropy = this.deep;
    if (srgb) target.texture.colorSpace = THREE.SRGBColorSpace;
    const material = new THREE.ShaderMaterial({
      depthTest: false,
      depthWrite: false,
      vertexShader: "varying vec2 at; void main(){ at=uv; gl_Position=vec4(position.xy,0.,1.); }",
      fragmentShader: `precision highp float; varying vec2 at; ${NOISE}\n${body}`,
    });
    const quad = new THREE.Mesh(QUAD, material);
    later(this.renderer, { material, target, draw: () => this.renderer.render(quad, VIEW) });
    return target.texture;
  }
  get(name: SurfaceName, size = this.size): Surface {
    const key = `${name}@${size}`;
    const known = this.made.get(key);
    if (known) return known;
    const r: Recipe = RECIPES[name];
    const common = `float high(vec2 uv){ ${r.high} } vec3 tone(vec2 uv,float h){ ${r.tone} } float gloss(vec2 uv,float h){ ${r.gloss} }`;
    const surface = {
      // Colour is stored as it will be read back: encoded, with height beside it.
      map: this.draw(`${common} void main(){ float h=high(at); vec3 c=clamp(tone(at,h),0.,1.); gl_FragColor=vec4(pow(c,vec3(1./2.2)),h); }`, size),
      normalMap: this.draw(`${common} void main(){ float e=${(1 / size).toFixed(7)}; float x=high(at+vec2(e,0.))-high(at-vec2(e,0.)); float y=high(at+vec2(0.,e))-high(at-vec2(0.,e)); vec3 n=normalize(vec3(-x*${r.relief.toFixed(2)},-y*${r.relief.toFixed(2)},e*${(size / 38).toFixed(3)})); gl_FragColor=vec4(n*.5+.5,1.); }`, size),
      roughnessMap: this.draw(`${common} void main(){ float h=high(at); gl_FragColor=vec4(h,clamp(gloss(at,h),0.,1.),0.,1.); }`, size >> 1),
    };
    this.made.set(key, surface);
    return surface;
  }
}

/* ---------- Materials ---------- */
const decode = "vec3 lin(vec3 c){ return pow(c,vec3(2.2)); }";
interface Dusty {
  /** How much dust has settled, from 0 to 1, and its colour. */
  dust?: number;
  dustColour?: THREE.ColorRepresentation;
  /** Tiles to a metre. */
  tiles?: number;
  /** False for copies that move, whose grain must travel with them. */
  fixed?: boolean;
}
/**
 * A surface laid on by position, so parts need no texture coordinates, with dust where the part
 * faces up. Works for plain, instanced and batched meshes alike.
 */
export function clad(surface: Surface, options: THREE.MeshPhysicalMaterialParameters & Dusty = {}) {
  const { dust = 0, dustColour = "#a5937a", tiles = 0.8, fixed = true, ...rest } = options;
  const material = new THREE.MeshPhysicalMaterial({ roughness: 1, ...rest });
  const uniforms = {
    tMap: { value: surface.map },
    tNormal: { value: surface.normalMap },
    tRough: { value: surface.roughnessMap },
    tTiles: { value: tiles },
    tDust: { value: dust },
    tDustColour: { value: new THREE.Color(dustColour) },
  };
  material.userData.uniforms = uniforms;
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, uniforms);
    shader.vertexShader = shader.vertexShader
      .replace("#include <common>", `#include <common>\n#define FIXED ${fixed ? "1." : "0."}\nvarying vec3 vLie; varying vec3 vFace; varying float vUp;`)
      .replace(
        "#include <project_vertex>",
        `#include <project_vertex>
        vLie = transformed; vFace = objectNormal;
        #ifdef USE_INSTANCING
          vLie *= length(instanceMatrix[0].xyz);
          vLie += FIXED * instanceMatrix[3].xyz * 1.37;
        #endif
        #ifdef USE_BATCHING
          vLie *= length(batchingMatrix[0].xyz);
        #endif
        vec3 upward = objectNormal;
        #ifdef USE_BATCHING
          upward = mat3(batchingMatrix) * upward;
        #endif
        #ifdef USE_INSTANCING
          upward = mat3(instanceMatrix) * upward;
        #endif
        vUp = normalize(mat3(modelMatrix) * upward).y;`,
      );
    shader.fragmentShader = shader.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
        varying vec3 vLie; varying vec3 vFace; varying float vUp;
        uniform sampler2D tMap, tNormal, tRough; uniform float tTiles, tDust; uniform vec3 tDustColour;
        ${decode}
        vec3 lay(){ vec3 w = pow(abs(normalize(vFace)), vec3(6.)); return w / (w.x + w.y + w.z); }
        float tSettled = 0.;`,
      )
      .replace(
        "#include <map_fragment>",
        `vec3 tw = lay(); vec3 tp = vLie * tTiles;
        vec4 tx = texture2D(tMap, tp.zy), ty = texture2D(tMap, tp.xz), tz = texture2D(tMap, tp.xy);
        diffuseColor.rgb *= lin(tx.rgb) * tw.x + lin(ty.rgb) * tw.y + lin(tz.rgb) * tw.z;
        diffuseColor.rgb *= .74 + .52 * mix(texture2D(tMap, tp.xz * .13 + .4).a, texture2D(tMap, tp.xy * .11 + tp.z * .07).a, .5 * (1. - tw.y));
        #ifdef DUSTY
          float patchy = texture2D(tMap, tp.xz * .21).a * .6 + texture2D(tMap, tp.xy * .33).a * .4;
          tSettled = clamp(tDust * (smoothstep(.15, .85, vUp) * 1.1 + .22) * smoothstep(.30, .62, patchy + tDust * .28), 0., 1.);
          diffuseColor.rgb = mix(diffuseColor.rgb, tDustColour * (.75 + patchy * .5), tSettled);
        #endif`,
      )
      .replace(
        "#include <roughnessmap_fragment>",
        `float roughnessFactor = roughness * (texture2D(tRough, tp.zy).g * tw.x + texture2D(tRough, tp.xz).g * tw.y + texture2D(tRough, tp.xy).g * tw.z);
        roughnessFactor = mix(roughnessFactor, .96, tSettled);`,
      )
      .replace("#include <metalnessmap_fragment>", "float metalnessFactor = metalness * (1. - tSettled);")
      .replace(
        "#include <normal_fragment_maps>",
        `{
          // Each of the three layings bends the face normal in its own plane; the bend is carried to view space by derivatives.
          vec3 a = texture2D(tNormal, tp.zy).xyz * 2. - 1., b = texture2D(tNormal, tp.xz).xyz * 2. - 1., c = texture2D(tNormal, tp.xy).xyz * 2. - 1.;
          vec3 bend = vec3(0., a.y, a.x) * tw.x + vec3(b.x, 0., b.y) * tw.y + vec3(c.x, c.y, 0.) * tw.z;
          vec3 px = dFdx(vLie), py = dFdy(vLie), vx = dFdx(-vViewPosition), vy = dFdy(-vViewPosition);
          // Solve for the view-space direction that moves along 'bend' in the part's own space.
          float xx = dot(px, px), yy = dot(py, py), xy = dot(px, py), det = max(xx * yy - xy * xy, 1e-20);
          float bx = dot(bend, px), by = dot(bend, py);
          vec3 lean = vx * ((bx * yy - by * xy) / det) + vy * ((by * xx - bx * xy) / det);
          normal = normalize(normal + lean * float(BEND) * (1. - tSettled * .7));
        }`,
      );
    shader.fragmentShader = `#define BEND ${(rest.normalScale?.x ?? 1).toFixed(3)}\n${dust > 0 ? "#define DUSTY\n" : ""}${shader.fragmentShader}`;
  };
  material.customProgramCacheKey = () => `clad-${dust > 0}-${fixed}-${rest.normalScale?.x ?? 1}`;
  return material;
}

/* ---------- Daylight ---------- */
const [EARTH, SKY] = [6371e3, 6471e3];
const RAYLEIGH = [5.802e-6, 13.558e-6, 33.1e-6] as const;
const OZONE = [0.65e-6, 1.881e-6, 0.085e-6] as const;
/** The colour of sunlight after its way through the air, from straight up at the ground. */
export function sunlight(elevation: number, haze: number): THREE.Color {
  const [dx, dy] = [Math.cos(elevation), Math.sin(elevation)];
  const start = EARTH + 200;
  const b = start * dy;
  const far = -b + Math.sqrt(b * b - start * start + SKY * SKY);
  const depth = [0, 0, 0];
  const steps = 64;
  for (let i = 0; i < steps; i++) {
    const t = ((i + 0.5) / steps) * far;
    const high = Math.hypot(dx * t, start + dy * t) - EARTH;
    const [r, m, o] = [Math.exp(-high / 8000), Math.exp(-high / 1200), Math.max(0, 1 - Math.abs(high - 25000) / 15000)];
    for (let k = 0; k < 3; k++) depth[k]! += (far / steps) * (RAYLEIGH[k]! * r + 4.4e-6 * haze * 1.1 * m + OZONE[k]! * o);
  }
  return new THREE.Color().setRGB(Math.exp(-depth[0]!), Math.exp(-depth[1]!), Math.exp(-depth[2]!), THREE.LinearSRGBColorSpace);
}
export interface Weather {
  /** Where the sun stands: degrees clockwise from the far side of the scene, and above the horizon. */
  azimuth: number;
  elevation: number;
  /** Dust and water in the air; 1 is a clear day, 6 is hazy. */
  haze?: number;
  cloud?: number;
  /** Brightness of the sky against the sun. */
  sky?: number;
}
export interface Day {
  sun: THREE.DirectionalLight;
  toSun: THREE.Vector3;
  /** Linear colour of the horizon in a horizontal direction, for fog that matches the sky behind it. */
  horizon(x: number, z: number): THREE.Color;
}
/**
 * Lights a scene from the air itself: single scattering by molecules, haze and ozone, marched once
 * into a cube that serves as the background, the reflections and the ambient light.
 */
export function daylight(renderer: THREE.WebGLRenderer, scene: THREE.Scene, w: Weather): Day {
  const { azimuth, elevation, haze = 2.4, cloud = 0.5, sky = 1 } = w;
  const [az, el] = [(azimuth * Math.PI) / 180, (elevation * Math.PI) / 180];
  const toSun = new THREE.Vector3(Math.sin(az) * Math.cos(el), Math.sin(el), -Math.cos(az) * Math.cos(el));
  const beam = sunlight(Math.max(el, 0.005), haze);
  const dome = new THREE.Mesh(
    new THREE.SphereGeometry(10, 64, 48),
    new THREE.ShaderMaterial({
      side: THREE.BackSide,
      depthWrite: false,
      uniforms: { s: { value: toSun }, haze: { value: haze }, cloud: { value: cloud }, gain: { value: sky }, beam: { value: beam } },
      vertexShader: "varying vec3 d; void main(){ d=position; gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.); }",
      fragmentShader: `precision highp float; varying vec3 d; uniform vec3 s, beam; uniform float haze, cloud, gain;
        ${NOISE}
        const float RE=6371e3, RA=6471e3; const vec3 BR=vec3(5.802e-6,13.558e-6,33.1e-6), BO=vec3(.65e-6,1.881e-6,.085e-6);
        float leave(vec3 o,vec3 v,float r){ float b=dot(o,v); return -b+sqrt(max(0.,b*b-dot(o,o)+r*r)); }
        vec3 dens(float h){ return vec3(exp(-h/8000.),exp(-h/1200.),max(0.,1.-abs(h-25000.)/15000.)); }
        vec3 air(vec3 v){
          float BM=4.4e-6*haze; vec3 o=vec3(0.,RE+200.,0.); float far=leave(o,v,RA); if(v.y<0.) far=min(far,220e3);
          vec3 sumR=vec3(0.),sumM=vec3(0.),od=vec3(0.); float last=0.;
          for(int i=0;i<28;i++){ float t=far*pow((float(i)+.5)/28.,2.); float next=far*pow((float(i)+1.)/28.,2.); float dt=next-last; last=next;
            vec3 p=o+v*t; float h=max(0.,length(p)-RE); vec3 k=dens(h)*dt; od+=k;
            float lit=leave(p,s,RA); vec3 ol=vec3(0.); for(int j=0;j<8;j++){ float tl=lit*(float(j)+.5)/8.; float hl=length(p+s*tl)-RE; if(hl<0.){ ol=vec3(1e9); break; } ol+=dens(hl)*lit/8.; }
            vec3 tr=exp(-(BR*(od.x+ol.x)+BM*1.1*(od.y+ol.y)+BO*(od.z+ol.z))); sumR+=tr*k.x; sumM+=tr*k.y; }
          float mu=dot(v,s), g=.78; float pr=.0596831*(1.+mu*mu); float pm=.1193662*((1.-g*g)*(1.+mu*mu))/((2.+g*g)*pow(1.+g*g-2.*g*mu,1.5));
          return 22.*(sumR*BR*pr+sumM*BM*pm);
        }
        void main(){
          vec3 v=normalize(d); vec3 up=normalize(vec3(v.x,max(v.y,.004),v.z));
          vec3 c=air(up);
          // Light that has scattered more than once keeps the sky opposite a low sun from going black.
          c+=vec3(.052,.070,.115)*(.35+.65*smoothstep(-.1,.4,s.y))*mix(1.35,.75,smoothstep(0.,.5,up.y));
          if(cloud>0. && v.y>.0){
            vec2 q=up.xz/(up.y+.085); float streak=fbm(q*vec2(.055,.10)+.31,8.,6); float puff=fbm(q*.13+.7,8.,6);
            float a=smoothstep(.50,.80,streak*.62+puff*.38)*cloud*smoothstep(.0,.10,up.y);
            float mu=max(dot(v,s),0.); vec3 lit=beam*(1.5+5.*pow(mu,6.))*.55+c*.55; c=mix(c,lit,a*.72);
          }
          if(v.y<0.) c=mix(c,vec3(.10,.085,.07)*(.3+s.y*2.),smoothstep(0.,-.22,v.y));
          gl_FragColor=vec4(c*gain*vec3(1.07,.985,.97),1.);
        }`,
    }),
  );
  const cube = new THREE.WebGLCubeRenderTarget(512, { type: THREE.HalfFloatType, generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter });
  const eye = new THREE.CubeCamera(0.1, 50, cube);
  const stage = new THREE.Scene();
  stage.add(dome);
  later(renderer, {
    material: dome.material,
    target: cube,
    draw() {
      eye.update(renderer, stage);
      const pmrem = new THREE.PMREMGenerator(renderer);
      scene.environment = pmrem.fromCubemap(cube.texture).texture;
      pmrem.dispose();
    },
  });
  scene.background = cube.texture;

  const top = Math.max(beam.r, beam.g, beam.b);
  const sun = new THREE.DirectionalLight(new THREE.Color().setRGB(beam.r / top, beam.g / top, beam.b / top, THREE.LinearSRGBColorSpace), 9 * top);
  sun.position.copy(toSun).multiplyScalar(60);
  scene.add(sun, sun.target);

  /** The same march as the shader's, on the processor, for the few directions fog needs. */
  const horizon = (x: number, z: number) => {
    const l = Math.hypot(x, z) || 1;
    const v = [x / l, 0.02, z / l] as const;
    const bm = 4.4e-6 * haze;
    const o = EARTH + 200;
    const leave = (p: readonly number[], d: readonly number[]) => {
      const b = p[0]! * d[0]! + p[1]! * d[1]! + p[2]! * d[2]!;
      return -b + Math.sqrt(Math.max(0, b * b - (p[0]! ** 2 + p[1]! ** 2 + p[2]! ** 2) + SKY * SKY));
    };
    const far = leave([0, o, 0], v);
    const od = [0, 0, 0];
    const [sr, sm] = [[0, 0, 0], [0, 0, 0]];
    let last = 0;
    const s = [toSun.x, toSun.y, toSun.z];
    const dens = (h: number) => [Math.exp(-h / 8000), Math.exp(-h / 1200), Math.max(0, 1 - Math.abs(h - 25000) / 15000)];
    for (let i = 0; i < 28; i++) {
      const [t, next] = [far * ((i + 0.5) / 28) ** 2, far * ((i + 1) / 28) ** 2];
      const dt = next - last;
      last = next;
      const p = [v[0] * t, o + v[1] * t, v[2] * t];
      const k = dens(Math.max(0, Math.hypot(...p) - EARTH));
      for (let q = 0; q < 3; q++) od[q]! += k[q]! * dt;
      const lit = leave(p, s);
      const ol = [0, 0, 0];
      for (let j = 0; j < 8; j++) {
        const tl = (lit * (j + 0.5)) / 8;
        const kl = dens(Math.max(0, Math.hypot(p[0]! + s[0]! * tl, p[1]! + s[1]! * tl, p[2]! + s[2]! * tl) - EARTH));
        for (let q = 0; q < 3; q++) ol[q]! += (kl[q]! * lit) / 8;
      }
      for (let c = 0; c < 3; c++) {
        const tr = Math.exp(-(RAYLEIGH[c]! * (od[0]! + ol[0]!) + bm * 1.1 * (od[1]! + ol[1]!) + OZONE[c]! * (od[2]! + ol[2]!)));
        sr[c]! += tr * k[0]! * dt;
        sm[c]! += tr * k[1]! * dt;
      }
    }
    const mu = v[0] * s[0]! + v[1] * s[1]! + v[2] * s[2]!;
    const g = 0.78;
    const pr = 0.0596831 * (1 + mu * mu);
    const pm = (0.1193662 * ((1 - g * g) * (1 + mu * mu))) / ((2 + g * g) * (1 + g * g - 2 * g * mu) ** 1.5);
    const lift = (0.35 + 0.65 * Math.min(1, Math.max(0, (toSun.y + 0.1) / 0.5))) * 1.3;
    const more = [0.052, 0.07, 0.115];
    const out = [0, 1, 2].map((c) => (22 * (sr[c]! * RAYLEIGH[c]! * pr + sm[c]! * bm * pm) + more[c]! * lift) * sky);
    return new THREE.Color().setRGB(out[0]!, out[1]!, out[2]!, THREE.LinearSRGBColorSpace);
  };
  return { sun, toSun, horizon };
}
