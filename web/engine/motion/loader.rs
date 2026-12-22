//! A wheel loader in the plane it drives in. frankensim's articulated dynamics moves its frames on
//! their tyres, its lift arms and its bucket. Oil moves the arms: one pump of limited flow and pressure
//! feeds the lift and the tilt cylinders, and the pressure in each follows from the oil that is in it.
//! Whatever lies in the bucket or in front of it pushes back through the walls the bucket carries.
//!
//! Lengths are in metres forward of the front axle and up from the ground. Whoever drives has what an
//! operator has: throttle, gear, brake and two levers.

use crate::machines::{at, lump, turn};
use crate::vector::*;
use crate::world::Frame;
use fs_ga::{Se3, Vec3, Wrench};
use fs_mbd::articulated::{ArticulatedModel, BaseState, JointModel, Link, forward_dynamics};

type P = [f64; 2];
fn swing([x, y]: P, a: f64) -> P {
    let (s, c) = fs_math::det::sin_cos(a);
    [x * c - y * s, x * s + y * c]
}
fn plus(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn far(a: P, b: P) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// The pins of a Z-bar linkage. `crank` and `arm` are along the lift arms and square to them, `bucket`
/// is from the bucket's hinge, and `tower`, `tilt` and `lift` are on the front frame.
struct Pins {
    tower: P,
    reach: f64,
    crank: P,
    /// Bellcrank from its pivot to the tilt cylinder and to the bucket's link, and the link's length.
    top: f64,
    foot: f64,
    link: f64,
    bucket: P,
    tilt: P,
    lift: P,
    arm: P,
}
impl Pins {
    /// Lengths of the lift and tilt cylinders with the arms at `a` and the bucket's floor at `c`, both
    /// measured from the front frame.
    fn rams(&self, a: f64, c: f64) -> P {
        let hinge = plus(self.tower, swing([self.reach, 0.0], a));
        let crank = plus(self.tower, swing(self.crank, a));
        let pull = plus(hinge, swing(self.bucket, c));
        // The crank's foot is at once `foot` from its pivot and `link` from the bucket's upper pin.
        let d = far(crank, pull);
        let along = (self.foot * self.foot - self.link * self.link + d * d) / (2.0 * d);
        let off = (self.foot * self.foot - along * along).max(0.0).sqrt();
        let u = [(pull[0] - crank[0]) / d, (pull[1] - crank[1]) / d];
        let k = self.top / self.foot;
        let top = [
            crank[0] - (u[0] * along + u[1] * off) * k,
            crank[1] - (u[1] * along - u[0] * off) * k,
        ];
        let arm = plus(self.tower, swing(self.arm, a));
        [far(self.lift, arm), far(self.tilt, top)]
    }
    /// How fast each cylinder opens with the arms, and with the bucket: `[ram][angle]`.
    fn levers(&self, a: f64, c: f64) -> [P; 2] {
        const E: f64 = 1e-5;
        let (ap, am) = (self.rams(a + E, c), self.rams(a - E, c));
        let (cp, cm) = (self.rams(a, c + E), self.rams(a, c - E));
        [0, 1].map(|i| [(ap[i] - am[i]) / (2.0 * E), (cp[i] - cm[i]) / (2.0 * E)])
    }
}

/// Stiffness of hydraulic oil with a little air in it and of the hoses that hold it, Pa.
const BULK: f64 = 1.2e9;
/// Oil in the hoses and ports on each side of a cylinder, m³.
const HOSE: f64 = 0.004;

/// The cylinders of one circuit, taken together.
struct Ram {
    /// Piston area on the head side and on the rod side, m².
    area: P,
    /// Shortest and longest it can be, m.
    ends: P,
    /// Flow out through the open valve for the square root of the pressure behind it, m³/s/√Pa.
    port: f64,
    /// The most of the pump's oil that its spool lets by.
    share: f64,
    /// Pressure on each side, Pa.
    oil: P,
    /// Where the spool is, from -1 to 1. It follows the lever with a short lag.
    spool: f64,
}
impl Ram {
    /// Moves oil for one step and returns the push of the rod, N.
    fn step(&mut self, dt: f64, long: f64, rate: f64, flow: f64, relief: f64) -> f64 {
        let open = self.spool.abs();
        let feeds = if self.spool > 0.0 { 0 } else { 1 };
        for side in 0..2 {
            let way = if side == 0 { 1.0 } else { -1.0 };
            let room = if side == 0 { long - self.ends[0] } else { self.ends[1] - long };
            let stiff = BULK / (self.area[side] * room.max(0.0) + HOSE);
            let p = self.oil[side];
            let gain = if side == feeds && p < relief { flow } else { 0.0 };
            // The side that is not fed drains through the valve. Solved for the end of the step, since
            // a small volume of oil answers faster than the step.
            let drain = if side == feeds { 0.0 } else { self.port * open / (p + 1e5).sqrt() };
            let filled = p + dt * stiff * (gain - way * self.area[side] * rate);
            // Oil is let back in before it would pull apart, and let out past the relief valves: the
            // pump's own, and one on each closed side that opens a tenth higher.
            let most = if side == feeds && open > 0.0 { relief } else { 1.1 * relief };
            self.oil[side] = (filled / (1.0 + dt * stiff * drain)).clamp(0.0, most);
        }
        let stop = |over: f64| if over > 0.0 { 6.0e7 * over + 4.0e5 * rate.abs() } else { 0.0 };
        let ends = stop(self.ends[0] - long) - stop(long - self.ends[1]);
        self.oil[0] * self.area[0] - self.oil[1] * self.area[1] - 3.0e4 * rate + ends
    }
}

/// What the operator does.
#[derive(Clone, Copy, Default)]
pub struct Hands {
    pub throttle: f64,
    /// 1 to 4 forward, -1 to -4 back, 0 for neutral.
    pub gear: i32,
    pub brake: f64,
    pub lift: f64,
    pub tilt: f64,
}

pub struct Loader {
    model: ArticulatedModel,
    pins: Pins,
    /// Distance along the ground, bounce, pitch, arms against the frame, bucket against the arms.
    q: [f64; 5],
    v: [f64; 5],
    rams: [Ram; 2],
    base: f64,
    /// Stiffness of the two tyres of an axle, N/m, and their radius, m.
    tyre: P,
    /// How far each axle's tyres give under the empty machine. Its heights are measured standing so.
    sag: P,
    /// Net power, W, and the share of it that reaches the wheels.
    power: P,
    /// Top speed in each gear, forward then back, m/s.
    gears: [f64; 8],
    pump: P,
    grip: f64,
    rolling: f64,
    lane: f64,
    pub hands: Hands,
    /// Load on each axle, N.
    axles: P,
    pull: f64,
    /// Turns of the wheels, rad: they go round faster than the ground passes when they slip.
    wheels: f64,
    used: f64,
}

impl Loader {
    /// `p`, in order: the pins (tower x y, reach, crank x y, top, foot, link, bucket x y, tilt x y, lift
    /// x y, arm x y); mass, x, y and radius of gyration of the two frames together, of the arms and of
    /// the bucket, each from its own joint; the distance between the axles; the stiffness of an axle's
    /// tyres and their radius; power and driveline efficiency; four speeds forward and four back; pump
    /// flow and pressure; head area, rod area, shortest, longest, valve port and share of the pump of the
    /// lift cylinders and of the tilt cylinder; grip; rolling resistance; then place, lane, arms and bucket to start.
    pub fn new(p: &[f64]) -> Self {
        let mut i = 0;
        let mut one = || {
            i += 1;
            p[i - 1]
        };
        let pins = Pins {
            tower: [one(), one()],
            reach: one(),
            crank: [one(), one()],
            top: one(),
            foot: one(),
            link: one(),
            bucket: [one(), one()],
            tilt: [one(), one()],
            lift: [one(), one()],
            arm: [one(), one()],
        };
        let mut body = || lump(one(), one(), one(), one());
        let (frames, arms, bucket) = (body(), body(), body());
        let base = one();
        let tyre = [one(), one()];
        let power = [one(), one()];
        let gears = std::array::from_fn(|_| one());
        let pump = [one(), one()];
        let mut ram = || Ram {
            area: [one(), one()],
            ends: [one(), one()],
            port: one(),
            share: one(),
            oil: [0.0; 2],
            spool: 0.0,
        };
        let rams = [ram(), ram()];
        let (grip, rolling) = (one(), one());
        let (place, lane, lift, curl) = (one(), one(), one(), one());
        let slide = |x: f64, y: f64| JointModel::prismatic(Vec3::new(x, y, 0.0), None).expect("axis");
        let model = ArticulatedModel::new(vec![
            Link::new("along", None, at(0.0, 0.0), slide(1.0, 0.0), lump(1.0, 0.0, 0.0, 0.1)),
            Link::new("bounce", Some(0), at(0.0, 0.0), slide(0.0, 1.0), lump(1.0, 0.0, 0.0, 0.1)),
            Link::new("frames", Some(1), at(0.0, 0.0), turn(), frames),
            Link::new("arms", Some(2), at(pins.tower[0], pins.tower[1]), turn(), arms),
            Link::new("bucket", Some(3), at(pins.reach, 0.0), turn(), bucket),
        ])
        .expect("loader");
        let mut loader = Self {
            model,
            pins,
            q: [place, 0.0, 0.0, lift, curl - lift],
            v: [0.0; 5],
            rams,
            base,
            tyre,
            sag: [0.0; 2],
            power,
            gears,
            pump,
            grip,
            rolling,
            lane,
            hands: Hands { brake: 1.0, ..Hands::default() },
            axles: [0.0; 2],
            pull: 0.0,
            wheels: 0.0,
            used: 0.0,
        };
        // Onto its tyres and its oil before anyone looks, first to learn how far the tyres give.
        let mut nothing = Frame::still();
        for _ in 0..2 {
            for _ in 0..8000 {
                loader.step(0.0005, &mut nothing);
            }
            loader.sag = loader.axles.map(|a| a / tyre[0]);
        }
        loader
    }

    /// Push of the wheels on the ground, N, for a pull of the engine and the brakes. Torque falls evenly
    /// with speed in a gear, as it does behind a torque converter, and most power comes at half its top
    /// speed.
    fn drive(&mut self, dt: f64) -> f64 {
        let h = self.hands;
        let v = self.v[0];
        let engine = match h.gear {
            0 => 0.0,
            g => {
                let (way, k) = (f64::from(g.signum()), (g.unsigned_abs() as usize - 1).min(3));
                let top = self.gears[if g > 0 { k } else { k + 4 }];
                // Pumping oil takes its share of the engine first.
                let left = (self.power[0] - self.used).max(0.2 * self.power[0]) * self.power[1];
                way * h.throttle * 4.0 * left / top * (1.0 - way * v / top).clamp(-0.4, 1.0)
            }
        };
        let weight = self.axles[0] + self.axles[1];
        // Brakes and rolling resistance only ever slow it down.
        let hold = (h.brake * 0.5 + self.rolling) * weight;
        let want = engine - hold * (v / 0.05).clamp(-1.0, 1.0);
        let most = self.grip * weight;
        let pull = want.clamp(-most, most);
        // Rubber creeps on the ground in proportion at first and lets go near its limit.
        let part = if most > 0.0 { (pull / most).clamp(-0.985, 0.985) } else { 0.0 };
        let slip = 0.5 * ((1.0 + part) / (1.0 - part)).ln() / 7.0;
        self.wheels += dt * (v + slip * v.abs().max(0.6)) / self.tyre[1];
        self.pull = pull;
        pull
    }

    pub fn step(&mut self, dt: f64, f: &mut Frame) {
        let (arms, curl) = (self.q[3], self.q[3] + self.q[4]);
        let long = self.pins.rams(arms, curl);
        let levers = self.pins.levers(arms, curl);
        let turning = [self.v[3], self.v[3] + self.v[4]];

        // One pump for both circuits: when they ask for more than it gives, each gets its part.
        let asked = [self.hands.lift, self.hands.tilt].map(|l| l.clamp(-1.0, 1.0));
        for (r, a) in self.rams.iter_mut().zip(asked) {
            r.spool += (a - r.spool).clamp(-dt / 0.15, dt / 0.15);
        }
        let sum = (self.rams[0].spool.abs() + self.rams[1].spool.abs()).max(1.0);
        let [flow, relief] = self.pump;
        let mut push = [0.0; 2];
        self.used = 0.0;
        for i in 0..2 {
            let rate = levers[i][0] * turning[0] + levers[i][1] * turning[1];
            let r = &mut self.rams[i];
            let given = flow * r.share * r.spool.abs() / sum;
            push[i] = r.step(dt, long[i], rate, given, relief);
            let fed = r.oil[if r.spool > 0.0 { 0 } else { 1 }];
            self.used += given * fed / 0.85;
        }

        // Tyres carry each axle.
        let mut force = [0.0; 5];
        for (i, x) in [0.0, -self.base].into_iter().enumerate() {
            let ground = Self::ground(self.q[0] + x);
            let down = ground + self.sag[i] - (self.q[1] + x * self.q[2]);
            let rate = self.v[1] + x * self.v[2];
            self.axles[i] = (self.tyre[0] * down - 4.0e4 * rate).max(0.0);
            force[1] += self.axles[i];
            force[2] += self.axles[i] * x;
        }
        force[0] = self.drive(dt);
        // A cylinder turns the arms and the bucket by its leverage on each.
        force[3] = push[0] * levers[0][0] + push[1] * (levers[1][0] + levers[1][1]);
        force[4] = push[1] * levers[1][1];

        let none = Wrench::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        let out = forward_dynamics(
            &self.model,
            BaseState::stationary(Se3::identity()),
            &self.q,
            &self.v,
            &force,
            Vec3::new(0.0, -9.81, 0.0),
            &[none, none, none, none, f.load()],
        )
        .expect("the loader moves");
        for i in 0..5 {
            self.v[i] += dt * out.generalized_acceleration[i];
            self.q[i] += dt * self.v[i];
        }
        self.carry(f);
    }

    /// Puts the bucket's frame where the hinge is.
    fn carry(&self, f: &mut Frame) {
        let (pitch, arm) = (self.q[2], self.q[2] + self.q[3]);
        let mast = swing(self.pins.tower, pitch);
        let reach = swing([self.pins.reach, 0.0], arm);
        let (w, wa) = (self.v[2], self.v[2] + self.v[3]);
        f.at = [self.q[0] + mast[0] + reach[0], self.q[1] + mast[1] + reach[1], self.lane];
        f.vel = [
            self.v[0] - w * mast[1] - wa * reach[1],
            self.v[1] + w * mast[0] + wa * reach[0],
            0.0,
        ];
        f.rot = about_z(arm + self.q[4]);
        f.spin = [0.0, 0.0, wa + self.v[4]];
    }

    /// A graded quarry floor: a few centimetres of swell, m.
    fn ground(x: f64) -> f64 {
        const WAVES: [(f64, f64, f64); 5] =
            [(11.0, 0.010, 0.4), (6.1, 0.006, 2.3), (3.7, 0.004, 4.9), (2.1, 0.002, 1.2), (1.3, 0.001, 3.3)];
        WAVES
            .iter()
            .map(|(l, a, p)| a * fs_math::det::sin(std::f64::consts::TAU * x / l + p))
            .sum()
    }

    /// Place, bounce, pitch, arms and bucket against the frame; speed; turns of the wheels; load on each
    /// axle; pull of the wheels; pressure at the head and rod of the lift and of the tilt cylinders; power
    /// that the pump takes.
    pub fn state(&self) -> Vec<f64> {
        let [x, y, pitch, arms, tip] = self.q;
        let mut out = vec![x, y, pitch, arms, arms + tip, self.v[0], self.wheels];
        out.extend(self.axles);
        out.push(self.pull);
        out.extend(self.rams.iter().flat_map(|r| r.oil));
        out.push(self.used);
        out
    }
}
