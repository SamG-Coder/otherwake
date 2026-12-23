//! Small maths helpers: random numbers, noise, easing and packing.

use glam::{Quat, Vec2, Vec3};

pub use std::f32::consts::{PI, TAU};

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn saturate(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn remap(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    c + (d - c) * saturate((x - a) / (b - a))
}

/// Frame-rate independent exponential approach: `rate` is "per second".
#[inline]
pub fn damp(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    lerp(target, current, (-rate * dt).exp())
}

#[inline]
pub fn damp3(current: Vec3, target: Vec3, rate: f32, dt: f32) -> Vec3 {
    target.lerp(current, (-rate * dt).exp())
}

/// Wraps an angle to -PI..PI.
#[inline]
pub fn wrap_angle(a: f32) -> f32 {
    let mut a = (a + PI) % TAU;
    if a < 0.0 {
        a += TAU;
    }
    a - PI
}

#[inline]
pub fn damp_angle(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    current + wrap_angle(target - current) * (1.0 - (-rate * dt).exp())
}

/// Yaw 0 faces -Z; positive yaw turns left (counter-clockwise from above).
#[inline]
pub fn yaw_dir(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

#[inline]
pub fn dir_yaw(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}

#[inline]
pub fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

#[inline]
pub fn xz(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

/// Shortest rotation taking `from` to `to` (both need not be normalised).
pub fn rot_between(from: Vec3, to: Vec3) -> Quat {
    let a = from.normalize_or_zero();
    let b = to.normalize_or_zero();
    if a == Vec3::ZERO || b == Vec3::ZERO {
        return Quat::IDENTITY;
    }
    Quat::from_rotation_arc(a, b)
}

/// Rotation whose -Z axis points along `fwd` and whose +Y axis is close to `up`.
pub fn look_rot(fwd: Vec3, up: Vec3) -> Quat {
    let z = -fwd.normalize_or(Vec3::NEG_Z);
    let mut x = up.cross(z);
    if x.length_squared() < 1e-6 {
        x = Vec3::X.cross(z);
        if x.length_squared() < 1e-6 {
            x = Vec3::Z.cross(z);
        }
    }
    let x = x.normalize();
    let y = z.cross(x);
    Quat::from_mat3(&glam::Mat3::from_cols(x, y, z))
}

// ---------------------------------------------------------------------------
// Easing
// ---------------------------------------------------------------------------

pub fn ease_in(t: f32) -> f32 {
    t * t * t
}
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
pub fn ease_in_out(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
pub fn ease_out_back(t: f32) -> f32 {
    let c = 1.6;
    1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2)
}

// ---------------------------------------------------------------------------
// Random numbers
// ---------------------------------------------------------------------------

/// SplitMix64-based generator: tiny, fast and deterministic across platforms.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    #[inline]
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    #[inline]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// 0..n
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }
    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn unit3(&mut self) -> Vec3 {
        let z = self.s();
        let a = self.f() * TAU;
        let r = (1.0 - z * z).max(0.0).sqrt();
        Vec3::new(r * a.cos(), z, r * a.sin())
    }
    pub fn in_disc(&mut self) -> Vec2 {
        let a = self.f() * TAU;
        let r = self.f().sqrt();
        Vec2::new(a.cos() * r, a.sin() * r)
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

// ---------------------------------------------------------------------------
// Noise
// ---------------------------------------------------------------------------

#[inline]
fn hash2i(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8DA6_B343)
        .wrapping_add((y as u32).wrapping_mul(0xD816_3841))
        .wrapping_add(seed.wrapping_mul(0xCB1A_B31F));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^ (h >> 15)
}

#[inline]
fn hash3i(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    hash2i(
        x.wrapping_add(z.wrapping_mul(7919)),
        y.wrapping_sub(z.wrapping_mul(104_729)),
        seed,
    )
}

/// 0..1 hash of an integer lattice point.
#[inline]
pub fn hash01(x: i32, y: i32, seed: u32) -> f32 {
    (hash2i(x, y, seed) >> 8) as f32 / 16_777_216.0
}

#[allow(clippy::approx_constant)]
const GRAD2: [(f32, f32); 8] = [
    (1.0, 0.0),
    (-1.0, 0.0),
    (0.0, 1.0),
    (0.0, -1.0),
    (0.7071, 0.7071),
    (-0.7071, 0.7071),
    (0.7071, -0.7071),
    (-0.7071, -0.7071),
];

#[inline]
fn quintic(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// 2D gradient noise, roughly -1..1.
pub fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let xf = x.floor();
    let yf = y.floor();
    let (xi, yi) = (xf as i32, yf as i32);
    let (fx, fy) = (x - xf, y - yf);
    let g = |ix: i32, iy: i32, dx: f32, dy: f32| {
        let (gx, gy) = GRAD2[(hash2i(ix, iy, seed) & 7) as usize];
        gx * dx + gy * dy
    };
    let u = quintic(fx);
    let v = quintic(fy);
    let a = g(xi, yi, fx, fy);
    let b = g(xi + 1, yi, fx - 1.0, fy);
    let c = g(xi, yi + 1, fx, fy - 1.0);
    let d = g(xi + 1, yi + 1, fx - 1.0, fy - 1.0);
    lerp(lerp(a, b, u), lerp(c, d, u), v) * 1.5
}

/// 3D gradient noise, roughly -1..1.
pub fn noise3(p: Vec3, seed: u32) -> f32 {
    let f = p.floor();
    let (xi, yi, zi) = (f.x as i32, f.y as i32, f.z as i32);
    let d = p - f;
    let g = |ix: i32, iy: i32, iz: i32, dx: f32, dy: f32, dz: f32| {
        let h = hash3i(ix, iy, iz, seed) % 12;
        match h {
            0 => dx + dy,
            1 => -dx + dy,
            2 => dx - dy,
            3 => -dx - dy,
            4 => dx + dz,
            5 => -dx + dz,
            6 => dx - dz,
            7 => -dx - dz,
            8 => dy + dz,
            9 => -dy + dz,
            10 => dy - dz,
            _ => -dy - dz,
        }
    };
    let (u, v, w) = (quintic(d.x), quintic(d.y), quintic(d.z));
    let mut z = [0.0f32; 2];
    for (k, zz) in z.iter_mut().enumerate() {
        let kz = k as i32;
        let dz = d.z - k as f32;
        let a = g(xi, yi, zi + kz, d.x, d.y, dz);
        let b = g(xi + 1, yi, zi + kz, d.x - 1.0, d.y, dz);
        let c = g(xi, yi + 1, zi + kz, d.x, d.y - 1.0, dz);
        let e = g(xi + 1, yi + 1, zi + kz, d.x - 1.0, d.y - 1.0, dz);
        *zz = lerp(lerp(a, b, u), lerp(c, e, u), v);
    }
    lerp(z[0], z[1], w)
}

/// Fractal noise: sum of octaves, roughly -1..1.
pub fn fbm2(mut x: f32, mut y: f32, octaves: u32, gain: f32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += noise2(x, y, seed.wrapping_add(o * 131)) * amp;
        norm += amp;
        amp *= gain;
        // Rotate between octaves to hide the lattice.
        let (nx, ny) = (x * 1.616 + y * 1.212, -x * 1.212 + y * 1.616);
        x = nx;
        y = ny;
    }
    sum / norm
}

pub fn fbm3(mut p: Vec3, octaves: u32, gain: f32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += noise3(p, seed.wrapping_add(o * 131)) * amp;
        norm += amp;
        amp *= gain;
        p = Vec3::new(p.y + 17.3, p.z - 4.1, p.x + 9.7) * 2.03;
    }
    sum / norm
}

/// Ridged multifractal, 0..1, sharp crests.
pub fn ridged2(mut x: f32, mut y: f32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut prev = 1.0;
    for o in 0..octaves {
        let n = 1.0 - noise2(x, y, seed.wrapping_add(o * 977)).abs();
        let n = n * n;
        sum += n * amp * prev;
        prev = n;
        amp *= 0.5;
        let (nx, ny) = (x * 1.62 + y * 1.18, -x * 1.18 + y * 1.62);
        x = nx;
        y = ny;
    }
    sum
}

/// [`noise2`] for a row of points: the same numbers, four at a time where the browser can.
fn noise2_many(x: &[f32], y: &[f32], seed: u32, out: &mut [f32]) {
    #[allow(unused_mut)]
    let mut done = 0;
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        use core::arch::wasm32::*;
        let f = f32x4_splat;
        let (one, plus) = (f(1.0), i32x4_splat(1));
        let salt = u32x4_splat(seed.wrapping_mul(0xCB1A_B31F));
        let hash = |x: v128, y: v128| {
            let h = i32x4_add(i32x4_add(i32x4_mul(x, u32x4_splat(0x8DA6_B343)), i32x4_mul(y, u32x4_splat(0xD816_3841))), salt);
            let h = i32x4_mul(v128_xor(h, u32x4_shr(h, 13)), u32x4_splat(0x5BD1_E995));
            v128_xor(h, u32x4_shr(h, 15))
        };
        // The eight directions of `GRAD2`, put together from the three bits of their number.
        let pull = |h: v128, dx: v128, dy: v128| {
            let bit = |b: i32| i32x4_eq(v128_and(h, i32x4_splat(b)), i32x4_splat(b));
            let (sx, sy) = (i32x4_shl(h, 31), i32x4_shl(u32x4_shr(h, 1), 31));
            let slant = f32x4_add(v128_xor(f32x4_mul(f(GRAD2[4].0), dx), sx), v128_xor(f32x4_mul(f(GRAD2[4].1), dy), sy));
            let along = v128_xor(v128_bitselect(dy, dx, bit(2)), sx);
            v128_bitselect(slant, along, bit(4))
        };
        let ease = |t: v128| {
            let k = f32x4_add(f32x4_mul(t, f32x4_sub(f32x4_mul(t, f(6.0)), f(15.0))), f(10.0));
            f32x4_mul(f32x4_mul(f32x4_mul(t, t), t), k)
        };
        let mix = |a: v128, b: v128, t: v128| f32x4_add(a, f32x4_mul(f32x4_sub(b, a), t));
        for ((x, y), out) in x.chunks_exact(4).zip(y.chunks_exact(4)).zip(out.chunks_exact_mut(4)) {
            let (x, y) = (f32x4(x[0], x[1], x[2], x[3]), f32x4(y[0], y[1], y[2], y[3]));
            let (xf, yf) = (f32x4_floor(x), f32x4_floor(y));
            let (x0, y0) = (i32x4_trunc_sat_f32x4(xf), i32x4_trunc_sat_f32x4(yf));
            let (x1, y1) = (i32x4_add(x0, plus), i32x4_add(y0, plus));
            let (fx, fy) = (f32x4_sub(x, xf), f32x4_sub(y, yf));
            let (gx, gy) = (f32x4_sub(fx, one), f32x4_sub(fy, one));
            let (u, v) = (ease(fx), ease(fy));
            let top = mix(pull(hash(x0, y0), fx, fy), pull(hash(x1, y0), gx, fy), u);
            let low = mix(pull(hash(x0, y1), fx, gy), pull(hash(x1, y1), gx, gy), u);
            let r = f32x4_mul(mix(top, low, v), f(1.5));
            out[0] = f32x4_extract_lane::<0>(r);
            out[1] = f32x4_extract_lane::<1>(r);
            out[2] = f32x4_extract_lane::<2>(r);
            out[3] = f32x4_extract_lane::<3>(r);
            done += 4;
        }
    }
    for i in done..out.len() {
        out[i] = noise2(x[i], y[i], seed);
    }
}

const BUNCH: usize = 64;

/// Calls `f` with up to 64 points of a row at a time, in a copy that it may change, and with the
/// places where the results go.
fn in_bunches(x: &[f32], y: &[f32], out: &mut [f32], mut f: impl FnMut(&mut [f32], &mut [f32], &mut [f32])) {
    let (mut px, mut py) = ([0.0f32; BUNCH], [0.0f32; BUNCH]);
    for ((x, y), out) in x.chunks(BUNCH).zip(y.chunks(BUNCH)).zip(out.chunks_mut(BUNCH)) {
        let n = out.len();
        px[..n].copy_from_slice(x);
        py[..n].copy_from_slice(y);
        f(&mut px[..n], &mut py[..n], out);
    }
}

/// [`fbm2`] for a row of points.
pub fn fbm2_many(x: &[f32], y: &[f32], octaves: u32, gain: f32, seed: u32, out: &mut [f32]) {
    let mut v = [0.0f32; BUNCH];
    in_bunches(x, y, out, |x, y, out| {
        out.fill(0.0);
        let (mut amp, mut norm) = (1.0, 0.0);
        for o in 0..octaves {
            noise2_many(x, y, seed.wrapping_add(o * 131), &mut v[..out.len()]);
            out.iter_mut().zip(&v).for_each(|(s, v)| *s += v * amp);
            norm += amp;
            amp *= gain;
            for (x, y) in x.iter_mut().zip(y.iter_mut()) {
                (*x, *y) = (*x * 1.616 + *y * 1.212, -*x * 1.212 + *y * 1.616);
            }
        }
        out.iter_mut().for_each(|s| *s /= norm);
    });
}

/// [`ridged2`] for a row of points.
pub fn ridged2_many(x: &[f32], y: &[f32], octaves: u32, seed: u32, out: &mut [f32]) {
    let mut v = [0.0f32; BUNCH];
    in_bunches(x, y, out, |x, y, out| {
        out.fill(0.0);
        let (mut amp, mut prev) = (0.5, [1.0f32; BUNCH]);
        for o in 0..octaves {
            noise2_many(x, y, seed.wrapping_add(o * 977), &mut v[..out.len()]);
            for ((s, v), prev) in out.iter_mut().zip(&v).zip(&mut prev) {
                let n = 1.0 - v.abs();
                let n = n * n;
                *s += n * amp * *prev;
                *prev = n;
            }
            amp *= 0.5;
            for (x, y) in x.iter_mut().zip(y.iter_mut()) {
                (*x, *y) = (*x * 1.62 + *y * 1.18, -*x * 1.18 + *y * 1.62);
            }
        }
    });
}

/// Distance to the nearest feature point (0 at the point) and that cell's hash.
pub fn worley2(x: f32, y: f32, seed: u32) -> (f32, f32, u32) {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0);
    for j in -1..=1 {
        for i in -1..=1 {
            let h = hash2i(xi + i, yi + j, seed);
            let px = (xi + i) as f32 + (h & 0xFFFF) as f32 / 65535.0;
            let py = (yi + j) as f32 + (h >> 16) as f32 / 65535.0;
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = h;
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2, id)
}

// ---------------------------------------------------------------------------
// Curves and polylines
// ---------------------------------------------------------------------------

pub fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
}

/// Samples a Catmull-Rom curve through `pts`; `u` runs 0..1 over the whole curve.
pub fn curve(pts: &[Vec3], u: f32) -> Vec3 {
    let n = pts.len();
    if n == 1 {
        return pts[0];
    }
    let f = saturate(u) * (n - 1) as f32;
    let i = (f.floor() as usize).min(n - 2);
    let t = f - i as f32;
    let p0 = if i == 0 { pts[0] * 2.0 - pts[1] } else { pts[i - 1] };
    let p3 = if i + 2 >= n { pts[n - 1] * 2.0 - pts[n - 2] } else { pts[i + 2] };
    catmull(p0, pts[i], pts[i + 1], p3, t)
}

/// Smooths a 2D polyline into evenly spaced points.
pub fn smooth_path(pts: &[Vec2], step: f32) -> Vec<Vec2> {
    let v: Vec<Vec3> = pts.iter().map(|p| Vec3::new(p.x, 0.0, p.y)).collect();
    let mut len = 0.0;
    for w in pts.windows(2) {
        len += w[0].distance(w[1]);
    }
    let n = ((len / step).ceil() as usize).max(2);
    (0..=n)
        .map(|i| {
            let p = curve(&v, i as f32 / n as f32);
            Vec2::new(p.x, p.z)
        })
        .collect()
}

/// Closest point on segment `ab`: returns (distance, 0..1 position along it).
#[inline]
pub fn seg_dist2(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let ab = b - a;
    let t = saturate((p - a).dot(ab) / ab.length_squared().max(1e-9));
    ((a + ab * t).distance(p), t)
}

/// Closest approach between two 3D segments, used for sword sweeps.
pub fn seg_seg_dist(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (f32, Vec3) {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.length_squared();
    let e = d2.length_squared();
    let f = d2.dot(r);
    let (s, t);
    if a <= 1e-8 && e <= 1e-8 {
        return (r.length(), p1);
    }
    if a <= 1e-8 {
        s = 0.0;
        t = saturate(f / e);
    } else {
        let c = d1.dot(r);
        if e <= 1e-8 {
            t = 0.0;
            s = saturate(-c / a);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut ss = if denom > 1e-8 { saturate((b * f - c * e) / denom) } else { 0.0 };
            let mut tt = (b * ss + f) / e;
            if tt < 0.0 {
                tt = 0.0;
                ss = saturate(-c / a);
            } else if tt > 1.0 {
                tt = 1.0;
                ss = saturate((b - c) / a);
            }
            s = ss;
            t = tt;
        }
    }
    let c1 = p1 + d1 * s;
    let c2 = p2 + d2 * t;
    (c1.distance(c2), (c1 + c2) * 0.5)
}

// ---------------------------------------------------------------------------
// Packing
// ---------------------------------------------------------------------------

/// f32 to IEEE half, enough for normals and colours (denormals flush to zero).
pub fn f16(x: f32) -> u16 {
    let b = x.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xFF) as i32 - 127 + 15;
    let man = b & 0x007F_FFFF;
    if exp <= 0 {
        sign
    } else if exp >= 31 {
        sign | 0x7BFF
    } else {
        // Round to nearest.
        let v = ((exp as u32) << 10) | (man >> 13);
        sign | (v + ((man >> 12) & 1)).min(0x7BFF) as u16
    }
}

#[inline]
pub fn unorm8(x: f32) -> u8 {
    (saturate(x) * 255.0 + 0.5) as u8
}

#[inline]
pub fn snorm16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// sRGB hex to linear RGB.
pub fn hex(c: u32) -> Vec3 {
    let f = |v: u32| {
        let s = (v & 255) as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(f(c >> 16), f(c >> 8), f(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_round_trip() {
        fn back(h: u16) -> f32 {
            let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
            let e = ((h >> 10) & 31) as i32;
            let m = (h & 1023) as f32 / 1024.0;
            if e == 0 {
                0.0
            } else {
                s * (1.0 + m) * 2f32.powi(e - 15)
            }
        }
        for x in [0.0f32, 1.0, -1.0, 0.5, 0.333, -0.721, 12.5, 600.25, 0.01] {
            assert!((back(f16(x)) - x).abs() <= x.abs() * 0.001 + 1e-4, "{x}");
        }
    }

    #[test]
    fn yaw_and_direction_agree() {
        for i in 0..16 {
            let a = wrap_angle(i as f32 * 0.4);
            assert!(wrap_angle(dir_yaw(yaw_dir(a)) - a).abs() < 1e-4);
            // The model's -Z axis must land on the same direction.
            let v = Quat::from_rotation_y(a) * Vec3::NEG_Z;
            assert!(v.distance(yaw_dir(a)) < 1e-4);
        }
    }

    #[test]
    fn noise_is_bounded_and_deterministic() {
        for i in 0..2000 {
            let (x, y) = (i as f32 * 0.37, i as f32 * -0.21);
            assert!(noise2(x, y, 5).abs() <= 1.3);
            assert_eq!(noise2(x, y, 5), noise2(x, y, 5));
        }
    }

    #[test]
    fn segments_cross() {
        let (d, _) = seg_seg_dist(Vec3::NEG_X, Vec3::X, Vec3::NEG_Y, Vec3::Y);
        assert!(d < 1e-5);
        let (d, _) = seg_seg_dist(Vec3::NEG_X, Vec3::X, Vec3::new(0.0, 2.0, -1.0), Vec3::new(0.0, 2.0, 1.0));
        assert!((d - 2.0).abs() < 1e-5);
    }
}
