//! A truck on the road, in the plane, alone or with a trailer on its fifth wheel. frankensim's
//! articulated dynamics moves the sprung bodies; each axle rides between its springs and its tyres.
//! Lengths are in metres back from the steer axle, heights above the road.

use crate::machines::{at, lump, turn};
use fs_ga::{Se3, Vec3, Wrench};
use fs_mbd::articulated::{ArticulatedModel, BaseState, JointModel, Link, forward_dynamics};

/// A sprung body: its mass, the distance back and height of its centre, and its radius of gyration.
#[derive(Clone, Copy)]
pub struct Sprung {
    pub mass: f64,
    pub back: f64,
    pub high: f64,
    pub gyration: f64,
}
/// One axle on its springs and tyres.
pub struct Axle {
    pub at: f64,
    /// Carried by the trailer rather than the truck.
    trailing: bool,
    spring: f64,
    /// What the spring holds at its drawn height, N. A levelling valve lets air in or out of the
    /// air springs until they are back at that height; the steer axle's leaves keep theirs.
    lift: f64,
    mass: f64,
    /// Stiffness of its tyres together.
    tyre: f64,
    hop: f64,
    rise: f64,
    load: f64,
}
pub struct Rig {
    model: ArticulatedModel,
    /// Bounce, pitch, and pitch of the trailer against the truck.
    q: Vec<f64>,
    v: Vec<f64>,
    pub axles: Vec<Axle>,
    /// Zero for a truck without a trailer.
    fifth: f64,
    pub speed: f64,
    pub gone: f64,
}
/// Vertical stiffness of one 11R22.5 tyre at highway pressure, N/m.
const TYRE: f64 = 8.8e5;

impl Rig {
    pub fn new(axles: &[f64], fifth: f64, front: Sprung, rear: Option<Sprung>) -> Self {
        let axles = axles
            .iter()
            .enumerate()
            .map(|(i, &at)| {
                let trailing = rear.is_some() && at > fifth + 1.0;
                // Taper leaves in front, air springs behind.
                let (spring, mass, tyres) = match (i, trailing) {
                    (0, _) => (3.8e5, 540.0, 2.0),
                    (_, false) => (3.3e5, 980.0, 4.0),
                    (_, true) => (3.6e5, 680.0, 4.0),
                };
                Axle { at, trailing, spring, lift: 4.6e4, mass, tyre: tyres * TYRE, hop: 0.0, rise: 0.0, load: 0.0 }
            })
            .collect();
        let n = if rear.is_some() { 3 } else { 2 };
        let mut rig = Self {
            model: Self::bodies(fifth, front, rear),
            q: vec![0.0; n],
            v: vec![0.0; n],
            axles,
            fifth,
            speed: 0.0,
            gone: 0.0,
        };
        // Let it settle on its springs before anyone looks.
        for _ in 0..12000 {
            rig.step(0.0005, 0.0, 4.0, 3.0);
        }
        rig
    }
    fn bodies(fifth: f64, front: Sprung, rear: Option<Sprung>) -> ArticulatedModel {
        let body = |b: Sprung| lump(b.mass, b.back, b.high, b.gyration);
        let slide = JointModel::prismatic(Vec3::new(0.0, 1.0, 0.0), None).expect("axis");
        let mut links = vec![
            Link::new("bounce", None, at(0.0, 0.0), slide, lump(1.0, 0.0, 0.0, 0.1)),
            Link::new("truck", Some(0), at(0.0, 0.0), turn(), body(front)),
        ];
        if let Some(rear) = rear {
            links.push(Link::new("trailer", Some(1), at(fifth, 0.0), turn(), body(rear)));
        }
        ArticulatedModel::new(links).expect("rig")
    }
    /// Changes what the truck carries, without moving it.
    pub fn carry(&mut self, front: Sprung, rear: Option<Sprung>) {
        self.model = Self::bodies(self.fifth, front, rear);
    }

    /// Road height at a distance along it: a fair pavement, ISO 8608 class A to B, by wavelength.
    fn road(x: f64) -> f64 {
        const WAVES: [(f64, f64, f64); 9] = [
            (23.0, 0.0052, 0.3),
            (13.7, 0.0034, 1.9),
            (8.1, 0.0023, 4.4),
            (5.3, 0.0016, 2.2),
            (3.1, 0.0011, 5.1),
            (1.9, 0.0007, 0.8),
            (1.3, 0.0005, 3.6),
            (0.83, 0.0003, 1.1),
            (0.51, 0.0002, 2.9),
        ];
        WAVES
            .iter()
            .map(|(l, a, p)| a * fs_math::det::sin(std::f64::consts::TAU * x / l + p))
            .sum()
    }

    /// `gain` is how fast the truck speeds up, m/s², or slows down when it is negative. The truck
    /// runs toward -x, so its bodies feel braking as a pull the same way. `valve` is the share of its
    /// error in height that an air spring makes up each second.
    pub fn step(&mut self, dt: f64, gain: f64, damping: f64, valve: f64) {
        self.speed += gain * dt;
        self.gone += self.speed * dt;
        let fifth = self.fifth;
        let height = |a: &Axle, q: &[f64]| {
            let own = if a.trailing { (a.at - fifth) * q[2] } else { 0.0 };
            q[0] + a.at * q[1] + own
        };
        let mut force = vec![0.0; self.q.len()];
        for (i, a) in self.axles.iter_mut().enumerate() {
            let (body, rate) = (height(a, &self.q), height(a, &self.v));
            // Bump stops and dampers beside each spring.
            let squash = a.hop - body;
            let stop = if squash > 0.09 { 2.0e6 * (squash - 0.09) } else { 0.0 };
            if i > 0 {
                a.lift = (a.lift + dt * valve * a.spring * squash).max(0.0);
            }
            let up = (a.lift + a.spring * squash + 2.6e4 * damping * (a.rise - rate) + stop).max(0.0);
            let ground = Self::road(self.gone - a.at);
            a.load = (a.tyre * (ground - a.hop) - 6.0e3 * a.rise).max(0.0);
            a.rise += dt * ((a.load - up) / a.mass - 9.81);
            a.hop += dt * a.rise;
            // The spring's lift, as a torque about each joint above it.
            force[0] += up;
            force[1] += up * a.at;
            if a.trailing {
                force[2] += up * (a.at - fifth);
            }
        }
        let none = Wrench::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        let still = vec![none; self.q.len()];
        let out = forward_dynamics(
            &self.model,
            BaseState::stationary(Se3::identity()),
            &self.q,
            &self.v,
            &force,
            Vec3::new(gain, -9.81, 0.0),
            &still,
        )
        .expect("the rig moves");
        for (i, a) in out.generalized_acceleration.iter().enumerate() {
            self.v[i] += dt * a;
            self.q[i] += dt * self.v[i];
        }
    }
    /// Distance gone, bounce, pitch, pitch of the trailer against the truck, then for each axle its
    /// rise and the load on its tyres in N.
    pub fn state(&self) -> Vec<f64> {
        let mut out =
            vec![self.gone, self.q[0], self.q[1], self.q.get(2).copied().unwrap_or(0.0)];
        out.extend(self.axles.iter().flat_map(|a| [a.hop, a.load]));
        out
    }
}
