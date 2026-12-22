//! The machines as linkages. frankensim's articulated dynamics solves each one every step, with the
//! load of the stones on it.

use crate::vector::*;
use crate::world::Frame;
use fs_ga::{Mat3, Se3, So3, Vec3, Wrench};
use fs_machine::MachineFrameSpec;
use fs_machine::elements::{HelicalSpringSpec, evaluate_helical_spring};
use fs_machine::gears::{InvoluteGearSpec, InvoluteMeshGeometry, InvolutePairSpec, analyze_involute_pair};
use fs_mbd::articulated::equality::{
    EqualityConstraint, EqualitySet, EqualityStabilization, constrained_forward_dynamics,
};
use fs_mbd::articulated::{ArticulatedModel, BaseState, JointModel, Link, SpatialInertia};
use std::f64::consts::TAU;

const DOWN: Vec3 = Vec3 { x: 0.0, y: -9.81, z: 0.0 };
const Z: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

pub fn at(x: f64, y: f64) -> Se3 {
    Se3::from_parts(So3::identity(), Vec3::new(x, y, 0.0)).expect("finite place")
}
/// Mass with its centre at (x, y) and a radius of gyration about z.
pub fn lump(mass: f64, x: f64, y: f64, gyration: f64) -> SpatialInertia {
    let i = mass * gyration * gyration;
    let m = [0.6 * i, 0.0, 0.0, 0.0, 0.6 * i, 0.0, 0.0, 0.0, i];
    SpatialInertia::new(mass, Vec3::new(x, y, 0.0), Mat3 { m }).expect("proper inertia")
}
pub fn turn() -> JointModel {
    JointModel::revolute(Z, None).expect("axis")
}
/// How long the jaw goes on closing on a stone that has cracked, s: half of a quarter turn at 230 rpm.
const CLOSING: f64 = 0.033;
const HOLD: EqualityStabilization = EqualityStabilization { kp: 1.0e5, kd: 600.0, compliance: 0.0 };

/// Induction motor through its V-belts, by its slip: torque in proportion up to pull-out.
fn motor(power: f64, speed: f64, now: f64) -> f64 {
    let rated = power / speed;
    (rated * (speed - now) / (0.02 * speed)).clamp(-0.5 * rated, 2.4 * rated)
}

/// Single-toggle jaw crusher. The pitman hangs on the eccentric of the flywheel shaft, and the
/// toggle plate holds its foot at a fixed distance from a seat on the frame.
pub struct Crusher {
    model: ArticulatedModel,
    toggle: EqualitySet,
    q: [f64; 2],
    v: [f64; 2],
    shaft: V,
    throw: f64,
    power: f64,
    speed: f64,
    /// Shaft power now, W.
    pub draw: f64,
    /// Work of crushing that the shaft has yet to give, J.
    pub owed: f64,
}
/// Lengths in metres; `foot` is the toggle seat on the pitman from the eccentric, `seat` the one on
/// the frame from the shaft.
pub struct Jaw {
    pub shaft: V,
    pub throw: f64,
    pub foot: [f64; 2],
    pub seat: [f64; 2],
    pub pitman: f64,
    pub flywheels: f64,
    pub rim: f64,
    pub power: f64,
    pub rpm: f64,
}
impl Crusher {
    pub fn new(j: &Jaw) -> Self {
        let shaft = Link::new("shaft", None, at(0.0, 0.0), turn(), lump(j.flywheels, 0.0, 0.0, j.rim));
        let pitman = Link::new(
            "pitman",
            Some(0),
            at(j.throw, 0.0),
            turn(),
            lump(j.pitman, 0.5 * j.foot[0], 0.45 * j.foot[1], 0.62),
        );
        // Length of the toggle that lets the pitman hang as drawn with the eccentric at mid height.
        let gap = [j.foot[0] + j.throw - j.seat[0], j.foot[1] - j.seat[1]];
        let toggle = EqualityConstraint::Distance {
            link_a: 1,
            anchor_a: Vec3::new(j.foot[0], j.foot[1], 0.0),
            link_b: None,
            anchor_b: Vec3::new(j.seat[0], j.seat[1], 0.0),
            length: (gap[0] * gap[0] + gap[1] * gap[1]).sqrt(),
        };
        let speed = j.rpm * TAU / 60.0;
        Self {
            model: ArticulatedModel::new(vec![shaft, pitman]).expect("crusher"),
            toggle: EqualitySet::new(vec![toggle]),
            q: [0.0; 2],
            v: [speed, -speed],
            shaft: j.shaft,
            throw: j.throw,
            power: j.power,
            speed,
            draw: 0.0,
            owed: 0.0,
        }
    }
    pub fn step(&mut self, dt: f64, f: &mut Frame) {
        let drive = motor(self.power, self.speed, self.v[0]);
        self.draw = drive * self.v[0];
        // A stone goes on being crushed while the jaw closes, about a quarter of a turn.
        let pull = self.owed / CLOSING;
        self.owed -= pull * dt;
        let drag = pull / self.v[0].max(1.0);
        let load = [Wrench::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0)), f.load()];
        let out = constrained_forward_dynamics(
            &self.model,
            BaseState::stationary(Se3::identity()),
            &self.q,
            &self.v,
            &[drive - drag, 0.0],
            DOWN,
            &load,
            &self.toggle,
            HOLD,
        )
        .expect("the crusher moves");
        for i in 0..2 {
            self.v[i] += dt * out.generalized_acceleration[i];
            self.q[i] += dt * self.v[i];
        }
        if self.q[0] > TAU {
            self.q[0] -= TAU;
            self.q[1] += TAU;
        }
        let (s, c) = fs_math::det::sin_cos(self.q[0]);
        let spin = self.v[0] + self.v[1];
        f.at = add(self.shaft, [self.throw * c, self.throw * s, 0.0]);
        f.vel = [-self.throw * s * self.v[0], self.throw * c * self.v[0], 0.0];
        f.rot = about_z(self.q[0] + self.q[1]);
        f.spin = [0.0, 0.0, spin];
    }
    /// Shaft angle, shaft speed, pitman angle.
    pub fn state(&self) -> [f64; 3] {
        [self.q[0], self.v[0], self.q[0] + self.q[1]]
    }
}

/// A spring-mounted box shaken by unbalanced weights. Two shafts with timing gears in mesh turn
/// against each other at one speed and shake it in a straight line; one shaft shakes it in a circle.
pub struct Shaker {
    model: ArticulatedModel,
    gears: EqualitySet,
    q: Vec<f64>,
    v: Vec<f64>,
    /// Rate and damping of the mount across, up and in tilt.
    mount: [[f64; 2]; 3],
    rest: V,
    power: f64,
    pub speed: f64,
    pub draw: f64,
}
pub struct Box2 {
    /// Centre of mass at rest.
    pub rest: V,
    pub mass: f64,
    pub gyration: f64,
    /// Half the distance between the spring seats.
    pub half: f64,
    /// Wire and coil diameter, m, and working coils of each of eight springs.
    pub spring: [f64; 3],
    /// First and second shaft from the centre of mass.
    pub shafts: [[f64; 2]; 2],
    /// Only the first shaft is there.
    pub single: bool,
    /// Unbalanced mass on each shaft, kg, and its radius, m.
    pub weight: [f64; 2],
    /// Direction of the stroke from the horizontal, rad.
    pub stroke: f64,
    pub power: f64,
    pub rpm: f64,
}
impl Shaker {
    pub fn new(b: &Box2) -> Self {
        let [d, coil, turns] = b.spring;
        let spec = HelicalSpringSpec {
            id: "screen spring".into(),
            frame: MachineFrameSpec::default(),
            wire_diameter_m: d,
            mean_coil_diameter_m: coil,
            active_coils: turns,
            shear_modulus_pa: 79.3e9,
            free_length_m: 2.4 * d * (turns + 2.0),
            solid_length_m: d * (turns + 2.0),
            shear_yield_pa: 700.0e6,
        };
        let shafts = if b.single { 1 } else { 2 };
        let share = (b.mass + shafts as f64 * b.weight[0]) * 9.81 / 8.0;
        let (one, ..) = evaluate_helical_spring(&spec, 0.0).expect("spring");
        // Refuses a spring that would bind or yield under the box at rest and at full stroke.
        evaluate_helical_spring(&spec, share / one + 0.012).expect("spring holds the box");
        let up = 8.0 * one;
        let across = 0.65 * up;
        let tilt = up * b.half * b.half;
        let damped = |k: f64, m: f64| 2.0 * 0.05 * (k * m).sqrt();
        let mount = [
            [across, damped(across, b.mass)],
            [up, damped(up, b.mass)],
            [tilt, damped(tilt, b.mass * b.gyration * b.gyration)],
        ];
        let slide = |axis: Vec3| JointModel::prismatic(axis, None).expect("axis");
        // Both weights point along the stroke at the same moment.
        let r = b.weight[1];
        let (s, c) = fs_math::det::sin_cos(b.stroke);
        let shaft = |name: &str, p: [f64; 2]| {
            Link::new(name, Some(2), at(p[0], p[1]), turn(), lump(b.weight[0], r * c, r * s, 0.09))
        };
        let mut links = vec![
            Link::new("across", None, at(0.0, 0.0), slide(Vec3::new(1.0, 0.0, 0.0)), lump(1.0, 0.0, 0.0, 0.1)),
            Link::new("up", Some(0), at(0.0, 0.0), slide(Vec3::new(0.0, 1.0, 0.0)), lump(1.0, 0.0, 0.0, 0.1)),
            Link::new("box", Some(1), at(0.0, 0.0), turn(), lump(b.mass, 0.0, 0.0, b.gyration)),
            shaft("driven", b.shafts[0]),
            shaft("geared", b.shafts[1]),
        ];
        links.truncate(3 + shafts);
        let model = ArticulatedModel::new(links).expect("shaker");
        let mesh = EqualityConstraint::JointPoly {
            link_a: 4,
            link_b: Some(3),
            coeffs: [0.0, -1.0, 0.0, 0.0, 0.0],
            ref0: 0.0,
            ref1: 0.0,
        };
        let speed = b.rpm * TAU / 60.0;
        Self {
            model,
            gears: EqualitySet::new(if b.single { vec![] } else { vec![mesh] }),
            q: [0.0, -share * 8.0 / up, 0.0, 0.0, 0.0][..3 + shafts].to_vec(),
            v: [0.0, 0.0, 0.0, speed, -speed][..3 + shafts].to_vec(),
            mount,
            rest: b.rest,
            power: b.power,
            speed,
            draw: 0.0,
        }
    }
    pub fn step(&mut self, dt: f64, f: &mut Frame) {
        // A shaft that turns with the flow of rock to the right turns clockwise, at a negative speed.
        let way = self.speed.signum();
        let drive = way * motor(self.power, self.speed.abs().max(1.0), way * self.v[3]);
        self.draw = drive * self.v[3];
        let none = Wrench::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        // The coil springs push back on the box in proportion to how far it has moved.
        let spring = |i: usize| -self.mount[i][0] * self.q[i] - self.mount[i][1] * self.v[i];
        let n = self.q.len();
        let out = constrained_forward_dynamics(
            &self.model,
            BaseState::stationary(Se3::identity()),
            &self.q,
            &self.v,
            &[spring(0), spring(1), spring(2), drive, 0.0][..n],
            DOWN,
            &[none, none, f.load(), none, none][..n],
            &self.gears,
            HOLD,
        )
        .expect("the screen moves");
        for i in 0..n {
            self.v[i] += dt * out.generalized_acceleration[i];
            self.q[i] += dt * self.v[i];
        }
        // Both shafts start a new turn together, so the teeth never see a jump.
        if self.q[3].abs() > TAU {
            self.q[3] -= way * TAU;
            if n > 4 {
                self.q[4] += way * TAU;
            }
        }
        f.at = add(self.rest, [self.q[0], self.q[1], 0.0]);
        f.vel = [self.v[0], self.v[1], 0.0];
        f.rot = about_z(self.q[2]);
        f.spin = [0.0, 0.0, self.v[2]];
    }
    /// Sideways, up, tilt, angle of the driven and of the geared shaft, if there is one.
    pub fn state(&self) -> [f64; 5] {
        std::array::from_fn(|i| self.q.get(i).copied().unwrap_or(0.0))
    }
}

/// Geometry of two spur gears in mesh, refused unless they roll on each other without a gap.
pub fn mesh(pinion: usize, wheel: usize, module: f64, angle: f64, face: f64, shift: f64) -> Result<InvoluteMeshGeometry, String> {
    let pair = pair(pinion, wheel, module, angle, face, shift);
    let out = analyze_involute_pair(&pair).map_err(|e| format!("{e:?}"))?;
    if out.transverse_contact_ratio < 1.1 || out.has_undercut() {
        return Err(format!("contact ratio {}", out.transverse_contact_ratio));
    }
    Ok(out)
}
fn pair(pinion: usize, wheel: usize, module: f64, angle: f64, face: f64, shift: f64) -> InvolutePairSpec {
    let gear = |id: &str, teeth: usize, x: f64| InvoluteGearSpec {
        id: id.into(),
        frame: MachineFrameSpec::default(),
        teeth,
        module_m: module,
        pressure_angle_rad: angle,
        profile_shift: x,
        addendum_coeff: 1.0,
        dedendum_coeff: 1.25,
        face_width_m: face,
        is_internal: false,
    };
    InvolutePairSpec {
        pinion: gear("pinion", pinion, shift),
        wheel: gear("wheel", wheel, -shift),
        center_distance_override_m: None,
        center_distance_tol_m: 0.0,
        tooth_thinning_m: 0.06 * module,
    }
}
/// Outline of a gear in its own plane, tooth by tooth: root, involute flank, tip, flank. One tooth
/// is centred on the x axis.
pub fn outline(teeth: usize, module: f64, angle: f64, shift: f64) -> Vec<f64> {
    let g = pair(teeth, teeth + 1, module, angle, module * 10.0, shift).pinion;
    let (base, tip, root) = (g.base_radius_m(), g.tip_radius_m(), g.root_radius_m());
    let inv = |a: f64| fs_math::det::tan(a) - a;
    // Half the tooth's angle at the pitch circle, thinned for running clearance, and at the base.
    let half = (0.5 * std::f64::consts::PI + 2.0 * shift * fs_math::det::tan(angle) - 0.03) / teeth as f64;
    let foot = half + inv(angle);
    let last = ((tip / base).powi(2) - 1.0).sqrt();
    let first = if root > base { ((root / base).powi(2) - 1.0).sqrt() } else { 0.0 };
    const STEPS: usize = 7;
    let mut flank = vec![];
    if root < base {
        flank.push((root, foot));
    }
    for i in 0..=STEPS {
        let t = first + (last - first) * i as f64 / STEPS as f64;
        let ([x, y], _) = g.involute_flank_point(t).expect("flank");
        flank.push(((x * x + y * y).sqrt(), foot - fs_math::det::atan2(y, x)));
    }
    let pitch = TAU / teeth as f64;
    let mut out = vec![];
    for k in 0..teeth {
        let mid = pitch * k as f64;
        for &(r, a) in &flank {
            out.extend([r * fs_math::det::cos(mid - a), r * fs_math::det::sin(mid - a)]);
        }
        for &(r, a) in flank.iter().rev() {
            out.extend([r * fs_math::det::cos(mid + a), r * fs_math::det::sin(mid + a)]);
        }
    }
    out
}
