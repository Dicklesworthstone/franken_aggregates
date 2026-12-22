//! A survey quadrotor. Its motors change speed; thrust, tilt, drift and overshoot follow.
//!
//! Each rotor is a disc that draws air through itself: its lift is what the blades get out of the air they
//! meet once that draught is taken off, so it gains lift moving forward and loses it climbing, as the
//! craft NASA put in a wind tunnel did. Every number that shapes it comes in from outside (`Spec`).

use crate::vector::*;
use fs_mbd::{
    Gravity, MassProperties, Pose, RigidBodyIntegrator, RigidBodyState, UnitQuaternion, Vec3,
    Wrench,
};

const AIR: f64 = 1.2;
const DOWN: f64 = 9.80665;
/// Sideways place, fore-and-aft place, and the way each rotor's drag turns the craft: against its own spin.
const ROTORS: [[f64; 3]; 4] = [[1.0, 1.0, 1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0], [1.0, -1.0, -1.0]];
/// Share of the blade, from the hub, that does no work.
const ROOT: f64 = 0.15;

/// What the craft is, in SI units and radians.
#[derive(Clone, Copy)]
pub struct Spec {
    mass: f64,
    /// Principal inertia about x, y (up) and z.
    inertia: V,
    /// Half the distance between rotors across and along, and the height of their discs over the middle.
    arm: V,
    radius: f64,
    /// Lift the blades give for each unit of angle, their angle at the tip, and how uneven the draught is.
    grab: f64,
    angle: f64,
    uneven: f64,
    /// How far the thrust leans back for each unit of forward speed over tip speed.
    lag: f64,
    /// Body's drag over the pressure of the wind, m².
    face: f64,
    /// Turning moment on the craft for each newton of a rotor's lift, m.
    reach: f64,
    /// How far each rotor leans about its arm, so that its lift helps its drag turn the craft.
    cant: f64,
    /// Limits of the autopilot: lean, climb, sink, turning speed; and the rotor's top speed.
    lean: f64,
    climb: f64,
    sink: f64,
    turn: f64,
    top: f64,
}
impl Spec {
    /// Numbers in the order they are listed above.
    pub fn read(n: &[f64]) -> Self {
        assert!(n.len() == 20, "a drone takes 20 numbers");
        Self {
            mass: n[0],
            inertia: [n[1], n[2], n[3]],
            arm: [n[4], n[5], n[6]],
            radius: n[7],
            grab: n[8],
            angle: n[9],
            uneven: n[10],
            lag: n[11],
            face: n[12],
            reach: n[13],
            cant: n[14],
            lean: n[15],
            climb: n[16],
            sink: n[17],
            turn: n[18],
            top: n[19],
        }
    }
    /// Lift of one rotor, N, turning at `rate` while it slides through the air edgewise and climbs along its axis.
    fn lift(&self, rate: f64, slide: f64, climb: f64) -> f64 {
        let tip = (rate * self.radius).max(1.0);
        let (ahead, up) = (slide / tip, climb / tip);
        let meets = self.angle * (1.0 + ahead * ahead * -ROOT.ln());
        let gives = |through: f64| (self.grab * (meets - through)).max(0.0);
        // The draught that gives just the lift that draws it: more of the one means less of the other.
        let (mut low, mut high) = (up.min(0.0), up.max(0.0) + 0.4);
        for _ in 0..34 {
            let through = 0.5 * (low + high);
            let drawn = self.uneven * gives(through) / (2.0 * (ahead * ahead + through * through).sqrt() + 1e-9);
            if up + drawn > through {
                low = through;
            } else {
                high = through;
            }
        }
        gives(0.5 * (low + high)) * AIR * std::f64::consts::PI * self.radius * self.radius * tip * tip
    }
    /// Force of a rotor that points along `axis`, moving at `v` through still air.
    fn rotor(&self, rate: f64, axis: V, v: V) -> V {
        let climb = dot(v, axis);
        let slide = sub(v, scale(axis, climb));
        let lift = self.lift(rate, len(slide), climb);
        let back = -self.lag * lift / (rate * self.radius).max(1.0);
        add(scale(axis, lift), scale(slide, back))
    }
    /// The way a rotor points, and the arm on which its lift turns the craft.
    fn points(&self, [x, z, way]: [f64; 3]) -> (V, f64) {
        let (s, c) = (way * self.cant).sin_cos();
        let (a, b) = (z * self.arm[1], -x * self.arm[0]);
        let long = a.hypot(b);
        ([s * a / long, c, s * b / long], long * self.cant.sin())
    }
    /// Drag along the wind and lift, N, of the craft held still in a wind tunnel: rotors at one speed, nose down by `lean`.
    pub fn tunnel(&self, rate: f64, lean: f64, wind: f64) -> [f64; 2] {
        let (s, c) = lean.sin_cos();
        // It meets the air as if it flew forward, along its own nose and up its own axis.
        let f = self.rotor(rate, [0.0, 1.0, 0.0], [0.0, wind * s, wind * c]);
        [-4.0 * (f[2] * c + f[1] * s) + 0.5 * AIR * self.face * wind * wind, 4.0 * (f[1] * c - f[2] * s)]
    }
}

/// Gusts on top of a steady wind, by the Dryden model for low flight (MIL-F-8785C): along the wind, up, and across it.
struct Gusts {
    /// Two stages of a filter for each, fed with noise. The gust along the wind needs only the first.
    stage: [[f64; 2]; 3],
    now: V,
    seed: u64,
}
impl Gusts {
    /// One draw from the normal curve.
    fn draw(&mut self) -> f64 {
        let mut even = || {
            self.seed = self.seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            ((self.seed >> 11) as f64 + 0.5) / (1u64 << 53) as f64
        };
        let (a, b) = (even(), even());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
    /// `through` is how fast the craft moves through the air, which carries the gusts along with the wind.
    fn step(&mut self, dt: f64, wind: V, high: f64, through: f64) {
        // The model is written in feet, for the wind twenty feet up.
        let feet = (high / 0.3048).clamp(10.0, 1000.0);
        let thin = 0.177 + 0.000_823 * feet;
        let rough = 0.1 * len(wind);
        let mut out = [0.0; 3];
        for k in 0..3 {
            let (long, size) = if k == 1 { (feet, rough) } else { (feet / thin.powf(1.2), rough / thin.powf(0.4)) };
            let pass = long * 0.3048 / through.max(1.0) * if k == 0 { 1.0 } else { 2.0 };
            let noise = size * (pass / dt * if k == 0 { 2.0 } else { 1.0 }).sqrt() * self.draw();
            let [a, b] = &mut self.stage[k];
            *a += (noise - *a) * (dt / pass).min(1.0);
            *b += (*a - *b) * (dt / pass).min(1.0);
            out[k] = if k == 0 { *a } else { *b + 3f64.sqrt() * (*a - *b) };
        }
        let flat = wind[0].hypot(wind[2]).max(1e-9);
        let (x, z) = (wind[0] / flat, wind[2] / flat);
        self.now = [x * out[0] + z * out[2], out[1], z * out[0] - x * out[2]];
    }
}

pub struct Drone {
    spec: Spec,
    go: RigidBodyIntegrator,
    props: MassProperties,
    state: RigidBodyState,
    gusts: Gusts,
    rate: [f64; 4],
    angle: [f64; 4],
    /// Lift of each rotor over the square of its speed, as it last was.
    gives: [f64; 4],
    lean: [f64; 2],
    /// What the autopilot has learnt to hold against the wind, m/s².
    held: [f64; 2],
    /// The turning speed it has learnt to ask for so as to keep its lean, rad/s.
    trim: [f64; 2],
    nose: [f64; 2],
}
fn v3(a: V) -> Vec3 {
    Vec3::new(a[0], a[1], a[2])
}
fn arr(a: Vec3) -> V {
    [a.x, a.y, a.z]
}

impl Drone {
    pub fn new(spec: Spec, at: V) -> Self {
        // The speed at which it hovers.
        let (mut low, mut high) = (1.0, spec.top);
        for _ in 0..40 {
            let rate = 0.5 * (low + high);
            if 4.0 * spec.lift(rate, 0.0, 0.0) < spec.mass * DOWN {
                low = rate;
            } else {
                high = rate;
            }
        }
        let gravity = Gravity::new(Vec3::new(0.0, -DOWN, 0.0)).expect("gravity");
        Self {
            spec,
            go: RigidBodyIntegrator::new(gravity),
            props: MassProperties::new(spec.mass, Vec3::ZERO, v3(spec.inertia)).expect("inertia"),
            state: RigidBodyState::new(
                Pose::new(v3(at), UnitQuaternion::IDENTITY).expect("pose"),
                Vec3::ZERO,
                Vec3::ZERO,
            )
            .expect("state"),
            gusts: Gusts { stage: [[0.0; 2]; 3], now: [0.0; 3], seed: 7 },
            rate: [high; 4],
            angle: [0.0, 0.7, 1.9, 2.6],
            gives: [0.25 * spec.mass * DOWN / (high * high); 4],
            lean: [0.0; 2],
            held: [0.0; 2],
            trim: [0.0; 2],
            nose: [0.0, 1.0],
        }
    }
    pub fn step(&mut self, dt: f64, to: V, cruise: f64, wind: V) {
        let is = self.spec;
        let pose = self.state.pose();
        let at = arr(pose.position_world());
        let rot = matrix(pose.orientation().components());
        let vel = scale(arr(self.state.linear_momentum_world()), 1.0 / is.mass);
        let spin = arr(self.props.angular_velocity_body(self.state.angular_momentum_body()));

        // Position asks for a velocity, velocity for an acceleration, and that for a lean.
        let mut want = scale(sub(to, at), 0.9);
        let flat = want[0].hypot(want[2]);
        if flat > cruise {
            want[0] *= cruise / flat;
            want[2] *= cruise / flat;
        }
        want[1] = want[1].clamp(-is.sink, is.climb);
        let short = sub(want, vel);
        let mut pull = scale(short, 2.2);
        for (k, axis) in [0, 2].into_iter().enumerate() {
            // It learns the push of the wind only while it is near the speed it wants.
            if short[0].hypot(short[2]) < 2.0 {
                self.held[k] = (self.held[k] + 0.9 * short[axis] * dt).clamp(-6.0, 6.0);
            }
            pull[axis] += self.held[k];
        }
        pull[1] = DOWN + pull[1].clamp(-4.0, 5.0);
        let (ask, most) = (pull[0].hypot(pull[2]), is.lean.tan() * pull[1]);
        if ask > most {
            pull[0] *= most / ask;
            pull[2] *= most / ask;
        }
        let up = apply(&rot, [0.0, 1.0, 0.0]);
        let total = (is.mass * dot(pull, up)).max(0.2 * is.mass * DOWN);
        let aim = unit(pull);
        for (k, axis) in [0, 2].into_iter().enumerate() {
            self.lean[k] += (aim[axis] - self.lean[k]) * (dt / 0.05).min(1.0);
        }
        let goal = unit([self.lean[0], aim[1], self.lean[1]]);
        let off = back(&rot, cross(up, goal));
        // Its nose follows the line it flies.
        if flat > 3.0 {
            self.nose = [want[0], want[2]];
        }
        let far = self.nose[0].hypot(self.nose[1]);
        let nose = apply(&rot, [0.0, 0.0, 1.0]);
        let aside = (nose[2] * self.nose[0] - nose[0] * self.nose[1]) / far;
        let along = (nose[2] * self.nose[1] + nose[0] * self.nose[0]) / far;
        // Wind on the rotors keeps pushing the nose up. It learns how hard to lean against that.
        for (k, axis) in [0, 2].into_iter().enumerate() {
            self.trim[k] = (self.trim[k] + 3.0 * off[axis] * dt).clamp(-1.5, 1.5);
        }
        let turns = [
            (6.8 * off[0] + self.trim[0]).clamp(-is.turn, is.turn),
            (1.6 * aside.atan2(along)).clamp(-1.0, 1.0),
            (6.8 * off[2] + self.trim[1]).clamp(-is.turn, is.turn),
        ];
        let torque = [
            is.inertia[0] * 22.0 * (turns[0] - spin[0]),
            is.inertia[1] * 7.0 * (turns[1] - spin[1]),
            is.inertia[2] * 22.0 * (turns[2] - spin[2]),
        ];

        // Each motor's share, the lag of a real motor, and the air its rotor meets.
        let air = sub(sub(vel, wind), self.gusts.now);
        self.gusts.step(dt, wind, at[1], len(air));
        let through = back(&rot, air);
        let (mut push, mut twist) = ([0.0; 3], [0.0; 3]);
        for (i, rotor) in ROTORS.into_iter().enumerate() {
            let ([x, z, way], (axis, arm)) = (rotor, is.points(rotor));
            let share = 0.25 * total - z * torque[0] / (4.0 * is.arm[1])
                + x * torque[2] / (4.0 * is.arm[0])
                + way * torque[1] / (4.0 * (is.reach + arm));
            let asked = (share.max(0.05) / self.gives[i]).sqrt().min(is.top);
            self.rate[i] += (asked - self.rate[i]) * (dt / 0.035).min(1.0);
            self.angle[i] = (self.angle[i] - way * self.rate[i] * dt) % std::f64::consts::TAU;
            let hub = [x * is.arm[0], is.arm[2], z * is.arm[1]];
            let f = is.rotor(self.rate[i], axis, add(through, cross(spin, hub)));
            self.gives[i] = (f[1] / (self.rate[i] * self.rate[i])).max(1e-6);
            push = add(push, f);
            twist = add(twist, cross(hub, f));
            twist[1] += way * is.reach * f[1];
        }
        let drag = scale(air, -0.5 * AIR * is.face * len(air));
        let wrench = Wrench::from_world_force_body_torque(v3(add(apply(&rot, push), drag)), v3(twist));
        let before = self.state;
        self.state = self.go.step(before, self.props, wrench, dt).map_or(before, |r| r.state_after);
    }
    pub fn state(&self) -> Vec<f64> {
        let pose = self.state.pose();
        let [w, x, y, z] = pose.orientation().components();
        let mut out = arr(pose.position_world()).to_vec();
        out.extend([x, y, z, w]);
        for i in 0..4 {
            out.extend([self.angle[i], self.rate[i]]);
        }
        out
    }
}
