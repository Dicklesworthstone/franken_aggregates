//! Broken stone among machine surfaces: a discrete-element model. Each stone is a rigid body stepped
//! by frankensim's integrator, with the mass and inertia of the polyhedron the page draws. It lies on
//! plates and belts with its own corners, and against woven wire its own faces are used, so that it
//! falls through only where it fits. Other stones, pulleys and the edges of plates meet spheres set
//! just inside its corners.

use crate::vector::*;
use fs_contact::primitives::collide;
use fs_mbd::{
    Gravity, MassProperties, Pose, RigidBodyIntegrator, RigidBodyState, UnitQuaternion, Vec3,
    Wrench,
};
use fs_query::gjk_epa::{ccd_query, CcdConfig, CcdWarmStart, ConvexGeom, GjkEpaScratch, PosedConvex};
use fs_query::hull::ConvexHull;
use fs_query::multiccd::{multi_contact_patch, PatchWitness};
use fs_query::primitives::{ColliderPose, ColliderShape, ContactPoint, ContactQuery, PosedPrimitive};

/// Granite and similar crushed stone, kg/m³.
const DENSITY: f64 = 2680.0;
/// Point-load strength index of sound granite, Pa. Broch and Franklin give 5 to 15 MPa.
const IS50: f64 = 8.0e6;
/// Damping of a contact against critical: a stone dropped on steel bounces to about a tenth.
const DAMP: f64 = 0.42;
const STONE_ON_STONE: f64 = 0.62;
/// Edges and corners of a stone are rounded by this part of its size, as they are on broken rock. Stones
/// that touch then overlap only in this rim, where the distance between what is under it says how deep.
const ROUND: f64 = 0.04;
/// Two stones are looked at again once they have moved this part of the smaller one's size past each
/// other, or have come this much nearer than they were known to be.
const STALE: f64 = 0.02;
const AHEAD: f64 = 0.05;
/// How far off a neighbour is still measured, against the smaller one's size: until the two have moved
/// that far, they need not be asked again.
const FAR: f64 = 0.35;
/// What one stone against another counts for, in corners on a plate.
const PAIR: f64 = 2.0;
/// Stones nearer than twice this may meet before the pairs are next gathered, m.
const SKIN: f64 = 0.03;
/// Speed at which stones put down overlapping are let apart, m/s.
const APART: f64 = 0.25;
/// Fastest that a squeezed contact can drive two surfaces apart, m/s. Broken rock hardly springs, so
/// a stone leaves a contact no faster than this, or than the faster of the two that met.
const REBOUND: f64 = 1.2;
/// A stone at rest on a belt wakes when a neighbour moves against it this fast, m/s.
const STIR: f64 = 0.1;

/// Force that splits a stone of equivalent diameter `d` metres between two points (ISRM 1985).
pub fn strength(d: f64) -> f64 {
    IS50 * d * d * fs_math::det::pow(d / 0.05, -0.45)
}

/// Force of a contact along its normal, `deep` metres past its rest and parting at `along`. Rock gives
/// way under rock: all its neighbours together load a stone no further than it `yields`.
fn press(deep: f64, along: f64, m: f64, stiff: f64, yields: f64) -> f64 {
    let damp = 2.0 * DAMP * (stiff * m).sqrt();
    let mut spring = stiff * deep;
    if spring > 2e3 {
        spring = spring.min(yields);
    }
    if along > 0.0 {
        spring = spring.min(damp * REBOUND);
    }
    (spring - damp * along).max(0.0)
}
/// Drag of a contact that can hold `most`. Its spring is kept in `slip` from step to step, turned into the
/// present contact plane.
fn grab(slip: &mut V, n: V, rate: V, m: f64, stiff: f64, most: f64, dt: f64) -> V {
    let damp = 1.2 * DAMP * (stiff * m).sqrt();
    let slide = sub(rate, scale(n, dot(rate, n)));
    *slip = add(sub(*slip, scale(n, dot(*slip, n))), scale(slide, dt));
    let side = 0.7 * stiff;
    let drag = sub(scale(*slip, -side), scale(slide, damp));
    let size = len(drag);
    if size <= most {
        return drag;
    }
    let drag = scale(drag, most / size);
    *slip = scale(add(drag, scale(slide, damp)), -1.0 / side);
    drag
}

struct Piece {
    shape: usize,
    at: V,
    turn: [f64; 4],
    scale: f64,
}
/// A stone of unit volume about its centre of mass, in its principal axes.
pub struct Shape {
    inertia: V,
    corners: Vec<V>,
    balls: Vec<(V, f64)>,
    /// Corners of what is left under the rounded rim.
    core: Vec<V>,
    /// Outward normal of each face and its distance from the centre.
    planes: Vec<(V, f64)>,
    reach: f64,
    pieces: Vec<Piece>,
}

pub struct Body {
    pub id: u32,
    pub shape: usize,
    /// Edge of the cube with the same volume, m.
    pub size: f64,
    pub mass: f64,
    reach: f64,
    /// What is under the rounded rim, and how thick the rim is.
    core: Box<ConvexHull>,
    rim: f64,
    state: RigidBodyState,
    props: MassProperties,
    pub at: V,
    pub vel: V,
    spin: V,
    /// Speed that turning gives its farthest corner, m/s.
    whirl: f64,
    rot: M,
    force: V,
    torque: V,
    /// Sum of the forces pressing on the stone, from plates and from its neighbours, and their
    /// sum as a vector.
    pressed: f64,
    net: V,
    /// What squeezed it from both sides in the last step, N.
    held: f64,
    tough: f64,
    /// All its neighbours together load it no further than this, N.
    yields: f64,
    /// Stiffness of the rock itself between two points, N/m: it splits within a fiftieth of its size.
    firm: f64,
    /// Square of its smallest radius of gyration, m².
    round: f64,
    calm: f64,
    /// Riding at rest on this wall.
    pub asleep: Option<usize>,
    touched: Option<usize>,
    /// Fastest thing that touches it in this step, m/s.
    met: f64,
    /// Velocity of the first thing touching it in this step: the ground its speed is judged from.
    bed: V,
    /// Contacts now, and lately at most.
    touches: f64,
    busy: f64,
    low: f64,
    high: f64,
}

pub enum Form {
    Block(V),
    /// Radius and half length, along the local z axis.
    Rod(f64, f64),
    /// Woven wire: clear width and length of its openings, wire diameter, half length, half width.
    /// It lies in local xz, with the openings' length along x.
    Cloth([f64; 2], f64, f64, f64),
}
pub struct Wall {
    pub frame: usize,
    pub form: Form,
    at: V,
    rot: M,
    /// Speed of the surface in its own axes, as on a belt.
    pub drift: V,
    /// Turning speed about the local z axis, as on a pulley.
    pub spin: f64,
    grip: f64,
    crush: bool,
    // World pose, kept for this step.
    pos: V,
    turn: M,
    posed: Option<PosedPrimitive>,
    low: V,
    high: V,
}
/// A moving part that carries walls, and the load the stones put on it, about its origin.
pub struct Frame {
    pub at: V,
    pub rot: M,
    pub vel: V,
    pub spin: V,
    pub force: V,
    pub torque: V,
}
pub struct Sink {
    low: V,
    high: V,
    pub mass: f64,
    pub count: u32,
}
struct Touch {
    key: u64,
    slip: V,
    /// Depth the two were found at when they were put down already touching; it carries no load.
    ease: f64,
}

/// Two stones near each other: where frankensim last found them closest, and what their contact remembers.
#[derive(Clone, Copy)]
struct Pair {
    /// How far one has been twisted on the other against their grip, rad.
    twist: f64,
    /// Where the two are in the list of stones, the one with the lower number first.
    who: [usize; 2],
    key: u64,
    /// Points on the first and on the second under their rims, each in its own stone's axes.
    points: [(V, V); 4],
    count: usize,
    /// From the first to the second, in the first one's axes.
    normal: V,
    /// How far they may still move before that has to be asked again, m.
    good: f64,
    warm: CcdWarmStart,
    slip: V,
    ease: f64,
    touching: bool,
}
pub struct World {
    pub dt: f64,
    go: RigidBodyIntegrator,
    pub shapes: Vec<Shape>,
    pub bodies: Vec<Body>,
    pub walls: Vec<Wall>,
    pub frames: Vec<Frame>,
    pub sinks: Vec<Sink>,
    /// Keeps every stone awake, as where a pile is dug from under.
    pub restless: bool,
    /// Whether there are jaws here. A contact is held by a softer spring than rock so that the step
    /// can follow it; between jaws, what counts is the force that the same squeeze would take in rock.
    crushes: bool,
    before: Vec<Touch>,
    now: Vec<Touch>,
    pairs: Vec<Pair>,
    /// How far any stone may still move before the pairs have to be gathered again, m.
    room: f64,
    desk: GjkEpaScratch,
    next: u32,
    seed: u64,
    /// Where stones broke since last asked: x, y, z, size, shape.
    pub breaks: Vec<f32>,
    /// What crushing takes, J/kg, for a stone of a given size, m, and the power of its size that this
    /// falls with. Nothing until the page sets it.
    pub toil: [f64; 3],
    /// Work that breaking stones has taken since the crusher last paid for it, J. The squeeze up to
    /// the first crack has already pushed back on the jaw, so only the rest is counted.
    pub spent: f64,
    pub time: f64,
}

fn v3(a: V) -> Vec3 {
    Vec3::new(a[0], a[1], a[2])
}
fn arr(a: Vec3) -> V {
    [a.x, a.y, a.z]
}

impl World {
    pub fn new(dt: f64) -> Self {
        let gravity = Gravity::new(Vec3::new(0.0, -9.81, 0.0)).expect("finite gravity");
        Self {
            dt,
            go: RigidBodyIntegrator::new(gravity),
            shapes: vec![],
            bodies: vec![],
            walls: vec![],
            frames: vec![Frame::still()],
            sinks: vec![],
            restless: false,
            crushes: false,
            before: vec![],
            now: vec![],
            pairs: vec![],
            room: 0.0,
            desk: GjkEpaScratch::default(),
            next: 0,
            seed: 0x9e37_79b9_7f4a_7c15,
            breaks: vec![],
            toil: [0.0, 1.0, 0.0],
            spent: 0.0,
            time: 0.0,
        }
    }
    /// splitmix64, so that a run repeats.
    pub fn lot(&mut self) -> f64 {
        self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Admits a convex solid of unit volume centred on its mass. `rings` lists each face as a count
    /// and then that many corner numbers. Returns the turn from its principal axes to the axes given.
    pub fn shape(&mut self, corners: &[V], rings: &[u32], most: usize) -> [f64; 4] {
        // Second moments of the solid, summed over the tetrahedra from the centre to each face.
        let mut second = [[0.0; 3]; 3];
        let mut planes: Vec<(V, f64, V)> = vec![];
        let mut i = 0;
        while i < rings.len() {
            let n = rings[i] as usize;
            let ring: Vec<V> = rings[i + 1..=i + n].iter().map(|&k| corners[k as usize]).collect();
            i += n + 1;
            for t in 1..n - 1 {
                let (a, b, c) = (ring[0], ring[t], ring[t + 1]);
                let volume = dot(a, cross(b, c)) / 6.0;
                let sum = add(add(a, b), c);
                for r in 0..3 {
                    for s in 0..3 {
                        second[r][s] +=
                            volume / 20.0 * (a[r] * a[s] + b[r] * b[s] + c[r] * c[s] + sum[r] * sum[s]);
                    }
                }
            }
            let normal = unit(cross(sub(ring[1], ring[0]), sub(ring[2], ring[0])));
            let mid = scale(ring.iter().fold([0.0; 3], |m, p| add(m, *p)), 1.0 / n as f64);
            planes.push((normal, dot(normal, ring[0]), mid));
        }
        let trace = second[0][0] + second[1][1] + second[2][2];
        let mut inertia = [0.0; 9];
        for r in 0..3 {
            for s in 0..3 {
                inertia[3 * r + s] = if r == s { trace - second[r][s] } else { -second[r][s] };
            }
        }
        let props = MassProperties::from_inertia_tensor(1.0, Vec3::ZERO, fs_ga::Mat3 { m: inertia })
            .expect("a solid has a proper inertia");
        let axes = props.principal_axes_to_body();
        let home = |p: V| arr(axes.rotate_world_to_body(v3(p)));

        // Spheres that touch the faces from inside near each corner, and one that fills the middle.
        let inner = planes.iter().fold(f64::MAX, |m, p| m.min(p.1));
        let round = 0.34 * inner;
        let mut spots: Vec<V> = vec![];
        for &corner in corners {
            let mut t: f64 = 0.0;
            for &(n, d, _) in &planes {
                let out = dot(n, corner);
                if out > d - round {
                    t = t.max(1.0 - (d - round) / out);
                }
            }
            let c = scale(corner, 1.0 - t);
            if !spots.iter().any(|s| len(sub(*s, c)) < 0.8 * round) {
                spots.push(c);
            }
        }
        // Keep the ones farthest from each other when there are more than asked for.
        spots.sort_by(|a, b| len(*b).total_cmp(&len(*a)));
        let mut kept: Vec<V> = vec![spots[0]];
        while kept.len() < most.min(spots.len()) {
            let far = |p: &V| kept.iter().fold(f64::MAX, |m, k| m.min(len(sub(*k, *p))));
            let best = spots.iter().max_by(|a, b| far(a).total_cmp(&far(b))).copied();
            kept.push(best.expect("spots remain"));
        }
        let mut balls: Vec<(V, f64)> = kept.into_iter().map(|c| (home(c), round)).collect();
        balls.push(([0.0; 3], inner * 0.98));
        let reach = corners.iter().fold(0.0, |m: f64, p| m.max(len(*p)));
        // Every face moved in by the rim: the corners are where three of them meet inside all the rest.
        let mut core: Vec<V> = vec![];
        for (i, a) in planes.iter().enumerate() {
            for (j, b) in planes.iter().enumerate().skip(i + 1) {
                for c in planes.iter().skip(j + 1) {
                    let edge = cross(b.0, c.0);
                    let whole = dot(a.0, edge);
                    if whole.abs() < 1e-6 {
                        continue;
                    }
                    let sum = add(
                        add(scale(edge, a.1 - ROUND), scale(cross(c.0, a.0), b.1 - ROUND)),
                        scale(cross(a.0, b.0), c.1 - ROUND),
                    );
                    let p = scale(sum, 1.0 / whole);
                    let inside = planes.iter().all(|q| dot(q.0, p) < q.1 - ROUND + 1e-7);
                    if inside && !core.iter().any(|q| len(sub(*q, p)) < 1e-3) {
                        core.push(p);
                    }
                }
            }
        }
        self.shapes.push(Shape {
            inertia: arr(props.principal_inertia_body()),
            corners: corners.iter().map(|&c| home(c)).collect(),
            balls,
            core: core.into_iter().map(home).collect(),
            planes: planes.iter().map(|&(n, d, _)| (home(n), d)).collect(),
            reach,
            pieces: vec![],
        });
        axes.components()
    }
    /// Says that `parent` breaks into `child` among others, at a place and turn in the parent.
    pub fn piece(&mut self, parent: usize, child: usize, at: V, turn: [f64; 4], size: f64) {
        self.shapes[parent].pieces.push(Piece { shape: child, at, turn, scale: size });
    }

    pub fn drop(&mut self, shape: usize, size: f64, at: V, turn: [f64; 4], vel: V, spin: V) -> u32 {
        let s = &self.shapes[shape];
        let mass = DENSITY * size * size * size;
        let k = mass * size * size;
        let props = MassProperties::new(mass, Vec3::ZERO, v3(scale(s.inertia, k))).expect("inertia");
        let q = UnitQuaternion::new(turn[0], turn[1], turn[2], turn[3]).expect("turn");
        let own = arr(q.rotate_world_to_body(v3(spin)));
        let turning = [
            own[0] * s.inertia[0] * k,
            own[1] * s.inertia[1] * k,
            own[2] * s.inertia[2] * k,
        ];
        let state = RigidBodyState::new(
            Pose::new(v3(at), q).expect("pose"),
            v3(scale(vel, mass)),
            v3(turning),
        )
        .expect("state");
        let reach = s.reach * size;
        let round = s.inertia[0].min(s.inertia[1]).min(s.inertia[2]) * size * size;
        let id = self.next;
        self.next += 1;
        let tough = 0.75 + 0.6 * self.lot();
        let s = &self.shapes[shape];
        let core: Vec<V> = s.core.iter().map(|&c| scale(c, size)).collect();
        self.room = 0.0;
        self.bodies.push(Body {
            core: Box::new(ConvexHull::from_points(&core).expect("a solid under the rim")),
            rim: ROUND * size,
            id,
            shape,
            size,
            mass,
            reach,
            state,
            props,
            at,
            vel,
            spin,
            whirl: len(spin) * reach,
            rot: matrix(q.components()),
            force: [0.0; 3],
            torque: [0.0; 3],
            pressed: 0.0,
            net: [0.0; 3],
            held: 0.0,
            tough,
            yields: 1.5 * strength(size * 1.24),
            firm: 50.0 * strength(size * 1.24) / size,
            round,
            calm: 0.0,
            asleep: None,
            touched: None,
            met: 0.0,
            bed: [0.0; 3],
            touches: 0.0,
            busy: 0.0,
            low: at[0] - reach,
            high: at[0] + reach,
        });
        id
    }
    /// Adds momentum to a stone, as the gas of a shot does.
    pub fn kick(&mut self, id: u32, vel: V, spin: V) {
        if let Some(b) = self.bodies.iter_mut().find(|b| b.id == id) {
            let q = b.state.pose().orientation();
            let own = arr(q.rotate_world_to_body(v3(spin)));
            let i = arr(b.props.principal_inertia_body());
            let more = [own[0] * i[0], own[1] * i[1], own[2] * i[2]];
            b.state = RigidBodyState::new(
                b.state.pose(),
                v3(add(arr(b.state.linear_momentum_world()), scale(vel, b.mass))),
                v3(add(arr(b.state.angular_momentum_body()), more)),
            )
            .expect("state");
            b.asleep = None;
            b.calm = 0.0;
        }
    }

    pub fn wall(&mut self, frame: usize, form: Form, at: V, turn: [f64; 4], drift: V, spin: f64, grip: f64, crush: bool) -> usize {
        self.crushes |= crush;
        self.walls.push(Wall {
            frame,
            form,
            at,
            rot: matrix(turn),
            drift,
            spin,
            grip,
            crush,
            pos: at,
            turn: matrix(turn),
            posed: None,
            low: [0.0; 3],
            high: [0.0; 3],
        });
        let last = self.walls.len() - 1;
        self.place(last);
        last
    }
    /// Carries a wall along with its frame.
    fn place(&mut self, i: usize) {
        let w = &mut self.walls[i];
        let f = &self.frames[w.frame];
        w.pos = add(f.at, apply(&f.rot, w.at));
        w.turn = times(&f.rot, &w.rot);
        let half = match w.form {
            Form::Block(h) => h,
            Form::Rod(r, l) => [r, r, l + r],
            Form::Cloth(_, d, a, b) => [a, d, b],
        };
        for k in 0..3 {
            let e = (0..3).map(|j| w.turn[k][j].abs() * half[j]).sum::<f64>();
            w.low[k] = w.pos[k] - e;
            w.high[k] = w.pos[k] + e;
        }
        let shape = match w.form {
            Form::Block(h) => Some(ColliderShape::Box { half_extents: h }),
            Form::Rod(r, l) => Some(ColliderShape::Capsule { radius: r, half_length: l }),
            Form::Cloth(..) => None,
        };
        w.posed = shape.map(|s| {
            PosedPrimitive::new(s, ColliderPose { position: w.pos, rotation: w.turn }).expect("a rigid pose")
        });
    }
    pub fn sink(&mut self, low: V, high: V) {
        self.sinks.push(Sink { low, high, mass: 0.0, count: 0 });
    }

    pub fn step(&mut self) {
        self.time += self.dt;
        for i in 0..self.walls.len() {
            if self.walls[i].frame > 0 {
                self.place(i);
            }
        }
        for f in &mut self.frames {
            f.force = [0.0; 3];
            f.torque = [0.0; 3];
        }
        self.room -= self.bodies.iter().fold(0.0, |m: f64, b| m.max(dot(b.vel, b.vel))).sqrt() * self.dt;
        if self.room <= 0.0 {
            self.gather();
        }
        std::mem::swap(&mut self.before, &mut self.now);
        self.now.clear();
        self.pairs();
        self.surfaces();
        self.now.sort_unstable_by_key(|t| t.key);
        self.advance();
        self.settle();
    }

    fn remembered(&self, key: u64) -> Option<(V, f64)> {
        let i = self.before.binary_search_by_key(&key, |t| t.key).ok()?;
        Some((self.before[i].slip, self.before[i].ease))
    }

    /// Normal and tangential force at a contact. `n` points into the stone that gets the force;
    /// `rate` is how fast that stone's surface moves against the other's. Between two stones, `yields`
    /// is the size of the smaller and this contact's part of its load.
    fn push(&mut self, key: u64, n: V, deep: f64, rate: V, m: f64, stiff: f64, grip: f64, yields: Option<(f64, f64)>) -> (V, f64) {
        let along = dot(rate, n);
        let damp = 2.0 * DAMP * (stiff * m).sqrt();
        // A contact that starts deeper than the two could have moved in a step was put there, by a
        // break or a hand-over. That depth is let out slowly and never turns into speed.
        let (mut slip, ease) = match self.remembered(key) {
            Some((slip, ease)) => (slip, (ease - APART * self.dt).max(0.0).min(deep)),
            None => ([0.0; 3], (deep + along.min(0.0) * self.dt).max(0.0)),
        };
        let mut spring = stiff * (deep - ease);
        // Rock gives way under rock: all its neighbours together load a stone no further than this,
        // whether or not it can split again. Steel does not, so a crumb never goes into a jaw.
        if let Some((size, part)) = yields {
            if spring > 2e3 {
                spring = spring.min(1.5 * strength(size * 1.24) * part);
            }
        }
        if along > 0.0 {
            spring = spring.min(damp * REBOUND);
        }
        let normal = (spring - damp * along).max(0.0);
        // The tangential spring is kept from step to step, turned into the present contact plane.
        let slide = sub(rate, scale(n, along));
        slip = add(sub(slip, scale(n, dot(slip, n))), scale(slide, self.dt));
        let side = 0.7 * stiff;
        let mut drag = sub(scale(slip, -side), scale(slide, 0.6 * damp));
        let most = grip * normal;
        let size = len(drag);
        if size > most {
            drag = if size > 0.0 { scale(drag, most / size) } else { [0.0; 3] };
            slip = scale(add(drag, scale(slide, 0.6 * damp)), -1.0 / side);
        }
        self.now.push(Touch { key, slip, ease });
        (add(scale(n, normal), drag), normal)
    }

    /// Lists the stones along x, and the pairs of them that are near each other.
    fn gather(&mut self) {
        // Nearly sorted from one time to the next, so an insertion sort is cheap.
        for i in 1..self.bodies.len() {
            let mut j = i;
            while j > 0 && self.bodies[j - 1].low > self.bodies[j].low {
                self.bodies.swap(j - 1, j);
                j -= 1;
            }
        }
        let mut known = std::mem::take(&mut self.pairs);
        known.retain(|p| p.touching);
        known.sort_unstable_by_key(|p| p.key);
        let spans: Vec<(f64, f64, V, f64, u32)> =
            self.bodies.iter().map(|b| (b.low, b.high, b.at, b.reach, b.id)).collect();
        for (i, &(_, high, from, reach, one)) in spans.iter().enumerate() {
            for (j, &(low, _, at, far, two)) in spans.iter().enumerate().skip(i + 1) {
                if low > high + 2.0 * SKIN {
                    break;
                }
                let gap = sub(at, from);
                let near = reach + far + 2.0 * SKIN;
                if dot(gap, gap) > near * near {
                    continue;
                }
                let who = if one < two { [i, j] } else { [j, i] };
                let key = u64::from(one.min(two)) << 32 | u64::from(one.max(two));
                self.pairs.push(match known.binary_search_by_key(&key, |p| p.key) {
                    Ok(k) => Pair { who, ..known[k] },
                    Err(_) => Pair {
                        who,
                        key,
                        points: [([0.0; 3], [0.0; 3]); 4],
                        count: 0,
                        normal: [0.0; 3],
                        good: 0.0,
                        warm: CcdWarmStart::default(),
                        slip: [0.0; 3],
                        twist: 0.0,
                        ease: 0.0,
                        touching: false,
                    },
                });
            }
        }
        self.room = SKIN;
    }

    /// Stones against stones. frankensim finds where two of them are closest, exactly and for the solids
    /// they are; that is carried along with both until they have moved enough for it to be asked again.
    fn pairs(&mut self) {
        // All of a stone's contacts together stay well inside what the step can follow.
        let hold = 0.45 / self.dt;
        let (dt, crushes) = (self.dt, self.crushes);
        let mut pairs = std::mem::take(&mut self.pairs);
        for pair in &mut pairs {
            let [i, j] = pair.who;
            let (a, b) = (&self.bodies[i], &self.bodies[j]);
            if a.asleep.is_some() && b.asleep.is_some() {
                continue;
            }
            let gap = sub(b.at, a.at);
            if dot(gap, gap) > (a.reach + b.reach) * (a.reach + b.reach) {
                pair.good = 0.0;
                pair.touching = false;
                continue;
            }
            // Only how one moves as seen from the other can change where they are closest: no point of the
            // second gets farther than this in the axes of the first, however fast the two travel or turn together.
            let (drift, turn) = (sub(b.vel, a.vel), sub(b.spin, a.spin));
            let seen = len(sub(drift, cross(a.spin, gap))).min(len(sub(drift, cross(b.spin, gap))));
            pair.good -= (seen + len(turn) * a.reach.max(b.reach)) * dt;
            let rims = a.rim + b.rim;
            if pair.good <= 0.0 {
                let least = a.size.min(b.size);
                let first = PosedConvex::new(ConvexGeom::Hull(&a.core), ColliderPose { position: a.at, rotation: a.rot });
                let second = PosedConvex::new(ConvexGeom::Hull(&b.core), ColliderPose { position: b.at, rotation: b.rot });
                let within = rims + AHEAD * least;
                // A tenth of a micron is far below what the step can feel.
                let how = CcdConfig { tolerance: 1e-7, dist_cutoff: rims + FAR * least, ..CcdConfig::default() };
                let mut spots = [PatchWitness::default(); 4];
                pair.count = 0;
                pair.good = AHEAD * least;
                if let Ok(near) = ccd_query(&first, &second, &how, &mut self.desk, Some(&mut pair.warm)) {
                    if !near.cutoff_exceeded && near.distance < within {
                        // Where faces lie on each other, the corners of what they share. The direction is always that
                        // of the closest points: it turns smoothly as stones rock, and either face's own would not.
                        pair.count = multi_contact_patch(&first, &second, &near, within, 4, &mut self.desk, &mut spots).count;
                        pair.normal = back(&a.rot, near.normal);
                    }
                    pair.good = if near.cutoff_exceeded { FAR * least } else { (near.distance - rims).max(AHEAD * least) };
                }
                if pair.count > 0 {
                    pair.good = STALE * least;
                }
                for (spot, hit) in pair.points.iter_mut().zip(&spots[..pair.count]) {
                    *spot = (back(&a.rot, sub(hit.x1, a.at)), back(&b.rot, sub(hit.x2, b.at)));
                }
            }
            if pair.count == 0 {
                pair.touching = false;
                continue;
            }
            let n = apply(&a.rot, pair.normal);
            let mut deep = [0.0; 4];
            let mut spots = [[0.0; 3]; 4];
            let mut most = 0;
            for k in 0..pair.count {
                let on = add(a.at, apply(&a.rot, pair.points[k].0));
                let of = add(b.at, apply(&b.rot, pair.points[k].1));
                deep[k] = rims - dot(sub(of, on), n);
                spots[k] = scale(add(on, of), 0.5);
                if deep[k] > deep[most] {
                    most = k;
                }
            }
            if deep[most] <= 0.0 {
                pair.touching = false;
                continue;
            }
            let share = a.share().min(b.share());
            let rate = |p: V| sub(add(b.vel, cross(b.spin, sub(p, b.at))), add(a.vel, cross(a.spin, sub(p, a.at))));
            let weigh = |p: V| {
                let (ma, mb) = (a.felt(sub(p, a.at)), b.felt(sub(p, b.at)));
                ma * mb / (ma + mb) * share
            };
            // Stones first found deeper than they could have moved in a step were put there, by a break or
            // a hand-over. That depth is let out slowly and never turns into speed.
            pair.ease = if pair.touching {
                (pair.ease - APART * dt).max(0.0).min(deep[most])
            } else {
                pair.slip = [0.0; 3];
                pair.twist = 0.0;
                (deep[most] + dot(rate(spots[most]), n).min(0.0) * dt).max(0.0)
            };
            pair.touching = true;
            // Two stones press as stiffly on one corner as on a whole face. Were it to go by the corners that
            // touch, a rocking stone would be let down softly and thrown back hard, and never come to rest.
            let part = PAIR / pair.count as f64;
            let yields = a.yields.min(b.yields) * share * part;
            let mut normal = [0.0; 4];
            let mut stiff = [0.0; 4];
            let (mut whole, mut middle) = (0.0, [0.0; 3]);
            for k in 0..pair.count {
                if deep[k] <= 0.0 {
                    continue;
                }
                let m = weigh(spots[k]) * part;
                stiff[k] = m * hold * hold;
                normal[k] = press(deep[k] - pair.ease, dot(rate(spots[k]), n), m, stiff[k], yields);
                whole += normal[k];
                middle = add(middle, scale(spots[k], normal[k]));
            }
            // They grip each other once, in the middle of where they press.
            let middle = if whole > 0.0 { scale(middle, 1.0 / whole) } else { spots[most] };
            let m = weigh(middle) * PAIR;
            let drag = grab(&mut pair.slip, n, rate(middle), m, m * hold * hold, STONE_ON_STONE * whole, dt);
            // Where they press over a breadth, the grip also holds against twisting.
            let (mut arm, mut arm2) = (0.0, 0.0);
            for k in 0..pair.count {
                let out = sub(spots[k], middle);
                let r2 = (dot(out, out) - dot(out, n) * dot(out, n)).max(0.0);
                arm += normal[k] * r2.sqrt();
                arm2 += normal[k] * r2;
            }
            let mut wring = 0.0;
            if arm2 > 0.0 {
                let turn = dot(sub(b.spin, a.spin), n);
                let side = 0.7 * m * hold * hold * arm2 / whole;
                let damp = 1.2 * DAMP * hold * m * arm2 / whole;
                let most = STONE_ON_STONE * arm;
                pair.twist += turn * dt;
                let ask = -side * pair.twist - damp * turn;
                wring = ask.clamp(-most, most);
                if ask != wring {
                    pair.twist = -(wring + damp * turn) / side;
                }
            }
            // How fast the two slide on each other, close on each other or part.
            let stir = len(rate(middle));
            // What rests on a sleeper may fall asleep on the same belt.
            let bed = a.asleep.or(b.asleep);
            for (k, way, other) in [(j, 1.0, i), (i, -1.0, j)] {
                let o = &self.bodies[other];
                let (vel, more, held) = (o.vel, o.whirl, o.held);
                let body = &mut self.bodies[k];
                body.meet(vel, more, crushes);
                body.touched = body.touched.or(bed);
                body.touches += PAIR;
                let mut real = 0.0;
                for p in 0..pair.count {
                    if normal[p] > 0.0 {
                        let f = scale(n, normal[p] * way);
                        body.force = add(body.force, f);
                        body.torque = add(body.torque, cross(sub(spots[p], body.at), f));
                        real += if crushes { body.bears(normal[p], stiff[p], held) } else { normal[p] };
                    }
                }
                let f = scale(drag, way);
                body.force = add(body.force, f);
                body.torque = add(body.torque, add(cross(sub(middle, body.at), f), scale(n, wring * way)));
                body.pressed += real;
                body.net = add(body.net, scale(n, real * way));
                // A sleeping stone wakes when something that presses on it moves. However heavy, what lies
                // still on it does not wake it.
                if body.asleep.is_some() && stir > STIR && whole > 0.5 * 9.81 * body.mass {
                    body.rouse();
                }
            }
        }
        self.pairs = pairs;
    }

    fn surfaces(&mut self) {
        let hold = 0.45 / self.dt;
        // They were put in order of their low ends when the pairs were last gathered, and none has moved
        // farther than the skin since.
        let wide = self.bodies.iter().fold(0.0, |m: f64, b| m.max(b.reach)) * 2.0 + 2.0 * SKIN;
        for w in 0..self.walls.len() {
            let (low, high) = (self.walls[w].low, self.walls[w].high);
            let first = self.bodies.partition_point(|b| b.low < low[0] - wide);
            for i in first..self.bodies.len() {
                let b = &self.bodies[i];
                if b.low > high[0] + 2.0 * SKIN {
                    break;
                }
                let r = b.reach;
                if b.low > high[0]
                    || b.high < low[0]
                    || b.asleep.is_some()
                    || b.at[1] - r > high[1]
                    || b.at[1] + r < low[1]
                    || b.at[2] - r > high[2]
                    || b.at[2] + r < low[2]
                {
                    continue;
                }
                if let Form::Cloth([open, slot], wire, long, wide) = self.walls[w].form {
                    self.sift(w, i, [slot + wire, open + wire], 0.5 * wire, [long, wide], hold);
                    continue;
                }
                if let Form::Block(half) = self.walls[w].form {
                    // Away from the plate's edges its corners are all that can touch.
                    if self.corners(w, i, half, hold) {
                        continue;
                    }
                }
                for x in 0..self.shapes[self.bodies[i].shape].balls.len() {
                    let b = &self.bodies[i];
                    let (c, r) = self.shapes[b.shape].balls[x];
                    let (c, r) = (add(b.at, apply(&b.rot, scale(c, b.size))), r * b.size);
                    if (0..3).any(|k| c[k] - r > high[k] || c[k] + r < low[k]) {
                        continue;
                    }
                    if let Form::Block(half) = self.walls[w].form {
                        let wall = &self.walls[w];
                        let q = back(&wall.turn, sub(c, wall.pos));
                        if (0..3).any(|k| q[k].abs() > half[k] + r) {
                            continue;
                        }
                    }
                    let ball = PosedPrimitive::new(
                        ColliderShape::Sphere { radius: r },
                        ColliderPose::from_translation(c),
                    )
                    .expect("a ball");
                    let mut hit = [ContactPoint::ZERO; 2];
                    let wall = self.walls[w].posed.as_ref().expect("placed");
                    if collide(&ball, wall, &ContactQuery::EXACT, &mut hit).unwrap_or(0) > 0 {
                        // Normals run from the first shape to the second, however deep the ball is.
                        let n = scale(hit[0].normal, -1.0);
                        self.touch(w, i, (x * 4 + 3) as u64, n, hit[0].position, -hit[0].distance, hold);
                    }
                }
            }
        }
    }

    /// A plate against a stone's own corners. True where no edge of the plate is within reach.
    fn corners(&mut self, w: usize, i: usize, half: V, hold: f64) -> bool {
        let wall = &self.walls[w];
        let b = &self.bodies[i];
        let middle = back(&wall.turn, sub(b.at, wall.pos));
        let past = |k: usize| middle[k].abs() > half[k];
        if (0..3).any(|k| middle[k].abs() > half[k] + b.reach) {
            return true;
        }
        let outside = (0..3).any(past);
        // A stone whose middle has been pressed into the plate leaves whole, by the nearest face.
        let room = |k: usize| half[k] - middle[k].abs();
        let near = (0..3).fold(0, |a, k| if room(k) < room(a) { k } else { a });
        let mut hits: [(u64, V, V, f64); 16] = [(0, [0.0; 3], [0.0; 3], 0.0); 16];
        let mut count = 0;
        for (x, &c) in self.shapes[b.shape].corners.iter().enumerate() {
            let p = add(b.at, apply(&b.rot, scale(c, b.size)));
            let q = back(&wall.turn, sub(p, wall.pos));
            let mut best = (f64::MAX, 0, 1.0);
            for k in 0..3 {
                // The way out is toward the side the stone's middle is on.
                let exit = if outside { past(k) } else { k == near };
                if !exit {
                    continue;
                }
                let way = middle[k].signum();
                let deep = half[k] - way * q[k];
                // A corner that is through a thin plate still counts while the middle is over it.
                let others = |f: &dyn Fn(usize) -> bool| (0..3).all(|j| j == k || f(j));
                let through = q[k].abs() < half[k] || others(&|j| !past(j));
                if deep > 0.0 && deep < best.0 && through && others(&|j| q[j].abs() < half[j]) {
                    best = (deep, k, way);
                }
            }
            let (deep, k, way) = best;
            if deep < 2.0 * b.reach && count < hits.len() {
                let n = [wall.turn[0][k] * way, wall.turn[1][k] * way, wall.turn[2][k] * way];
                hits[count] = (256 | x as u64, n, p, deep);
                count += 1;
            }
        }
        let clear = (0..3).filter(|&k| middle[k].abs() > half[k] - b.reach).count() < 2;
        for &(spot, n, p, deep) in &hits[..count] {
            self.touch(w, i, spot, n, p, deep, hold);
        }
        clear
    }

    /// Woven wire against a stone's own faces. Each wire is a straight line through the inflated
    /// solid; the middle of the part inside is pushed out through the nearest face, square to the wire.
    fn sift(&mut self, w: usize, i: usize, pitches: [f64; 2], thick: f64, half: [f64; 2], hold: f64) {
        let wall = &self.walls[w];
        let b = &self.bodies[i];
        // The stone's centre in the cloth's axes, and the cloth's axes in the stone's.
        let q = back(&wall.turn, sub(b.at, wall.pos));
        if q[1].abs() > b.reach + thick || q[0].abs() > half[0] + b.reach || q[2].abs() > half[1] + b.reach {
            return;
        }
        let mut hits: [(u64, V, V, f64); 16] = [(0, [0.0; 3], [0.0; 3], 0.0); 16];
        let mut count = 0;
        for (side, across, along) in [(0usize, 0usize, 2usize), (1, 2, 0)] {
            let pitch = pitches[side];
            let mut run = [0.0; 3];
            run[along] = 1.0;
            let line = back(&b.rot, apply(&wall.turn, run));
            let first = ((q[across] - b.reach).max(-half[side]) / pitch).ceil() as i64;
            let last = ((q[across] + b.reach).min(half[side]) / pitch).floor() as i64;
            for k in first..=last {
                // Where the wire passes closest to the centre, from the centre, in the stone's axes.
                let mut off = [0.0; 3];
                off[across] = k as f64 * pitch - q[across];
                off[1] = -q[1];
                let from = back(&b.rot, apply(&wall.turn, off));
                let (mut enter, mut leave) = (-b.reach, b.reach);
                let faces = &self.shapes[b.shape].planes;
                for &(n, d) in faces {
                    let (slope, room) = (dot(n, line), d * b.size + thick - dot(n, from));
                    if slope > 1e-9 {
                        leave = leave.min(room / slope);
                    } else if slope < -1e-9 {
                        enter = enter.max(room / slope);
                    } else if room < 0.0 {
                        leave = enter;
                    }
                }
                if leave <= enter || count == hits.len() {
                    continue;
                }
                let mid = add(from, scale(line, 0.5 * (enter + leave)));
                let mut best = (f64::MAX, [0.0; 3]);
                for &(n, d) in faces {
                    let flat = sub(n, scale(line, dot(n, line)));
                    let size = len(flat);
                    if size > 0.2 {
                        let deep = (d * b.size + thick - dot(n, mid)) / size;
                        if deep < best.0 {
                            best = (deep, scale(flat, 1.0 / size));
                        }
                    }
                }
                let (deep, n) = best;
                if deep > 0.0 && deep < b.reach {
                    // The face looks out of the stone, so the wire pushes the other way.
                    let push = scale(apply(&b.rot, n), -1.0);
                    let spot = ((k & 63) as u64) << 1 | side as u64;
                    hits[count] = (spot, push, add(b.at, apply(&b.rot, mid)), deep);
                    count += 1;
                }
            }
        }
        for &(spot, n, p, deep) in &hits[..count] {
            self.touch(w, i, spot, n, p, deep, hold);
        }
    }

    fn touch(&mut self, w: usize, i: usize, spot: u64, n: V, p: V, deep: f64, hold: f64) {
        let b = &self.bodies[i];
        let wall = &self.walls[w];
        let f = &self.frames[wall.frame];
        let arm = sub(p, b.at);
        let mut skin = add(f.vel, cross(f.spin, sub(p, f.at)));
        skin = add(skin, apply(&wall.turn, wall.drift));
        if wall.spin != 0.0 {
            let axis = apply(&wall.turn, [0.0, 0.0, wall.spin]);
            skin = add(skin, cross(axis, sub(p, wall.pos)));
        }
        let rate = sub(add(b.vel, cross(b.spin, arm)), skin);
        let (mass, id) = (b.felt(arm) * b.share(), b.id);
        let (grip, crush, frame) = (wall.grip, wall.crush, wall.frame);
        let firm = b.firm;
        // Jaws are held stiffer than the stones between them, as steel is.
        let hold = if crush { hold * 4.0 / 3.0 } else { hold };
        let stiff = (mass * hold * hold).min(if crush { firm } else { f64::MAX });
        let crushes = self.crushes;
        let key = ((w as u64) << 40) | (u64::from(id) << 9) | spot;
        let (push, normal) = self.push(key, n, deep, rate, mass, stiff, grip, None);
        let b = &mut self.bodies[i];
        b.force = add(b.force, push);
        b.torque = add(b.torque, cross(arm, push));
        b.meet(skin, 0.0, crushes);
        b.touched = Some(w);
        b.touches += 1.0;
        let real = if crushes { b.bears(normal, stiff, if crush { f64::INFINITY } else { 0.0 }) } else { normal };
        b.pressed += real;
        b.net = add(b.net, scale(n, real));
        let f = &mut self.frames[frame];
        f.force = sub(f.force, push);
        f.torque = sub(f.torque, cross(sub(p, f.at), push));
    }

    fn advance(&mut self) {
        let dt = self.dt;
        for b in &mut self.bodies {
            b.busy = b.touches.max(b.busy + 0.002 * (b.touches - b.busy));
            let free = b.touches == 0.0;
            let met = std::mem::take(&mut b.met);
            b.touches = 0.0;
            if let Some(w) = b.asleep {
                // At rest on a belt, a stone simply travels with it.
                let drift = apply(&self.walls[w].turn, self.walls[w].drift);
                if drift != [0.0; 3] {
                    b.at = add(b.at, scale(drift, dt));
                    b.low += drift[0] * dt;
                    b.high += drift[0] * dt;
                }
                b.force = [0.0; 3];
                b.torque = [0.0; 3];
                continue;
            }
            // Drag of the air on a blunt body.
            let speed = len(b.vel);
            let air = scale(b.vel, -0.5 * 1.2 * 1.0 * b.size * b.size * speed);
            let own = back(&b.rot, b.torque);
            let wrench = Wrench::from_world_force_body_torque(v3(add(b.force, air)), v3(own));
            let state = b.state;
            // A stone in a grip soon moves with what grips it; any other may fall faster.
            let gripped = 0.5 * (b.pressed - len(b.net)) > 10.0 * 9.81 * b.mass;
            let bed = std::mem::take(&mut b.bed);
            let own = if gripped { b.pace(bed) * (1.0 - 40.0 * dt) } else { b.pace(bed) + 9.81 * dt };
            let most = own.max(met).max(REBOUND);
            b.state = self.go.step(state, b.props, wrench, dt).map_or(state, |r| r.state_after);
            b.refresh();
            if !free && b.pace(bed) > most {
                b.slow(bed, most / b.pace(bed));
            }
        }
    }

    /// Breaks what is crushed, parks what has come to rest and removes what has left.
    fn settle(&mut self) {
        let dt = self.dt;
        let mut born = vec![];
        let mut i = 0;
        while i < self.bodies.len() {
            let b = &mut self.bodies[i];
            // Squeezed is what presses from both sides, beyond what simply pushes the stone along.
            let squeezed = 0.5 * (b.pressed - len(b.net));
            b.pressed = 0.0;
            b.net = [0.0; 3];
            b.held = squeezed;
            if squeezed > strength(b.size * 1.24) * b.tough && !self.shapes[b.shape].pieces.is_empty() {
                let b = self.bodies.swap_remove(i);
                self.room = 0.0;
                let [work, size, fall] = self.toil;
                let whole = work * b.mass * fs_math::det::pow(b.size / size, -fall);
                self.spent += (whole - 0.5 * squeezed * squeezed / b.firm).max(0.0);
                self.breaks.extend([b.at[0], b.at[1], b.at[2], b.size, b.shape as f64].map(|v| v as f32));
                born.push(b);
                continue;
            }
            if b.asleep.is_none() {
                let rest = b.touched.map(|w| {
                    let wall = &self.walls[w];
                    let quiet = matches!(wall.form, Form::Block(_)) && wall.frame == 0 && !wall.crush;
                    (w, quiet, apply(&wall.turn, wall.drift))
                });
                match rest {
                    Some((w, true, drift)) if len(sub(b.vel, drift)) < 0.05 && len(b.spin) < 0.5 => {
                        b.calm += dt;
                        if b.calm > 0.12 && !self.restless {
                            b.asleep = Some(w);
                            b.vel = drift;
                            b.spin = [0.0; 3];
                        }
                    }
                    _ => b.calm = 0.0,
                }
            } else if let Some(w) = b.asleep {
                // Awake again where the belt ends.
                let wall = &self.walls[w];
                let q = back(&wall.turn, sub(b.at, wall.pos));
                let Form::Block(half) = wall.form else { unreachable!("only blocks carry sleepers") };
                if wall.drift != [0.0; 3] && (q[0].abs() > half[0] - b.reach || q[2].abs() > half[2]) {
                    b.rouse();
                }
            }
            b.touched = None;
            let at = b.at;
            let mass = b.mass;
            let inside = |s: &Sink| (0..3).all(|k| at[k] >= s.low[k] && at[k] <= s.high[k]);
            if let Some(s) = self.sinks.iter_mut().find(|s| inside(s)) {
                s.mass += mass;
                s.count += 1;
                self.bodies.swap_remove(i);
                self.room = 0.0;
                continue;
            }
            i += 1;
        }
        for b in born {
            for k in 0..self.shapes[b.shape].pieces.len() {
                let p = &self.shapes[b.shape].pieces[k];
                let arm = apply(&b.rot, scale(p.at, b.size));
                let q = b.state.pose().orientation().components();
                let (shape, turn, size) = (p.shape, hamilton(q, p.turn), b.size * p.scale);
                // Pieces leave with the parent's motion and a little of the stored strain.
                let away = add(add(b.vel, cross(b.spin, arm)), scale(unit(arm), 0.25));
                self.drop(shape, size, add(b.at, arm), turn, away, b.spin);
            }
        }
    }
    /// Removes the stones in a box and lists them: shape, size, position, turn, velocity, spin.
    pub fn take(&mut self, low: V, high: V) -> Vec<f64> {
        let mut out = vec![];
        let mut i = 0;
        while i < self.bodies.len() {
            let b = &self.bodies[i];
            if (0..3).all(|k| b.at[k] >= low[k] && b.at[k] <= high[k]) {
                out.extend([b.shape as f64, b.size]);
                out.extend(b.at);
                out.extend(b.turn());
                out.extend(b.vel);
                out.extend(b.spin);
                self.bodies.swap_remove(i);
                self.room = 0.0;
            } else {
                i += 1;
            }
        }
        out
    }
    pub fn mass(&self) -> f64 {
        self.bodies.iter().map(|b| b.mass).sum()
    }
}

impl Body {
    /// Part of the stone's mass that each contact answers for. A stone held at many points would
    /// otherwise be held by springs too stiff for the step.
    fn share(&self) -> f64 {
        (2.0 / self.busy).min(1.0)
    }
    /// Mass that a push at `arm` from its middle has to move at the least: a corner gives way by
    /// turning, and a spring sized for the whole stone would be too strong for the step.
    fn felt(&self, arm: V) -> f64 {
        self.mass / (1.0 + dot(arm, arm) / self.round)
    }
    /// Force on the rock itself at a contact whose spring in the model is not as stiff as rock. A jaw
    /// closes whatever it meets, so the rock is squeezed as deep as the spring is. A blow brings only
    /// its energy, and the force of that goes with the root of the stiffness. A neighbour passes on
    /// the squeeze it is `held` in and gives the rest as a blow, so that rock is crushed through other
    /// rock between the jaws and stones that merely fall on each other seldom break.
    fn bears(&self, normal: f64, stiff: f64, held: f64) -> f64 {
        let ratio = self.firm / stiff;
        let blow = normal * ratio.sqrt();
        blow + (normal * ratio.max(1.0) - blow).min(held)
    }
    fn refresh(&mut self) {
        let pose = self.state.pose();
        self.at = arr(pose.position_world());
        self.rot = matrix(pose.orientation().components());
        self.vel = scale(arr(self.state.linear_momentum_world()), 1.0 / self.mass);
        let own = arr(self.props.angular_velocity_body(self.state.angular_momentum_body()));
        self.spin = apply(&self.rot, own);
        self.whirl = len(self.spin) * self.reach;
        self.force = [0.0; 3];
        self.torque = [0.0; 3];
        self.low = self.at[0] - self.reach;
        self.high = self.at[0] + self.reach;
    }
    /// Takes note of something that touches it, moving at `vel` and with `more` from its turning. On
    /// a belt or a screen speeds count from what the stone lies on, so that the same tumble dies out
    /// whether its bed moves or not. Between jaws they count from the frame of the machine.
    fn meet(&mut self, vel: V, more: f64, jaws: bool) {
        if self.touches == 0.0 && !jaws {
            self.bed = vel;
        }
        self.met = self.met.max(len(sub(vel, self.bed)) + more);
    }
    /// Speed of the fastest point on it against a bed that moves, m/s.
    fn pace(&self, bed: V) -> f64 {
        len(sub(self.vel, bed)) + len(self.spin) * self.reach
    }
    /// Keeps only the part `k` of its motion against its bed.
    fn slow(&mut self, bed: V, k: f64) {
        self.vel = add(bed, scale(sub(self.vel, bed), k));
        self.spin = scale(self.spin, k);
        self.state = RigidBodyState::new(
            self.state.pose(),
            v3(scale(self.vel, self.mass)),
            v3(scale(arr(self.state.angular_momentum_body()), k)),
        )
        .expect("state");
    }
    /// Gives a parked stone back to the integrator, where the belt has carried it.
    fn rouse(&mut self) {
        let q = self.state.pose().orientation();
        self.state = RigidBodyState::new(
            Pose::new(v3(self.at), q).expect("pose"),
            v3(scale(self.vel, self.mass)),
            Vec3::ZERO,
        )
        .expect("state");
        self.asleep = None;
        self.calm = 0.0;
    }
    pub fn turn(&self) -> [f64; 4] {
        self.state.pose().orientation().components()
    }
}
impl Frame {
    pub fn still() -> Self {
        Self {
            at: [0.0; 3],
            rot: ONE,
            vel: [0.0; 3],
            spin: [0.0; 3],
            force: [0.0; 3],
            torque: [0.0; 3],
        }
    }
    /// Turns the load on this frame into its own axes: torque, then force.
    pub fn load(&self) -> fs_ga::Wrench {
        let (t, f) = (back(&self.rot, self.torque), back(&self.rot, self.force));
        fs_ga::Wrench::new(
            fs_ga::Vec3::new(t[0], t[1], t[2]),
            fs_ga::Vec3::new(f[0], f[1], f[2]),
        )
    }
}
