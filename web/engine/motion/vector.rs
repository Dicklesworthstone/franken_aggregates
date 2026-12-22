//! Three-vectors and turns, as plain arrays.

pub type V = [f64; 3];
pub type M = [[f64; 3]; 3];
pub const ONE: M = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V, k: f64) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn len(a: V) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V) -> V {
    let l = len(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { a }
}
pub fn apply(m: &M, a: V) -> V {
    [dot(m[0], a), dot(m[1], a), dot(m[2], a)]
}
/// Applies the inverse of a rotation.
pub fn back(m: &M, a: V) -> V {
    [
        m[0][0] * a[0] + m[1][0] * a[1] + m[2][0] * a[2],
        m[0][1] * a[0] + m[1][1] * a[1] + m[2][1] * a[2],
        m[0][2] * a[0] + m[1][2] * a[1] + m[2][2] * a[2],
    ]
}
pub fn times(a: &M, b: &M) -> M {
    let mut out = ONE;
    for (row, of) in out.iter_mut().zip(a) {
        for (j, x) in row.iter_mut().enumerate() {
            *x = of[0] * b[0][j] + of[1] * b[1][j] + of[2] * b[2][j];
        }
    }
    out
}
/// Rotation matrix of a unit quaternion `[w, x, y, z]`.
pub fn matrix([w, x, y, z]: [f64; 4]) -> M {
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
        [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
        [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
pub fn hamilton(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
/// Rotation about z.
pub fn about_z(angle: f64) -> M {
    let (s, c) = (fs_math::det::sin(angle), fs_math::det::cos(angle));
    [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]
}
