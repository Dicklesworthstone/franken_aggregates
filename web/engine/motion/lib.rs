//! The machines and the stone on the page, moved by frankensim in the browser.
//!
//! The page owns the drawings; this program owns the motion. The page hands over the same solids,
//! plates, belts and linkages that it draws, in metres, kilograms and seconds with y up, and reads
//! back where everything is.

mod drone;
mod loader;
mod machines;
mod quake;
mod truck;
mod vector;
mod world;

use drone::{Drone, Spec};
use loader::{Hands, Loader};
use machines::{Box2, Crusher, Jaw, Shaker};
use truck::{Rig, Sprung};
use vector::V;
use wasm_bindgen::prelude::*;
use world::{Form, Frame, World};

fn triple(a: &[f64], i: usize) -> V {
    [a[i], a[i + 1], a[i + 2]]
}
fn quad(a: &[f64], i: usize) -> [f64; 4] {
    [a[i], a[i + 1], a[i + 2], a[i + 3]]
}

/// A feed of new stones over an area.
struct Pour {
    rate: f64,
    low: V,
    high: V,
    vel: V,
    /// Smallest and largest size, m.
    sizes: [f64; 2],
    shapes: [usize; 2],
    owed: f64,
}

/// One place with its machines, belts and stones.
#[wasm_bindgen]
pub struct Works {
    world: World,
    crusher: Option<(usize, Crusher)>,
    shakers: Vec<(usize, Shaker)>,
    loader: Option<(usize, Loader)>,
    pours: Vec<Pour>,
}

#[wasm_bindgen]
impl Works {
    #[wasm_bindgen(constructor)]
    pub fn new(dt: f64) -> Works {
        Works { world: World::new(dt), crusher: None, shakers: vec![], loader: None, pours: vec![] }
    }
    /// A convex stone of unit volume about its centre of mass. Returns the turn, as w, x, y, z, from
    /// its principal axes, in which stones are reported, to the axes the corners came in.
    pub fn shape(&mut self, corners: &[f64], rings: &[u32], balls: usize) -> Vec<f64> {
        let corners: Vec<V> = corners.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        self.world.shape(&corners, rings, balls).to_vec()
    }
    /// `place`: x, y, z, then a turn, then the size against the parent.
    pub fn piece(&mut self, parent: usize, child: usize, place: &[f64]) {
        self.world.piece(parent, child, triple(place, 0), quad(place, 3), place[7]);
    }
    /// `place`: position, turn, velocity, spin.
    pub fn stone(&mut self, shape: usize, size: f64, place: &[f64]) -> u32 {
        self.world.drop(shape, size, triple(place, 0), quad(place, 3), triple(place, 7), triple(place, 10))
    }
    pub fn kick(&mut self, id: u32, by: &[f64]) {
        self.world.kick(id, triple(by, 0), triple(by, 3));
    }

    /// `kind` 0: a plate with half sizes a, b, c. 1: a round bar along z with radius a and half
    /// length b. 2: woven wire with opening a, wire b, half length c, half width d, and openings e long
    /// if they are not square.
    /// `place`: position, turn, surface speed along its own axes, turning speed, friction.
    pub fn wall(&mut self, frame: usize, kind: u8, size: &[f64], place: &[f64], crush: bool) -> usize {
        let form = match kind {
            0 => Form::Block(triple(size, 0)),
            1 => Form::Rod(size[0], size[1]),
            _ => Form::Cloth([size[0], size.get(4).copied().unwrap_or(size[0])], size[1], size[2], size[3]),
        };
        self.world.wall(frame, form, triple(place, 0), quad(place, 3), triple(place, 7), place[10], place[11], crush)
    }
    pub fn drift(&mut self, wall: usize, x: f64, y: f64, z: f64, spin: f64) {
        let w = &mut self.world.walls[wall];
        w.drift = [x, y, z];
        w.spin = spin;
    }
    /// Stones whose centre enters this box are weighed and leave.
    pub fn sink(&mut self, low: &[f64], high: &[f64]) {
        self.world.sink(triple(low, 0), triple(high, 0));
    }
    /// `area`: low corner, high corner, velocity.
    pub fn pour(&mut self, rate: f64, area: &[f64], small: f64, large: f64, first: usize, last: usize) -> usize {
        self.pours.push(Pour {
            rate,
            low: triple(area, 0),
            high: triple(area, 3),
            vel: triple(area, 6),
            sizes: [small, large],
            shapes: [first, last],
            owed: 0.0,
        });
        self.pours.len() - 1
    }
    pub fn rate(&mut self, pour: usize, rate: f64) {
        self.pours[pour].rate = rate;
    }
    /// What crushing a stone of `size` metres takes, J/kg, and the power of its size that this falls
    /// with. The jaw's shaft pays for it.
    pub fn toil(&mut self, work: f64, size: f64, fall: f64) {
        self.world.toil = [work, size, fall];
    }

    /// `p`: shaft x, y, z; throw; toggle seat on the pitman x, y; seat on the frame x, y; pitman kg;
    /// flywheels kg; their radius of gyration; power W; rpm. Returns the pitman's frame.
    pub fn crusher(&mut self, p: &[f64]) -> usize {
        let jaw = Jaw {
            shaft: triple(p, 0),
            throw: p[3],
            foot: [p[4], p[5]],
            seat: [p[6], p[7]],
            pitman: p[8],
            flywheels: p[9],
            rim: p[10],
            power: p[11],
            rpm: p[12],
        };
        self.world.frames.push(Frame::still());
        let frame = self.world.frames.len() - 1;
        let mut c = Crusher::new(&jaw);
        c.step(self.world.dt, &mut self.world.frames[frame]);
        self.crusher = Some((frame, c));
        frame
    }
    /// `p`: rest x, y, z; mass; radius of gyration; half the spring base; wire, coil, turns; shaft one
    /// x, y; shaft two x, y; weight kg, its radius; stroke angle; power W; rpm; 1 if shaft two is
    /// left out. Returns its frame.
    pub fn shaker(&mut self, p: &[f64]) -> usize {
        let b = Box2 {
            rest: triple(p, 0),
            mass: p[3],
            gyration: p[4],
            half: p[5],
            spring: triple(p, 6),
            shafts: [[p[9], p[10]], [p[11], p[12]]],
            single: p.get(18) == Some(&1.0),
            weight: [p[13], p[14]],
            stroke: p[15],
            power: p[16],
            rpm: p[17],
        };
        self.world.frames.push(Frame::still());
        let frame = self.world.frames.len() - 1;
        let mut s = Shaker::new(&b);
        // Starting transients die out before anyone looks.
        for _ in 0..(2.0 / self.world.dt) as usize {
            s.step(self.world.dt, &mut self.world.frames[frame]);
        }
        self.shakers.push((frame, s));
        frame
    }
    pub fn pace(&mut self, shaker: usize, rpm: f64) {
        self.shakers[shaker].1.speed = rpm * std::f64::consts::TAU / 60.0;
    }

    /// A wheel loader, by the numbers that `Loader::new` lists. Returns its bucket's frame.
    pub fn loader(&mut self, p: &[f64]) -> usize {
        self.world.frames.push(Frame::still());
        self.loader = Some((self.world.frames.len() - 1, Loader::new(p)));
        self.world.frames.len() - 1
    }
    /// Throttle, gear, brake, lift lever, tilt lever.
    pub fn hands(&mut self, h: &[f64]) {
        if let Some((_, l)) = &mut self.loader {
            l.hands = Hands { throttle: h[0], gear: h[1] as i32, brake: h[2], lift: h[3], tilt: h[4] };
        }
    }
    pub fn riding(&self) -> Vec<f64> {
        self.loader.as_ref().map_or(vec![], |(_, l)| l.state())
    }
    /// Keeps every stone awake, as where a pile is dug from under.
    pub fn restless(&mut self, on: bool) {
        self.world.restless = on;
    }

    pub fn run(&mut self, steps: usize) {
        let dt = self.world.dt;
        for _ in 0..steps {
            for p in &mut self.pours {
                p.owed += p.rate * dt;
                while p.owed > 0.0 {
                    // Sizes even in the logarithm, which is close to how broken rock falls.
                    let k = (p.sizes[1] / p.sizes[0]).ln();
                    let size = p.sizes[0] * (k * self.world.lot()).exp();
                    let span = (p.shapes[1] - p.shapes[0] + 1) as f64;
                    let shape = p.shapes[0] + (self.world.lot() * span) as usize;
                    let mut at = [0.0; 3];
                    let mut turn = [0.0; 4];
                    for i in 0..3 {
                        at[i] = p.low[i] + (p.high[i] - p.low[i]) * self.world.lot();
                    }
                    for t in &mut turn {
                        *t = self.world.lot() - 0.5;
                    }
                    let spin = [self.world.lot() - 0.5, self.world.lot() - 0.5, self.world.lot() - 0.5];
                    self.world.drop(shape, size, at, turn, p.vel, spin);
                    p.owed -= 2680.0 * size * size * size;
                }
            }
            if let Some((f, c)) = &mut self.crusher {
                c.step(dt, &mut self.world.frames[*f]);
            }
            for (f, s) in &mut self.shakers {
                s.step(dt, &mut self.world.frames[*f]);
            }
            if let Some((f, l)) = &mut self.loader {
                l.step(dt, &mut self.world.frames[*f]);
            }
            self.world.step();
            if let Some((_, c)) = &mut self.crusher {
                c.owed += std::mem::take(&mut self.world.spent);
            }
        }
    }

    /// Eleven numbers for each stone: number, shape, size, position, turn as x, y, z, w, and 1 if at rest.
    pub fn stones(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.world.bodies.len() * 11);
        for b in &self.world.bodies {
            let q = b.turn();
            out.extend([b.id as f32, b.shape as f32, b.size as f32]);
            out.extend([b.at[0] as f32, b.at[1] as f32, b.at[2] as f32]);
            out.extend([q[1] as f32, q[2] as f32, q[3] as f32, q[0] as f32]);
            out.push(if b.asleep.is_some() { 1.0 } else { 0.0 });
        }
        out
    }
    /// Hands stones that fell past `y` between two x to another place, as shape, size, position, turn,
    /// velocity, spin: thirteen numbers after the first two.
    pub fn take(&mut self, low: &[f64], high: &[f64]) -> Vec<f64> {
        self.world.take(triple(low, 0), triple(high, 0))
    }
    /// Shaft angle, shaft speed, pitman angle, shaft power.
    pub fn jaw(&self) -> Vec<f64> {
        self.crusher.as_ref().map_or(vec![], |(_, c)| {
            let [a, b, p] = c.state();
            vec![a, b, p, c.draw]
        })
    }
    /// For each shaker: sideways, up, tilt, both shaft angles, power.
    pub fn shakes(&self) -> Vec<f64> {
        self.shakers.iter().flat_map(|(_, s)| s.state().into_iter().chain([s.draw])).collect()
    }
    /// Where stones broke since the last call: x, y, z, size, shape.
    pub fn breaks(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.world.breaks)
    }
    /// Mass and count weighed in each sink since the start, then the mass still in play and the time.
    pub fn weighed(&self) -> Vec<f64> {
        let mut out: Vec<f64> =
            self.world.sinks.iter().flat_map(|s| [s.mass, f64::from(s.count)]).collect();
        out.extend([self.world.mass(), self.world.time]);
        out
    }
}

/// Mass, distance back, height and radius of gyration of each sprung body: the truck, then its trailer.
fn sprung(b: &[f64]) -> (Sprung, Option<Sprung>) {
    let one = |c: &[f64]| Sprung { mass: c[0], back: c[1], high: c[2], gyration: c[3] };
    (one(b), b.get(4..8).map(one))
}
/// A truck that drives, shifts, brakes and rides on its springs and tyres, with or without a trailer.
#[wasm_bindgen]
pub struct Truck(Rig);
#[wasm_bindgen]
impl Truck {
    /// Ten numbers for each axle, as `Rig::new` lists them; the fifth wheel; four numbers for each body;
    /// then the engine's.
    #[wasm_bindgen(constructor)]
    pub fn new(axles: &[f64], fifth: f64, bodies: &[f64], engine: &[f64]) -> Truck {
        let (front, rear) = sprung(bodies);
        Truck(Rig::new(axles, fifth, front, rear, engine))
    }
    /// Slides the axles to new places.
    pub fn axles(&mut self, at: &[f64]) {
        for (a, at) in self.0.axles.iter_mut().zip(at) {
            a.at = *at;
        }
    }
    pub fn carry(&mut self, bodies: &[f64]) {
        let (front, rear) = sprung(bodies);
        self.0.carry(front, rear);
    }
    /// Puts it on the road already rolling, m/s.
    pub fn roll(&mut self, speed: f64) {
        self.0.roll(speed);
    }
    /// Drives for some seconds at `cruise`, or so as to stop in `left` more metres (infinite if it does not
    /// stop) with a braking of about `ease` m/s².
    pub fn run(&mut self, seconds: f64, cruise: f64, left: f64, ease: f64) {
        self.0.run(seconds, cruise, left, ease);
    }
    /// Seconds with a foot flat on the brake.
    pub fn slam(&mut self, seconds: f64) {
        self.0.slam(seconds);
    }
    pub fn state(&self) -> Vec<f64> {
        self.0.state()
    }
}

/// A survey drone: a rigid body under four rotors, flown by its own controller.
#[wasm_bindgen]
pub struct Survey(Drone);
#[wasm_bindgen]
impl Survey {
    /// Takes what `drone::Spec` lists, and where it starts.
    #[wasm_bindgen(constructor)]
    pub fn new(spec: &[f64], x: f64, y: f64, z: f64) -> Survey {
        Survey(Drone::new(Spec::read(spec), [x, y, z]))
    }
    /// Drag and lift, N, of a craft held in a wind tunnel, nose down by `lean`, all rotors at one speed.
    pub fn tunnel(spec: &[f64], rate: f64, lean: f64, wind: f64) -> Vec<f64> {
        Spec::read(spec).tunnel(rate, lean, wind).to_vec()
    }
    /// Flies toward a place at a cruising speed, in a wind that has its gusts, for some seconds.
    pub fn run(&mut self, seconds: f64, to: &[f64], cruise: f64, wind: &[f64]) {
        for _ in 0..(seconds / 0.002).round() as usize {
            self.0.step(0.002, triple(to, 0), cruise, triple(wind, 0));
        }
    }
    /// Position, turn as x, y, z, w, and the angle and speed of each rotor.
    pub fn state(&self) -> Vec<f64> {
        self.0.state()
    }
}

/// The ground around one blast hole: waves in layered rock, the same all the way round it.
#[wasm_bindgen]
pub struct Quake(quake::Quake);
#[wasm_bindgen]
impl Quake {
    /// Takes what `quake::Quake::new` lists.
    #[wasm_bindgen(constructor)]
    pub fn new(r: &[f64], z: &[f64], layers: &[f64], fade: f64) -> Quake {
        Quake(quake::Quake::new(r, z, layers, fade))
    }
    /// Seconds in one step.
    #[wasm_bindgen(getter)]
    pub fn step(&self) -> f64 {
        self.0.step
    }
    #[allow(clippy::too_many_arguments)]
    pub fn load(&mut self, top: f64, bottom: f64, grows: f64, rise: f64, from: f64, speed: f64, round: Option<bool>) {
        self.0.load(top, bottom, grows, rise, from, speed, round.unwrap_or(false));
    }
    pub fn run(&mut self, steps: usize) {
        self.0.run(steps);
    }
    pub fn row(&self, j: usize) -> Vec<f64> {
        self.0.row(j)
    }
    pub fn energy(&self) -> Vec<f64> {
        self.0.energy().to_vec()
    }
}

/// Contact ratio, centre distance, working pressure angle and speed ratio of two gears in mesh.
#[wasm_bindgen]
pub fn mesh(pinion: usize, wheel: usize, module: f64, angle: f64, face: f64, shift: f64) -> Result<Vec<f64>, String> {
    let m = machines::mesh(pinion, wheel, module, angle, face, shift)?;
    Ok(vec![
        m.transverse_contact_ratio,
        m.working_center_distance_m,
        m.working_pressure_angle_rad,
        m.signed_velocity_ratio,
    ])
}
#[wasm_bindgen]
pub fn gear(teeth: usize, module: f64, angle: f64, shift: f64) -> Vec<f64> {
    machines::outline(teeth, module, angle, shift)
}
#[wasm_bindgen]
pub fn strength(d: f64) -> f64 {
    world::strength(d)
}
