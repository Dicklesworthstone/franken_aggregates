//! The ground a blast shakes: layers of soil and rock, solved as an elastic solid that is the same all the
//! way round the hole. Four-node finite elements carry the stiffness, each node its share of the mass, and
//! frankensim's Störmer–Verlet stepper carries them through time. Waves that reach the sides leave.

use fs_math::det::{exp, sqrt};
use fs_time::symplectic::verlet_step;
use std::cell::Cell;

/// Coefficients that tie one node's two directions to those of itself and its eight neighbours.
type Row = [f64; 36];

struct Charge {
    /// The nodes of one element, the pushes on them for each square metre the hole has grown, and when.
    push: [(usize, f64); 8],
    after: f64,
}

pub struct Quake {
    /// Nodes down one column, with one spare at each end; columns, with one spare at each side.
    tall: usize,
    wide: usize,
    soil: usize,
    stiff: Vec<Row>,
    /// Damping that grows with frequency, for the rows near the surface only.
    sticky: Vec<Row>,
    /// How much of its speed each direction keeps over a step.
    keeps: Vec<f64>,
    mass: Vec<f64>,
    at: Vec<f64>,
    going: Vec<f64>,
    spare: Vec<f64>,
    charges: Vec<Charge>,
    rise: f64,
    pub step: f64,
    pub time: f64,
    r: Vec<f64>,
    z: Vec<f64>,
    elastic: Vec<(f64, f64)>,
}

const G: f64 = 0.577_350_269_189_625_8;

/// What each corner of an element adds to the four strains (outward, around, down, shear) at one point,
/// and the volume that point stands for, by radian.
fn point(r: [f64; 2], z: [f64; 2], xi: f64, eta: f64) -> ([[f64; 8]; 4], [f64; 4], f64) {
    let (dr, dz) = (r[1] - r[0], z[1] - z[0]);
    let shape = [
        0.25 * (1.0 - xi) * (1.0 - eta),
        0.25 * (1.0 + xi) * (1.0 - eta),
        0.25 * (1.0 + xi) * (1.0 + eta),
        0.25 * (1.0 - xi) * (1.0 + eta),
    ];
    let out = [-(1.0 - eta), 1.0 - eta, 1.0 + eta, -(1.0 + eta)].map(|v| v * 0.5 / dr);
    let down = [-(1.0 - xi), -(1.0 + xi), 1.0 + xi, 1.0 - xi].map(|v| v * 0.5 / dz);
    let here = r[0] + 0.5 * (1.0 + xi) * dr;
    let mut b = [[0.0; 8]; 4];
    for a in 0..4 {
        b[0][2 * a] = out[a];
        b[1][2 * a] = shape[a] / here;
        b[2][2 * a + 1] = down[a];
        b[3][2 * a] = down[a];
        b[3][2 * a + 1] = out[a];
    }
    (b, shape, 0.25 * dr * dz * here)
}

impl Quake {
    /// Distances of the columns from the hole, depths of the rows, then for each layer: rows, density, speed
    /// of pressure waves, speed of shear waves, damping by frequency (s) and damping by time (1/s). `fade`
    /// is where the outer columns begin to soak up what reaches them.
    pub fn new(r: &[f64], z: &[f64], layers: &[f64], fade: f64) -> Self {
        let (nr, nz) = (r.len(), z.len());
        let (wide, tall) = (nr + 2, nz + 2);
        let n = wide * tall;
        let node = |i: usize, j: usize| (i + 1) * tall + j + 1;
        let mut of = Vec::new();
        for l in layers.chunks_exact(6) {
            of.resize(of.len() + l[0] as usize, [l[1], l[2], l[3], l[4], l[5]]);
        }
        assert_eq!(of.len(), nz - 1, "a layer for every row");
        let mut stiff = vec![[0.0; 36]; n];
        let mut sticky = vec![[0.0; 36]; n];
        let mut mass = vec![0.0; 2 * n];
        let mut lose = vec![0.0; 2 * n];
        let soil = of.iter().rposition(|l| l[3] > 0.0).map_or(0, |j| j + 3);
        for i in 0..nr - 1 {
            for j in 0..nz - 1 {
                let [rho, vp, vs, beta, alpha] = of[j];
                let mu = rho * vs * vs;
                let lambda = rho * vp * vp - 2.0 * mu;
                let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                let mut k = [[0.0; 8]; 8];
                let mut m = [0.0; 4];
                for (xi, eta) in [(-G, -G), (G, -G), (G, G), (-G, G)] {
                    let (b, shape, w) = point([r[i], r[i + 1]], [z[j], z[j + 1]], xi, eta);
                    for p in 0..8 {
                        let swell = b[0][p] + b[1][p] + b[2][p];
                        let stress = [
                            lambda * swell + 2.0 * mu * b[0][p],
                            lambda * swell + 2.0 * mu * b[1][p],
                            lambda * swell + 2.0 * mu * b[2][p],
                            mu * b[3][p],
                        ];
                        for q in 0..8 {
                            k[q][p] += w * (0..4).map(|s| b[s][q] * stress[s]).sum::<f64>();
                        }
                    }
                    for a in 0..4 {
                        m[a] += w * shape[a] * rho;
                    }
                }
                let far = (0.5 * (r[i] + r[i + 1]) - fade).max(0.0) / (r[nr - 1] - fade).max(1e-9);
                for a in 0..4 {
                    let (ia, ja) = corners[a];
                    let row = node(ia, ja);
                    for d in 0..2 {
                        mass[2 * row + d] += m[a];
                        // The outer columns are coarse, so what the soil carries there is taken out of it.
                        lose[2 * row + d] += m[a] * (alpha + 12.0 * vs / r[nr - 1] * far * far * 8.0);
                    }
                    for c in 0..4 {
                        let (ic, jc) = corners[c];
                        let near = (ic + 1 - ia) * 3 + jc + 1 - ja;
                        for d in 0..2 {
                            for e in 0..2 {
                                let v = k[2 * a + d][2 * c + e];
                                stiff[row][18 * d + 2 * near + e] += v;
                                sticky[row][18 * d + 2 * near + e] += beta * v;
                            }
                        }
                    }
                }
            }
        }
        // Past the last row and column the ground goes on: what pushes on it is carried away.
        for j in 0..nz - 1 {
            let [rho, vp, vs, ..] = of[j];
            let area = 0.5 * r[nr - 1] * (z[j + 1] - z[j]);
            for (row, _) in [(node(nr - 1, j), 0), (node(nr - 1, j + 1), 0)] {
                lose[2 * row] += rho * vp * area;
                lose[2 * row + 1] += rho * vs * area;
            }
        }
        for i in 0..nr - 1 {
            let [rho, vp, vs, ..] = of[nz - 2];
            let area = 0.25 * (r[i + 1] * r[i + 1] - r[i] * r[i]);
            for row in [node(i, nz - 1), node(i + 1, nz - 1)] {
                lose[2 * row] += rho * vs * area;
                lose[2 * row + 1] += rho * vp * area;
            }
        }
        // From forces to accelerations. On the line of the hole nothing moves sideways.
        let mut quickest: f64 = 0.0;
        for i in 0..nr {
            for j in 0..nz {
                let row = node(i, j);
                for d in 0..2 {
                    let held = d == 0 && r[i] == 0.0;
                    let m = mass[2 * row + d];
                    let scale = if held { 0.0 } else { 1.0 / m };
                    let mut sum = 0.0;
                    for v in 0..18 {
                        stiff[row][18 * d + v] *= scale;
                        sticky[row][18 * d + v] *= scale;
                        sum += stiff[row][18 * d + v].abs();
                    }
                    quickest = quickest.max(sum);
                }
            }
        }
        // The row sums bound the quickest vibration the grid has; the step stays inside what that allows.
        let step = 1.9 / sqrt(quickest);
        let keeps = (0..2 * n).map(|k| if mass[k] > 0.0 { exp(-step * lose[k] / mass[k]) } else { 0.0 }).collect();
        Self {
            tall,
            wide,
            soil,
            stiff,
            sticky,
            keeps,
            mass,
            at: vec![0.0; 2 * n],
            going: vec![0.0; 2 * n],
            spare: vec![0.0; 2 * n],
            charges: Vec::new(),
            rise: 1e-3,
            step,
            time: 0.0,
            r: r.to_vec(),
            z: z.to_vec(),
            elastic: of.iter().map(|l| (l[0] * l[1] * l[1] - 2.0 * l[0] * l[2] * l[2], l[0] * l[2] * l[2])).collect(),
        }
    }
    /// Loads the hole between two depths. Each square metre by which it grows pushes the rock around it; the
    /// growth is smooth and takes a few times `rise`. The explosive goes off at depth `from` and burns along the
    /// hole at `speed`. `round` pushes up and down as well, as a ball of explosive would.
    pub fn load(&mut self, top: f64, bottom: f64, grows: f64, rise: f64, from: f64, speed: f64, round: bool) {
        self.rise = rise;
        let node = |i: usize, j: usize| (i + 1) * self.tall + j + 1;
        for j in 0..self.z.len() - 1 {
            let (a, b) = (self.z[j].max(top), self.z[j + 1].min(bottom));
            if b <= a {
                continue;
            }
            let (lambda, mu) = self.elastic[j];
            let strain = grows * (b - a) / (self.z[j + 1] - self.z[j]) / (2.0 * core::f64::consts::PI * self.r[1] * self.r[1]);
            let swell = if round { 3.0 } else { 2.0 };
            let stress = [
                (lambda * swell + 2.0 * mu) * strain,
                (lambda * swell + 2.0 * mu) * strain,
                (lambda * swell + if round { 2.0 * mu } else { 0.0 }) * strain,
            ];
            let corners = [node(0, j), node(1, j), node(1, j + 1), node(0, j + 1)];
            let mut push = [(0, 0.0); 8];
            for (xi, eta) in [(-G, -G), (G, -G), (G, G), (-G, G)] {
                let (part, _, w) = point([self.r[0], self.r[1]], [self.z[j], self.z[j + 1]], xi, eta);
                for p in 0..8 {
                    push[p].1 += w * (0..3).map(|s| part[s][p] * stress[s]).sum::<f64>();
                }
            }
            for (p, v) in push.iter_mut().enumerate() {
                v.0 = 2 * corners[p / 2] + p % 2;
                v.1 = if self.r[0] == 0.0 && (p == 0 || p == 6) { 0.0 } else { v.1 / self.mass[v.0] };
            }
            self.charges.push(Charge { push, after: (0.5 * (a + b) - from).abs() / speed });
        }
    }
    fn times(rows: &[Row], tall: usize, wide: usize, down: usize, x: &[f64], y: &mut [f64], by: f64) {
        for i in 1..wide - 1 {
            let (a, b) = (i * tall + 1, i * tall + down);
            let columns = [&x[2 * (a - tall - 1)..], &x[2 * (a - 1)..], &x[2 * (a + tall - 1)..]];
            for (k, (row, out)) in rows[a..b].iter().zip(y[2 * a..2 * b].chunks_exact_mut(2)).enumerate() {
                let near = [0, 1, 2].map(|c| -> &[f64; 6] { columns[c][2 * k..2 * k + 6].try_into().expect("six") });
                for (d, out) in out.iter_mut().enumerate() {
                    let row: &[f64; 18] = row[18 * d..18 * d + 18].try_into().expect("eighteen");
                    let mut sum = 0.0;
                    for (c, near) in near.iter().enumerate() {
                        for v in 0..6 {
                            sum += row[6 * c + v] * near[v];
                        }
                    }
                    *out += by * sum;
                }
            }
        }
    }
    pub fn run(&mut self, steps: usize) {
        let h = self.step;
        for _ in 0..steps {
            let when = Cell::new(self.time);
            let force = |q: &[f64], out: &mut [f64]| {
                out.fill(0.0);
                Self::times(&self.stiff, self.tall, self.wide, self.tall - 1, q, out, -1.0);
                for c in &self.charges {
                    let t = (when.get() - c.after) / self.rise;
                    if t > 0.0 {
                        let grown = 1.0 - (1.0 + t) * exp(-t);
                        for &(k, v) in &c.push {
                            out[k] += grown * v;
                        }
                    }
                }
                when.set(when.get() + h);
            };
            verlet_step(&mut self.at, &mut self.going, h, &force, &mut self.spare);
            if self.soil > 0 {
                self.spare.fill(0.0);
                Self::times(&self.sticky, self.tall, self.wide, self.soil.min(self.tall - 1), &self.going, &mut self.spare, -h);
                for (v, more) in self.going.iter_mut().zip(&self.spare) {
                    *v += more;
                }
            }
            for (v, keep) in self.going.iter_mut().zip(&self.keeps) {
                *v *= keep;
            }
            self.time += h;
        }
    }
    /// Outward and upward speed of each column at row `j`, m/s; then how far each has moved, m.
    pub fn row(&self, j: usize) -> Vec<f64> {
        let pick = |of: &[f64]| -> Vec<f64> { (0..self.r.len()).flat_map(|i| [of[2 * ((i + 1) * self.tall + j + 1)], -of[2 * ((i + 1) * self.tall + j + 1) + 1]]).collect() };
        let mut out = pick(&self.going);
        out.extend(pick(&self.at));
        out
    }
    /// Energy of motion and of strain, and what the push of the charge still holds, J. With no losses the three
    /// add up to the same number at every step once the hole has stopped growing.
    pub fn energy(&self) -> [f64; 3] {
        let mut pull = vec![0.0; self.at.len()];
        Self::times(&self.stiff, self.tall, self.wide, self.tall - 1, &self.at, &mut pull, 1.0);
        let round = 2.0 * core::f64::consts::PI;
        let of = |a: &[f64], b: &[f64]| round * 0.5 * a.iter().zip(b).zip(&self.mass).map(|((a, b), m)| a * b * m).sum::<f64>();
        let mut held = 0.0;
        for c in &self.charges {
            let t = ((self.time - c.after) / self.rise).max(0.0);
            let grown = 1.0 - (1.0 + t) * exp(-t);
            held -= round * c.push.iter().map(|&(k, v)| grown * v * self.mass[k] * self.at[k]).sum::<f64>();
        }
        [of(&self.going, &self.going), of(&self.at, &pull), held]
    }
}
