//! Landmarks of the wilderness and what stands by the road: the Spire, the falls, the shrine
//! under the old cherry, the wolves' cave and the goblins' camp. Fronts face +Z.

use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use crate::terrain::Terrain;
use crate::town::*;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn tip(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

pub const BONE: u32 = 0xe6dcc3;
const POLE: u32 = 0xa87848;
const ROPE: u32 = 0xf0e0b8;
const BLOOD: u32 = 0xc23b2e;
const RUNE: u32 = 0x7fd0ff;
/// Rock of the valley, the same as the boulders.
const CRAG: u32 = 0xd9dcea;
const HIDES: [u32; 5] = [0xc99a66, 0xb07c4e, 0xd8b484, 0x9a6640, 0xbf8d5c];

fn glow(c: u32, k: f32) -> Mat {
    Mat { emissive: k, ..Mat::hex(c, layer::NONE, 0.4) }
}

impl Builder {
    /// A rough block round the origin: a box whose faces have each slipped a little, with its
    /// corners struck off. Whatever faces the sky grows moss.
    pub fn slab(&mut self, half: Vec3, seed: u64, color: u32, moss: bool) {
        let mut r = Rng::new(seed);
        let mut cuts = vec![];
        for (axis, h) in [(Vec3::X, half.x), (Vec3::Y, half.y), (Vec3::Z, half.z)] {
            for s in [-1.0f32, 1.0] {
                let n = (axis * s + v3(r.s(), r.s(), r.s()) * 0.11).normalize();
                cuts.push((n, h * r.range(0.92, 1.0)));
            }
        }
        for i in 0..8 {
            let side = |bit: i32| if i & bit == 0 { -1.0f32 } else { 1.0 };
            let c = v3(side(1), side(2), side(4));
            let n = (c + v3(r.s(), r.s(), r.s()) * 0.45).normalize();
            cuts.push((n, n.dot(c * half) * r.range(0.78, 0.94)));
        }
        let tone: Vec<f32> = (0..16).map(|_| r.range(0.86, 1.10)).collect();
        let xf = Mat3::from_mat4(self.xf);
        let base = Mat::hex(color, layer::ROCK, 0.92).model(model::ROUGH);
        let from = self.mesh.verts.len();
        self.hewn_worn(&cuts, half.min_element() * 0.09, &|i, n, edge| {
            let up = (xf * n).normalize().y;
            if edge { base.tint(if up > 0.1 { 1.26 } else { 1.05 }) } else { base.tint(tone[i % 16]) }
        });
        if moss {
            cuts.retain(|c| (xf * c.0).normalize().y > 0.80);
            self.moss(from, &cuts);
        }
    }

    /// A crooked stick, bark still on in places.
    fn stick(&mut self, a: Vec3, b: Vec3, r: f32, seed: u64) {
        let mut g = Rng::new(seed);
        let l = a.distance(b);
        let mut bend = |t: f32| a.lerp(b, t) + g.unit3() * l * 0.018;
        let pts = [a, bend(0.33), bend(0.67), b];
        self.tube(&pts, &[r * 1.12, r, r * 0.96, r * 0.84], 6, 1.0, Vec3::X, true);
    }

    /// Rope wound round a post along `d`.
    fn lashing(&mut self, at: Vec3, d: Vec3, r: f32, turns: i32) {
        self.with(paint(ROPE));
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let n = turns * 8;
        let pts: Vec<Vec3> = (0..=n).map(|i| {
            let a = i as f32 / 8.0 * TAU;
            at + (u * a.cos() + v * a.sin()) * r + d * (i as f32 / n as f32 - 0.5) * turns as f32 * 0.045
        }).collect();
        self.tube(&pts, &vec![0.026; pts.len()], 4, 1.0, d, true);
    }

    /// The skull of something with teeth, looking along +Z, `s` times as big as a wolf's.
    fn skull(&mut self, s: f32, horns: bool) {
        let bone = |k: f32| paint(BONE).tint(k);
        let dark = paint(0x2a1f26);
        self.push(Mat4::from_scale(Vec3::splat(s)));
        // Braincase, then a long flat muzzle with a ridge along it.
        self.with(bone(1.0));
        self.blob(2, |d| v3(d.x * 0.108, d.y * if d.y < 0.0 { 0.070 } else { 0.092 } + 0.012, d.z * 0.125 - 0.030));
        let ring = |z: f32, w: f32, top: f32, low: f32| [v3(0.0, top, z), v3(-w * 0.62, top - (top - low) * 0.20, z), v3(-w, low + (top - low) * 0.34, z), v3(-w * 0.80, low, z), v3(w * 0.80, low, z), v3(w, low + (top - low) * 0.34, z), v3(w * 0.62, top - (top - low) * 0.20, z)];
        let rings = [ring(0.02, 0.098, 0.082, -0.050), ring(0.115, 0.076, 0.056, -0.052), ring(0.215, 0.056, 0.026, -0.056), ring(0.305, 0.047, 0.010, -0.056), ring(0.335, 0.030, -0.012, -0.052)];
        for w in rings.windows(2) {
            for i in 0..7 {
                let k = (i + 1) % 7;
                self.with(bone([1.08, 0.96, 0.84, 0.76, 0.84, 0.96, 1.08][i]));
                self.quad(w[0][i], w[0][k], w[1][k], w[1][i]);
            }
        }
        self.with(bone(0.9));
        self.facet(&rings[4], Vec3::Z);
        for x in [-1.0f32, 1.0] {
            // Sockets under a frowning brow, and the arch of the cheek.
            self.with(dark);
            self.blob(1, |d| v3(x * 0.062, 0.030, 0.072) + Quat::from_rotation_z(x * 0.45) * (d * v3(0.040, 0.028, 0.040)));
            self.blob(1, |d| v3(x * 0.017, -0.006, 0.322) + Quat::from_rotation_z(x * -0.5) * (d * v3(0.010, 0.018, 0.016)));
            self.with(bone(1.06));
            self.tube(&[v3(x * 0.012, 0.050, 0.118), v3(x * 0.058, 0.070, 0.098), v3(x * 0.104, 0.082, 0.040), v3(x * 0.112, 0.060, -0.030)], &[0.010, 0.019, 0.019, 0.006], 6, 1.0, Vec3::Y, true);
            self.tube(&[v3(x * 0.066, -0.022, 0.135), v3(x * 0.118, -0.018, 0.070), v3(x * 0.128, -0.006, 0.000), v3(x * 0.096, 0.002, -0.066)], &[0.013, 0.017, 0.016, 0.010], 6, 1.0, Vec3::Y, true);
        }
        self.with(paint(0xfff8e6));
        for x in [-1.0f32, 1.0] {
            for (z, l, w) in [(0.300f32, 0.105f32, 0.017f32), (0.258, 0.046, 0.013), (0.214, 0.050, 0.014), (0.168, 0.054, 0.016), (0.120, 0.050, 0.016)] {
                let a = v3(x * lerp(0.064, 0.036, (z - 0.12) / 0.18), -0.050, z);
                self.tube(&[a, a - Vec3::Y * l * 0.6, a - Vec3::Y * l - Vec3::Z * l * 0.25], &[w, w * 0.75, 0.001], 5, 1.0, Vec3::Z, false);
            }
        }
        if horns {
            for x in [-1.0f32, 1.0] {
                self.with(paint(0x6b5648));
                self.tube(&[v3(x * 0.085, 0.070, -0.035), v3(x * 0.17, 0.115, -0.055), v3(x * 0.245, 0.20, -0.030), v3(x * 0.255, 0.31, 0.030), v3(x * 0.215, 0.40, 0.085)], &[0.034, 0.032, 0.025, 0.014, 0.001], 7, 1.0, Vec3::Z, true);
                self.with(bone(0.9));
                self.blob(1, |d| v3(x * 0.088, 0.070, -0.036) + d * v3(0.038, 0.030, 0.038));
            }
        }
        self.pop();
    }

    /// A ragged strip of cloth hanging from two corners.
    fn rag(&mut self, a: Vec3, b: Vec3, len: f32, c: u32, seed: u64) {
        let mut r = Rng::new(seed);
        let n = 5;
        let out = (b - a).cross(Vec3::Y).normalize_or(Vec3::Z) * -1.0;
        let ends: Vec<f32> = (0..=n).map(|i| len * if i % 2 == 0 { r.range(0.92, 1.0) } else { r.range(0.62, 0.82) }).collect();
        let at = |i: usize, t: f32| a.lerp(b, i as f32 / n as f32) - Vec3::Y * ends[i] * t + out * (i as f32 * 1.9 + t * 2.4).sin() * 0.05 * t;
        self.with(cloth(c));
        for i in 0..n {
            for j in 0..3 {
                let (t0, t1) = (j as f32 / 3.0, (j + 1) as f32 / 3.0);
                let q = [at(i, t1), at(i + 1, t1), at(i + 1, t0), at(i, t0)];
                let v0 = self.mesh.verts.len();
                self.quad(q[0], q[1], q[2], q[3]);
                let e = out * 0.012;
                self.quad(q[1] - e, q[0] - e, q[3] - e, q[2] - e);
                for (k, v) in self.mesh.verts[v0..].iter_mut().enumerate() {
                    let t = if [true, true, false, false][k % 4] { t1 } else { t0 };
                    v.normal[3] = snorm16(t * 0.22);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- The Spire

/// The thing in the north-east nobody has a name for: a nine-sided needle, 420 m high, broken
/// three quarters up. Its point still hangs over the break, and round it a ring in pieces.
pub fn spire() -> Mesh {
    const N: usize = 9;
    let mut b = Builder::new();
    let mut r = Rng::new(77);
    let hull = |k: f32| Mat::hex(0xdfe9fb, layer::NONE, 0.7).tint(k);
    let dark = |k: f32| Mat::hex(0xa3b8e2, layer::NONE, 0.7).tint(k);
    // Height and radius, from the roots to the break.
    let rings = [
        (-70.0f32, 52.0f32), (-10.0, 39.0), (26.0, 31.0), (70.0, 25.5), (72.0, 29.0), (80.0, 29.0), (82.0, 24.5), (160.0, 19.5),
        (162.0, 23.0), (169.0, 23.0), (171.0, 18.5), (246.0, 14.5), (248.0, 17.5), (254.0, 17.5), (256.0, 13.5), (316.0, 10.5),
    ];
    let radius = |y: f32| {
        let i = rings.windows(2).position(|w| y <= w[1].0).unwrap_or(rings.len() - 2);
        let (p, q) = (rings[i], rings[i + 1]);
        lerp(p.1, q.1, saturate((y - p.0) / (q.0 - p.0)))
    };
    let at = |i: f32, y: f32, k: f32| {
        let a = i / N as f32 * TAU + y * 0.0016;
        v3(a.cos() * radius(y) * k, y, a.sin() * radius(y) * k)
    };
    for w in rings.windows(2) {
        let (y0, y1) = (w[0].0, w[1].0);
        let tall = y1 - y0 > 20.0;
        for i in 0..N {
            let f = i as f32;
            let k = [1.0, 0.92, 1.06, 0.90, 1.02, 0.95, 1.08, 0.93, 0.99][i];
            b.with(if tall { dark(k * 1.1) } else { hull(k * 1.15) });
            b.quad(at(f + 1.0, y0, 1.0), at(f, y0, 1.0), at(f, y1, 1.0), at(f + 1.0, y1, 1.0));
            if tall {
                // Pale ribs up the corners.
                b.with(hull(1.12));
                let out = v3(at(f, y0, 1.0).x, 0.0, at(f, y0, 1.0).z).normalize();
                b.beam(at(f, y0, 1.0), at(f, y1, 1.0), 3.4, 3.4, out, 0.0);
            }
        }
    }
    // Lights in the wall, most of them long gone out.
    for (y0, rows, h) in [(30.0f32, 2, 11.0f32), (90.0, 3, 13.0), (180.0, 3, 12.0), (264.0, 2, 11.0)] {
        for j in 0..rows {
            for i in 0..N {
                if r.chance(0.30) {
                    continue;
                }
                let lit = r.chance(0.62);
                let y = y0 + j as f32 * (h * 1.65);
                let (p, q) = (at(i as f32 + 0.5, y, 0.95), at(i as f32 + 0.5, y + h, 0.95));
                let out = v3(p.x, 0.0, p.z).normalize();
                b.with(hull(1.2));
                b.beam(p - Vec3::Y * 1.0, q + Vec3::Y * 1.0, 4.2, 1.0, out, 0.0);
                b.with(if lit { glow(RUNE, 2.2) } else { dark(0.42) });
                b.beam(p, q, 2.3, 1.7, out, 0.0);
            }
        }
    }
    // The crack that brought it down still shines.
    let mut last = at(2.35, 188.0, 0.97);
    for k in 1..=9 {
        let y = 188.0 + k as f32 * 14.4;
        let next = at(2.45 + r.s() * 0.30, y, 0.98);
        let out = v3(next.x, 0.0, next.z).normalize();
        b.with(glow(0x9fe4ff, 2.6));
        b.beam(last, next, 0.9 + k as f32 * 0.28, 1.6, out, 0.0);
        last = next;
    }
    // Broken edge, with the light of whatever is inside.
    for i in 0..N {
        let f = i as f32;
        let (p, q) = (at(f, 316.0, 1.06), at(f + 1.0, 316.0, 1.06));
        let top = at(f + r.range(0.3, 0.7), 316.0, r.range(0.80, 1.0)) + Vec3::Y * r.range(7.0, 34.0);
        b.with(hull(r.range(0.95, 1.15)));
        b.tri3(q, p, top);
        b.with(dark(0.7));
        b.tri3(p * v3(0.9, 1.0, 0.9), q * v3(0.9, 1.0, 0.9), top);
    }
    b.with(glow(0x9fe4ff, 2.4));
    b.lathe(&[(6.0, 306.0), (4.2, 322.0), (1.2, 338.0), (0.0, 352.0)], 9, true);
    // The point.
    b.at(v3(7.0, 368.0, -3.0), tip(-0.13) * Quat::from_rotation_x(0.07));
    b.with(hull(1.06));
    b.lathe(&[(0.0, -25.0), (3.6, -14.0), (9.8, 0.0), (8.2, 3.0), (5.0, 36.0), (0.0, 74.0)], N as u32, true);
    b.with(glow(0x9fe4ff, 2.2));
    for a in 0..3 {
        b.at(Vec3::ZERO, turn(a as f32 * TAU / 3.0 + 0.4));
        b.beam(v3(0.0, 8.0, 7.6), v3(0.0, 40.0, 4.4), 1.3, 1.0, Vec3::Z, 0.0);
        b.pop();
    }
    b.pop();
    for i in 0..15u64 {
        let a = i as f32 * 2.4;
        let q = r.range(8.0, 27.0);
        b.at(v3(a.cos() * q, 322.0 + r.f() * 50.0, a.sin() * q), Quat::from_euler(glam::EulerRot::XYZ, r.f() * 3.0, r.f() * 3.0, r.f() * 3.0));
        let s = r.range(1.4, 4.4);
        b.slab(v3(s, s * 0.7, s * 0.55), 300 + i, 0xe6edfb, false);
        b.pop();
    }
    // The ring, once whole.
    let slots = 44;
    b.at(v3(0.0, 212.0, 0.0), tip(0.20) * Quat::from_rotation_x(0.13));
    for i in 0..slots {
        if [6, 7, 18, 19, 20, 31, 38, 39].contains(&i) {
            continue;
        }
        let frayed = [5, 8, 17, 21, 30, 32, 37, 40].contains(&i);
        let k = if frayed { 1.0 } else { 0.0 };
        let q = 68.0 + k * r.range(1.0, 7.0);
        b.at(Vec3::ZERO, turn(i as f32 / slots as f32 * TAU));
        b.at(v3(0.0, k * r.s() * 6.0, q), Quat::from_euler(glam::EulerRot::XYZ, k * r.s() * 0.4, k * r.s() * 0.3, k * r.s() * 0.4));
        let w = q * TAU / slots as f32 * 0.5 - 0.12;
        b.with(hull(r.range(0.98, 1.12)));
        b.cube(Vec3::ZERO, v3(w, 5.2, 2.6), 0.5);
        b.with(dark(1.0));
        b.cube(Vec3::ZERO, v3(w, 3.4, 3.2), 0.0);
        if !frayed {
            b.with(glow(RUNE, 2.2));
            for s in [-1.0f32, 1.0] {
                b.cube(v3(0.0, 0.0, s * 3.3), v3(0.45, 2.2, 0.2), 0.0);
                b.cube(v3(if i % 2 == 0 { 1.2 } else { -1.2 }, if i % 3 == 0 { 1.4 } else { -0.8 }, s * 3.3), v3(1.0, 0.42, 0.2), 0.0);
            }
        }
        b.pop();
        b.pop();
    }
    b.pop();
    // Roots.
    for i in 0..4 {
        b.at(Vec3::ZERO, turn(0.5 + i as f32 * TAU / 4.0));
        b.with(hull(0.98));
        b.prism(&[v2(20.0, -70.0), v2(104.0, -70.0), v2(68.0, 2.0), v2(47.0, 50.0), v2(34.0, 104.0), v2(24.0, 138.0)], -3.2, 3.2);
        b.pop();
    }
    b.finish()
}

// ---------------------------------------------------------------- Falling water

/// Height of the cliff behind the pool, by the distance from the middle of the pool.
pub fn cliff(r: f32) -> f32 {
    let step = |a: f32, b: f32| smoothstep(a, b, r);
    -0.8 + 15.8 * step(21.5, 25.5) + 1.2 * step(25.5, 32.0) + 15.8 * step(32.0, 36.0) + 1.2 * step(36.0, 42.0) + 15.8 * step(42.0, 46.0)
}

/// Water in the air: a sheet along `path`, given as the middle and half the width.
fn sheet(b: &mut Builder, path: &[(Vec3, f32)], bulge: f32, slip: f32) {
    let cols = 8;
    let mut v = slip;
    let mut last: Vec<u32> = vec![];
    for (i, &(p, w)) in path.iter().enumerate() {
        if i > 0 {
            v += p.distance(path[i - 1].0);
        }
        let d = (path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::NEG_Y);
        let n = d.cross(Vec3::X).normalize_or(Vec3::Z);
        let n = if n.y < -0.2 || n.z < 0.0 { -n } else { n };
        let cur: Vec<u32> = (0..=cols)
            .map(|j| {
                let u = j as f32 / cols as f32 * 2.0 - 1.0;
                // How far from the torn edge.
                b.ao = saturate((1.0 - u.abs()) * 2.6);
                b.vert(p + Vec3::X * u * w + n * bulge * (1.0 - u * u), (n + Vec3::X * u * 0.5).normalize(), v2(u * w + slip, v))
            })
            .collect();
        if i > 0 {
            for j in 0..cols {
                b.quad_idx(last[j], cur[j], cur[j + 1], last[j + 1]);
            }
        }
        last = cur;
    }
    b.ao = 1.0;
}

fn water() -> Mat {
    Mat { color: Vec3::ONE, layer: layer::FALLS, model: model::STANDARD, rough: 0.6, metal: 0.0, emissive: 0.25 }
}

/// The brook on top of the cliff, seen from the middle of the pool (north is up).
pub const BROOK: [Vec2; 4] = [Vec2::new(-29.0, -87.0), Vec2::new(-17.0, -74.0), Vec2::new(-4.0, -61.0), Vec2::new(0.0, -46.0)];

/// The falls, 48 m in three steps. The origin is the middle of the pool; the cliff is north.
pub fn falls() -> Model {
    let mut b = Builder::new();
    b.with(water());
    let z = |r: f32| -r;
    let p = |x: f32, y: f32, r: f32| v3(x, y, z(r));
    // The brook on top, then lip, fall and ledge three times over.
    let main = [
        (p(-29.0, 48.4, 88.0), 5.0), (p(-17.0, 48.3, 74.0), 5.0), (p(-4.0, 48.2, 61.0), 4.8), (p(0.0, 48.15, 47.5), 4.2),
        (p(0.0, 47.5, 44.8), 4.4), (p(0.0, 45.2, 42.8), 4.5), (p(0.0, 40.0, 41.6), 4.8), (p(0.0, 32.4, 41.0), 5.4),
        (p(-0.4, 32.25, 38.6), 6.2), (p(-0.6, 32.2, 36.6), 6.2),
        (p(-0.6, 31.4, 34.6), 6.0), (p(-0.6, 28.8, 32.8), 6.1), (p(-0.6, 23.0, 31.6), 6.4), (p(-0.6, 15.6, 31.0), 7.0),
        (p(0.2, 15.35, 28.6), 8.0), (p(0.4, 15.3, 26.4), 8.0),
        (p(0.4, 14.5, 24.2), 7.8), (p(0.4, 12.0, 22.4), 7.9), (p(0.4, 6.0, 21.2), 8.3), (p(0.4, -0.4, 20.6), 9.0),
    ];
    sheet(&mut b, &main, 0.5, 0.0);
    // Thinner threads beside it.
    for (x, w, k) in [(-8.8f32, 1.1f32, 0.6f32), (10.2, 1.5, 0.2), (12.9, 0.6, 0.8)] {
        sheet(&mut b, &[(p(x, 15.4, 27.0), w), (p(x, 14.6, 24.6 + k), w), (p(x, 11.0, 22.9 + k), w), (p(x, -0.3, 22.0 + k), w * 1.3)], 0.25, x * 7.0);
    }
    let leafy = b.finish();

    let mut b = Builder::new();
    // Rocks at both sides and in the current.
    let mut n = 0;
    let mut block = |b: &mut Builder, x: f32, y: f32, r: f32, half: Vec3, lean: f32, yaw: f32| {
        n += 1;
        b.at(p(x, y, r), turn(yaw) * tip(lean));
        b.slab(half, 900 + n, CRAG, true);
        b.pop();
    };
    for (foot, r0, w) in [(0.0f32, 25.0f32, 9.6f32), (15.6, 35.6, 7.6), (32.0, 45.6, 5.6)] {
        for s in [-1.0f32, 1.0] {
            let k = if s > 0.0 { 1.0 } else { 0.8 };
            block(&mut b, s * (w + 3.4), foot + 6.2, r0, v3(2.8, 9.6 * k, 2.6), s * -0.05, 0.2 * s);
            block(&mut b, s * (w + 8.0), foot + 4.6, r0 + 1.4, v3(3.2, 9.8 * (1.7 - k), 2.8), s * 0.04, -0.3 * s);
            block(&mut b, s * (w + 1.2), foot + 0.6, r0 - 4.2, v3(1.7, 1.9, 1.5), s * 0.2, 0.7);
        }
    }
    // In the way of the water.
    block(&mut b, -3.4, 15.4, 26.0, v3(1.3, 1.6, 1.6), 0.15, 0.4);
    block(&mut b, 5.0, 15.2, 25.6, v3(1.0, 1.3, 1.4), -0.10, 1.1);
    block(&mut b, 2.2, 32.4, 36.0, v3(1.1, 1.4, 1.4), 0.12, 0.8);
    block(&mut b, -2.6, 48.6, 46.6, v3(0.9, 1.1, 1.1), -0.1, 0.3);
    block(&mut b, -9.0, 0.2, 18.6, v3(2.2, 1.6, 1.8), 0.1, 0.9);
    block(&mut b, 11.4, 0.0, 17.4, v3(2.6, 1.9, 2.0), -0.12, 0.2);
    block(&mut b, 14.6, 0.0, 13.0, v3(1.4, 1.2, 1.3), 0.12, 1.4);
    // Foam where it lands.
    let mut r = Rng::new(5);
    for (y, at, w, k) in [(-0.1f32, 19.8f32, 9.0f32, 1.0f32), (15.3, 30.2, 6.6, 0.62), (32.1, 40.2, 5.0, 0.52)] {
        for i in 0..(w * 2.2) as i32 {
            let x = lerp(-w, w, (i as f32 + r.f()) / (w * 2.2).floor());
            let s = k * r.range(0.7, 1.5) * (1.0 - 0.45 * (x / w).powi(2));
            let c = p(x, y, at - r.f() * 1.5 * k);
            b.with(Mat { emissive: 0.30, ..Mat::hex(0xf4fbff, layer::NONE, 0.9) });
            b.blob(1, |d| c + d * v3(s, s * 0.72, s * 0.9));
        }
    }
    let solid = b.finish();
    Model { name: "falls", lods: vec![(Part { solid, leafy }, 1500.0)], impostor: 0.0, shell: false }
}

/// A brook tumbling down a mountainside from `from`, always the steepest way, laid on the
/// ground. Returns where it starts, too.
pub fn cascade(t: &Terrain, from: Vec2, len: f32, w: f32) -> (Vec3, Mesh) {
    let origin = t.at(from);
    let fall = |p: Vec2| {
        let e = 5.0;
        -v2(t.height(p.x + e, p.y) - t.height(p.x - e, p.y), t.height(p.x, p.y + e) - t.height(p.x, p.y - e)) / (2.0 * e)
    };
    let mut p = from;
    let mut d = fall(p).normalize_or(Vec2::Y);
    let mut line = vec![(p, d)];
    let step = 3.0;
    for _ in 0..(len / step) as i32 {
        let g = fall(p);
        if g.length() < 0.16 || t.height(p.x, p.y) < 24.0 {
            break;
        }
        d = (d * 1.2 + g.normalize()).normalize();
        p += d * step;
        line.push((p, d));
    }
    let mut b = Builder::new();
    b.with(Mat { emissive: 0.0, ..water() });
    let n = line.len();
    let cols = 4;
    let mut last: Vec<u32> = vec![];
    for (i, &(p, d)) in line.iter().enumerate() {
        let k = i as f32 / (n - 1).max(1) as f32;
        let half = w * lerp(0.35, 1.0, k.sqrt()) * (1.0 + 0.45 * noise2(i as f32 * 0.23, 3.0, 71)) * smoothstep(0.0, 0.03, k);
        let side = d.perp();
        let cur: Vec<u32> = (0..=cols)
            .map(|j| {
                let u = j as f32 / cols as f32 * 2.0 - 1.0;
                let q = p + side * u * half;
                b.ao = saturate((1.0 - u.abs()) * 2.4) * smoothstep(1.0, 0.93, k);
                b.vert(v3(q.x, t.height(q.x, q.y) + 0.8 + 0.5 * (1.0 - u * u), q.y) - origin, t.normal(q.x, q.y), v2(u * half, i as f32 * step * 1.3))
            })
            .collect();
        if i > 0 {
            for j in 0..cols {
                b.quad_idx(last[j], last[j + 1], cur[j + 1], cur[j]);
            }
        }
        last = cur;
    }
    b.ao = 1.0;
    (origin, b.finish())
}

// ---------------------------------------------------------------- Under the old cherry

/// Straw rope with paper strips, tied round something `r` thick at the origin.
pub fn sacred_rope(r: f32) -> Mesh {
    let mut b = Builder::new();
    let n = 84;
    let ring = |i: f32| {
        let a = i / n as f32 * TAU;
        (a, v3(a.cos(), 0.0, a.sin()), 0.10 * (a * 5.0).cos())
    };
    for s in 0..2 {
        b.with(paint(if s == 0 { 0xe8d29a } else { 0xd2b878 }));
        let pts: Vec<Vec3> = (0..=n).map(|i| {
            let (_, d, y) = ring(i as f32);
            let q = i as f32 / n as f32 * TAU * 15.0 + s as f32 * PI;
            d * (r + 0.13 + 0.10 * q.cos()) + Vec3::Y * (y + 0.10 * q.sin())
        }).collect();
        b.tube(&pts, &vec![0.125; pts.len()], 6, 1.0, Vec3::Y, false);
    }
    for i in 0..10 {
        let (a, d, y) = ring((i as f32 + 0.5) / 10.0 * n as f32);
        b.at(d * (r + 0.30) + Vec3::Y * (y - 0.12), turn(PI / 2.0 - a));
        if i % 2 == 0 {
            // Paper, folded in lightning.
            b.with(Mat { emissive: 0.25, ..paint(0xfdfdff) });
            for k in 0..4 {
                let x = if k % 2 == 0 { -0.09 } else { 0.09 };
                let (y0, y1) = (-0.30 * k as f32, -0.30 * k as f32 - 0.36);
                let q = [v3(x - 0.13, y1, 0.03 * k as f32), v3(x + 0.13, y1, 0.03 * k as f32), v3(x + 0.13, y0, 0.03 * k as f32), v3(x - 0.13, y0, 0.03 * k as f32)];
                b.quad(q[0], q[1], q[2], q[3]);
                b.quad(q[1], q[0], q[3], q[2]);
            }
        } else {
            b.with(paint(0xe8d29a));
            b.lathe(&[(0.0, -0.62), (0.13, -0.60), (0.06, -0.14), (0.09, -0.08), (0.05, 0.02)], 7, false);
        }
        b.pop();
    }
    b.finish()
}

/// Lantern of stone with a light in its window.
fn stone_lantern(b: &mut Builder, at: Vec3) {
    b.at(at, Quat::IDENTITY);
    b.with(paint(0xb9b4bf));
    b.lathe(&[(0.34, -0.2), (0.34, 0.12), (0.17, 0.20), (0.15, 0.92), (0.30, 1.04), (0.30, 1.14)], 6, true);
    b.with(lamp_glass(6.0));
    b.lathe(&[(0.17, 1.14), (0.17, 1.44)], 6, true);
    b.with(paint(0xd8d4dc));
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        b.beam(v3(a.cos() * 0.19, 1.12, a.sin() * 0.19), v3(a.cos() * 0.19, 1.46, a.sin() * 0.19), 0.06, 0.06, Vec3::X, 0.0);
    }
    b.lathe(&[(0.0, 1.43), (0.46, 1.44), (0.50, 1.50), (0.20, 1.70), (0.09, 1.76), (0.11, 1.88), (0.0, 1.98)], 6, true);
    b.pop();
}

/// The little shrine under the cherry, with its lanterns and steps down to the water.
pub fn cherry_shrine() -> Mesh {
    let mut b = Builder::new();
    let red = paint(0xd8432f);
    let gold = paint(0xffd76a);
    b.with(stone_mat(ASHLAR));
    b.cube(v3(0.0, -0.05, 0.0), v3(1.55, 0.35, 1.35), 0.05);
    b.cube(v3(0.0, 0.42, -0.15), v3(1.25, 0.14, 1.05), 0.04);
    b.cube(v3(0.0, 0.0, 1.62), v3(0.8, 0.12, 0.35), 0.03);
    // Body.
    b.with(limewash(0xfff6e6));
    b.cube(v3(0.0, 1.28, -0.25), v3(0.78, 0.72, 0.62), 0.0);
    b.with(red);
    for x in [-0.86f32, 0.86] {
        for z in [-0.92f32, 0.44] {
            b.timber(v3(x, 0.55, z), v3(x, 2.05, z), 0.15);
        }
        b.timber(v3(x, 0.72, -1.0), v3(x, 0.72, 0.62), 0.11);
        b.timber(v3(x, 1.98, -1.05), v3(x, 1.98, 0.66), 0.13);
    }
    for (y, z) in [(0.72f32, 0.44f32), (1.98, 0.44), (1.98, -0.92)] {
        b.timber(v3(-1.0, y, z), v3(1.0, y, z), 0.12);
    }
    // Doors, half open on a warm light.
    b.with(glow(0xffc46a, 1.7));
    b.quad(v3(-0.44, 0.76, 0.375), v3(0.44, 0.76, 0.375), v3(0.44, 1.78, 0.375), v3(-0.44, 1.78, 0.375));
    for s in [-1.0f32, 1.0] {
        b.at(v3(s * 0.46, 0.0, 0.39), turn(s * 0.95));
        b.with(beam_mat(WOOD));
        for i in 0..4 {
            b.beam(v3(-s * (0.05 + i as f32 * 0.11), 0.76, 0.0), v3(-s * (0.05 + i as f32 * 0.11), 1.78, 0.0), 0.035, 0.03, Vec3::Z, 0.0);
        }
        for y in [0.80, 1.28, 1.74] {
            b.beam(v3(0.0, y, 0.0), v3(-s * 0.42, y, 0.0), 0.05, 0.04, Vec3::Z, 0.0);
        }
        b.with(gold);
        b.cube(v3(-s * 0.36, 1.26, 0.03), v3(0.03, 0.05, 0.02), 0.0);
        b.pop();
    }
    let roof = Roof { w: 2.0, d: 1.9, y: 2.06, rise: 0.92, over: 0.50, curve: 0.46, kick: 0.26, hip: 0.0, color: 0x3f7f8c, wall: Some(limewash(0xfff6e6)) };
    b.at(v3(0.0, 0.0, -0.24), Quat::IDENTITY);
    b.swept(&roof);
    b.with(gold);
    for s in [-1.0f32, 1.0] {
        for k in [-1.0f32, 1.0] {
            let y = 2.06 + 0.92 + 0.26;
            b.beam(v3(s * 1.46, y, 0.0), v3(s * 1.62, y + 0.62, k * 0.34), 0.09, 0.06, Vec3::X, 0.0);
        }
    }
    b.pop();
    // Offering box and rope.
    b.with(beam_mat(WOOD));
    b.cube(v3(0.0, 0.76, 0.92), v3(0.42, 0.20, 0.20), 0.02);
    b.with(paint(0x3a2620));
    for i in 0..5 {
        b.cube(v3(-0.30 + i as f32 * 0.15, 0.965, 0.92), v3(0.045, 0.008, 0.17), 0.0);
    }
    b.with(paint(0xe8d29a));
    let sag: Vec<Vec3> = (0..=12).map(|i| i as f32 / 12.0 * 2.0 - 1.0).map(|u| v3(u * 0.92, 1.80 + 0.16 * u * u, 0.58)).collect();
    b.tube(&sag, &[0.07; 13], 6, 1.0, Vec3::Y, true);
    for x in [-0.45f32, 0.0, 0.45] {
        b.with(Mat { emissive: 0.25, ..paint(0xfdfdff) });
        for k in 0..3 {
            let q = v3(x + if k % 2 == 0 { -0.03 } else { 0.03 }, 1.72 - 0.11 * k as f32, 0.62);
            b.cube(q, v3(0.045, 0.065, 0.004), 0.0);
        }
    }
    for x in [-2.0f32, 2.0] {
        stone_lantern(&mut b, v3(x, 0.0, 1.7));
    }
    // Steps down to the shore.
    let mut r = Rng::new(3);
    for i in 0..9 {
        let z = 3.0 + i as f32 * 1.25;
        let y = -0.02 - 3.3 * smoothstep(6.0, 15.5, z);
        b.at(v3(r.s() * 0.18, y, z), turn(r.s() * 0.12));
        b.slab(v3(0.95, 0.20, 0.50), 40 + i as u64, 0xe8e6ea, false);
        b.pop();
    }
    b.finish()
}

/// The red gate standing in the lake before the island. The origin is at the water.
pub fn torii() -> Mesh {
    let mut b = Builder::new();
    let red = paint(0xe04a32);
    let black = paint(0x2e2a3a);
    for s in [-1.0f32, 1.0] {
        let (foot, top) = (v3(s * 3.1, -4.5, 0.0), v3(s * 2.72, 6.6, 0.0));
        b.with(red);
        b.cylinder(foot, top, 0.44, 0.36, 14, false);
        b.with(black);
        b.cylinder(foot, foot.lerp(top, 0.48), 0.53, 0.50, 14, true);
        // The smaller legs that keep it standing in the mud.
        for z in [-1.0f32, 1.0] {
            b.with(red);
            b.cylinder(v3(s * 3.02, -4.5, z * 2.0), v3(s * 2.96, 2.5, z * 1.7), 0.22, 0.20, 10, false);
            b.with(black);
            b.lathe_at(v3(s * 2.96, 2.5, z * 1.7), &[(0.29, 0.0), (0.29, 0.10), (0.0, 0.26)], 10);
        }
        b.with(red);
        b.beam(v3(s * 2.98, 1.7, -2.1), v3(s * 2.98, 1.7, 2.1), 0.20, 0.34, Vec3::Y, 0.02);
    }
    b.with(red);
    b.beam(v3(-3.9, 5.0, 0.0), v3(3.9, 5.0, 0.0), 0.30, 0.52, Vec3::Y, 0.03);
    b.with(paint(0xffd76a));
    b.cube(v3(0.0, 5.68, 0.0), v3(0.42, 0.42, 0.10), 0.02);
    b.with(black);
    b.cube(v3(0.0, 5.68, 0.0), v3(0.30, 0.32, 0.13), 0.0);
    b.with(paint(0xffd76a));
    for s in [-1.0f32, 1.0] {
        // A waning moon.
        b.at(v3(0.0, 5.68, 0.0), if s > 0.0 { Quat::IDENTITY } else { turn(PI) });
        let arc = |r: f32, dx: f32| (0..=8).map(move |i| 0.9 + i as f32 / 8.0 * 4.48).map(move |a| v2(a.cos() * r + dx, a.sin() * r));
        let (o, i): (Vec<Vec2>, Vec<Vec2>) = (arc(0.21, 0.0).collect(), arc(0.15, 0.075).collect());
        for k in 0..8 {
            b.quad(o[k].extend(0.135), i[k].extend(0.135), i[k + 1].extend(0.135), o[k + 1].extend(0.135));
            b.quad(i[k].extend(0.135), o[k].extend(0.135), o[k + 1].extend(0.135), i[k + 1].extend(0.135));
        }
        b.pop();
    }
    // Lintel and cap, swept up at the ends.
    let n = 14;
    let y = |x: f32| 0.55 * (x.abs() / 4.9).powi(3);
    for i in 0..n {
        let (x0, x1) = (lerp(-4.9, 4.9, i as f32 / n as f32), lerp(-4.9, 4.9, (i + 1) as f32 / n as f32));
        b.with(red);
        b.beam(v3(x0 * 0.95, 6.75 + y(x0), 0.0), v3(x1 * 0.95, 6.75 + y(x1), 0.0), 0.56, 0.50, Vec3::Y, 0.0);
        b.with(black);
        b.beam(v3(x0, 7.14 + y(x0), 0.0), v3(x1, 7.14 + y(x1), 0.0), 0.98, 0.28, Vec3::Y, 0.0);
    }
    // Rope and paper between the pillars.
    b.with(paint(0xe8d29a));
    let sag: Vec<Vec3> = (0..=16).map(|i| i as f32 / 16.0 * 2.0 - 1.0).map(|u| v3(u * 2.6, 3.95 + 0.55 * u * u, 0.0)).collect();
    let fat: Vec<f32> = (0..=16).map(|i| 0.10 + 0.10 * (i as f32 / 16.0 * PI).sin()).collect();
    b.tube(&sag, &fat, 8, 1.0, Vec3::Y, true);
    for i in 0..4 {
        let u = -0.66 + i as f32 * 0.44;
        b.with(Mat { emissive: 0.25, ..paint(0xfdfdff) });
        for k in 0..4 {
            b.cube(v3(u * 2.6 + if k % 2 == 0 { -0.08 } else { 0.08 }, 3.68 + 0.55 * u * u - 0.27 * k as f32, 0.0), v3(0.12, 0.16, 0.006), 0.0);
        }
    }
    b.finish()
}

// ---------------------------------------------------------------- The den

/// Where the wolves sleep: slabs leaning together over a dark hollow, its mouth towards +Z.
pub fn cave() -> Mesh {
    let mut b = Builder::new();
    let mut n = 0;
    let mut block = |b: &mut Builder, at: Vec3, half: Vec3, rot: Quat| {
        n += 1;
        b.at(at, rot);
        b.slab(half, 500 + n, CRAG, true);
        b.pop();
    };
    let tilt = Quat::from_rotation_x;
    block(&mut b, v3(-4.0, 2.2, -0.8), v3(1.5, 3.9, 3.5), tip(-0.24));
    block(&mut b, v3(4.2, 2.0, -1.0), v3(1.6, 3.6, 3.7), tip(0.28));
    block(&mut b, v3(0.3, 5.9, -1.4), v3(5.9, 1.05, 4.4), tip(0.11) * tilt(0.09));
    block(&mut b, v3(-1.9, 7.6, -2.4), v3(3.0, 1.2, 2.5), turn(0.5) * tip(-0.06));
    block(&mut b, v3(1.3, 9.0, -2.9), v3(1.5, 0.8, 1.4), turn(1.2) * tip(0.1));
    block(&mut b, v3(0.0, 2.6, -6.2), v3(5.4, 4.2, 1.9), tilt(0.12));
    block(&mut b, v3(-7.3, 1.2, 0.3), v3(2.4, 2.5, 2.3), turn(0.4) * tip(-0.1));
    block(&mut b, v3(7.6, 1.0, -0.1), v3(2.4, 2.1, 2.6), turn(-0.5) * tip(0.12));
    block(&mut b, v3(-9.9, 0.4, 1.8), v3(1.5, 1.4, 1.6), turn(1.1));
    block(&mut b, v3(10.4, 0.3, 1.2), v3(1.7, 1.3, 1.5), turn(0.9));
    block(&mut b, v3(-3.7, 0.1, 4.0), v3(0.9, 0.7, 0.8), turn(0.3));
    block(&mut b, v3(4.4, 0.0, 4.2), v3(1.1, 0.8, 0.9), turn(0.8));
    // Darkness.
    b.with(paint(0x14121f));
    b.quad(v3(-3.2, -0.3, -3.6), v3(3.2, -0.3, -3.6), v3(3.2, 5.6, -3.2), v3(-3.2, 5.6, -3.2));
    b.with(paint(0x2a2636));
    b.quad(v3(-3.0, 0.03, 1.4), v3(3.0, 0.03, 1.4), v3(3.0, 0.06, -3.7), v3(-3.0, 0.06, -3.7));
    b.finish()
}

/// The ribs of something that was far larger than any wolf, standing over the way in along Z.
pub fn rib_arch() -> Mesh {
    let mut b = Builder::new();
    let bone = |k: f32| paint(BONE).tint(k);
    let mut top = vec![];
    for (i, (z, s)) in [(-5.1f32, 0.80f32), (-2.6, 0.97), (0.0, 1.05), (2.6, 1.0), (5.0, 0.84)].into_iter().enumerate() {
        top.push(v3(0.0, 5.3 * s, z));
        for side in [-1.0f32, 1.0] {
            let mut pts: Vec<Vec3> = [(3.2f32, -0.6f32), (3.75, 1.0), (3.75, 2.6), (3.0, 4.0), (1.7, 4.9), (0.15, 5.25)].iter().map(|q| v3(side * q.0 * s, q.1 * s, z + 0.35 * (1.0 - (q.1 / 5.3).powi(2)))).collect();
            let mut radii = vec![0.12f32, 0.21, 0.27, 0.29, 0.26, 0.18];
            if i == 3 && side > 0.0 {
                // One is broken off short.
                pts.truncate(4);
                radii.truncate(4);
                radii[3] = 0.10;
            }
            for r in &mut radii {
                *r *= s;
            }
            b.with(bone(if i % 2 == 0 { 1.0 } else { 0.94 }));
            // Bone is never straight.
            let m = (pts.len() - 1) * 4;
            let fine: Vec<Vec3> = (0..=m).map(|k| curve(&pts, k as f32 / m as f32)).collect();
            let thick: Vec<f32> = (0..=m).map(|k| (k as f32 / 4.0, (k / 4).min(pts.len() - 2))).map(|(f, i)| lerp(radii[i], radii[i + 1], f - i as f32)).collect();
            b.tube(&fine, &thick, 7, 0.72, Vec3::X * side, true);
        }
    }
    // The spine above.
    let at = |t: f32| {
        let f = t * (top.len() - 1) as f32;
        let i = (f as usize).min(top.len() - 2);
        top[i].lerp(top[i + 1], f - i as f32)
    };
    for k in 0..13 {
        let c = at(k as f32 / 12.0);
        b.with(bone(if k % 2 == 0 { 1.04 } else { 0.96 }));
        b.blob(1, |d| c + d * v3(0.40, 0.33, 0.36));
        b.tube(&[c + Vec3::Y * 0.2, c + v3(0.0, 0.72, -0.22), c + v3(0.0, 1.05, -0.55)], &[0.14, 0.10, 0.01], 5, 1.6, Vec3::Z, false);
    }
    b.finish()
}

/// Its head, half sunk in the ground.
pub fn great_skull() -> Mesh {
    let mut b = Builder::new();
    b.at(v3(0.0, 0.62, 0.0), Quat::from_rotation_x(0.10) * tip(0.12));
    b.skull(6.2, true);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- The camp

/// A goblin's hut: crooked poles tied together at the top, patched hides hung over them.
pub fn hut(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let n = 7usize;
    let peak = v3(r.s() * 0.25, 3.3 + r.s() * 0.15, r.s() * 0.2);
    // The gap for the door lies between the last pole and the first.
    let feet: Vec<Vec3> = (0..n).map(|i| {
        let a = (i as f32 + 0.5) / n as f32 * TAU;
        v3(a.sin(), -0.02, a.cos()) * r.range(2.05, 2.35)
    }).collect();
    for (i, f) in feet.iter().enumerate() {
        b.with(beam_mat(POLE).tint(r.range(0.8, 1.1)));
        let over = *f + (peak - *f) * r.range(1.16, 1.34) + v3(r.s(), 0.0, r.s()) * 0.12;
        b.stick(*f - Vec3::Y * 0.3, over, 0.065, seed * 10 + i as u64);
    }
    b.lashing(peak - Vec3::Y * 0.04, Vec3::Y, 0.19, 4);
    // Hides, in three overlapping rows.
    let at = |i: usize, u: f32, v: f32, lift: f32| {
        let (p, q) = (feet[i % n], feet[(i + 1) % n]);
        let line = |f: Vec3| f.lerp(peak, v * 0.955);
        let m = line(p).lerp(line(q), u);
        let axis = v3(peak.x, m.y, peak.z) * v;
        let out = v3(m.x - axis.x, 0.0, m.z - axis.z).normalize_or(Vec3::Z);
        m - out * 0.26 * (u * PI).sin() * (1.0 - v) + out * (0.055 + lift)
    };
    let rows = [(0.0f32, 0.40f32), (0.36, 0.72), (0.68, 1.0)];
    for i in 0..n {
        for (j, &(v0, v1)) in rows.iter().enumerate() {
            let door = i == n - 1 && j < 2;
            let c = HIDES[r.below(5)];
            for (u0, u1) in [(0.0f32, 0.22f32), (0.22, 0.5), (0.5, 0.78), (0.78, 1.0)] {
                if door && u0 > 0.1 && u1 < 0.9 {
                    continue;
                }
                b.with(Mat::hex(c, layer::LEATHER, 0.9).tint(1.5));
                for (s, t) in [(0.0f32, 0.5f32), (0.5, 1.0)] {
                    let (a, z) = (lerp(v0, v1, s), lerp(v0, v1, t));
                    // The lower edge of a hide stands off the one below it.
                    let q = [at(i, u0, a, 0.07 * (1.0 - s)), at(i, u1, a, 0.07 * (1.0 - s)), at(i, u1, z, 0.07 * (1.0 - t)), at(i, u0, z, 0.07 * (1.0 - t))];
                    b.quad(q[0], q[1], q[2], q[3]);
                    b.quad(q[1], q[0], q[3], q[2]);
                }
            }
            // Big stitches down every seam.
            b.with(paint(0x4a2f22));
            if !door {
                for k in 0..4 {
                    let v = lerp(v0, v1, (k as f32 + 0.5) / 4.0);
                    let (p, q) = (at(i, 0.03, v, 0.07), at(i, 0.0, v, 0.07));
                    let d = (p - q).normalize_or(Vec3::X) * 0.09;
                    b.beam(q - d, q + d, 0.035, 0.03, q.with_y(0.0).normalize_or(Vec3::Z), 0.0);
                }
            }
        }
        // War paint: a red zigzag all round.
        if i != n - 1 {
            b.with(paint(BLOOD));
            for (u0, u1, y0, y1) in [(0.02f32, 0.25f32, 0.40f32, 0.52f32), (0.25, 0.5, 0.52, 0.40), (0.5, 0.75, 0.40, 0.52), (0.75, 0.98, 0.52, 0.40)] {
                let (p, q) = (at(i, u0, y0, 0.085), at(i, u1, y1, 0.085));
                b.beam(p, q, 0.10, 0.03, ((p + q) * 0.5).with_y(0.6).normalize(), 0.0);
            }
        }
        // Fur along the ground.
        for k in 0..6 {
            let u = (k as f32 + 0.5) / 6.0;
            if i == n - 1 && (0.2..0.8).contains(&u) {
                continue;
            }
            let p = at(i, u, 0.05, 0.10);
            b.with(paint(*r.pick(&[0x8b6f5a, 0x77604f, 0x9c8068])));
            b.tuft(p, Vec3::NEG_Y + p.with_y(0.0).normalize() * 0.35, p.with_y(0.0), 0.26, 0.13, 0.35);
        }
    }
    // Dark inside, one flap thrown back, and a warning over the door.
    let f = |u: f32, v: f32| at(n - 1, u, v, -0.30);
    b.with(paint(0x1c1418));
    b.quad(f(0.12, 0.0), f(0.88, 0.0), f(0.88, 0.72), f(0.12, 0.72));
    let (p, q) = (at(n - 1, 0.22, 0.66, 0.05), at(n - 1, 0.22, 0.02, 0.05));
    let out = q.with_y(0.0).normalize();
    b.with(Mat::hex(HIDES[2], layer::LEATHER, 0.9).tint(1.5));
    for (x, y, z) in [(p, q, q + out * 0.55 - Vec3::X * 0.55), (p, q + out * 0.55 - Vec3::X * 0.55, q)] {
        b.tri3(x, y, z);
    }
    b.at(at(n - 1, 0.5, 0.73, 0.12), Quat::from_rotation_x(-0.35));
    b.skull(1.35, true);
    b.pop();
    b.finish()
}

/// Two crooked trunks with a beam across, and everything a goblin finds impressive.
pub fn camp_gate() -> Mesh {
    let mut b = Builder::new();
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        b.with(beam_mat(0x966a40));
        b.tube(&[v3(s * 3.55, -0.6, 0.0), v3(s * 3.45, 1.6, 0.06), v3(s * 3.62, 3.4, -0.05), v3(s * 3.34, 5.0, 0.0), v3(s * 3.40, 5.75, 0.0)], &[0.32, 0.27, 0.25, 0.22, 0.02], 8, 1.0, Vec3::Z, false);
        b.lashing(v3(s * 3.44, 4.22, 0.0), Vec3::Y, 0.28, 7);
        b.at(v3(s * 3.50, 2.35, 0.27), Quat::from_rotation_x(0.1) * turn(s * -0.1));
        b.skull(1.5, i == 0);
        b.pop();
        b.rag(v3(s * 2.75 - 0.45, 4.12, 0.12), v3(s * 2.75 + 0.45, 4.12, 0.12), 1.9, BLOOD, 5 + i as u64);
        // Stakes leaning out at the feet.
        for (k, (x, l)) in [(4.25f32, 1.9f32), (4.7, 1.6), (2.95, 1.35)].into_iter().enumerate() {
            b.with(beam_mat(if k == 1 { 0xc08a55 } else { POLE }));
            let a = v3(s * x, -0.2, 0.1);
            let d = v3(s * 0.16, 0.72, 0.62).normalize();
            b.tube(&[a, a + d * l * 0.8, a + d * l], &[0.085, 0.075, 0.004], 6, 1.0, Vec3::X, false);
        }
    }
    b.with(beam_mat(0xb98a5a));
    b.tube(&[v3(-4.5, 4.05, 0.05), v3(-1.4, 4.32, 0.0), v3(1.6, 4.26, 0.02), v3(4.6, 4.42, 0.0)], &[0.16, 0.20, 0.19, 0.13], 8, 1.0, Vec3::Y, true);
    // The big one in the middle.
    b.lashing(v3(0.0, 4.28, 0.0), Vec3::X, 0.22, 6);
    b.at(v3(0.0, 4.55, 0.16), Quat::from_rotation_x(0.12));
    b.skull(3.4, true);
    b.with(paint(BLOOD));
    b.beam(v3(0.0, 0.40, -0.05), v3(0.0, 0.30, 0.36), 0.11, 0.05, Vec3::Y, 0.0);
    b.pop();
    // Bones on strings, which clack in the wind.
    for (x, l) in [(-1.55f32, 0.9f32), (-1.15, 0.6), (1.15, 0.75), (1.6, 1.0)] {
        b.with(paint(ROPE));
        b.beam(v3(x, 4.2, 0.1), v3(x, 4.2 - l, 0.1), 0.02, 0.02, Vec3::Z, 0.0);
        b.with(paint(BONE));
        let c = v3(x, 4.2 - l, 0.1);
        b.tube(&[c - v3(0.17, 0.05, 0.0), c - v3(0.12, 0.03, 0.0), c + v3(0.12, 0.03, 0.0), c + v3(0.17, 0.05, 0.0)], &[0.055, 0.026, 0.026, 0.055], 6, 1.0, Vec3::Y, true);
    }
    b.finish()
}

/// Lookout on four legs, with a ladder on its front.
pub fn watchtower() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(17);
    let leg = |x: f32, z: f32, y: f32| v3(x * lerp(1.65, 1.10, y / 5.0), y, z * lerp(1.65, 1.10, y / 5.0));
    let corners = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (i, &(x, z)) in corners.iter().enumerate() {
        b.with(beam_mat(0x966a40));
        b.stick(leg(x, z, -0.4), leg(x, z, 7.0), 0.13, 60 + i as u64);
        let (x2, z2) = corners[(i + 1) % 4];
        b.with(beam_mat(0xc08a55));
        b.stick(leg(x, z, 0.5), leg(x2, z2, 2.4), 0.06, 70 + i as u64);
        b.stick(leg(x2, z2, 2.3), leg(x, z, 4.2), 0.06, 80 + i as u64);
        b.lashing(leg(x, z, 4.42), Vec3::Y, 0.17, 5);
        b.lashing(leg(x, z, 2.35), Vec3::Y, 0.16, 3);
    }
    // Floor and rail.
    for i in 0..12 {
        b.with(plank_mat(*r.pick(&[0xb98a5a, 0xa47546, 0xc79a68])));
        let x = -1.5 + (i as f32 + 0.5) * 0.25;
        b.cube(v3(x, 4.62 + r.s() * 0.02, r.s() * 0.08), v3(0.115, 0.04, 1.6), 0.01);
    }
    for z in [-1.25f32, 1.25] {
        b.with(beam_mat(POLE));
        b.stick(v3(-1.7, 4.50, z), v3(1.7, 4.50, z), 0.09, 90);
    }
    for (i, &(x, z)) in corners.iter().enumerate() {
        let (x2, z2) = corners[(i + 1) % 4];
        if i == 2 {
            continue;
        }
        b.with(beam_mat(0xc08a55));
        b.stick(leg(x, z, 5.45), leg(x2, z2, 5.45), 0.055, 95 + i as u64);
        // A hide over the rail against arrows.
        let (p, q) = (leg(x, z, 5.5).lerp(leg(x2, z2, 5.5), 0.14) * v3(1.09, 1.0, 1.09), leg(x, z, 5.5).lerp(leg(x2, z2, 5.5), 0.86) * v3(1.09, 1.0, 1.09));
        b.rag(p, q, 0.85, [HIDES[0], BLOOD, HIDES[2], HIDES[3]][i], 33 + i as u64);
    }
    // Roof of hides.
    let peak = v3(0.1, 8.3, 0.0);
    for i in 0..4 {
        let (x, z) = corners[i];
        let (x2, z2) = corners[(i + 1) % 4];
        let (p, q) = (v3(x * 1.75, 6.75, z * 1.75), v3(x2 * 1.75, 6.75, z2 * 1.75));
        b.with(Mat::hex(HIDES[i], layer::LEATHER, 0.9).tint(1.5));
        let m = (p + q) * 0.5 - Vec3::Y * 0.14;
        for (a, c) in [(p, m), (m, q)] {
            b.tri3(c, a, peak);
            b.tri3(a, c, peak - Vec3::Y * 0.03);
        }
        b.with(beam_mat(POLE));
        b.stick(p * v3(1.04, 1.0, 1.04) - Vec3::Y * 0.08, peak + (peak - p) * 0.10, 0.05, 44 + i as u64);
    }
    // Flag.
    b.with(beam_mat(POLE));
    b.stick(peak - Vec3::Y * 0.5, peak + Vec3::Y * 2.0, 0.05, 50);
    b.rag(peak + v3(0.02, 1.95, 0.0), peak + v3(1.25, 1.85, 0.0), 0.95, BLOOD, 51);
    b.with(paint(0xfff0dc));
    for s in [-1.0f32, 1.0] {
        let c = peak + v3(0.62, 1.55, s * 0.06);
        b.blob(1, |d| c + d * v3(0.17, 0.15, 0.02));
        b.cube(c - Vec3::Y * 0.17, v3(0.09, 0.06, 0.018), 0.0);
    }
    // Ladder.
    b.with(beam_mat(0xc08a55));
    for x in [-0.32f32, 0.32] {
        b.stick(v3(x, -0.2, 2.5), v3(x, 5.2, 1.50), 0.05, 53);
    }
    for i in 0..10 {
        let y = 0.35 + i as f32 * 0.46;
        let z = lerp(2.5, 1.50, (y + 0.2) / 5.4);
        b.beam(v3(-0.40, y, z), v3(0.40, y + r.s() * 0.03, z), 0.055, 0.055, Vec3::Y, 0.0);
    }
    b.finish()
}

/// Iron pot on three poles, to stand over a fire.
pub fn cauldron() -> Mesh {
    let mut b = Builder::new();
    let peak = v3(0.0, 3.0, 0.0);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.5;
        b.with(beam_mat(POLE));
        b.stick(v3(a.cos() * 1.45, -0.2, a.sin() * 1.45), peak + v3(-a.cos(), 0.9, -a.sin()) * 0.28, 0.065, i as u64 + 4);
    }
    b.lashing(peak - Vec3::Y * 0.03, Vec3::Y, 0.14, 4);
    b.with(paint(0x3a3a48));
    b.beam(peak, v3(0.0, 2.12, 0.0), 0.04, 0.04, Vec3::X, 0.0);
    let handle: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0 * PI).map(|a| v3(a.cos() * 0.56, 1.72 + a.sin() * 0.42, 0.0)).collect();
    b.tube(&handle, &[0.025; 11], 5, 1.0, Vec3::Z, true);
    b.with(paint(0x34343f));
    b.lathe(&[(0.0, 1.02), (0.34, 1.06), (0.58, 1.24), (0.64, 1.46), (0.55, 1.66), (0.52, 1.70)], 16, false);
    b.with(paint(0x55556a));
    b.lathe(&[(0.52, 1.68), (0.62, 1.70), (0.64, 1.76), (0.60, 1.80), (0.50, 1.79), (0.48, 1.66)], 16, false);
    b.with(glow(0x9bd84a, 0.9));
    b.disc(1.70, 0.50, 16, true);
    for (x, z, s) in [(0.16f32, 0.1f32, 0.09f32), (-0.18, 0.12, 0.07), (0.02, -0.22, 0.11), (-0.26, -0.12, 0.05), (0.28, -0.1, 0.05)] {
        b.blob(1, |d| v3(x, 1.70, z) + d * s);
    }
    b.with(beam_mat(0xc08a55));
    b.stick(v3(0.1, 1.5, 0.1), v3(0.52, 2.35, 0.34), 0.035, 9);
    b.finish()
}

/// What they took off the last cart.
pub fn loot() -> Mesh {
    let mut b = Builder::new();
    let put = |b: &mut Builder, m: Mesh, at: Vec3, rot: Quat, s: f32| b.mesh.append(&m, Mat4::from_scale_rotation_translation(Vec3::splat(s), rot, at));
    put(&mut b, crate::kit::crate_box(), v3(-0.75, 0.0, -0.25), turn(0.3), 1.0);
    put(&mut b, crate::kit::crate_box(), v3(-0.62, 0.725, -0.22), turn(-0.25), 0.85);
    put(&mut b, crate::kit::crate_box(), v3(0.55, 0.0, -0.55), turn(-0.4), 0.9);
    put(&mut b, crate::kit::barrel(), v3(1.55, 0.36, 0.1), turn(0.7) * Quat::from_rotation_x(PI / 2.0), 0.95);
    b.sack(v3(0.25, 0.0, 0.45), 0.36, 0xd8b98a);
    b.sack(v3(-0.45, 0.0, 0.72), 0.30, 0xc7a372);
    b.sack(v3(0.58, 0.650, -0.52), 0.28, 0xe0c69a);
    // Glims, spilled.
    let mut r = Rng::new(2);
    for _ in 0..26 {
        let q = r.in_disc() * 0.75;
        b.with(Mat { emissive: 0.5, ..paint(*r.pick(&[0xffd24a, 0xffe27a, 0xf0b030])) });
        b.at(v3(1.0 + q.x, 0.02 + r.f() * 0.02, 1.05 + q.y * 0.7), turn(r.f() * 3.0) * tip(r.s() * 0.3));
        b.lathe(&[(0.0, -0.01), (0.055, -0.01), (0.055, 0.01), (0.0, 0.01)], 8, true);
        b.pop();
    }
    // A cloth from the inn, which was not theirs either.
    b.rag(v3(-0.995, 1.362, 0.045), v3(-0.405, 1.362, 0.193), 0.62, 0x3f7fc0, 8);
    b.quad(v3(-0.995, 1.362, 0.045), v3(-0.405, 1.362, 0.193), v3(-0.285, 1.364, -0.30), v3(-0.875, 1.364, -0.44));
    b.finish()
}

// ---------------------------------------------------------------- By the road

/// A post with boards that point somewhere: text, the way it points (0 is +Z) and its colour.
pub fn signpost(arms: &[(&str, f32, u32)]) -> Mesh {
    let mut b = Builder::new();
    b.slab(v3(0.36, 0.24, 0.34), 71, 0xe4e4ec, true);
    b.with(beam_mat(WOOD));
    b.timber(v3(0.0, -0.4, 0.0), v3(0.0, 2.75, 0.0), 0.15);
    b.with(paint(0xd8432f));
    b.at(v3(0.0, 2.75, 0.0), turn(PI / 4.0));
    b.lathe(&[(0.24, 0.0), (0.24, 0.05), (0.0, 0.26)], 4, true);
    b.pop();
    for (i, &(text, yaw, c)) in arms.iter().enumerate() {
        let h = 0.17;
        let l = text.len() as f32 * h * 0.86 + 0.62;
        let y = 2.42 - i as f32 * 0.42;
        // The board runs along X; its point is at +X.
        b.at(v3(0.0, y, 0.0), turn(yaw - PI / 2.0));
        let board = [v2(-0.20, -0.16), v2(l - 0.20, -0.16), v2(l, 0.0), v2(l - 0.20, 0.16), v2(-0.20, 0.16)];
        b.with(paint(c));
        b.prism(&board, 0.076, 0.136);
        let rim: Vec<Vec2> = board.iter().map(|p| v2(lerp(l * 0.5 - 0.1, p.x, 1.03), p.y * 1.20)).collect();
        b.with(paint(0x6a4430));
        b.prism(&rim, 0.088, 0.124);
        for back in [false, true] {
            b.at(v3(l * 0.5 - 0.09, 0.0, 0.0), if back { turn(PI) } else { Quat::IDENTITY });
            b.with(paint(0x4a2c22));
            b.letters(text, h, if back { -0.074 } else { 0.138 });
            b.pop();
        }
        b.pop();
    }
    b.finish()
}

/// A saint of the road in a niche, a roof over it and something for the night.
pub fn wayside_shrine() -> Mesh {
    let mut b = Builder::new();
    b.slab(v3(0.72, 0.22, 0.62), 81, 0xe4e4ec, true);
    b.with(stone_mat(ASHLAR));
    b.cube(v3(0.0, 0.62, 0.0), v3(0.36, 0.52, 0.32), 0.03);
    b.with(stone_mat(LIGHT_STONE));
    b.cube(v3(0.0, 1.18, 0.0), v3(0.46, 0.06, 0.42), 0.02);
    // The housing is open in front.
    for x in [-0.36f32, 0.36] {
        b.cube(v3(x, 1.62, -0.02), v3(0.07, 0.40, 0.32), 0.01);
    }
    b.cube(v3(0.0, 1.62, -0.30), v3(0.40, 0.40, 0.05), 0.0);
    b.with(glow(0xffc46a, 0.8));
    b.quad(v3(-0.30, 1.25, -0.24), v3(0.30, 1.25, -0.24), v3(0.30, 2.0, -0.24), v3(-0.30, 2.0, -0.24));
    b.with(paint(0xfff6e2));
    b.drape(&[(0.17, 1.24), (0.12, 1.42), (0.09, 1.60), (0.055, 1.70)], 7.0, 0.14, 0.0, TAU, 0.85);
    b.blob(2, |d| v3(0.0, 1.78, 0.01) + d * v3(0.072, 0.082, 0.074));
    b.with(glow(0xffd76a, 1.6));
    let halo: Vec<Vec3> = (0..=16).map(|i| i as f32 / 16.0 * TAU).map(|a| v3(a.cos() * 0.145, 1.80 + a.sin() * 0.145, -0.08)).collect();
    b.tube(&halo, &[0.014; 17], 5, 1.0, Vec3::Z, false);
    let roof = Roof { w: 0.92, d: 0.80, y: 2.02, rise: 0.46, over: 0.18, curve: 0.40, kick: 0.09, hip: 0.0, color: 0xc4553c, wall: Some(limewash(0xfff2dc)) };
    b.swept(&roof);
    for (x, h) in [(-0.44f32, 0.17f32), (-0.34, 0.11), (0.42, 0.14)] {
        b.with(paint(0xfff6dc));
        b.cylinder(v3(x, 0.20, 0.42), v3(x, 0.20 + h, 0.42), 0.035, 0.032, 7, true);
        b.with(glow(0xffb040, 3.0));
        b.lathe_at(v3(x, 0.20 + h, 0.42), &[(0.0, 0.0), (0.022, 0.03), (0.0, 0.085)], 6);
    }
    let mut r = Rng::new(12);
    for i in 0..15 {
        let p = v3(-0.55 + i as f32 / 14.0 * 1.1, 0.24, 0.50 + r.s() * 0.10);
        b.with(paint(*r.pick(&[0xffd1e0, 0xfff3c0, 0xc9d8ff, 0xff9fb8])));
        b.blob(0, |d| p + d * v3(0.055, 0.035, 0.055));
    }
    b.finish()
}

/// What is left of a wall, `len` long.
pub fn broken_wall(len: f32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let height = |x: f32| 0.62 + 1.75 * (0.5 + 0.5 * noise2(x * 0.42 + seed as f32, 1.5, 17)).powf(1.4);
    let mut row = 0;
    let mut y = -0.12;
    while y < 1.9 {
        let h = r.range(0.17, 0.21);
        let mut x = -len / 2.0 + if row % 2 == 0 { 0.0 } else { 0.26 };
        while x < len / 2.0 {
            let w = r.range(0.24, 0.40);
            if y + h < height(x + w) {
                b.at(v3(x + w, y + h, r.s() * 0.025), turn(r.s() * 0.04));
                b.slab(v3(w, h, 0.27 + r.s() * 0.02), seed * 50 + (row * 40) as u64 + (x * 3.0 + 90.0) as u64, *r.pick(&[0xefe6d8, 0xdcd3c6, 0xe6dfe2]), true);
                b.pop();
            }
            x += 2.0 * w + 0.012;
        }
        y += 2.0 * h + 0.01;
        row += 1;
    }
    for i in 0..5u64 {
        b.at(v3(r.s() * len * 0.5, 0.02, 0.62 + r.f() * 0.7), Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.4, r.f() * 3.0, r.s() * 0.4));
        b.slab(v3(r.range(0.18, 0.34), 0.17, 0.22), seed * 90 + i, 0xe6dfd4, true);
        b.pop();
    }
    b.finish()
}

/// One of the old stones on the hill, with a line of light that has not gone out.
pub fn standing_stone(h: f32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    // Each side leans in a little; `d` is how far out it stands at the foot.
    let side = |x: f32, z: f32, lean: f32, d: f32| {
        let o = v3(x, 0.0, z).normalize();
        let n = (o + Vec3::Y * lean).normalize();
        (n, n.dot(o * d))
    };
    let (w, t, lean) = (h * r.range(0.23, 0.29), h * 0.15, 0.075f32);
    let mut cuts = vec![(Vec3::NEG_Y, 0.5), side(0.0, 1.0, lean, t), side(0.0, -1.0, lean, t)];
    for s in [-1.0f32, 1.0] {
        cuts.push(side(s, r.s() * 0.2, r.range(0.08, 0.16), w));
        cuts.push(side(s, 0.8, r.range(0.05, 0.12), w * r.range(0.86, 0.98)));
        cuts.push(side(s, -0.8, r.range(0.05, 0.12), w * r.range(0.86, 0.98)));
    }
    let s = if r.chance(0.5) { 1.0f32 } else { -1.0 };
    let top = v3(s * r.range(0.35, 0.65), 1.0, r.s() * 0.15).normalize();
    cuts.push((top, top.y * h));
    let nick = v3(-s, 0.8, 0.25).normalize();
    cuts.push((nick, nick.dot(v3(-s * w * 0.55, h, 0.0)) * 0.97));
    let tone: Vec<f32> = (0..12).map(|_| r.range(0.88, 1.10)).collect();
    let base = Mat::hex(0xd6d8ea, layer::ROCK, 0.92).model(model::ROUGH);
    b.at(Vec3::ZERO, tip(r.s() * 0.09));
    let from = b.mesh.verts.len();
    b.hewn_worn(&cuts, h * 0.016, &|i, _, edge| if edge { base.tint(1.24) } else { base.tint(tone[i % 12]) });
    cuts.retain(|c| c.0.y > 0.72);
    b.moss(from, &cuts);
    // The writing, on both faces.
    b.with(glow(RUNE, 2.0));
    let on = |x: f32, y: f32| v3(x * h, y * h, t - lean * y * h + 0.006);
    let mark: &[(f32, f32, f32, f32)] = [
        &[(0.0, 0.66, 0.0, 0.26), (0.0, 0.60, 0.07, 0.52), (0.07, 0.52, 0.0, 0.44), (0.0, 0.36, -0.07, 0.44)][..],
        &[(-0.05, 0.64, 0.05, 0.54), (0.05, 0.54, -0.05, 0.44), (-0.05, 0.44, 0.05, 0.34), (0.05, 0.34, 0.0, 0.26)][..],
        &[(-0.06, 0.62, -0.06, 0.30), (0.06, 0.62, 0.06, 0.30), (-0.06, 0.50, 0.06, 0.42), (-0.06, 0.40, 0.06, 0.32)][..],
    ][(seed % 3) as usize];
    for back in [false, true] {
        b.at(Vec3::ZERO, if back { turn(PI) } else { Quat::IDENTITY });
        for m in mark {
            let (p, q) = (on(m.0, m.1), on(m.2, m.3));
            let d = (q - p).normalize() * 0.008 * h;
            b.beam(p - d, q + d, 0.022 * h, 0.012, Vec3::Z, 0.0);
        }
        b.pop();
    }
    b.pop();
    b.finish()
}

/// Bleached wood the river has put down.
pub fn driftwood(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    for k in 0..3 {
        let l = [2.1f32, 1.4, 0.9][k];
        let a = k as f32 * 0.9 + r.f();
        let d = v3(a.cos(), 0.0, a.sin());
        let c = v3(r.s() * 0.5, 0.10, r.s() * 0.4);
        let pts: Vec<Vec3> = (0..6).map(|i| i as f32 / 5.0 * 2.0 - 1.0).map(|u| c + d * u * l + Vec3::Y * (0.10 * u * u + r.s() * 0.05) + d.cross(Vec3::Y) * r.s() * 0.10).collect();
        b.with(Mat::hex(0xe9dcc8, layer::BARK, 0.95).tint(1.5));
        b.tube(&pts, &[0.13, 0.16, 0.15, 0.13, 0.09, 0.03], 7, 1.0, Vec3::Y, true);
        for i in 1..4 {
            let q = pts[i];
            let s = d.cross(Vec3::Y) * if i % 2 == 0 { 1.0 } else { -1.0 };
            b.tube(&[q, q + (s + Vec3::Y * 0.7 + d * 0.3) * 0.28, q + (s + Vec3::Y * 1.3 + d * 0.8) * 0.45], &[0.06, 0.045, 0.012], 5, 1.0, Vec3::Y, false);
        }
    }
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landmarks_are_sound() {
        let list: Vec<(&str, Mesh, usize)> = vec![
            ("spire", spire(), 9000),
            ("rope", sacred_rope(1.4), 3000),
            ("shrine", cherry_shrine(), 9000),
            ("torii", torii(), 2500),
            ("cave", cave(), 3000),
            ("ribs", rib_arch(), 5000),
            ("skull", great_skull(), 1500),
            ("hut", hut(1), 5000),
            ("gate", camp_gate(), 6000),
            ("tower", watchtower(), 6000),
            ("cauldron", cauldron(), 3000),
            ("loot", loot(), 6000),
            ("sign", signpost(&[("RUINS", 0.0, 0xf0d090)]), 1500),
            ("saint", wayside_shrine(), 5000),
            ("wall", broken_wall(6.0, 3), 7000),
            ("stone", standing_stone(2.6, 4), 500),
            ("driftwood", driftwood(1), 1500),
        ];
        for (name, m, most) in list {
            println!("{name}: {} triangles", m.tris());
            assert!(m.tris() < most, "{name}: {}", m.tris());
            assert!(m.verts.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{name} has holes in space");
        }
        let f = falls();
        assert!(f.lods[0].0.solid.tris() < 12000, "{}", f.lods[0].0.solid.tris());
        let (lo, hi) = f.lods[0].0.bounds();
        assert!(lo.is_finite() && hi.is_finite() && hi.y > 48.0);
    }
}
