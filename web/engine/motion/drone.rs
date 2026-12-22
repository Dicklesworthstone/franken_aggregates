//! A survey quadrotor of about 1.4 kg. Its motors change thrust; tilt, drift and overshoot follow.

use crate::vector::*;
use fs_mbd::{
    Gravity, MassProperties, Pose, RigidBodyIntegrator, RigidBodyState, UnitQuaternion, Vec3,
    Wrench,
};

const MASS: f64 = 1.39;
/// Principal inertia about x, y (up), z, kg·m².
const INERTIA: V = [0.0135, 0.0246, 0.0147];
/// Half the distance between rotors, across and along, m.
const ARM: [f64; 2] = [0.142, 0.108];
/// Thrust and drag of a 23 cm rotor for each (rad/s)².
const LIFT: f64 = 1.05e-5;
const DRAG: f64 = 1.6e-7;
/// Sideways place, fore-and-aft place and turning sense of each rotor.
const ROTORS: [[f64; 3]; 4] = [[1.0, 1.0, 1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0], [1.0, -1.0, -1.0]];

pub struct Drone {
    go: RigidBodyIntegrator,
    props: MassProperties,
    state: RigidBodyState,
    rate: [f64; 4],
    angle: [f64; 4],
    lean: [f64; 2],
}
fn v3(a: V) -> Vec3 {
    Vec3::new(a[0], a[1], a[2])
}
fn arr(a: Vec3) -> V {
    [a.x, a.y, a.z]
}

impl Drone {
    pub fn new(at: V) -> Self {
        let hover = (MASS * 9.81 / 4.0 / LIFT).sqrt();
        let gravity = Gravity::new(Vec3::new(0.0, -9.81, 0.0)).expect("gravity");
        Self {
            go: RigidBodyIntegrator::new(gravity),
            props: MassProperties::new(MASS, Vec3::ZERO, v3(INERTIA)).expect("inertia"),
            state: RigidBodyState::new(
                Pose::new(v3(at), UnitQuaternion::IDENTITY).expect("pose"),
                Vec3::ZERO,
                Vec3::ZERO,
            )
            .expect("state"),
            rate: [hover; 4],
            angle: [0.0, 0.7, 1.9, 2.6],
            lean: [0.0; 2],
        }
    }
    pub fn step(&mut self, dt: f64, to: V, cruise: f64, wind: V) {
        let pose = self.state.pose();
        let at = arr(pose.position_world());
        let rot = matrix(pose.orientation().components());
        let vel = scale(arr(self.state.linear_momentum_world()), 1.0 / MASS);
        let spin = arr(self.props.angular_velocity_body(self.state.angular_momentum_body()));

        // Position asks for a velocity, velocity for an acceleration, and that for a lean.
        let mut want = scale(sub(to, at), 0.9);
        let flat = (want[0] * want[0] + want[2] * want[2]).sqrt();
        if flat > cruise {
            want[0] *= cruise / flat;
            want[2] *= cruise / flat;
        }
        want[1] = want[1].clamp(-2.0, 2.5);
        let mut pull = scale(sub(want, vel), 2.2);
        for k in [0, 2] {
            pull[k] = pull[k].clamp(-4.5, 4.5);
        }
        pull[1] = 9.81 + pull[1].clamp(-4.0, 5.0);
        let up = apply(&rot, [0.0, 1.0, 0.0]);
        let total = (MASS * dot(pull, up)).max(0.2 * MASS * 9.81);
        let aim = unit(pull);
        for (k, axis) in [0, 2].into_iter().enumerate() {
            self.lean[k] += (aim[axis] - self.lean[k]) * (dt / 0.05).min(1.0);
        }
        let goal = unit([self.lean[0], aim[1], self.lean[1]]);
        let off = back(&rot, cross(up, goal));
        // It keeps its nose along the way it was built, so yaw only holds.
        let nose = apply(&rot, [0.0, 0.0, 1.0]);
        let torque = [
            INERTIA[0] * (150.0 * off[0] - 22.0 * spin[0]),
            INERTIA[1] * (-14.0 * nose[0] - 7.0 * spin[1]),
            INERTIA[2] * (150.0 * off[2] - 22.0 * spin[2]),
        ];
        // Each motor's share, then the lag of a real motor.
        let mut push = [0.0; 3];
        let mut lift = 0.0;
        for (i, [x, z, way]) in ROTORS.into_iter().enumerate() {
            let share = 0.25 * total - z * torque[0] / (4.0 * ARM[1])
                + x * torque[2] / (4.0 * ARM[0])
                + way * torque[1] * LIFT / (4.0 * DRAG);
            let asked = (share.max(0.05) / LIFT).sqrt().min(1150.0);
            self.rate[i] += (asked - self.rate[i]) * (dt / 0.035).min(1.0);
            self.angle[i] = (self.angle[i] + way * self.rate[i] * dt) % std::f64::consts::TAU;
            let f = LIFT * self.rate[i] * self.rate[i];
            lift += f;
            push[0] -= z * ARM[1] * f;
            push[2] += x * ARM[0] * f;
            push[1] += way * DRAG * self.rate[i] * self.rate[i];
        }
        let air = sub(vel, wind);
        let drag = scale(air, -0.5 * 1.2 * 0.055 * len(air));
        let force = add(scale(up, lift), drag);
        let wrench = Wrench::from_world_force_body_torque(v3(force), v3(push));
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
