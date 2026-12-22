//! A truck on the road, in the plane, alone or with a trailer on its fifth wheel. frankensim's
//! articulated dynamics moves the bodies. Each axle rides between its springs and its tyres, and only the
//! tyres push on the road: an engine turns some of the wheels through a gearbox, air presses the brakes of
//! all of them after the time air takes, and every tyre slips a little to grip and a lot once it lets go.
//! Lengths are in metres back from the steer axle, heights above the road.

use crate::machines::{at, lump, turn};
use fs_ga::{Se3, Vec3, Wrench};
use fs_mbd::articulated::{ArticulatedModel, BaseState, JointModel, Link, forward_dynamics};

const G: f64 = 9.81;
/// Height of the fifth wheel, where the trailer's push meets the truck, m.
const COUPLING: f64 = 1.2;
/// Height at which the air pushes on it all, m.
const WIND: f64 = 1.9;
/// Air that a brake chamber takes before the shoes touch, psi, and a full pedal, psi.
const TOUCH: f64 = 11.5;
const FULL: f64 = 100.0;
/// Distance over which a rolling tyre builds up its slip, m, and how far a stopped one can wind up.
const RELAX: f64 = 0.3;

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
    /// Turned by the engine.
    driven: bool,
    /// Rolling inertia of its wheels, kg m².
    inertia: f64,
    /// Radius they roll at, m.
    radius: f64,
    /// Push of its brakes at the road for each psi past the touch of the shoes, N.
    bite: f64,
    /// Time in which its chambers fill and empty, s, each stage of two.
    lag: [f64; 2],
    line: f64,
    air: f64,
    /// Its antilock valve has let the air out.
    freed: bool,
    turned: f64,
    spin: f64,
    slip: f64,
    push: f64,
}
/// Engine, gearbox and the resistances of the road and the air.
struct Works {
    /// Engine speed, rad/s, and full torque there, N m.
    curve: [[f64; 2]; 7],
    /// Torque it gives while the clutch still slips, and the engine speed at which it stops slipping.
    clutch: [f64; 2],
    ratios: [f64; 12],
    last: f64,
    efficiency: f64,
    inertia: f64,
    /// Seconds without drive in a change of gear.
    change: f64,
    grip: f64,
    rolling: f64,
    drag: f64,
}
impl Works {
    fn torque(&self, speed: f64) -> f64 {
        let c = &self.curve;
        if speed <= c[0][0] {
            return c[0][1];
        }
        for w in c.windows(2) {
            if speed <= w[1][0] {
                return w[0][1] + (w[1][1] - w[0][1]) * (speed - w[0][0]) / (w[1][0] - w[0][0]);
            }
        }
        0.0
    }
}
/// The person driving: a foot on one pedal or the other.
#[derive(Default)]
struct Driver {
    throttle: f64,
    brake: f64,
    stopping: bool,
    parked: bool,
    wait: f64,
}
pub struct Rig {
    model: ArticulatedModel,
    /// Distance, bounce, pitch, and pitch of the trailer against the truck.
    q: Vec<f64>,
    v: Vec<f64>,
    pub axles: Vec<Axle>,
    /// Zero for a truck without a trailer.
    fifth: f64,
    works: Works,
    driver: Driver,
    /// Gear from 0, and the seconds left of a change into it.
    gear: usize,
    changing: f64,
    engine: f64,
    pull: f64,
}

/// How hard a tyre holds for its slip, as a share of what it can: Pacejka's curve.
fn hold(slip: f64) -> f64 {
    const B: f64 = 8.0;
    const C: f64 = 1.55;
    const E: f64 = 0.2;
    let x = B * slip;
    fs_math::det::sin(C * fs_math::det::atan(x - E * (x - fs_math::det::atan(x))))
}

impl Rig {
    /// Ten numbers for each axle: place, spring, mass, stiffness of its tyres, rolling inertia, rolling
    /// radius, brake push for each psi, time to fill, time to empty, and 1 if the engine turns it. Then the
    /// place of the fifth wheel, the bodies, and the engine's list: seven speeds and torques, clutch torque
    /// and speed, twelve ratios, axle ratio, efficiency, inertia, change time, grip, rolling resistance and
    /// drag area times half the density of air.
    pub fn new(axles: &[f64], fifth: f64, front: Sprung, rear: Option<Sprung>, engine: &[f64]) -> Self {
        let axles: Vec<Axle> = axles
            .chunks_exact(10)
            .map(|a| Axle {
                at: a[0],
                trailing: rear.is_some() && a[0] > fifth + 1.0,
                spring: a[1],
                lift: 4.6e4,
                mass: a[2],
                tyre: a[3],
                hop: 0.0,
                rise: 0.0,
                load: 0.0,
                driven: a[9] > 0.0,
                inertia: a[4],
                radius: a[5],
                bite: a[6],
                lag: [a[7], a[8]],
                line: 0.0,
                air: 0.0,
                freed: false,
                turned: 0.0,
                spin: 0.0,
                slip: 0.0,
                push: 0.0,
            })
            .collect();
        let e = |i: usize| engine[i];
        let works = Works {
            curve: std::array::from_fn(|i| [e(2 * i), e(2 * i + 1)]),
            clutch: [e(14), e(15)],
            ratios: std::array::from_fn(|i| e(16 + i)),
            last: e(28),
            efficiency: e(29),
            inertia: e(30),
            change: e(31),
            grip: e(32),
            rolling: e(33),
            drag: e(34),
        };
        let n = if rear.is_some() { 4 } else { 3 };
        let mut rig = Self {
            model: Self::bodies(&axles, fifth, front, rear),
            q: vec![0.0; n],
            v: vec![0.0; n],
            axles,
            fifth,
            works,
            driver: Driver { brake: 0.6, parked: true, ..Driver::default() },
            gear: 0,
            changing: 0.0,
            engine: 0.0,
            pull: 0.0,
        };
        // Let it settle on its springs before anyone looks.
        for _ in 0..12000 {
            rig.step(0.0005, 4.0, 3.0);
        }
        rig.q[0] = 0.0;
        rig
    }
    fn bodies(axles: &[Axle], fifth: f64, front: Sprung, rear: Option<Sprung>) -> ArticulatedModel {
        let body = |b: Sprung, up: f64| lump(b.mass, b.back, b.high - up, b.gyration);
        let slide = |x: f64, y: f64| JointModel::prismatic(Vec3::new(x, y, 0.0), None).expect("axis");
        // The axles go along with the truck, and rise and fall on their own.
        let below: f64 = axles.iter().map(|a| a.mass).sum();
        let mut links = vec![
            Link::new("along", None, at(0.0, 0.0), slide(-1.0, 0.0), lump(below, 0.0, 0.5, 0.1)),
            Link::new("bounce", Some(0), at(0.0, 0.0), slide(0.0, 1.0), lump(1.0, 0.0, 0.0, 0.1)),
            Link::new("truck", Some(1), at(0.0, 0.0), turn(), body(front, 0.0)),
        ];
        if let Some(rear) = rear {
            links.push(Link::new("trailer", Some(2), at(fifth, COUPLING), turn(), body(rear, COUPLING)));
        }
        ArticulatedModel::new(links).expect("rig")
    }
    /// Changes what the truck carries, without moving it.
    pub fn carry(&mut self, front: Sprung, rear: Option<Sprung>) {
        self.model = Self::bodies(&self.axles, self.fifth, front, rear);
    }
    /// Puts it on the road at a speed, wheels turning.
    pub fn roll(&mut self, speed: f64) {
        self.v[0] = speed;
        for a in &mut self.axles {
            (a.spin, a.slip, a.air, a.line) = (speed / a.radius, 0.0, 0.0, 0.0);
        }
        self.driver = Driver::default();
        self.gear = self.gear_for(speed, 1.15);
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

    /// Whole mass, kg, from what the tyres carry.
    fn mass(&self) -> f64 {
        self.axles.iter().map(|a| a.load).sum::<f64>() / G
    }
    fn geared(&self, gear: usize) -> f64 {
        self.works.ratios[gear] * self.works.last
    }
    /// The highest gear that keeps the engine above `pace` times its slowest full pull.
    fn gear_for(&self, speed: f64, pace: f64) -> usize {
        let wheel = speed / self.axles.last().map_or(0.5, |a| a.radius);
        (0..12).rev().find(|&g| wheel * self.geared(g) > pace * self.works.curve[1][0]).unwrap_or(self.first())
    }
    /// The gear it starts in: the highest that the slipping clutch can start it in with a fifth of g.
    fn first(&self) -> usize {
        let need = 0.2 * self.mass() * G * 0.51 / (self.works.clutch[0] * self.works.efficiency);
        (0..4).rev().find(|&g| self.geared(g) >= need).unwrap_or(0)
    }

    /// Looks up, and moves a foot: to go at `cruise`, or to stop after `left` more metres, braking at
    /// about `ease` m/s².
    fn drive(&mut self, dt: f64, cruise: f64, left: f64, ease: f64) {
        let v = self.v[0];
        let mass = self.mass();
        let w = &self.works;
        let resist = w.rolling * mass * G + w.drag * v * v;
        let bite: f64 = self.axles.iter().map(|a| a.bite).sum();
        let mut want = (0.8 * (cruise - v)).clamp(-1.5, 1.5);
        // What it takes to stop there, once the air has had its time to act.
        let d = &mut self.driver;
        let late = if d.stopping { 0.12 } else { 0.45 };
        let need = if left.is_finite() { v * v / (2.0 * (left - late * v).max(0.03)) } else { 0.0 };
        if v < 0.05 && (cruise <= 0.0 || left < 0.25) {
            d.parked = true;
        } else if cruise > 0.0 && left > 0.6 {
            d.parked = false;
        }
        if need > ease {
            d.stopping = true;
        } else if need < 0.25 * ease {
            d.stopping = false;
        }
        if left < 0.15 {
            want = -0.6;
        } else if d.stopping {
            // Eased off at the last, so that it does not rock back; and what the brakes give now counts,
            // since air leaves a trailer slowly.
            let has = -self.axles.iter().map(|a| a.push).sum::<f64>() / mass;
            let aim = need.min(if v < 0.6 { 0.6 + v } else { 7.0 });
            want = -(aim + 0.7 * (aim - has)).max(0.0);
        } else if left < 6.0 {
            want = (0.8 * ((0.35 * left).min(cruise).max(0.25) - v)).clamp(-1.5, 0.6);
        }
        let (mut go, mut stop) = (0.0, 0.0);
        if d.parked {
            stop = 0.55;
        } else {
            let force = mass * want + resist;
            if force > 0.0 && !d.stopping {
                let reduction = w.ratios[self.gear] * w.last;
                let full = w.torque(self.engine.max(w.curve[1][0])) * reduction * w.efficiency / self.axles[0].radius;
                go = (force / full).min(1.0);
            } else if want < -0.12 && force < 0.0 {
                stop = ((TOUCH - force / bite) / FULL).min(1.0);
            }
        }
        // A foot takes about a third of a second to go all the way.
        let most = dt / 0.3;
        d.throttle += (go - d.throttle).clamp(-3.0 * most, most);
        d.brake += (stop - d.brake).clamp(-2.0 * most, 2.0 * most);
        self.shift(dt);
    }
    /// An automated gearbox: it waits, then skips as many gears as leave the engine pulling.
    fn shift(&mut self, dt: f64) {
        self.changing = (self.changing - dt).max(0.0);
        self.driver.wait = (self.driver.wait - dt).max(0.0);
        let v = self.v[0];
        if v < 0.4 {
            self.gear = self.first();
            return;
        }
        if self.changing > 0.0 || self.driver.wait > 0.0 {
            return;
        }
        let low = self.works.curve[1][0];
        let high = low * (1.3 + 0.36 * self.driver.throttle);
        let next = if self.engine > high && self.gear < 11 {
            self.gear_for(v, 1.12).max(self.gear + 1).min(self.gear + 3)
        } else if self.engine < 0.95 * low && self.gear > self.first() {
            self.gear_for(v, 1.3).min(self.gear - 1)
        } else {
            return;
        };
        (self.gear, self.changing, self.driver.wait) = (next, self.works.change, 0.9);
    }

    /// Seconds of driving. `left` is how far it still has to the place where it stops, or infinite.
    pub fn run(&mut self, seconds: f64, cruise: f64, left: f64, ease: f64) {
        const DT: f64 = 0.0005;
        let end = self.q[0] + left;
        for i in 0..(seconds / DT).round().max(1.0) as usize {
            if i % 20 == 0 {
                self.drive(20.0 * DT, cruise, end - self.q[0], ease);
            }
            self.step(DT, 1.0, 0.5);
        }
    }
    /// Seconds with a foot flat on the brake.
    pub fn slam(&mut self, seconds: f64) {
        const DT: f64 = 0.0005;
        (self.driver.throttle, self.driver.brake) = (0.0, 1.0);
        for _ in 0..(seconds / DT).round().max(1.0) as usize {
            self.step(DT, 1.0, 0.5);
        }
    }

    /// Torque on each driven wheel set, N m, and the engine's inertia as each of them feels it.
    fn driveline(&mut self) -> [f64; 2] {
        let (sum, n) = self.axles.iter().filter(|a| a.driven).fold((0.0, 0.0), |(s, n), a| (s + a.spin, n + 1.0));
        let reduction = self.geared(self.gear);
        let w = &self.works;
        let met = sum / f64::max(n, 1.0) * reduction;
        let throttle = self.driver.throttle;
        if self.changing > 0.0 {
            // The engine finds the next gear's speed on its own.
            self.engine += (met.max(w.clutch[1]) - self.engine) * 0.004;
            self.pull = 0.0;
            return [0.0; 2];
        }
        if met < w.clutch[1] {
            self.engine = w.clutch[1].max(met);
            self.pull = throttle.min(1.0) * w.clutch[0].min(w.torque(self.engine));
            return [self.pull * reduction * w.efficiency / n, 0.0];
        }
        self.engine = met;
        // With no fuel it holds back.
        self.pull = throttle * w.torque(met) - (1.0 - throttle) * 0.09 * w.curve[1][1];
        let through = if self.pull > 0.0 { w.efficiency } else { 1.0 };
        [self.pull * reduction * through / n, w.inertia * reduction * reduction / n]
    }

    /// `valve` is the share of its error in height that an air spring makes up each second.
    fn step(&mut self, dt: f64, damping: f64, valve: f64) {
        let fifth = self.fifth;
        let height = |a: &Axle, q: &[f64]| {
            let more = if a.trailing { (a.at - fifth) * q[3] } else { 0.0 };
            q[1] + a.at * q[2] + more
        };
        let [torque, reflected] = self.driveline();
        let (along, gone) = (self.v[0], self.q[0]);
        let pedal = self.driver.brake * FULL;
        let mut force = vec![0.0; self.q.len()];
        // How far each spring is squashed. The air springs of a tandem share their air, so they share this.
        let own: Vec<f64> = self.axles.iter().map(|a| a.hop - height(a, &self.q)).collect();
        let places: Vec<(f64, bool)> = self.axles.iter().map(|a| (a.at, a.trailing)).collect();
        let shared = |i: usize| {
            let near = |k: &usize| *k > 0 && places[*k].1 == places[i].1 && (places[*k].0 - places[i].0).abs() < 2.0;
            let (sum, n) = (0..own.len()).filter(near).fold((0.0, 0.0), |(s, n), k| (s + own[k], n + 1.0));
            if i == 0 { own[0] } else { sum / n }
        };
        for (i, a) in self.axles.iter_mut().enumerate() {
            // Air: down the line, then into the chamber. An antilock valve beside the chamber lets some of
            // it out while the wheel slips too far, and holds what is left until the wheel has caught up.
            let filling = |want: f64, has: f64| if want > has { a.lag[0] } else { a.lag[1] };
            a.line += dt * (pedal - a.line) / filling(pedal, a.line);
            if along > 1.5 && a.slip < -0.2 {
                a.freed = true;
            } else if a.slip > -0.13 || along < 1.5 {
                a.freed = false;
            }
            a.air += if !a.freed {
                dt * (a.line - a.air) / filling(a.line, a.air)
            } else if a.slip < -0.2 {
                -dt * a.air / 0.12
            } else {
                0.0
            };

            // The tyre: slip builds up as it rolls, and the road pushes back for it.
            let over = a.spin * a.radius - along;
            a.slip = (a.slip + dt * (over - along.abs() * a.slip) / RELAX).clamp(-1.0, 1.0);
            let rub = 2.6e4 * over / (1.0 + 4.0 * along * along);
            let most = self.works.grip * a.load;
            a.push = (most * hold(a.slip) + rub).clamp(-most, most);

            // The wheels: engine against road, then the shoes, which can stop them but not turn them back.
            let j = a.inertia + if a.driven { reflected } else { 0.0 };
            let net = if a.driven { torque } else { 0.0 } - a.push * a.radius;
            let free = a.spin + dt * net / j;
            let shoes = a.bite * (a.air - TOUCH).max(0.0) + self.works.rolling * a.load;
            let slow = dt * shoes * a.radius / j;
            a.spin = free.signum() * (free.abs() - slow).max(0.0);
            a.turned += dt * a.spin;
            force[0] += a.push;
            if a.trailing {
                force[3] -= COUPLING * a.push;
            }

            let rate = height(a, &self.v);
            // Bump stops and dampers beside each spring.
            let squash = shared(i);
            let stop = if own[i] > 0.09 { 2.0e6 * (own[i] - 0.09) } else { 0.0 };
            if i > 0 {
                a.lift = (a.lift + dt * valve * a.spring * squash).max(0.0);
            }
            let up = (a.lift + a.spring * squash + 2.6e4 * damping * (a.rise - rate) + stop).max(0.0);
            let ground = Self::road(gone - a.at);
            a.load = (a.tyre * (ground - a.hop) - 6.0e3 * a.rise).max(0.0);
            a.rise += dt * ((a.load - up) / a.mass - G);
            a.hop += dt * a.rise;
            // The spring's lift, as a torque about each joint above it.
            force[1] += up;
            force[2] += up * a.at;
            if a.trailing {
                force[3] += up * (a.at - fifth);
            }
        }
        // The air holds back whatever stands highest: the trailer, if there is one.
        let wind = self.works.drag * along * along.abs();
        force[0] -= wind;
        force[2] -= WIND * wind;
        if let Some(f) = force.get_mut(3) {
            *f -= (WIND - COUPLING) * wind;
        }
        let none = Wrench::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        let still = vec![none; self.q.len()];
        let out = forward_dynamics(
            &self.model,
            BaseState::stationary(Se3::identity()),
            &self.q,
            &self.v,
            &force,
            Vec3::new(0.0, -G, 0.0),
            &still,
        )
        .expect("the rig moves");
        for (i, a) in out.generalized_acceleration.iter().enumerate() {
            self.v[i] += dt * a;
            self.q[i] += dt * self.v[i];
        }
    }
    /// Distance gone, bounce, pitch, pitch of the trailer against the truck, then for each axle its
    /// rise and the load on its tyres in N; then speed, gear from 1, engine speed in rad/s and torque,
    /// throttle, brake pedal; then for each axle how far its wheels have turned, the air in its chambers
    /// in psi, its push along the road in N and its slip.
    pub fn state(&self) -> Vec<f64> {
        let mut out = vec![self.q[0], self.q[1], self.q[2], self.q.get(3).copied().unwrap_or(0.0)];
        out.extend(self.axles.iter().flat_map(|a| [a.hop, a.load]));
        out.extend([self.v[0], self.gear as f64 + 1.0, self.engine, self.pull, self.driver.throttle, self.driver.brake]);
        out.extend(self.axles.iter().flat_map(|a| [a.turned, a.air, a.push, a.slip]));
        out
    }
}
