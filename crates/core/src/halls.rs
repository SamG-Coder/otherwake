//! The crypt and what stands above it: pointed vaults, giants in armour, the great clock, the
//! throne, fires that burn the way they are drawn, and the Gate among the ruins. Fronts face +Z.

use crate::math::*;
use crate::mesh::*;
use crate::town::*;
use glam::{Mat4, Quat, Vec2, Vec3};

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

/// Stone of the crypt: in the light, in the middle, in the dark.
pub const PALE: u32 = 0xc3c6e6;
pub const SLATE: u32 = 0x9a9dc4;
pub const DARK: u32 = 0x5c5e8a;
pub const GILT: u32 = 0xdca94c;
pub const RUNE: u32 = 0x7fd0ff;
/// Stone of the ruins, which have stood in the sun.
pub const SAND: u32 = 0xe9dfc6;
const MOSS: u32 = 0x8fbf4a;

fn blocks(c: u32) -> Mat {
    Mat::hex(c, layer::BRICK, 0.9).model(model::ROUGH).tint(1.35)
}
fn glow(c: u32, k: f32) -> Mat {
    Mat { emissive: k, ..Mat::hex(c, layer::NONE, 0.4) }
}

/// A pointed arch: half its width, the height it springs from, and how far beyond the middle
/// the centre of each side's arc lies.
#[derive(Clone, Copy)]
pub struct Arch {
    pub half: f32,
    pub spring: f32,
    pub over: f32,
}

impl Arch {
    pub const fn new(half: f32, spring: f32, over: f32) -> Self {
        Arch { half, spring, over }
    }
    /// Height over `x`.
    pub fn top(&self, x: f32) -> f32 {
        let (r, d) = (self.half + self.over, x.abs() + self.over);
        self.spring + (r * r - d * d).max(0.0).sqrt()
    }
    /// A point on it: -1 where it springs on the left, 0 at the crown, 1 on the right.
    pub fn at(&self, s: f32) -> Vec2 {
        let r = self.half + self.over;
        let a = (1.0 - s.abs()) * (self.over / r).acos();
        v2((a.cos() * r - self.over) * if s < 0.0 { -1.0 } else { 1.0 }, self.spring + a.sin() * r)
    }
    /// The way in from there.
    pub fn inward(&self, s: f32) -> Vec2 {
        let c = v2(if s < 0.0 { self.over } else { -self.over }, self.spring);
        (c - self.at(s)).normalize_or(Vec2::NEG_Y)
    }
}

// The rooms, each around its own middle line, from z = 0 towards -Z.
pub const ENTRY: Arch = Arch::new(8.0, 6.0, 3.0);
pub const PASSAGE: Arch = Arch::new(4.0, 4.2, 1.2);
const GUARDS: Arch = Arch::new(8.0, 9.2, 3.0);
const GUARD_AISLE: Arch = Arch::new(4.0, 7.2, 1.0);
const NAVE: Arch = Arch::new(16.0, 13.0, 8.0);
const AISLE: Arch = Arch::new(4.0, 9.5, 1.0);
/// Height of the panels along the outer walls.
pub const WALLS: [f32; 5] = [6.0, 4.2, 7.2, 10.2, 9.5];
/// Rows of pillars in the hall, seen from its door.
pub const ROWS: [f32; 5] = [-6.0, -15.5, -25.0, -34.5, -44.0];
/// Radius of the great clock.
pub const ROSE: f32 = 8.2;

impl Builder {
    /// A flat face that looks at `eye`.
    fn face_to(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, eye: Vec3) {
        let n = (c - a).cross(d - b);
        if n.dot(eye - (a + b + c + d) * 0.25) < 0.0 {
            self.quad(d, c, b, a);
        } else {
            self.quad(a, b, c, d);
        }
    }

    /// The same with three corners.
    fn tri_to(&mut self, a: Vec3, b: Vec3, c: Vec3, eye: Vec3) {
        if (b - a).cross(c - a).dot(eye - (a + b + c) / 3.0) < 0.0 {
            self.tri3(a, c, b);
        } else {
            self.tri3(a, b, c);
        }
    }

    /// Draws a moulding along a path. Each point brings the way in; the section is given as
    /// (how far in, how far to the side).
    fn sweep(&mut self, path: &[(Vec3, Vec3)], section: &[Vec2]) {
        let n = path.len();
        let mid = section.iter().sum::<Vec2>() / section.len() as f32;
        let rings: Vec<(Vec<Vec3>, Vec3)> = (0..n)
            .map(|i| {
                let (p, inward) = path[i];
                let t = (path[(i + 1).min(n - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::X);
                let side = t.cross(inward).normalize_or(Vec3::Z);
                (section.iter().map(|s| p + inward * s.x + side * s.y).collect(), p + inward * mid.x + side * mid.y)
            })
            .collect();
        for w in rings.windows(2) {
            let core = (w[0].1 + w[1].1) * 0.5;
            for j in 0..section.len() - 1 {
                let q = [w[0].0[j], w[0].0[j + 1], w[1].0[j + 1], w[1].0[j]];
                let m = (q[0] + q[1] + q[2] + q[3]) * 0.25;
                self.face_to(q[0], q[1], q[2], q[3], m + (m - core) * 9.0);
            }
        }
    }

    /// A rib `w` wide that stands `d` out of whatever it lies on, following an arch at `z`.
    fn rib(&mut self, a: Arch, x: f32, z: f32, w: f32, d: f32) {
        let path: Vec<(Vec3, Vec3)> = (0..=20).map(|i| i as f32 / 10.0 - 1.0).map(|s| ((a.at(s) + v2(x, 0.0)).extend(z), a.inward(s).extend(0.0))).collect();
        self.sweep(&path, &moulding(w, d));
    }

    /// Ceiling between the lines `zs`: a pointed barrel with ribs across, crossed ribs in every
    /// bay and a gilded boss where they meet.
    fn vault(&mut self, a: Arch, x: f32, zs: &[f32], skin: u32, rib: (f32, f32)) {
        let n = 16;
        let p = |k: i32, z: f32| (a.at(k as f32 / n as f32 * 2.0 - 1.0) + v2(x, 0.0)).extend(z);
        for w in zs.windows(2) {
            let eye = v3(x, a.spring, (w[0] + w[1]) * 0.5);
            self.with(blocks(skin));
            for k in 0..n {
                self.face_to(p(k, w[0]), p(k + 1, w[0]), p(k + 1, w[1]), p(k, w[1]), eye);
            }
            self.with(paint(SLATE));
            for flip in [-1.0f32, 1.0] {
                let path: Vec<(Vec3, Vec3)> = (0..=16)
                    .map(|i| i as f32 / 16.0)
                    .map(|t| {
                        let s = (t * 2.0 - 1.0) * flip;
                        ((a.at(s) + v2(x, 0.0)).extend(lerp(w[0], w[1], t)), a.inward(s).extend(0.0))
                    })
                    .collect();
                self.sweep(&path, &moulding(rib.0 * 0.6, rib.1 * 0.7));
            }
            let c = v3(x, a.crown(), eye.z);
            self.with(paint(GILT));
            self.cylinder(c - Vec3::Y * rib.1 * 1.7, c, rib.0 * 0.75, rib.0 * 1.1, 8, true);
        }
        self.with(paint(PALE));
        for &z in zs {
            self.rib(a, x, z, rib.0, rib.1);
        }
        self.with(paint(SLATE));
        let (first, last) = (zs[0], zs[zs.len() - 1]);
        self.beam(v3(x, a.crown() - rib.1 * 0.3, first), v3(x, a.crown() - rib.1 * 0.3, last), rib.0 * 0.6, rib.1 * 0.8, Vec3::Y, 0.0);
    }

    /// A wall across a room at `z`, from `low` to `top`, seen from `way` (1 is +Z).
    fn end_wall(&mut self, xs: (f32, f32), z: f32, way: f32, steps: &[f32], low: &dyn Fn(f32) -> f32, top: &dyn Fn(f32) -> f32) {
        let mut cuts: Vec<f32> = (0..=((xs.1 - xs.0) / 0.8) as i32).map(|i| xs.0 + i as f32 * 0.8).filter(|x| steps.iter().all(|s| (s - x).abs() > 0.15)).collect();
        cuts.extend(steps.iter().copied().filter(|s| *s > xs.0 && *s < xs.1));
        cuts.push(xs.1);
        cuts.sort_by(f32::total_cmp);
        for w in cuts.windows(2) {
            let (a, b) = (w[0] + 1e-3, w[1] - 1e-3);
            if b - a < 0.01 || top((a + b) * 0.5) - low((a + b) * 0.5) < 0.02 {
                continue;
            }
            let (x0, x1) = (w[0], w[1]);
            self.face_to(v3(x0, low(a), z), v3(x1, low(b), z), v3(x1, top(b).max(low(b)), z), v3(x0, top(a).max(low(a)), z), v3(0.5 * (x0 + x1), 1.0, z + way));
        }
    }

    /// The wall over the arch between two pillars that stand along Z at `x`.
    fn arcade(&mut self, x: f32, z0: f32, z1: f32, a: Arch, top: f32) {
        let mid = (z0 + z1) * 0.5;
        let l = (z0 - z1).abs() * 0.5;
        let t = 0.55;
        let mut cuts: Vec<f32> = (0..=14).map(|i| (i as f32 / 7.0 - 1.0) * a.half).collect();
        cuts.insert(0, -l);
        cuts.push(l);
        self.with(blocks(SLATE));
        for w in cuts.windows(2) {
            let low = |s: f32| if s.abs() > a.half + 1e-3 { a.spring } else { a.top(s) };
            let (ya, yb) = (low(w[0] * 0.9999), low(w[1] * 0.9999));
            for s in [-1.0f32, 1.0] {
                let f = x + s * t;
                self.face_to(v3(f, ya, mid + w[0]), v3(f, yb, mid + w[1]), v3(f, top, mid + w[1]), v3(f, top, mid + w[0]), v3(x + s * 9.0, ya, mid));
            }
            if w[0].abs() <= a.half && w[1].abs() <= a.half {
                self.face_to(v3(x - t, ya, mid + w[0]), v3(x + t, ya, mid + w[0]), v3(x + t, yb, mid + w[1]), v3(x - t, yb, mid + w[1]), v3(x, a.spring - 1.0, mid));
            }
        }
        self.with(paint(PALE));
        for s in [-1.0f32, 1.0] {
            let path: Vec<(Vec3, Vec3)> = (0..=12)
                .map(|i| i as f32 / 6.0 - 1.0)
                .map(|k| {
                    let (p, q) = (a.at(k), a.inward(k));
                    (v3(x + s * t, p.y, mid + p.x), v3(0.0, q.y, q.x))
                })
                .collect();
            self.sweep(&path, &moulding(0.34, 0.16));
        }
    }

    /// A blade with a ridge, edge on along Y from `y0` to its point at `y1`, both faces.
    fn blade(&mut self, y0: f32, y1: f32, w: f32, t: f32, m: Mat) {
        let shoulder = lerp(y0, y1, 0.86);
        for z in [-1.0f32, 1.0] {
            for x in [-1.0f32, 1.0] {
                self.with(m.tint(if x * z > 0.0 { 1.16 } else { 0.78 }));
                let (e0, e1) = (v3(x * w, y0, 0.0), v3(x * w * 0.82, shoulder, 0.0));
                let (r0, r1, p) = (v3(0.0, y0, t * z), v3(0.0, shoulder, t * z), v3(0.0, y1, 0.0));
                self.face_to(e0, r0, r1, e1, v3(x * w, y0, z * 9.0));
                if x * z > 0.0 {
                    self.tri3(r1, e1, p);
                } else {
                    self.tri3(e1, r1, p);
                }
            }
        }
    }

    /// A greatsword standing on its pommel at the origin, `len` long. `lit`: how brightly the
    /// line down its middle glows.
    fn greatsword(&mut self, len: f32, m: Mat, trim: Mat, lit: f32) {
        let k = len;
        self.with(trim);
        self.blob(1, |d| v3(0.0, k * 0.012, 0.0) + d * k * 0.026);
        self.with(paint(0x3a2c48));
        self.cylinder(v3(0.0, k * 0.03, 0.0), v3(0.0, k * 0.17, 0.0), k * 0.014, k * 0.016, 8, false);
        self.with(trim);
        for s in [-1.0f32, 1.0] {
            self.beam(v3(0.0, k * 0.180, 0.0), v3(s * k * 0.125, k * 0.200, 0.0), k * 0.030, k * 0.032, Vec3::Y, k * 0.004);
            self.blob(1, |d| v3(s * k * 0.128, k * 0.201, 0.0) + d * k * 0.020);
        }
        self.blade(k * 0.185, k, k * 0.042, k * 0.013, m);
        if lit > 0.0 {
            self.with(glow(RUNE, lit));
            for z in [-1.0f32, 1.0] {
                let (w, o) = (k * 0.0065, z * k * 0.0135);
                self.face_to(v3(-w, k * 0.24, o), v3(w, k * 0.24, o), v3(w * 0.5, k * 0.84, o), v3(-w * 0.5, k * 0.84, o), v3(0.0, k * 0.5, z * 50.0));
            }
        }
    }

    /// The King's sign: a dial with its hands at five minutes to midnight, `r` across half.
    fn sign(&mut self, at: Vec3, r: f32, m: Mat) {
        self.at(at, Quat::IDENTITY);
        self.with(m);
        let p = |t: f32, r: f32| v3((t * TAU).sin() * r, (t * TAU).cos() * r, 0.0);
        let d = r * 0.10;
        for i in 0..24 {
            self.beam(p(i as f32 / 24.0 - 0.002, r), p((i + 1) as f32 / 24.0 + 0.002, r), r * 0.13, d, Vec3::Z, 0.0);
        }
        for i in 0..12 {
            self.beam(p(i as f32 / 12.0, r * if i % 3 == 0 { 0.66 } else { 0.78 }), p(i as f32 / 12.0, r * 0.88), r * 0.09, d, Vec3::Z, 0.0);
        }
        self.beam(p(0.493, r * 0.12), p(-0.007, r * 0.44), r * 0.11, d * 1.3, Vec3::Z, 0.0);
        self.beam(p(0.417, r * 0.16), p(-0.083, r * 0.62), r * 0.08, d * 1.6, Vec3::Z, 0.0);
        self.pop();
    }
}

impl Arch {
    pub fn crown(&self) -> f32 {
        self.top(0.0)
    }
}

/// Section of a rib: (in, side), open at the back.
fn moulding(w: f32, d: f32) -> [Vec2; 6] {
    [v2(-0.06 * d, -0.5 * w), v2(0.55 * d, -0.5 * w), v2(d, -0.24 * w), v2(d, 0.24 * w), v2(0.55 * d, 0.5 * w), v2(-0.06 * d, 0.5 * w)]
}

// ---------------------------------------------------------------- Rooms

/// The first room: a hole has fallen into its vault.
pub fn entry_shell() -> Mesh {
    let mut b = Builder::new();
    b.vault(ENTRY, 0.0, &[0.0, -8.0, -16.0, -24.0], DARK, (0.62, 0.42));
    b.with(blocks(SLATE));
    b.end_wall((-8.0, 8.0), 0.0, -1.0, &[], &|_| 0.0, &|x| ENTRY.top(x));
    b.end_wall((-8.0, 8.0), -24.0, 1.0, &[-4.0, 4.0], &|x| if x.abs() < 4.0 { PASSAGE.top(x) } else { 0.0 }, &|x| ENTRY.top(x));
    b.with(paint(PALE));
    b.rib(PASSAGE, 0.0, -23.9, 0.9, 0.30);
    b.finish()
}

pub fn passage_shell() -> Mesh {
    let mut b = Builder::new();
    b.vault(PASSAGE, 0.0, &[0.0, -5.0, -10.0, -15.0, -20.0], DARK, (0.46, 0.34));
    b.finish()
}

/// Where the guards wait: a nave between two rows of pillars.
pub fn guard_shell() -> Mesh {
    let mut b = Builder::new();
    let zs = [0.0f32, -8.0, -16.0, -24.0, -32.0];
    b.vault(GUARDS, 0.0, &zs, DARK, (0.62, 0.42));
    for s in [-1.0f32, 1.0] {
        b.vault(GUARD_AISLE, s * 12.0, &zs, DARK, (0.40, 0.28));
        for w in zs.windows(2) {
            b.arcade(s * 8.0, w[0], w[1], Arch::new(3.05, 4.6, 1.6), 9.5);
        }
        b.with(paint(PALE));
        for z in &zs[1..4] {
            b.cylinder(v3(s * 7.40, 4.5, *z), v3(s * 7.40, 9.4, *z), 0.19, 0.19, 8, false);
        }
    }
    let top = |x: f32| if x.abs() < 8.0 { GUARDS.top(x) } else { GUARD_AISLE.top(x.abs() - 12.0) };
    b.with(blocks(SLATE));
    b.end_wall((-16.0, 16.0), 0.0, -1.0, &[-8.0, -4.0, 4.0, 8.0], &|x| if x.abs() < 4.0 { PASSAGE.top(x) } else { 0.0 }, &top);
    b.end_wall((-16.0, 16.0), -32.0, 1.0, &[-8.0, -3.0, 3.0, 8.0], &|x| if x.abs() < 3.0 { 5.15 } else { 0.0 }, &top);
    b.with(paint(PALE));
    b.rib(PASSAGE, 0.0, -0.1, 0.9, 0.30);
    b.finish()
}

/// Down to the hall. Its floor falls six metres, its ceiling does not.
pub fn stair_shell() -> Mesh {
    let mut b = Builder::new();
    b.vault(PASSAGE, 0.0, &[0.0, -6.0, -12.0, -18.0, -24.0], DARK, (0.46, 0.34));
    b.with(blocks(SLATE));
    b.end_wall((-4.0, 4.0), -0.5, -1.0, &[-3.0, 3.0], &|x| if x.abs() < 3.0 { 5.15 } else { 0.0 }, &|x| PASSAGE.top(x));
    b.finish()
}

/// The throne hall: 56 m long, 48 m wide, and a ceiling that has to be taken on trust.
pub fn hall_shell() -> Mesh {
    let mut b = Builder::new();
    let mut zs = vec![0.0f32];
    zs.extend(ROWS);
    zs.push(-56.0);
    b.vault(NAVE, 0.0, &zs, DARK, (1.05, 0.75));
    for s in [-1.0f32, 1.0] {
        b.vault(AISLE, s * 20.0, &zs, DARK, (0.6, 0.4));
        for w in zs.windows(2) {
            let half = (w[0] - w[1]) * 0.5 - 1.3;
            b.arcade(s * 16.0, w[0], w[1], Arch::new(half, 7.0, if half > 4.0 { 0.6 } else { 2.0 }), 13.4);
        }
        // Shafts that carry the great ribs down to the pillars.
        for z in ROWS {
            b.with(paint(PALE));
            for (o, r) in [(0.0f32, 0.26f32), (-0.34, 0.15), (0.34, 0.15)] {
                b.cylinder(v3(s * 15.36, 6.9, z + o), v3(s * 15.36, 13.2, z + o), r, r, 8, false);
            }
            b.with(paint(GILT));
            b.lathe_at(v3(s * 15.36, 12.9, z), &[(0.30, 0.0), (0.52, 0.30), (0.52, 0.46), (0.0, 0.46)], 8);
        }
    }
    let top = |x: f32| if x.abs() < 16.0 { NAVE.top(x) } else { AISLE.top(x.abs() - 20.0) };
    let door = Arch { spring: PASSAGE.spring + 6.0, ..PASSAGE };
    b.with(blocks(SLATE));
    b.end_wall((-24.0, 24.0), 0.0, -1.0, &[-16.0, -4.0, 4.0, 16.0], &|x| if x.abs() < 4.0 { door.top(x) } else { 0.0 }, &top);
    b.end_wall((-24.0, 24.0), -56.0, 1.0, &[-16.0, 16.0], &|_| 0.0, &top);
    b.with(paint(PALE));
    b.rib(door, 0.0, -0.1, 1.0, 0.34);
    // The frame of the great clock, and shafts that carry it.
    let frame = Arch::new(10.6, 15.0, 5.0);
    for (d, w, c) in [(0.9f32, 1.5f32, SLATE), (1.25, 0.8, PALE), (1.42, 0.30, GILT)] {
        b.with(paint(c));
        b.rib(frame, 0.0, -56.0 + d * 0.5, w, d * 0.5);
        for s in [-1.0f32, 1.0] {
            b.cylinder(v3(s * 10.6, 0.0, -56.0 + d * 0.45), v3(s * 10.6, 15.0, -56.0 + d * 0.45), w * 0.46, w * 0.46, 10, false);
        }
    }
    b.with(paint(PALE));
    for s in [-1.0f32, 1.0] {
        b.at(v3(s * 10.6, 0.0, -55.3), Quat::IDENTITY);
        b.lathe(&[(1.25, 0.0), (1.25, 0.9), (0.95, 1.15), (0.95, 1.35)], 8, true);
        b.lathe(&[(0.75, 14.0), (1.10, 14.8), (1.10, 15.2), (0.0, 15.2)], 8, true);
        b.pop();
    }
    b.finish()
}

/// Wall panel, 4 m wide, its face on z = 0, with a niche in it. What stands in the niche:
/// 0 nothing, 1 candles, 2 a shield and swords; 3 is a wall without one.
pub fn crypt_wall(h: f32, kind: u32) -> Mesh {
    let mut b = Builder::new();
    let a = Arch::new(1.16, (h * 0.44).min(5.6), 0.8);
    let (foot, deep) = (0.95, -0.42);
    let xs: Vec<f32> = (0..=10).map(|i| (i as f32 / 5.0 - 1.0) * a.half).collect();
    if kind == 3 {
        b.with(blocks(SLATE));
        b.quad(v3(-2.0, 0.0, 0.0), v3(2.0, 0.0, 0.0), v3(2.0, h, 0.0), v3(-2.0, h, 0.0));
        ends(&mut b, h);
        return b.finish();
    }
    b.with(blocks(SLATE));
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = (s * a.half, s * 2.0);
        b.face_to(v3(x0, 0.0, 0.0), v3(x1, 0.0, 0.0), v3(x1, h, 0.0), v3(x0, h, 0.0), Vec3::Z * 50.0);
    }
    b.quad(v3(-a.half, 0.0, 0.0), v3(a.half, 0.0, 0.0), v3(a.half, foot, 0.0), v3(-a.half, foot, 0.0));
    for w in xs.windows(2) {
        b.quad(v3(w[0], a.top(w[0]), 0.0), v3(w[1], a.top(w[1]), 0.0), v3(w[1], h, 0.0), v3(w[0], h, 0.0));
    }
    // Where candles stand, the niche is painted with their light.
    for w in xs.windows(2) {
        let up = |x: f32, t: f32| lerp(foot, a.top(x), t);
        for j in 0..if kind == 1 { 5 } else { 1 } {
            let (t0, t1) = if kind == 1 { (j as f32 / 5.0, (j + 1) as f32 / 5.0) } else { (0.0, 1.0) };
            let side = 1.0 - 0.45 * ((w[0] + w[1]) * 0.5 / a.half).abs();
            b.with(if kind == 1 { Mat { emissive: [0.24, 0.17, 0.10, 0.05, 0.02][j] * side, ..paint([0x86b4ff, 0x7099f2, 0x6a83dc, 0x6a74bc, 0x676ba6][j]).tint(0.9) } } else { blocks(DARK) });
            b.quad(v3(w[0], up(w[0], t0), deep), v3(w[1], up(w[1], t0), deep), v3(w[1], up(w[1], t1), deep), v3(w[0], up(w[0], t1), deep));
        }
        b.with(blocks(DARK));
        b.face_to(v3(w[0], a.top(w[0]), 0.0), v3(w[1], a.top(w[1]), 0.0), v3(w[1], a.top(w[1]), deep), v3(w[0], a.top(w[0]), deep), v3(0.0, a.spring - 1.0, -0.2));
    }
    for s in [-1.0f32, 1.0] {
        b.face_to(v3(s * a.half, foot, 0.0), v3(s * a.half, a.spring, 0.0), v3(s * a.half, a.spring, deep), v3(s * a.half, foot, deep), v3(0.0, foot + 1.0, -0.2));
    }
    b.with(paint(PALE));
    b.quad(v3(-a.half, foot, 0.0), v3(a.half, foot, 0.0), v3(a.half, foot, deep), v3(-a.half, foot, deep));
    b.cube(v3(0.0, foot - 0.09, 0.06), v3(a.half + 0.22, 0.09, 0.12), 0.02);
    // Moulding with a keystone, on two thin shafts.
    b.rib(a, 0.0, 0.0, 0.26, 0.10);
    let path: Vec<(Vec3, Vec3)> = (0..=14).map(|i| i as f32 / 7.0 - 1.0).map(|s| ((a.at(s) - a.inward(s) * 0.16).extend(0.02), Vec3::Z)).collect();
    b.sweep(&path, &[v2(-0.02, -0.15), v2(0.09, -0.11), v2(0.09, 0.11), v2(-0.02, 0.15)]);
    for s in [-1.0f32, 1.0] {
        b.cylinder(v3(s * (a.half + 0.13), foot, 0.05), v3(s * (a.half + 0.13), a.spring, 0.05), 0.09, 0.09, 8, false);
        b.cube(v3(s * (a.half + 0.13), a.spring, 0.06), v3(0.17, 0.09, 0.13), 0.02);
    }
    b.with(paint(GILT));
    let c = a.crown();
    b.prism(&[v2(-0.13, c - 0.12), v2(0.13, c - 0.12), v2(0.21, c + 0.42), v2(-0.21, c + 0.42)], 0.0, 0.19);
    // Plinth in two steps, a pilaster at each end, and a cornice.
    b.with(paint(DARK).tint(1.12));
    b.cube(v3(0.0, 0.20, 0.10), v3(2.0, 0.20, 0.14), 0.02);
    b.with(paint(SLATE));
    b.cube(v3(0.0, 0.50, 0.03), v3(2.0, 0.11, 0.12), 0.03);
    ends(&mut b, h);
    match kind {
        1 => {
            let mut r = Rng::new(3);
            for (x, l) in [(-0.62f32, 0.34f32), (-0.40, 0.20), (0.34, 0.26), (0.62, 0.42), (0.80, 0.17)] {
                let z = -0.20 + r.s() * 0.08;
                b.with(paint(0xe9ecff));
                b.lathe_at(v3(x, foot, z), &[(0.085, 0.0), (0.060, 0.03), (0.052, l), (0.0, l)], 8);
                b.with(glow(0x8fd4ff, 2.2));
                b.lathe_at(v3(x, foot + l, z), &[(0.0, 0.0), (0.030, 0.035), (0.0, 0.13)], 6);
            }
            b.at(v3(-0.02, foot + 0.33, -0.20), turn(0.25) * Quat::from_rotation_x(0.12));
            b.push(Mat4::from_scale(Vec3::splat(0.72)));
            helm(&mut b, SLATE, 0.0, false);
            b.pop();
            b.pop();
        }
        2 => {
            let y = lerp(foot, a.spring, 0.62);
            for s in [-1.0f32, 1.0] {
                b.at(v3(s * 0.62, y - 0.95, deep + 0.10), tip(s * 0.62));
                b.greatsword(2.1, paint(0xaeb6d8), paint(GILT).tint(0.8), 0.0);
                b.pop();
            }
            b.at(v3(0.0, y, deep + 0.20), Quat::IDENTITY);
            let half = [v2(0.0, -0.72), v2(0.34, -0.36), v2(0.48, 0.06), v2(0.48, 0.42), v2(0.0, 0.52)];
            for (k, c, z) in [(1.0f32, GILT, 0.05f32), (0.86, 0x4a3f8c, 0.075)] {
                b.with(paint(c));
                for s in [-1.0f32, 1.0] {
                    for w in half.windows(2) {
                        let q = [v3(0.0, 0.0, z + 0.10), (w[0] * k * v2(s, 1.0)).extend(z), (w[1] * k * v2(s, 1.0)).extend(z)];
                        if s > 0.0 {
                            b.tri3(q[0], q[1], q[2]);
                        } else {
                            b.tri3(q[0], q[2], q[1]);
                        }
                    }
                }
            }
            b.sign(v3(0.0, 0.02, 0.19), 0.24, paint(GILT));
            b.pop();
        }
        _ => {}
    }
    b.finish()
}

/// Pilasters where two panels meet, and the cornice.
fn ends(b: &mut Builder, h: f32) {
    b.with(paint(PALE).tint(0.9));
    for x in [-2.0f32, 2.0] {
        b.cylinder(v3(x, 0.55, 0.0), v3(x, h - 0.34, 0.0), 0.21, 0.21, 8, false);
        b.cube(v3(x, 0.66, 0.04), v3(0.28, 0.10, 0.26), 0.03);
        b.cube(v3(x, h - 0.42, 0.04), v3(0.29, 0.10, 0.27), 0.03);
    }
    b.cube(v3(0.0, h - 0.14, 0.05), v3(2.0, 0.14, 0.20), 0.04);
}

/// A bundle of shafts round a core, `r` the radius of the core, with a crown of leaves.
pub fn pillar(h: f32, r: f32) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(DARK).tint(1.12));
    b.lathe(&[(r * 1.75, -0.2), (r * 1.75, r * 0.34), (r * 1.62, r * 0.42), (0.0, r * 0.42)], 8, true);
    b.with(paint(SLATE));
    b.lathe(&[(r * 1.52, r * 0.40), (r * 1.52, r * 0.62), (r * 1.34, r * 0.78), (r * 1.30, r * 0.92), (r * 0.9, r * 1.02)], 16, true);
    b.with(blocks(SLATE));
    b.lathe(&[(r * 0.86, r * 0.9), (r * 0.80, h - r)], 16, false);
    let foot = r * 0.9;
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        b.with(paint(if i % 2 == 0 { PALE } else { SLATE }).tint(0.92));
        let k = if i % 2 == 0 { 0.27 } else { 0.20 };
        b.cylinder(d * r * 0.88 + Vec3::Y * foot, d * r * 0.84 + Vec3::Y * (h - r * 1.3), r * k, r * k * 0.94, 8, false);
    }
    b.with(paint(GILT).tint(0.92));
    for t in [0.36f32, 0.70] {
        let y = lerp(foot, h - r * 1.3, t);
        b.lathe(&[(r * 1.02, y - r * 0.09), (r * 1.20, y - r * 0.05), (r * 1.20, y + r * 0.05), (r * 1.02, y + r * 0.09)], 16, true);
    }
    b.with(paint(SLATE));
    b.lathe(&[(r * 1.08, h - r * 1.42), (r * 1.18, h - r * 1.30), (r * 1.02, h - r * 1.18), (r * 1.22, h - r * 0.72), (r * 1.60, h - r * 0.30)], 16, true);
    b.with(paint(PALE));
    b.lathe(&[(r * 1.66, h - r * 0.32), (r * 1.72, h - r * 0.22), (r * 1.72, h), (0.0, h)], 8, true);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        b.with(paint(PALE).tint(1.05));
        b.tuft(d * r * 1.02 + Vec3::Y * (h - r * 1.20), Vec3::Y + d * 0.22, d, r * 1.05, r * 0.26, r * 0.42);
    }
    b.finish()
}

/// Rim of a hole in the vault, `r` wide, with the sky in it at y = 0.
pub fn oculus(r: f32) -> Mesh {
    let mut b = Builder::new();
    let n = 18;
    let at = |i: i32, r: f32, y: f32| v3((i as f32 / n as f32 * TAU).sin() * r, y, (i as f32 / n as f32 * TAU).cos() * r);
    let mut g = Rng::new(4);
    for i in 0..n {
        b.with(paint(PALE).tint(g.range(0.82, 1.08)));
        let (lo, hi) = (-0.62 - g.range(0.0, 0.26), 0.8);
        let mid = v3(0.0, -9.0, 0.0);
        b.face_to(at(i, r, lo), at(i + 1, r, lo), at(i + 1, r, hi), at(i, r, hi), Vec3::ZERO);
        b.face_to(at(i, r, lo), at(i + 1, r, lo), at(i + 1, r + 0.7, lo + 0.15), at(i, r + 0.7, lo + 0.15), mid);
        b.face_to(at(i, r + 0.7, lo + 0.15), at(i + 1, r + 0.7, lo + 0.15), at(i + 1, r + 0.8, hi), at(i, r + 0.8, hi), at(i, r * 9.0, 0.0));
    }
    b.with(glow(0xcfeaff, 1.7));
    b.disc(0.0, r + 0.05, n as u32, false);
    // Something has taken root up there.
    b.with(paint(0x3f6f62));
    for i in 0..9 {
        let a = g.f() * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        let l = g.range(0.8, 2.6);
        b.tube(&[d * r * 0.98 - Vec3::Y * 0.1, d * r * 0.93 - Vec3::Y * l * 0.4, d * r * 0.95 - Vec3::Y * l], &[0.05, 0.035, 0.008], 5, 1.0, d, false);
        for k in 0..4 {
            let y = -l * (0.25 + 0.2 * k as f32);
            let s = d.cross(Vec3::Y) * if (i + k) % 2 == 0 { 1.0 } else { -1.0 };
            b.tuft(d * r * 0.93 + Vec3::Y * y, s * 0.8 - Vec3::Y * 0.7 - d * 0.3, -d, 0.26, 0.07, 0.05);
        }
    }
    b.finish()
}

/// Slab of the floor, 4 m square, in a darker frame.
pub fn floor_tile() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(51);
    b.with(paint(0x2f3052));
    b.quad(v3(-2.0, -0.05, 2.0), v3(2.0, -0.05, 2.0), v3(2.0, -0.05, -2.0), v3(-2.0, -0.05, -2.0));
    for j in 0..2 {
        for i in 0..2 {
            b.with(Mat::hex(0x9396ba, layer::PLASTER, 0.72).model(model::ROUGH).tint(r.range(0.90, 1.12)));
            b.cube(v3(-1.0 + 2.0 * i as f32, -0.15 + r.s() * 0.010, -1.0 + 2.0 * j as f32), v3(0.982, 0.15, 0.982), 0.035);
        }
    }
    b.finish()
}

/// The way through the crypt, a strip 2.7 m wide and 4 m long with a stone set in every length.
pub fn way() -> Mesh {
    let mut b = Builder::new();
    let y = 0.016;
    let mut flat = |c: u32, k: f32, x0: f32, x1: f32, z0: f32, z1: f32, y: f32| {
        b.with(Mat::hex(c, layer::PLASTER, 0.6).model(model::ROUGH).tint(k));
        b.quad(v3(x0, y, z0), v3(x1, y, z0), v3(x1, y, z1), v3(x0, y, z1));
    };
    for s in 0..4 {
        flat(DARK, [1.0, 1.12, 0.94, 1.06][s], -1.12, 1.12, 2.0 - s as f32, 1.03 - s as f32, y);
    }
    for s in [-1.0f32, 1.0] {
        flat(PALE, 0.95, s * 1.24 - 0.11, s * 1.24 + 0.11, 2.0, -2.0, y);
        flat(GILT, 0.8, s * 1.10 - 0.025, s * 1.10 + 0.025, 2.0, -2.0, y + 0.003);
    }
    let mut diamond = |m: Mat, r: f32, y: f32| {
        b.with(m);
        b.quad(v3(-r * 0.62, y, 0.0), v3(0.0, y, r), v3(r * 0.62, y, 0.0), v3(0.0, y, -r));
    };
    diamond(paint(GILT).tint(0.8), 1.05, y + 0.003);
    diamond(paint(PALE), 0.98, y + 0.006);
    diamond(paint(DARK).tint(0.8), 0.72, y + 0.009);
    diamond(glow(RUNE, 0.55), 0.20, y + 0.012);
    b.finish()
}

/// Broad stair, 8 m wide, falling `drop` over `run` towards -Z; every nosing is pale.
pub fn stairs(run: f32, drop: f32) -> Mesh {
    let mut b = Builder::new();
    let n = (drop / 0.20).round() as i32;
    let d = run / n as f32;
    for i in 0..n {
        let z = -(i as f32 + 0.5) * d;
        let y = -(i as f32 + 0.5) * drop / n as f32;
        b.with(Mat::hex(0x8e91b6, layer::PLASTER, 0.75).model(model::ROUGH).tint(if i % 2 == 0 { 1.04 } else { 0.94 }));
        b.cube(v3(0.0, y - 0.36, z), v3(4.0, 0.36, d * 0.5 + 0.02), 0.0);
        b.with(paint(PALE));
        b.cube(v3(0.0, y - 0.03, z - d * 0.5 + 0.03), v3(4.0, 0.036, 0.055), 0.0);
    }
    b.finish()
}

/// Broken masonry.
pub fn rubble(seed: u64, c: u32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    for i in 0..9 {
        let s = if i < 3 { r.range(0.30, 0.46) } else { r.range(0.10, 0.24) };
        let q = r.in_disc() * if i < 3 { 0.6 } else { 1.3 };
        b.at(v3(q.x, s * 0.45, q.y), Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.5, r.f() * TAU, r.s() * 0.5));
        b.with(worn(c).tint(r.range(0.92, 1.14)));
        b.cube(Vec3::ZERO, v3(s, s * r.range(0.5, 0.8), s * r.range(0.6, 0.9)), s * 0.12);
        b.pop();
    }
    b.finish()
}

/// Where someone fell who was not one of them: a sword in the floor, a helmet, and the only
/// flowers for a mile.
pub fn lone_grave() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(9);
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU;
        b.at(v3(a.sin() * 0.62, 0.03, a.cos() * 0.62), turn(a));
        b.slab(v3(0.26, 0.17, 0.22), 60 + i, PALE, true);
        b.pop();
    }
    b.with(paint(0x4a6b45));
    b.disc(0.10, 0.62, 12, true);
    b.at(v3(0.0, 2.02, 0.0), tip(PI - 0.10) * turn(0.5));
    b.greatsword(1.95, paint(0xc8d2ea), paint(GILT), 0.0);
    b.pop();
    b.at(v3(0.40, 0.42, 0.34), turn(0.7) * Quat::from_rotation_z(-0.25));
    b.push(Mat4::from_scale(Vec3::splat(0.55)));
    helm(&mut b, 0xaeb6cc, 0.0, false);
    b.pop();
    b.pop();
    for i in 0..46 {
        let q = r.in_disc() * 1.5;
        let y = if q.length() < 0.7 { 0.12 } else { 0.0 };
        let h = r.range(0.16, 0.34);
        let p = v3(q.x, y, q.y);
        let t = p + v3(r.s() * 0.06, h, r.s() * 0.06);
        b.with(paint(0x3f8a5c));
        b.beam(p, t, 0.012, 0.012, Vec3::X, 0.0);
        b.with(Mat { emissive: 0.35, ..paint(if i % 4 == 0 { 0xffffff } else { 0x9fd8ff }) });
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU + i as f32;
            let d = v3(a.sin(), 0.35, a.cos());
            b.tuft(t, d, Vec3::Y, 0.075, 0.026, 0.01);
        }
        b.with(paint(0xffe08a));
        b.blob(0, |d| t + Vec3::Y * 0.012 + d * 0.016);
    }
    b.finish()
}

// ---------------------------------------------------------------- Giants

/// A great helm, 0.9 high, its middle at the origin. `eyes` is how brightly they burn.
fn helm(b: &mut Builder, c: u32, eyes: f32, horns: bool) {
    let n = |x: f32, y: f32, z: f32| v3(x, y, z).normalize();
    let cuts = [
        (n(-0.62, 0.0, 0.785), 0.335), (n(0.62, 0.0, 0.785), 0.335), (Vec3::X, 0.335), (Vec3::NEG_X, 0.335), (Vec3::NEG_Z, 0.40),
        (n(0.7, 0.0, -0.7), 0.42), (n(-0.7, 0.0, -0.7), 0.42), (Vec3::NEG_Y, 0.46), (n(0.62, 0.78, 0.0), 0.46), (n(-0.62, 0.78, 0.0), 0.46),
        (n(0.0, 0.72, 0.69), 0.50), (n(0.0, 0.80, -0.6), 0.48), (Vec3::Y, 0.52), (n(0.45, -0.62, 0.64), 0.46), (n(-0.45, -0.62, 0.64), 0.46),
    ];
    let m = paint(c);
    b.hewn_worn(&cuts, 0.020, &|i, n, edge| if edge { m.tint(1.25) } else if n.y < -0.9 { m.tint(0.3) } else { m.tint([1.06, 0.92, 0.84, 0.84, 0.8, 0.86, 0.86, 0.5, 1.0, 1.0, 1.12, 0.9, 1.1, 0.78, 0.72][i.min(14)]) });
    // On the two faces of the front: `x` out from the ridge, `o` off the steel.
    let front = |s: f32, x: f32, y: f32, o: f32| v3(s * x, y, (0.335 + o - 0.62 * x) / 0.785);
    for s in [-1.0f32, 1.0] {
        let plate = |b: &mut Builder, q: [(f32, f32); 4], o: f32| {
            let q = q.map(|(x, y)| front(s, x, y, o));
            b.face_to(q[0], q[1], q[2], q[3], Vec3::Z * 50.0);
        };
        // The slit rises outwards and comes to a point.
        b.with(paint(0x12132a));
        plate(b, [(0.030, -0.045), (0.315, 0.065), (0.315, 0.120), (0.030, 0.045)], 0.006);
        for (x, y) in [(0.085f32, -0.17f32), (0.085, -0.31), (0.155, -0.15), (0.155, -0.29)] {
            plate(b, [(x, y - 0.045), (x + 0.028, y - 0.037), (x + 0.028, y + 0.053), (x, y + 0.045)], 0.006);
        }
        if eyes > 0.0 {
            b.with(glow(RUNE, eyes));
            plate(b, [(0.075, -0.010), (0.255, 0.058), (0.290, 0.092), (0.085, 0.032)], 0.011);
        }
        // Brow plate, low over the nose.
        b.with(paint(GILT).tint(0.88));
        plate(b, [(0.0, 0.050), (0.330, 0.150), (0.330, 0.200), (0.0, 0.130)], 0.022);
        b.with(m.tint(0.6));
        plate(b, [(0.0, 0.028), (0.330, 0.128), (0.330, 0.152), (0.0, 0.052)], 0.014);
    }
    b.with(paint(GILT).tint(0.88));
    b.beam(v3(0.0, -0.40, 0.42), v3(0.0, 0.10, 0.43), 0.045, 0.03, Vec3::Z, 0.0);
    b.tuft(v3(0.0, 0.08, 0.44), v3(0.0, 1.0, 0.02), Vec3::Z, 0.40, 0.055, 0.05);
    if horns {
        for s in [-1.0f32, 1.0] {
            b.with(m.tint(1.12));
            let p = |x: f32, y: f32, z: f32| v3(s * x, y, z);
            b.tube(&[p(0.30, 0.24, -0.02), p(0.52, 0.30, -0.09), p(0.70, 0.50, -0.13), p(0.74, 0.82, -0.09), p(0.64, 1.18, 0.05)], &[0.13, 0.125, 0.10, 0.06, 0.003], 7, 1.0, Vec3::Z, true);
            b.with(paint(GILT).tint(0.88));
            b.blob(1, |d| p(0.33, 0.25, -0.03) + d * v3(0.08, 0.155, 0.155));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Giant {
    /// Standing, both hands on his sword.
    Whole,
    /// The same without the cloak, for lying down.
    Asleep,
    /// What is left standing of one who broke.
    Legs,
}

/// A giant in armour, 6 m to the top of his helm, feet at the origin.
pub fn giant(b: &mut Builder, c: u32, eyes: f32, how: Giant) {
    let m = paint(c);
    let gold = paint(GILT).tint(0.88);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.55;
        b.with(m.tint(0.86));
        b.cube(v3(x, 0.17, 0.16), v3(0.30, 0.17, 0.52), 0.06);
        b.cube(v3(x, 0.13, 0.72), v3(0.20, 0.12, 0.18), 0.05);
        b.at(v3(x, 0.0, 0.0), Quat::IDENTITY);
        b.with(m);
        b.lathe(&[(0.33, 0.24), (0.42, 0.95), (0.33, 1.50)], 8, true);
        b.with(gold);
        b.lathe(&[(0.36, 0.24), (0.38, 0.30), (0.36, 0.40), (0.30, 0.42)], 8, true);
        b.pop();
        b.with(m.tint(1.14));
        b.blob(1, |d| v3(x, 1.68, 0.10) + d * v3(0.36, 0.34, 0.38));
        b.with(m.tint(0.9));
        b.tuft(v3(x, 1.55, 0.42), v3(0.0, 1.0, 0.10), Vec3::Z, 0.62, 0.20, 0.10);
    }
    let cloak = |b: &mut Builder, top: usize| {
        let profile = [(1.78f32, 0.0f32), (1.60, 0.9), (1.40, 2.3), (1.24, 3.7), (1.05, 4.55), (0.72, 4.98)];
        b.push(Mat4::from_translation(v3(0.0, 0.0, -0.22)));
        b.with(m.tint(0.70));
        b.drape(&profile[..top], 6.0, 0.16, 1.12, TAU - 1.12, 0.80);
        let inner: Vec<(f32, f32)> = profile[..top].iter().map(|p| (p.0 * 0.96, p.1)).collect();
        b.with(m.tint(0.40));
        // From the inside it runs the other way round.
        b.push(Mat4::from_scale(v3(-1.0, 1.0, 1.0)));
        let from = b.mesh.idx.len();
        b.drape(&inner, 6.0, 0.16, 1.12, TAU - 1.12, 0.80);
        b.pop();
        let at = b.mesh.verts.len();
        let first = b.mesh.idx[from..].iter().copied().min().unwrap_or(0) as usize;
        for v in &mut b.mesh.verts[first..at] {
            let n = unpack_normal(v.normal);
            v.normal = pack_normal(-n, 0.0);
        }
        b.pop();
    };
    if how == Giant::Legs {
        cloak(b, 3);
        for s in [-1.0f32, 1.0] {
            b.at(v3(s * 0.55, 1.95, 0.0), turn(s) * tip(s * 0.2));
            b.slab(v3(0.40, 0.30, 0.36), 90 + (s > 0.0) as u64, c, true);
            b.pop();
        }
        b.at(v3(0.0, 3.4, 1.12), tip(PI));
        b.blade(0.4, 3.4, 0.26, 0.08, m);
        b.pop();
        return;
    }
    for s in [-1.0f32, 1.0] {
        b.at(v3(s * 0.50, 0.0, 0.0), Quat::IDENTITY);
        b.with(m.tint(0.86));
        b.lathe(&[(0.36, 1.75), (0.50, 2.70)], 8, true);
        b.pop();
    }
    if how == Giant::Whole {
        cloak(b, 6);
    }
    b.push(Mat4::from_scale(v3(1.0, 1.0, 0.74)));
    // Plates like the scales of a fish round the hips, then the chest.
    for (i, (r, y)) in [(1.16f32, 2.02f32), (1.06, 2.38), (0.94, 2.72)].into_iter().enumerate() {
        b.with(m.tint([0.92, 1.0, 1.08][i]));
        b.lathe(&[(r, y), (r * 0.82, y + 0.52), (r * 0.70, y + 0.54)], 10, true);
        b.with(gold);
        b.lathe(&[(r * 0.985, y - 0.045), (r * 1.02, y - 0.02), (r * 1.01, y + 0.045), (r * 0.98, y + 0.05)], 10, true);
    }
    b.with(m.tint(0.62));
    b.lathe(&[(0.72, 3.10), (0.74, 3.34)], 10, true);
    b.with(m.tint(1.04));
    b.lathe(&[(0.70, 3.30), (0.84, 3.46), (1.10, 4.06), (1.12, 4.38), (0.88, 4.80), (0.50, 4.98)], 10, true);
    b.with(gold);
    b.lathe(&[(0.60, 4.86), (0.66, 4.92), (0.54, 5.20), (0.46, 5.20)], 10, true);
    b.pop();
    b.sign(v3(0.0, 4.06, 0.86), 0.30, gold);
    // What hangs in front, with the same sign woven in.
    let hang = |y: f32| lerp(0.88, 1.00, (3.1 - y) / 2.4);
    for (k, c, o) in [(1.0f32, GILT, 0.0f32), (0.84, 0x4b3f86, 0.02)] {
        b.with(paint(c).tint(0.9));
        let w = |y: f32| lerp(0.36, 0.50, (3.1 - y) / 2.4) * k;
        let ys = [3.06f32, 2.3, 1.5, 0.95 + (1.0 - k) * 0.4];
        for q in ys.windows(2) {
            b.quad(v3(-w(q[1]), q[1], hang(q[1]) + o), v3(w(q[1]), q[1], hang(q[1]) + o), v3(w(q[0]), q[0], hang(q[0]) + o), v3(-w(q[0]), q[0], hang(q[0]) + o));
        }
        let y = ys[3];
        b.tri3(v3(-w(y), y, hang(y) + o), v3(0.0, y - 0.42 * k, hang(y) + o + 0.02), v3(w(y), y, hang(y) + o));
    }
    b.sign(v3(0.0, 1.95, hang(1.95) + 0.04), 0.27, gold);
    for s in [-1.0f32, 1.0] {
        let p = |x: f32, y: f32, z: f32| v3(s * x, y, z);
        b.with(m.tint(0.88));
        b.tube(&[p(1.10, 4.42, 0.0), p(1.30, 4.05, 0.08), p(1.36, 3.62, 0.22)], &[0.34, 0.31, 0.27], 8, 1.0, Vec3::Z, true);
        b.with(m.tint(1.12));
        b.blob(1, |d| p(1.37, 3.55, 0.22) + d * v3(0.32, 0.30, 0.34));
        b.tuft(p(1.40, 3.60, 0.0), p(0.45, 0.25, -1.0), p(1.0, 0.2, 0.0), 0.55, 0.16, 0.05);
        b.with(m.tint(0.95));
        b.tube(&[p(1.34, 3.52, 0.34), p(0.86, 3.58, 0.80), p(0.40, 3.68, 1.06)], &[0.27, 0.31, 0.20], 8, 1.0, Vec3::Y, true);
        b.with(gold);
        b.tube(&[p(0.92, 3.57, 0.76), p(0.84, 3.59, 0.82)], &[0.335, 0.335], 8, 1.0, Vec3::Y, true);
        // Fist on fist.
        b.with(m.tint(1.10));
        let y = if s > 0.0 { 3.62 } else { 3.90 };
        b.blob(1, |d| v3(s * 0.06, y, 1.14) + d * v3(0.30, 0.19, 0.24));
        for k in 0..4 {
            let q = v3(-s * (-0.02 + 0.075 * k as f32), y, 1.34);
            b.tube(&[q + v3(0.0, 0.12, -0.06), q + v3(0.0, 0.03, 0.03), q + v3(0.0, -0.13, -0.03)], &[0.052, 0.058, 0.045], 5, 1.0, Vec3::X, true);
        }
        // Three plates over each shoulder, the topmost with a rising point.
        for (i, (r, y, x)) in [(0.50f32, 4.14f32, 1.36f32), (0.60, 4.40, 1.30), (0.70, 4.66, 1.16)].into_iter().enumerate() {
            b.at(p(x, y, 0.0), tip(-s * (0.55 - 0.12 * i as f32)));
            b.with(m.tint([0.86, 0.98, 1.12][i]));
            b.blob(2, |d| v3(d.x * r, d.y.max(-0.12) * r * 0.62, d.z * r * 1.04));
            b.with(gold);
            let ring: Vec<Vec3> = (0..=16).map(|k| k as f32 / 16.0 * TAU).map(|a| v3(a.cos() * r * 1.0, -0.075 * r, a.sin() * r * 1.04)).collect();
            b.tube(&ring, &[0.040; 17], 5, 1.0, Vec3::Y, false);
            b.pop();
        }
        b.with(m.tint(1.18));
        b.tuft(p(1.30, 4.92, 0.0), p(0.55, 1.0, -0.12), p(-1.0, 0.55, 0.0), 0.95, 0.24, 0.10);
    }
    // The sword stands point down between his feet.
    b.at(v3(0.0, 4.02, 1.14), tip(PI));
    b.greatsword(4.02, m.tint(1.12), gold, if eyes > 0.0 { 0.9 } else { 0.0 });
    b.pop();
    b.at(v3(0.0, 5.46, 0.10), Quat::from_rotation_x(0.13));
    b.push(Mat4::from_scale(Vec3::splat(0.98)));
    helm(b, c, eyes, true);
    b.pop();
    b.pop();
}

/// One of ten along the hall, on a plinth.
pub fn statue(how: Giant) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(DARK).tint(1.1));
    b.cube(v3(0.0, 0.16, 0.05), v3(1.95, 0.16, 1.85), 0.05);
    b.with(blocks(SLATE));
    b.cube(v3(0.0, 0.62, 0.05), v3(1.72, 0.34, 1.62), 0.03);
    b.with(paint(PALE));
    b.cube(v3(0.0, 1.04, 0.05), v3(1.88, 0.10, 1.78), 0.05);
    b.with(paint(GILT));
    b.cube(v3(0.0, 0.62, 1.68), v3(0.85, 0.20, 0.03), 0.0);
    b.push(Mat4::from_translation(v3(0.0, 1.14, 0.0)));
    giant(&mut b, SLATE, 1.6, how);
    b.pop();
    if how == Giant::Legs {
        b.at(v3(1.1, 0.55, 2.6), turn(0.6) * Quat::from_rotation_x(-0.35) * tip(0.4));
        b.push(Mat4::from_scale(Vec3::splat(1.08)));
        helm(&mut b, SLATE, 0.0, true);
        b.pop();
        b.pop();
    }
    b.finish()
}

/// Out in the grass: twenty metres of him, moss on his shoulders. `legs`: the other one.
pub fn colossus(legs: bool) -> Mesh {
    let mut b = Builder::new();
    b.push(Mat4::from_scale(Vec3::splat(3.3)));
    giant(&mut b, SAND, if legs { 0.0 } else { 1.2 }, if legs { Giant::Legs } else { Giant::Whole });
    if !legs {
        for (x, y, z, s) in [(1.18f32, 5.06f32, -0.1f32, 0.34f32), (-1.22, 5.04, 0.05, 0.30), (0.05, 6.02, 0.0, 0.26), (-0.95, 5.0, 0.35, 0.18)] {
            b.with(Mat::hex(MOSS, layer::GRASS, 0.95).model(model::ROUGH));
            b.blob(2, |d| v3(x, y, z) + d * v3(s, s * 0.22, s));
        }
    }
    b.pop();
    b.finish()
}

/// His helmet, where it rolled to.
pub fn fallen_helm() -> Mesh {
    let mut b = Builder::new();
    b.at(v3(0.0, 1.0, 0.0), Quat::from_rotation_x(-0.30) * tip(0.38));
    b.push(Mat4::from_scale(Vec3::splat(3.56)));
    helm(&mut b, SAND, 0.0, true);
    b.with(Mat::hex(MOSS, layer::GRASS, 0.95).model(model::ROUGH));
    b.blob(2, |d| v3(0.02, 0.47, -0.05) + d * v3(0.25, 0.06, 0.25));
    b.pop();
    b.pop();
    b.finish()
}

/// A tomb with its owner asleep on it, head at -Z.
pub fn sarcophagus() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(DARK).tint(1.1));
    b.cube(v3(0.0, 0.08, 0.0), v3(0.80, 0.10, 1.50), 0.03);
    b.with(blocks(SLATE));
    b.cube(v3(0.0, 0.44, 0.0), v3(0.62, 0.28, 1.30), 0.02);
    b.with(paint(PALE));
    b.cube(v3(0.0, 0.80, 0.0), v3(0.74, 0.08, 1.44), 0.03);
    b.with(paint(SLATE));
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            let z = -0.96 + 0.64 * k as f32;
            b.cube(v3(s * 0.64, 0.44, z), v3(0.03, 0.25, 0.05), 0.0);
        }
        b.at(v3(s * 0.64, 0.45, 0.0), turn(s * PI * 0.5));
        b.sign(Vec3::Z * 0.02, 0.18, paint(GILT));
        b.pop();
    }
    b.push(Mat4::from_translation(v3(0.0, 1.02, 1.12)) * Mat4::from_rotation_x(-PI / 2.0) * Mat4::from_scale(Vec3::splat(0.36)));
    giant(&mut b, PALE, 0.0, Giant::Asleep);
    b.pop();
    b.finish()
}

/// Oak and brass, 0.92 m wide, front at +Z.
pub fn chest(open: bool) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(12);
    let (w, d, h) = (0.46f32, 0.30f32, 0.44f32);
    let wood = |k: f32| Mat::hex(0x8a5230, layer::PLANK, 0.8).model(model::ROUGH).tint(k);
    let brass = paint(GILT);
    let dark = paint(0x2a1a20);
    // Boards, open on top.
    b.with(wood(1.25));
    b.cube(v3(0.0, h * 0.5, d - 0.02), v3(w, h * 0.5, 0.02), 0.006);
    b.cube(v3(0.0, h * 0.5, -d + 0.02), v3(w, h * 0.5, 0.02), 0.006);
    for s in [-1.0f32, 1.0] {
        b.with(wood(1.10));
        b.cube(v3(s * (w - 0.02), h * 0.5, 0.0), v3(0.02, h * 0.5, d - 0.04), 0.0);
    }
    b.with(dark);
    b.cube(v3(0.0, 0.05, 0.0), v3(w - 0.04, 0.04, d - 0.04), 0.0);
    b.with(brass);
    b.cube(v3(0.0, 0.035, 0.0), v3(w + 0.02, 0.035, d + 0.02), 0.01);
    for s in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            b.cube(v3(s * (w - 0.015), h * 0.5, z * (d - 0.015)), v3(0.035, h * 0.5, 0.035), 0.01);
        }
        b.cube(v3(s * 0.20, h * 0.5, d), v3(0.028, h * 0.5, 0.012), 0.004);
        b.cube(v3(0.0, h - 0.02, s * d), v3(w, 0.025, 0.014), 0.004);
        b.cube(v3(s * w, h - 0.02, 0.0), v3(0.014, 0.025, d), 0.004);
    }
    if open {
        b.with(paint(0xffc64a).tint(0.9));
        b.blob(2, |q| v3(0.0, 0.30, 0.0) + v3(q.x * 0.41, (q.y.max(0.0)) * 0.19 + noise2(q.x * 5.0, q.z * 5.0, 3) * 0.03, q.z * 0.25));
        for i in 0..42 {
            let q = r.in_disc();
            let y = 0.30 + 0.19 * (1.0 - q.length_squared()).max(0.0).sqrt();
            let n = v3(q.x * 0.8 + r.s() * 0.4, 1.0, q.y * 0.8 + r.s() * 0.4).normalize();
            let p = v3(q.x * 0.38, y + 0.012, q.y * 0.23);
            b.with(Mat { emissive: 0.25, ..paint(if i % 3 == 0 { 0xffe58a } else { 0xffc64a }) });
            b.cylinder(p, p + n * 0.012, 0.038, 0.038, 10, true);
        }
        for (x, z, c, s) in [(-0.22f32, 0.08f32, 0x58c8ff, 0.075f32), (0.16, 0.12, 0xff5a7a, 0.065), (0.26, -0.06, 0x7dffb0, 0.05)] {
            let p = v3(x, 0.30 + 0.19 * (1.0 - (x / 0.41).powi(2) - (z / 0.25).powi(2)).max(0.0).sqrt() + 0.045, z);
            b.with(Mat { emissive: 0.7, ..paint(c) });
            b.blob(0, |q| p + q * v3(s, s * 1.25, s));
        }
    }
    // The lid: half a barrel, hollow, hinged at the back.
    b.at(v3(0.0, h, -d), Quat::from_rotation_x(if open { -1.95 } else { 0.0 }));
    let n = 8;
    let arc = |i: usize, k: f32| {
        let a = i as f32 / n as f32 * PI;
        v3(0.0, a.sin() * 0.25 * k, d - a.cos() * d * k)
    };
    for i in 0..n {
        let (p, q) = (arc(i, 1.0), arc(i + 1, 1.0));
        let (u, t) = (arc(i, 0.88), arc(i + 1, 0.88));
        let x = |p: Vec3, x: f32| v3(x, p.y, p.z);
        let mid = v3(0.0, 0.05, d);
        b.with(wood(1.25 + 0.10 * (i % 2) as f32));
        b.face_to(x(p, -w), x(p, w), x(q, w), x(q, -w), mid + (p + q - mid * 2.0) * 9.0);
        b.with(dark);
        b.face_to(x(u, -w), x(u, w), x(t, w), x(t, -w), mid);
        for s in [-1.0f32, 1.0] {
            b.with(wood(1.05));
            b.tri_to(x(mid, s * w), x(p, s * w), x(q, s * w), x(mid, s * 9.0));
            b.with(dark);
            b.tri_to(x(mid, s * (w - 0.03)), x(u, s * (w - 0.03)), x(t, s * (w - 0.03)), x(mid, 0.0));
        }
        b.with(brass);
        for c in [-w + 0.03, -0.20, 0.20, w - 0.03] {
            let (p, q) = (arc(i, 1.03), arc(i + 1, 1.03));
            b.face_to(x(p, c - 0.034), x(p, c + 0.034), x(q, c + 0.034), x(q, c - 0.034), mid + (p + q - mid * 2.0) * 9.0);
        }
    }
    b.with(brass);
    for (y, z) in [(0.0f32, 2.0 * d), (0.0, 0.0)] {
        b.cube(v3(0.0, y + 0.012, z), v3(w + 0.008, 0.022, 0.014), 0.004);
    }
    // Lock with a stone in it.
    b.cube(v3(0.0, -0.02, 2.0 * d + 0.015), v3(0.075, 0.09, 0.02), 0.012);
    b.with(Mat { emissive: 0.8, ..paint(0x58c8ff) });
    b.blob(0, |q| v3(0.0, -0.01, 2.0 * d + 0.036) + q * 0.036);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- Fire

/// A bowl on three clawed legs, 1.45 m high.
pub fn brazier() -> Mesh {
    let mut b = Builder::new();
    let iron = paint(0x3d3f63);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        b.with(iron);
        b.tube(&[d * 0.62 + Vec3::Y * 0.03, d * 0.40 + Vec3::Y * 0.16, d * 0.17 + Vec3::Y * 0.55, d * 0.30 + Vec3::Y * 0.98, d * 0.52 + Vec3::Y * 1.20], &[0.05, 0.055, 0.045, 0.045, 0.03], 6, 1.0, d, true);
        b.with(paint(GILT));
        b.blob(1, |q| d * 0.62 + Vec3::Y * 0.06 + q * 0.085);
        b.blob(1, |q| d * 0.545 + Vec3::Y * 1.20 + q * 0.075);
    }
    b.with(paint(GILT));
    b.lathe(&[(0.18, 0.50), (0.22, 0.55), (0.18, 0.60)], 10, true);
    b.with(iron.tint(1.2));
    b.lathe(&[(0.10, 0.92), (0.36, 1.02), (0.55, 1.22), (0.60, 1.40)], 12, true);
    b.with(paint(GILT));
    b.lathe(&[(0.60, 1.38), (0.66, 1.40), (0.66, 1.47), (0.56, 1.47), (0.50, 1.36)], 12, true);
    b.with(glow(GHOST_FIRE[0], 0.7));
    b.disc(1.38, 0.54, 12, true);
    b.finish()
}

/// A small bowl on an arm, its wall at z = 0.
pub fn sconce() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x3d3f63));
    b.cube(v3(0.0, -0.05, 0.03), v3(0.11, 0.30, 0.03), 0.01);
    b.tube(&[v3(0.0, -0.25, 0.05), v3(0.0, -0.32, 0.26), v3(0.0, -0.12, 0.42)], &[0.035, 0.035, 0.05], 6, 1.0, Vec3::X, true);
    b.lathe_at(v3(0.0, -0.14, 0.42), &[(0.05, 0.0), (0.19, 0.08), (0.21, 0.17)], 10);
    b.with(paint(GILT));
    b.lathe_at(v3(0.0, 0.02, 0.42), &[(0.21, 0.0), (0.24, 0.02), (0.22, 0.06), (0.16, 0.0)], 10);
    b.finish()
}

/// Broken paving of the old road, a patch of 4 m.
pub fn paving(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    for j in 0..4 {
        for i in 0..4 {
            if r.chance(0.24) {
                continue;
            }
            b.at(v3(-1.5 + i as f32 + r.s() * 0.05, -0.10 + r.range(0.0, 0.05), -1.5 + j as f32 + r.s() * 0.05), Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.035, r.s() * 0.06, r.s() * 0.035));
            b.with(worn(SAND).tint(r.range(0.84, 1.04)));
            b.cube(Vec3::ZERO, v3(0.47, 0.13, 0.47), 0.04);
            b.pop();
        }
    }
    b.finish()
}

/// Colours of a fire from the outside in.
pub const GHOST_FIRE: [u32; 3] = [0x2f62ff, 0x6fc0ff, 0xf2fbff];
pub const WOOD_FIRE: [u32; 3] = [0xff4a1c, 0xffa02a, 0xfff2b8];
/// Drawings of a fire before it starts again.
pub const DRAWINGS: usize = 10;

/// One drawing of a fire a metre high, flat, to be turned towards whoever looks at it: three
/// colours, each with tongues of its own that whip upwards, and licks that tear off and fly.
pub fn flame(colors: [u32; 3], frame: usize) -> Mesh {
    let mut b = Builder::new();
    let time = frame as f32 / DRAWINGS as f32;
    // Round at the bottom, hollow towards the tip; a wave runs up through it.
    let tongue = |b: &mut Builder, x: f32, y: f32, w: f32, h: f32, lean: f32, phase: f32, z: f32| {
        let n = 14;
        let mid = |u: f32| x + lean * u * u + 0.115 * h * u * (4.6 * u - (time + phase) * TAU).sin();
        let half = |u: f32| w * if u < 0.24 { (1.0 - (1.0 - u / 0.24).powi(2)).max(0.0).sqrt() } else { ((1.0 - u) / 0.76).max(0.0).powf(1.45) };
        for i in 0..n {
            let (u0, u1) = ((i as f32 / n as f32).powf(1.35), ((i + 1) as f32 / n as f32).powf(1.35));
            let p = |u: f32, s: f32| v3(mid(u) + s * half(u).max(1e-4), y + u * h, z);
            b.quad(p(u0, -1.0), p(u0, 1.0), p(u1, 1.0), p(u1, -1.0));
        }
    };
    let wave = |p: f32| ((time + p) * TAU).sin();
    b.with(glow(colors[0], 0.95));
    tongue(&mut b, 0.0, -0.08, 0.27, 1.02 + 0.10 * wave(0.0), 0.05 * wave(0.2), 0.0, 0.0);
    for (i, (x, w, h, lean)) in [(-0.20f32, 0.17f32, 0.66f32, 0.02f32), (0.21, 0.16, 0.58, -0.04), (-0.33, 0.10, 0.34, -0.05), (0.34, 0.095, 0.40, 0.03)].into_iter().enumerate() {
        let p = 0.17 + 0.29 * i as f32;
        tongue(&mut b, x, -0.07, w, h * (1.0 + 0.22 * wave(p)), lean, p, -0.004 - 0.002 * i as f32);
    }
    for i in 0..3 {
        // Torn off, it shrinks as it climbs.
        let t = (time + 0.35 * i as f32).fract();
        let s = (1.0 - t).powf(0.7) * smoothstep(0.0, 0.2, t);
        let x = [-0.15f32, 0.17, 0.03][i] + (t * 4.0 + i as f32 * 2.0).sin() * 0.06;
        tongue(&mut b, x, 0.52 + t * 0.80, 0.055 * s, 0.24 * s, 0.05, 0.3 * i as f32, 0.002);
    }
    b.with(glow(colors[1], 1.25));
    tongue(&mut b, 0.0, -0.06, 0.19, 0.72 + 0.08 * wave(0.1), 0.04 * wave(0.3), 0.06, 0.03);
    for (i, (x, w, h)) in [(-0.16f32, 0.10f32, 0.40f32), (0.165, 0.095, 0.35)].into_iter().enumerate() {
        let p = 0.22 + 0.31 * i as f32;
        tongue(&mut b, x, -0.06, w, h * (1.0 + 0.2 * wave(p)), 0.0, p, 0.026);
    }
    b.with(glow(colors[2], 1.7));
    tongue(&mut b, 0.0, -0.05, 0.115, 0.44 + 0.05 * wave(0.15), 0.02 * wave(0.4), 0.12, 0.06);
    b.finish()
}

/// Wheel of candles on a chain `h` long; the origin is the wheel.
pub fn chandelier(h: f32) -> Mesh {
    let mut b = Builder::new();
    let iron = paint(0x3d3f63);
    let at = |i: f32, n: f32, r: f32, y: f32| v3((i / n * TAU).sin() * r, y, (i / n * TAU).cos() * r);
    for i in 0..16 {
        b.with(iron.tint(if i % 2 == 0 { 1.0 } else { 1.2 }));
        b.beam(at(i as f32, 16.0, 1.5, 0.0), at(i as f32 + 1.0, 16.0, 1.5, 0.0), 0.10, 0.20, Vec3::Y, 0.0);
    }
    for i in 0..4 {
        b.with(iron);
        b.beam(at(i as f32, 4.0, 1.46, 0.05), v3(0.0, 2.0, 0.0), 0.035, 0.035, Vec3::Y, 0.0);
        b.beam(at(i as f32, 4.0, 1.46, 0.0), at(i as f32 + 2.0, 4.0, 1.46, 0.0), 0.07, 0.07, Vec3::Y, 0.0);
    }
    b.with(iron.tint(1.1));
    b.blob(1, |q| q * v3(0.20, 0.26, 0.20));
    b.blob(1, |q| v3(0.0, 2.0, 0.0) + q * 0.12);
    let links = ((h - 2.0) / 0.34) as i32;
    for i in 0..links {
        let y = 2.0 + (i as f32 + 0.5) * (h - 2.0) / links as f32;
        b.at(v3(0.0, y, 0.0), turn(i as f32 * PI * 0.5));
        b.with(iron.tint(1.1));
        b.cube(v3(-0.055, 0.0, 0.0), v3(0.018, 0.19, 0.018), 0.0);
        b.cube(v3(0.055, 0.0, 0.0), v3(0.018, 0.19, 0.018), 0.0);
        b.pop();
    }
    for i in 0..8 {
        let p = at(i as f32, 8.0, 1.5, 0.10);
        b.with(paint(GILT));
        b.lathe_at(p, &[(0.05, 0.0), (0.16, 0.05), (0.16, 0.09), (0.0, 0.09)], 8);
        b.with(paint(0xe9ecff));
        b.lathe_at(p + Vec3::Y * 0.09, &[(0.065, 0.0), (0.060, 0.26), (0.0, 0.26)], 7);
        b.with(glow(GHOST_FIRE[1], 2.4));
        b.lathe_at(p + Vec3::Y * 0.35, &[(0.0, 0.0), (0.055, 0.07), (0.040, 0.16), (0.0, 0.32)], 7);
    }
    b.finish()
}

/// A long banner with a torn hem; it hangs from the origin, 2 m wide, `h` long.
pub fn banner(h: f32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let n = 10;
    let len: Vec<f32> = (0..=n).map(|i| h * if i % 2 == 0 { r.range(0.93, 1.0) } else { r.range(0.80, 0.92) }).collect();
    let sway = |x: f32, y: f32| 0.10 * (x * 3.1 + y * 0.5 + seed as f32).sin() * (y / h) + 0.05 * (y * 1.3).sin() + 0.12;
    b.with(paint(GILT));
    b.beam(v3(-1.18, 0.0, 0.10), v3(1.18, 0.0, 0.10), 0.09, 0.09, Vec3::Y, 0.0);
    for s in [-1.0f32, 1.0] {
        b.blob(1, |d| v3(s * 1.22, 0.0, 0.10) + d * 0.10);
    }
    let rows = 7;
    for i in 0..n {
        for j in 0..rows {
            let x = |i: usize| (i as f32 / n as f32 * 2.0 - 1.0) * (1.0 - 0.0 * j as f32);
            let y = |i: usize, j: usize| -len[i] * j as f32 / rows as f32;
            let p = |i: usize, j: usize| v3(x(i), y(i, j), sway(x(i), -y(i, j)));
            let edge = i == 0 || i == n - 1;
            let fold = 0.5 + 0.5 * ((x(i) * 3.1 + j as f32 * 0.6 + seed as f32).cos());
            b.with(paint(if edge { GILT } else { 0x6d2f86 }).tint(0.72 + 0.34 * fold));
            b.quad(p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), p(i, j));
        }
    }
    b.sign(v3(0.0, -h * 0.34, 0.33), 0.56, paint(GILT));
    b.finish()
}

/// The runner from the door to the throne: half a width of 2.2 m, `len` long towards -Z, worn
/// through in places.
pub fn carpet(len: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(40);
    let rows = (len / 0.8) as i32;
    let xs = [-2.2f32, -1.95, -1.80, -0.7, 0.7, 1.80, 1.95, 2.2];
    for j in 0..rows {
        let (z0, z1) = (-j as f32 * len / rows as f32, -(j + 1) as f32 * len / rows as f32);
        for i in 0..7 {
            let c = match i {
                1 | 5 => GILT,
                _ => 0x8e2450,
            };
            b.with(cloth(c).tint(if i == 3 { 1.10 } else { 1.0 } * r.range(0.95, 1.04)));
            b.quad(v3(xs[i], 0.03, z0), v3(xs[i + 1], 0.03, z0), v3(xs[i + 1], 0.03, z1), v3(xs[i], 0.03, z1));
        }
    }
    b.finish()
}

// ---------------------------------------------------------------- The throne and the clock

/// Heights and radii of the steps under the throne.
pub const STEPS: [(f32, f32); 6] = [(0.3, 9.0), (0.6, 8.0), (0.9, 7.0), (1.2, 6.0), (1.5, 5.1), (1.8, 4.3)];

pub fn throne_steps() -> Mesh {
    let mut b = Builder::new();
    for (i, (y, r)) in STEPS.into_iter().enumerate() {
        b.with(Mat::hex(if i % 2 == 0 { 0x8a8db4 } else { 0x7b7ea6 }, layer::PLASTER, 0.75).model(model::ROUGH));
        b.lathe(&[(r, y - 0.32), (r, y - 0.05)], 48, true);
        b.lathe(&[(r + 0.05, y), (STEPS.get(i + 1).map_or(0.0, |s| s.1 - 0.05), y)], 48, true);
        b.with(paint(if i % 2 == 0 { GILT } else { PALE }));
        b.lathe(&[(r + 0.02, y - 0.075), (r + 0.06, y - 0.06), (r + 0.06, y), (r - 0.10, y + 0.004)], 48, true);
    }
    // The runner goes up with them.
    let xs = [-2.2f32, -1.95, -1.80, -0.6, 0.6, 1.80, 1.95, 2.2];
    for (i, (y, r)) in STEPS.into_iter().enumerate() {
        let z = |x: f32, r: f32| (r * r - x * x).max(0.0).sqrt();
        let next = STEPS.get(i + 1).map_or(1.4, |s| s.1);
        for k in 0..7 {
            let (x0, x1) = (xs[k], xs[k + 1]);
            b.with(cloth(if k == 1 || k == 5 { GILT } else { 0x8e2450 }));
            b.quad(v3(x0, y + 0.03, z(x0, r + 0.09)), v3(x1, y + 0.03, z(x1, r + 0.09)), v3(x1, y + 0.03, z(x1, next)), v3(x0, y + 0.03, z(x0, next)));
            b.with(cloth(if k == 1 || k == 5 { GILT } else { 0x6f1b40 }));
            b.quad(v3(x0, y - 0.30, z(x0, r + 0.10)), v3(x1, y - 0.30, z(x1, r + 0.10)), v3(x1, y + 0.03, z(x1, r + 0.09)), v3(x0, y + 0.03, z(x0, r + 0.09)));
        }
    }
    b.finish()
}

/// The seat is 0.78 m high; whoever sits on it has his back at z = -0.45. Ten swords stand
/// behind it like the hours on a dial, and none of them points at midnight.
pub fn throne() -> Mesh {
    let mut b = Builder::new();
    let steel = paint(0xa9b2dc);
    for i in 0..5 {
        for s in [-1.0f32, 1.0] {
            let a = s * (0.30 + 0.27 * i as f32);
            let l = [7.4f32, 7.0, 6.4, 5.7, 4.9][i];
            b.at(v3(s * 0.25, 1.35, -1.25 - 0.06 * i as f32) - Quat::from_rotation_z(-a) * Vec3::Y * 0.4, tip(-a));
            b.greatsword(l, steel.tint(1.15 - 0.05 * i as f32), paint(GILT), 1.3);
            b.pop();
        }
    }
    b.with(paint(DARK));
    b.cube(v3(0.0, 0.14, -0.20), v3(1.45, 0.14, 1.05), 0.03);
    b.with(paint(SLATE));
    b.cube(v3(0.0, 0.42, -0.20), v3(1.12, 0.28, 0.62), 0.03);
    b.with(paint(GILT));
    b.cube(v3(0.0, 0.66, 0.42), v3(1.10, 0.05, 0.04), 0.01);
    // A high back that comes to a point.
    let back = |k: f32| {
        let mut p = vec![v2(-0.98 * k, 0.2), v2(0.98 * k, 0.2), v2(1.06 * k, 3.0)];
        let a = Arch::new(1.06 * k, 3.0, 0.9);
        p.extend((1..8).map(|i| a.at(1.0 - i as f32 / 4.0)));
        p.push(v2(-1.06 * k, 3.0));
        p
    };
    b.with(paint(GILT));
    b.prism(&back(1.0), -0.95, -0.56);
    b.with(paint(DARK));
    b.prism(&back(0.91), -1.02, -0.52);
    b.with(cloth(0x5b2f8c));
    b.prism(&back(0.78), -0.9, -0.47);
    b.with(paint(GILT));
    for y in 0..4 {
        for x in -1..=1 {
            let q = v3(x as f32 * 0.42 + if y % 2 == 0 { 0.0 } else { 0.21 }, 1.45 + 0.42 * y as f32, -0.46);
            if q.x < 0.5 {
                b.blob(0, |d| q + d * 0.045);
            }
        }
    }
    b.sign(v3(0.0, 3.55, -0.42), 0.42, paint(GILT));
    b.with(cloth(0x6a38a0));
    b.cube(v3(0.0, 0.72, -0.06), v3(0.74, 0.075, 0.44), 0.05);
    for s in [-1.0f32, 1.0] {
        b.with(paint(SLATE));
        b.cube(v3(s * 0.94, 0.72, -0.10), v3(0.20, 0.42, 0.52), 0.04);
        b.with(paint(GILT));
        b.cube(v3(s * 0.94, 1.18, -0.06), v3(0.25, 0.06, 0.60), 0.03);
        // Each arm ends in a helmet that looks at the visitor.
        b.at(v3(s * 0.94, 1.02, 0.52), Quat::IDENTITY);
        b.push(Mat4::from_scale(Vec3::splat(0.50)));
        helm(&mut b, PALE, 1.2, true);
        b.pop();
        b.pop();
        // Spires.
        b.with(paint(SLATE));
        b.at(v3(s * 1.24, 0.0, -0.80), Quat::IDENTITY);
        b.lathe(&[(0.24, 0.0), (0.20, 3.1), (0.30, 3.2), (0.30, 3.4), (0.18, 3.5), (0.0, 4.7)], 6, true);
        b.with(paint(GILT));
        b.lathe(&[(0.24, 1.2), (0.28, 1.25), (0.24, 1.3)], 6, true);
        b.pop();
    }
    b.finish()
}

/// The great clock over the throne, seen from +Z, its middle at the origin. Moonlight comes
/// through it, or morning.
pub fn clock_window(dawn: bool) -> Mesh {
    let mut b = Builder::new();
    let at = |t: f32, r: f32| v2((t * TAU).sin(), (t * TAU).cos()) * r * ROSE;
    let glass: [u32; 6] = if dawn { [0xffa84a, 0xffcf7a, 0xff7f5c, 0xffe9b0, 0xff9a7a, 0xfff6dc] } else { [0x2d62f0, 0x5aa2ff, 0x5a48e0, 0x9ed6ff, 0x3f7dff, 0xd8f0ff] };
    let base = if dawn { 1.9 } else { 1.35 };
    let pane = |b: &mut Builder, c: usize, k: f32, t0: f32, t1: f32, r0: f32, r1: f32| {
        b.with(glow(glass[c % 6], base * k));
        for i in 0..3 {
            let (a, d) = (lerp(t0, t1, i as f32 / 3.0), lerp(t0, t1, (i + 1) as f32 / 3.0));
            b.quad(at(a, r0).extend(0.0), at(d, r0).extend(0.0), at(d, r1).extend(0.0), at(a, r1).extend(0.0));
        }
    };
    let h = |i: i32, k: i32| 0.82 + 0.36 * hash01(i, k, 77);
    for i in 0..12 {
        let t = i as f32 / 12.0;
        let half = 0.5 / 12.0;
        pane(&mut b, if i % 2 == 0 { 3 } else { 5 }, h(i, 0), t - half, t + half, 0.735, 0.93);
        pane(&mut b, if i % 2 == 0 { 0 } else { 2 }, h(i, 1), t, t + half, 0.52, 0.735);
        pane(&mut b, if i % 2 == 0 { 4 } else { 0 }, h(i, 2), t + half, t + half * 2.0, 0.52, 0.735);
        pane(&mut b, 1, h(i, 3), t, t + half, 0.295, 0.52);
        pane(&mut b, 3, h(i, 4), t + half, t + half * 2.0, 0.295, 0.52);
        if i % 2 == 0 {
            pane(&mut b, 5, 1.1, t, t + 1.0 / 6.0, 0.10, 0.295);
        }
    }
    // Lead and stone.
    let lead = paint(0x2c2d50);
    let ring = |b: &mut Builder, r: f32, w: f32, z: f32, n: i32| {
        for i in 0..n {
            let (t0, t1) = (i as f32 / n as f32 - 0.0015, (i + 1) as f32 / n as f32 + 0.0015);
            b.beam(at(t0, r).extend(z * 0.5), at(t1, r).extend(z * 0.5), w * ROSE, z, Vec3::Z, 0.0);
        }
    };
    let bar = |b: &mut Builder, p: Vec2, q: Vec2, w: f32, z: f32| b.beam(p.extend(z * 0.5), q.extend(z * 0.5), w, z, Vec3::Z, 0.0);
    b.with(lead);
    ring(&mut b, 0.735, 0.036, 0.24, 48);
    ring(&mut b, 0.295, 0.032, 0.24, 24);
    ring(&mut b, 0.52, 0.010, 0.10, 36);
    for i in 0..12 {
        let t = i as f32 / 12.0;
        bar(&mut b, at(t, 0.10), at(t, 0.735), 0.26, 0.22);
        bar(&mut b, at(t + 0.5 / 12.0, 0.735), at(t + 0.5 / 12.0, 0.94), 0.24, 0.22);
        bar(&mut b, at(t + 0.5 / 12.0, 0.30), at(t + 0.5 / 12.0, 0.73), 0.09, 0.10);
        // The hour, upright towards the rim.
        let text = ["XII", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"][i as usize];
        let wide = |c: char| if c == 'I' { 0.30f32 } else { 0.62 };
        let total: f32 = text.chars().map(wide).sum();
        b.at(at(t, 0.832).extend(0.0), tip(-t * TAU));
        let mut x = -total * 0.5;
        for c in text.chars() {
            let w = wide(c);
            let (l, r, u) = (x + w * 0.12, x + w * 0.88, 0.56);
            match c {
                'I' => bar(&mut b, v2((l + r) * 0.5, -u), v2((l + r) * 0.5, u), 0.13, 0.12),
                'V' => {
                    bar(&mut b, v2(l, u), v2((l + r) * 0.5, -u), 0.13, 0.12);
                    bar(&mut b, v2(r, u), v2((l + r) * 0.5, -u), 0.10, 0.12);
                }
                _ => {
                    bar(&mut b, v2(l, u), v2(r, -u), 0.13, 0.12);
                    bar(&mut b, v2(r, u), v2(l, -u), 0.10, 0.12);
                }
            }
            x += w;
        }
        b.pop();
    }
    b.with(paint(SLATE));
    ring(&mut b, 1.00, 0.13, 0.62, 48);
    b.with(paint(GILT));
    ring(&mut b, 0.945, 0.024, 0.74, 48);
    b.cylinder(Vec3::ZERO, v3(0.0, 0.0, 0.42), ROSE * 0.115, ROSE * 0.095, 20, true);
    // A small rose above, and two tall lights on either side.
    let small = |b: &mut Builder, c: Vec2, r: f32| {
        for i in 0..6 {
            let p = |k: f32, r: f32| c + v2((k / 6.0 * TAU).sin(), (k / 6.0 * TAU).cos()) * r;
            let i = i as f32;
            b.with(glow(glass[if i as i32 % 2 == 0 { 1 } else { 3 }], base));
            for k in 0..2 {
                let (a, d) = (i + 0.5 * k as f32, i + 0.5 * (k + 1) as f32);
                b.tri3(c.extend(0.0), p(d, r).extend(0.0), p(a, r).extend(0.0));
            }
            b.with(lead);
            bar(b, c, p(i, r), 0.14, 0.18);
        }
        b.with(paint(GILT));
        for i in 0..18 {
            let p = |k: i32| c + v2((k as f32 / 18.0 * TAU).sin(), (k as f32 / 18.0 * TAU).cos()) * r;
            bar(b, p(i), p(i + 1), 0.22, 0.34);
        }
    };
    small(&mut b, v2(0.0, 11.0), 1.75);
    for s in [-1.0f32, 1.0] {
        small(&mut b, v2(s * 5.55, 8.25), 0.95);
        let a = Arch::new(1.15, 1.2, 0.8);
        let x0 = s * 13.3;
        for j in 0..7 {
            let (y0, y1) = (-10.0 + 1.6 * j as f32, -8.4 + 1.6 * j as f32);
            for i in 0..2 {
                let (l, r) = (x0 - 1.15 + 1.15 * i as f32, x0 + 1.15 * i as f32);
                b.with(glow(glass[((i + j) % 3 + if i == 0 { 0 } else { 2 }) as usize % 6], base * h(i + j * 2, 9)));
                b.quad(v3(l, y0, 0.0), v3(r, y0, 0.0), v3(r, y1, 0.0), v3(l, y1, 0.0));
            }
            b.with(lead);
            bar(&mut b, v2(x0 - 1.15, y0), v2(x0 + 1.15, y0), 0.14, 0.18);
        }
        b.with(glow(glass[3], base));
        for i in 0..8 {
            let (l, r) = (-1.15 + i as f32 * 0.2875, -0.8625 + i as f32 * 0.2875);
            b.quad(v3(x0 + l, 1.2, 0.0), v3(x0 + r, 1.2, 0.0), v3(x0 + r, a.top(r), 0.0), v3(x0 + l, a.top(l) + 1e-3, 0.0));
        }
        b.with(lead);
        bar(&mut b, v2(x0, -10.0), v2(x0, 1.3), 0.16, 0.20);
        b.with(paint(PALE));
        b.rib(a, x0, 0.1, 0.5, -0.30);
        for k in [-1.0f32, 1.0] {
            b.cube(v3(x0 + k * 1.30, -4.4, 0.10), v3(0.15, 5.65, 0.22), 0.0);
        }
        b.cube(v3(x0, -10.1, 0.18), v3(1.6, 0.16, 0.34), 0.04);
    }
    b.finish()
}

/// Hand of the great clock, pointing up.
pub fn clock_hand(len: f32, w: f32) -> Mesh {
    let mut b = Builder::new();
    let lance = |k: f32| [v2(w * 0.5 * k, -len * 0.12), v2(w * 0.7 * k, len * 0.58), v2(w * 1.9 * k, len * 0.66), v2(0.0, len * (0.95 + 0.05 * k)), v2(-w * 1.9 * k, len * 0.66), v2(-w * 0.7 * k, len * 0.58), v2(-w * 0.5 * k, -len * 0.12)];
    for (k, c, z) in [(1.0f32, 0x1d1e3a, 0.10f32), (0.45, GILT, 0.13)] {
        b.with(paint(c));
        let p = lance(k);
        // Two convex pieces: the shaft and the head.
        b.prism(&[p[6], p[0], p[1], p[5]], 0.0, z);
        b.prism(&[p[4], p[2], p[3]], 0.0, z);
    }
    b.with(paint(GILT));
    b.cylinder(v3(0.0, 0.0, -0.05), v3(0.0, 0.0, 0.20), w * 2.2, w * 1.9, 14, true);
    b.finish()
}

/// Two leaves of stone, 6 m wide and 5.2 m high, with the clock across both. They sink.
pub fn crypt_door() -> Mesh {
    let mut b = Builder::new();
    for s in [-1.0f32, 1.0] {
        b.with(blocks(DARK));
        b.cube(v3(s * 1.52, 2.6, 0.0), v3(1.52, 2.6, 0.24), 0.02);
        b.with(paint(SLATE));
        for (c, h) in [((0.30f32, 2.6f32), (0.12f32, 2.45f32)), ((2.78, 2.6), (0.14, 2.45)), ((1.54, 0.20), (1.36, 0.14)), ((1.54, 5.0), (1.36, 0.14))] {
            b.cube(v3(s * c.0, c.1, 0.27), v3(h.0, h.1, 0.06), 0.02);
        }
        b.with(paint(PALE));
        for (p, q) in [((0.42f32, 0.34f32), (2.64f32, 1.20f32)), ((0.42, 4.86), (2.64, 4.00))] {
            b.beam(v3(s * p.0, p.1, 0.28), v3(s * q.0, q.1, 0.28), 0.16, 0.10, Vec3::Z, 0.0);
        }
        b.with(paint(GILT));
        for y in [0.55f32, 1.6, 3.6, 4.65] {
            b.blob(1, |d| v3(s * 2.78, y, 0.33) + d * v3(0.10, 0.10, 0.06));
        }
    }
    let c = v3(0.0, 2.6, 0.30);
    b.with(paint(0x25264a));
    b.cylinder(v3(c.x, c.y, 0.20), v3(c.x, c.y, 0.36), 1.55, 1.50, 36, true);
    let p = |t: f32, r: f32, z: f32| v3((t * TAU).sin() * r, c.y + (t * TAU).cos() * r, z);
    b.with(paint(GILT));
    for i in 0..36 {
        let (t0, t1) = (i as f32 / 36.0 - 0.002, (i + 1) as f32 / 36.0 + 0.002);
        b.beam(p(t0, 1.50, 0.36), p(t1, 1.50, 0.36), 0.17, 0.16, Vec3::Z, 0.02);
        b.beam(p(t0, 0.92, 0.37), p(t1, 0.92, 0.37), 0.05, 0.06, Vec3::Z, 0.0);
    }
    for i in 0..12 {
        let t = i as f32 / 12.0;
        b.with(paint(GILT));
        b.beam(p(t, 0.92, 0.37), p(t, 1.42, 0.37), 0.045, 0.05, Vec3::Z, 0.0);
        b.with(glow(if i == 0 { 0x8a6bff } else { RUNE }, 1.7));
        b.at(p(t + 0.5 / 12.0, 1.20, 0.37), tip(-(t + 0.5 / 12.0) * TAU));
        let k = 0.12;
        for (x, y) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let (a, d, o) = (v3(x * k * 0.7, 0.0, 0.0), v3(0.0, y * k, 0.0), v3(0.0, 0.0, 0.07));
            if x * y > 0.0 {
                b.tri3(o, a, d);
            } else {
                b.tri3(o, d, a);
            }
        }
        b.pop();
    }
    for (t, l, w) in [(-0.5f32 / 720.0 * 5.0, 0.62f32, 0.075f32), (-5.0 / 60.0, 1.0, 0.055)] {
        b.with(glow(0xeaf6ff, 1.8));
        b.beam(p(t, 0.05, 0.46), p(t, l, 0.46), w, 0.05, Vec3::Z, 0.0);
    }
    b.with(paint(GILT));
    b.cylinder(v3(0.0, c.y, 0.36), v3(0.0, c.y, 0.54), 0.15, 0.12, 12, true);
    b.finish()
}

/// The frame of that door: three steps of arches on shafts, and a closed eye over the lintel.
pub fn portal() -> Mesh {
    let mut b = Builder::new();
    for (i, c) in [PALE, SLATE, PALE].into_iter().enumerate() {
        let k = i as f32;
        let a = Arch::new(3.25 + 0.42 * k, 5.35, 2.4 + 0.2 * k);
        b.with(paint(c));
        b.rib(a, 0.0, 0.66 - 0.18 * k, 0.40, 0.26);
        for s in [-1.0f32, 1.0] {
            let p = v3(s * a.half, 0.0, 0.60 - 0.18 * k);
            b.with(paint(c));
            b.cylinder(p + Vec3::Y * 0.5, p + Vec3::Y * 5.1, 0.17, 0.16, 8, false);
            b.cube(p + Vec3::Y * 0.26, v3(0.24, 0.28, 0.24), 0.04);
            b.with(paint(GILT));
            b.lathe_at(p + Vec3::Y * 5.0, &[(0.17, 0.0), (0.27, 0.22), (0.27, 0.34), (0.0, 0.34)], 8);
        }
    }
    b.with(paint(SLATE));
    b.cube(v3(0.0, 5.32, 0.34), v3(3.2, 0.18, 0.30), 0.04);
    // He is asleep.
    b.with(paint(GILT));
    let lid: Vec<Vec3> = (0..=12).map(|i| i as f32 / 6.0 - 1.0).map(|x| v3(x * 1.45, 7.05 - 0.62 * (1.0 - x * x), 0.16)).collect();
    b.tube(&lid, &[0.05, 0.07, 0.09, 0.10, 0.11, 0.12, 0.12, 0.12, 0.11, 0.10, 0.09, 0.07, 0.05], 7, 1.0, Vec3::Z, true);
    for i in 0..7 {
        let x = (i as f32 / 3.0 - 1.0) * 0.82;
        let p = v3(x * 1.45, 7.05 - 0.62 * (1.0 - x * x), 0.18);
        b.tuft(p, v3(x * 0.55, -1.0, 0.05), Vec3::Z, 0.52 - 0.16 * x.abs(), 0.065, 0.05);
    }
    let brow: Vec<Vec3> = (0..=10).map(|i| i as f32 / 5.0 - 1.0).map(|x| v3(x * 1.75, 7.55 + 0.55 * (1.0 - x * x), 0.14)).collect();
    b.with(paint(PALE));
    b.tube(&brow, &[0.03, 0.06, 0.08, 0.10, 0.11, 0.11, 0.11, 0.10, 0.08, 0.06, 0.03], 7, 1.0, Vec3::Z, true);
    b.finish()
}

// ---------------------------------------------------------------- The ruins

fn worn(c: u32) -> Mat {
    Mat::hex(c, layer::PLASTER, 0.92).model(model::ROUGH).tint(1.05)
}

/// Fluted column of the old temple, `h` to the top of its shaft. If it is `broken`, the top is
/// an oblique cut instead of a crown of leaves.
pub fn column(h: f32, broken: bool, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut g = Rng::new(seed);
    b.with(worn(SAND).tint(0.92));
    b.cube(v3(0.0, -0.05, 0.0), v3(1.05, 0.35, 1.05), 0.06);
    b.with(worn(SAND));
    b.lathe(&[(0.98, 0.28), (1.0, 0.44), (0.84, 0.56), (0.80, 0.66)], 20, true);
    let segs = 36u32;
    let cut = Vec2::from_angle(g.f() * TAU) * g.range(0.30, 0.48);
    let drums = ((h - 0.6) / 1.7).ceil() as i32;
    let shape = |i: u32, y: f32, k: f32| {
        let a = i as f32 / segs as f32 * TAU;
        let groove = [1.0f32, 0.945, 0.905, 0.945][(i % 4) as usize];
        let r = 0.74 * (1.0 - 0.15 * (y / 8.5)) * groove * k;
        v3(a.sin() * r, y, a.cos() * r)
    };
    for j in 0..drums {
        let (y0, y1) = (0.6 + (h - 0.6) * j as f32 / drums as f32, 0.6 + (h - 0.6) * (j + 1) as f32 / drums as f32);
        let tone = worn(SAND).tint(g.range(0.90, 1.06));
        // Drums are a little rounded at the joints.
        let ys = [(y0, 0.965f32), (y0 + 0.05, 1.0), (y1 - 0.05, 1.0), (y1, 0.965)];
        for w in ys.windows(2) {
            for i in 0..segs {
                let top = |p: Vec3| if broken && p.y > h - 0.2 { p + Vec3::Y * (v2(p.x, p.z).dot(cut) * 1.5 + noise2(p.x * 3.1, p.z * 3.1, seed as u32) * 0.16) } else { p };
                let q = [shape(i, w[0].0, w[0].1), shape(i + 1, w[0].0, w[0].1), top(shape(i + 1, w[1].0, w[1].1)), top(shape(i, w[1].0, w[1].1))];
                b.with(tone.tint([1.0, 0.90, 0.90, 1.0][(i % 4) as usize]));
                b.quad(q[0], q[1], q[2], q[3]);
                if broken && j == drums - 1 && w[1].0 == y1 {
                    b.with(worn(SAND).tint(1.10));
                    b.tri3(v3(0.0, h - 0.05, 0.0), q[3], q[2]);
                }
            }
        }
    }
    if !broken {
        b.with(worn(SAND));
        b.lathe(&[(0.68, h - 0.10), (0.76, h - 0.04), (0.66, h + 0.04), (0.74, h + 0.42), (1.00, h + 0.72)], 20, true);
        for i in 0..8 {
            for (up, k) in [(0.0f32, 1.0f32), (0.26, 0.86)] {
                let a = (i as f32 + if up > 0.0 { 0.5 } else { 0.0 }) / 8.0 * TAU;
                let d = v3(a.sin(), 0.0, a.cos());
                b.with(worn(SAND).tint(1.08 - up * 0.4));
                b.tuft(d * 0.66 + Vec3::Y * (h + 0.02 + up), Vec3::Y + d * 0.30, d, 0.62 * k, 0.19 * k, 0.26);
            }
        }
        b.with(worn(SAND).tint(1.04));
        b.cube(v3(0.0, h + 0.84, 0.0), v3(1.06, 0.12, 1.06), 0.05);
    }
    // Ivy has got as far as this.
    for _ in 0..5 {
        let a = g.f() * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        let l = g.range(0.6, 2.2f32).min(h - 0.8);
        b.with(paint(0x4d7a35));
        b.tube(&[d * 0.92 + Vec3::Y * 0.2, d * 0.78 + Vec3::Y * 0.8, d * 0.76 + Vec3::Y * (0.6 + l)], &[0.045, 0.035, 0.01], 5, 1.0, d, false);
        for k in 0..15 {
            let y = 0.30 + l * k as f32 / 15.0;
            let s = d.cross(Vec3::Y) * if k % 2 == 0 { 1.0 } else { -1.0 };
            b.with(paint(if k % 3 == 0 { 0x8fbf4a } else { 0x5f9a3c }));
            b.tuft(d * if y < 0.6 { 0.95 } else { 0.79 } + Vec3::Y * y, s * g.range(0.5, 1.2) + Vec3::Y * g.range(-0.3, 0.6), d, g.range(0.13, 0.21), 0.058, 0.03);
        }
    }
    b.finish()
}

/// Beam across two columns, `len` from middle to middle, lying on y = 0 along X.
pub fn architrave(len: f32) -> Mesh {
    let mut b = Builder::new();
    let half = len * 0.5 + 0.78;
    b.with(worn(SAND));
    b.cube(v3(0.0, 0.30, 0.0), v3(half, 0.30, 0.66), 0.05);
    b.with(worn(SAND).tint(0.90));
    b.cube(v3(0.0, 0.76, 0.0), v3(half - 0.05, 0.17, 0.60), 0.02);
    for i in 0..((len / 0.62) as i32) {
        let x = -len * 0.5 + 0.31 + i as f32 * 0.62;
        for z in [-1.0f32, 1.0] {
            b.with(worn(SAND).tint(1.10));
            b.cube(v3(x, 0.76, z * 0.62), v3(0.15, 0.17, 0.05), 0.015);
        }
    }
    b.with(worn(SAND).tint(1.08));
    b.cube(v3(0.0, 1.02, 0.0), v3(half + 0.10, 0.10, 0.80), 0.04);
    b.with(Mat::hex(MOSS, layer::GRASS, 0.95).model(model::ROUGH));
    b.blob(2, |d| v3(half * 0.4, 1.10, 0.1) + d * v3(half * 0.42, 0.09, 0.52));
    b.finish()
}

/// A pointed arch that stands on its own. `left` is how much of the right side is left, 1 for
/// all of it.
pub fn lone_arch(left: f32) -> Mesh {
    let mut b = Builder::new();
    let a = Arch::new(2.2, 4.6, 1.5);
    let n = 9;
    let mut g = Rng::new(70);
    for s in [-1.0f32, 1.0] {
        let whole = s < 0.0 || left > 0.99;
        let h = if whole { a.spring } else { a.spring * (left * 1.6).min(1.0) };
        b.with(worn(SAND).tint(0.92));
        b.cube(v3(s * (a.half + 0.42), 0.22, 0.0), v3(0.62, 0.42, 0.66), 0.06);
        let rows = (h / 0.62).max(1.0) as i32;
        for j in 0..rows {
            b.with(worn(SAND).tint(g.range(0.88, 1.08)));
            b.cube(v3(s * (a.half + 0.42), 0.64 + 0.31 + j as f32 * (h - 0.64) / rows as f32, 0.0), v3(0.42, (h - 0.64) / rows as f32 * 0.5 - 0.006, 0.46), 0.035);
        }
        let keep = if whole { n } else { ((left * 1.6 - 1.0).max(0.0) / 0.6 * n as f32) as i32 };
        for k in 0..keep {
            // Wedges from the springing up to the crown.
            let (u0, u1) = (1.0 - k as f32 / n as f32, 1.0 - (k + 1) as f32 / n as f32);
            let (p, q) = (a.at(u0), a.at(u1));
            let (np, nq) = (-a.inward(u0), -a.inward(u1));
            let mut poly = vec![p, p + np * 0.84, q + nq * 0.84, q];
            if s < 0.0 {
                poly.iter_mut().for_each(|v| v.x = -v.x);
                poly.reverse();
            }
            b.with(worn(SAND).tint(g.range(0.90, 1.10)));
            b.prism(&poly, -0.46, 0.46);
        }
    }
    if left > 0.99 {
        b.with(worn(SAND).tint(1.15));
        let c = a.crown();
        b.prism(&[v2(-0.20, c - 0.18), v2(0.20, c - 0.18), v2(0.34, c + 1.05), v2(-0.34, c + 1.05)], -0.58, 0.58);
        b.sign(v3(0.0, c + 0.45, 0.62), 0.22, paint(GILT));
    }
    b.with(Mat::hex(MOSS, layer::GRASS, 0.95).model(model::ROUGH));
    let p = a.at(-0.45) - a.inward(-0.45) * 0.80;
    b.blob(2, |d| v3(p.x, p.y, 0.0) + Quat::from_rotation_z(0.62) * (d * v3(0.85, 0.12, 0.44)));
    b.finish()
}

/// What the Gate stands on: steps with a ring of runes let into the topmost.
pub fn dais() -> Mesh {
    let mut b = Builder::new();
    for i in 0..4 {
        let k = i as f32;
        let (r, y) = (6.4 - k * 0.55, 0.18 + k * 0.18);
        b.with(worn(SAND).tint(if i % 2 == 0 { 0.92 } else { 1.02 }));
        b.lathe(&[(r, -1.2), (r, y - 0.03), (r - 0.03, y), (0.0, y)], 32, true);
    }
    let y = 0.722;
    let at = |t: f32, r: f32| v3((t * TAU).sin() * r, y, (t * TAU).cos() * r);
    b.with(paint(0x3b3f58));
    for i in 0..48 {
        let (a, d) = (i as f32 / 48.0, (i + 1) as f32 / 48.0);
        b.quad(at(a, 4.3), at(d, 4.3), at(d, 3.75), at(a, 3.75));
    }
    for i in 0..24 {
        let t = i as f32 / 24.0;
        b.with(glow(RUNE, 1.5));
        b.at(at(t, 4.02) + Vec3::Y * 0.006, turn(t * TAU));
        glyph(&mut b, i, 0.34, false);
        b.pop();
    }
    b.finish()
}

/// One of the old letters, `s` tall, in strokes; standing up in XY or lying down in XZ.
fn glyph(b: &mut Builder, i: usize, s: f32, up: bool) {
    const G: [&[(f32, f32, f32, f32)]; 8] = [
        &[(0.0, 0.5, 0.0, -0.5), (0.0, 0.3, 0.25, 0.05), (0.25, 0.05, 0.0, -0.18)],
        &[(-0.2, 0.5, -0.2, -0.5), (0.2, 0.5, 0.2, -0.5), (-0.2, 0.18, 0.2, -0.12)],
        &[(-0.22, 0.42, 0.2, 0.15), (0.2, 0.15, -0.2, -0.15), (-0.2, -0.15, 0.22, -0.42)],
        &[(0.0, 0.5, 0.0, -0.5), (-0.25, 0.22, 0.0, 0.5), (0.25, 0.22, 0.0, 0.5)],
        &[(-0.22, 0.5, 0.22, -0.5), (0.22, 0.5, -0.22, -0.5)],
        &[(-0.18, 0.5, -0.18, -0.5), (-0.18, 0.5, 0.2, 0.28), (-0.18, 0.12, 0.2, -0.10)],
        &[(0.0, 0.5, 0.24, 0.0), (0.24, 0.0, 0.0, -0.5), (0.0, -0.5, -0.24, 0.0), (-0.24, 0.0, 0.0, 0.5)],
        &[(-0.2, -0.5, -0.2, 0.3), (-0.2, 0.3, 0.2, 0.5), (0.2, 0.5, 0.2, -0.3)],
    ];
    for l in G[i % 8] {
        let p = |x: f32, y: f32| if up { v3(x * s, y * s, 0.0) } else { v3(x * s, 0.0, -y * s) };
        let (a, c) = (p(l.0, l.1), p(l.2, l.3));
        let e = (c - a).normalize_or_zero() * s * 0.045;
        b.beam(a - e, c + e, s * 0.12, s * 0.05, if up { Vec3::Z } else { Vec3::Y }, 0.0);
    }
}

/// The Gate: a dark ring, 3.1 m inside, with twelve stones for the hours, a horned one on top,
/// and three that have given up on touching it. Its middle is the origin; it stands on y = -3.
pub fn gate_ring(c: u32) -> Mesh {
    let mut b = Builder::new();
    let at = |t: f32, r: f32| v2((t * TAU).sin(), (t * TAU).cos()) * r;
    let n = 60;
    let band = paint(0x4a4d78);
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let q = |t: f32, r: f32, z: f32| at(t, r).extend(z);
        let out = |t: f32| at((t0 + t1) * 0.5, t).extend(0.0);
        // Section: flat front, chamfers, a groove with light in it.
        let sec = [(3.10f32, -0.30f32), (3.10, 0.30), (3.22, 0.44), (3.62, 0.44), (3.68, 0.38), (3.76, 0.38), (3.82, 0.44), (4.05, 0.44), (4.16, 0.32), (4.16, -0.32), (4.05, -0.44), (3.82, -0.44), (3.76, -0.38), (3.68, -0.38), (3.62, -0.44), (3.22, -0.44), (3.10, -0.30)];
        for (k, w) in sec.windows(2).enumerate() {
            let light = k == 4 || k == 12;
            b.with(if light { glow(RUNE, 1.9) } else { band.tint([0.85, 1.25, 1.0, 1.1, 1.0, 1.1, 1.0, 1.25, 0.9, 1.25, 1.0, 1.1, 1.0, 1.1, 1.0, 1.25][k]) });
            let mid = v2((w[0].0 + w[1].0) * 0.5, (w[0].1 + w[1].1) * 0.5);
            let core = v2(3.63, 0.0);
            let away = (mid - core).normalize();
            let eye = out(mid.x + away.x * 9.0) + Vec3::Z * (mid.y + away.y * 9.0);
            b.face_to(q(t0, w[0].0, w[0].1), q(t1, w[0].0, w[0].1), q(t1, w[1].0, w[1].1), q(t0, w[1].0, w[1].1), eye);
        }
    }
    for i in 0..12 {
        let t = i as f32 / 12.0;
        // Below, the ground is in the way.
        if (5..=7).contains(&i) {
            continue;
        }
        let loose = [2, 9, 11].contains(&i);
        let r = if loose { 4.80 } else { 4.28 };
        b.at(at(t, r).extend(0.0), tip(-t * TAU + if loose { 0.10 } else { 0.0 }));
        let top = i == 0;
        let (w, h) = if top { (0.74, 1.30) } else { (0.52, 0.80) };
        b.with(worn(c).tint(if i % 2 == 0 { 1.06 } else { 0.96 }));
        b.cube(v3(0.0, h * 0.42, 0.0), v3(w, h * 0.5, 0.62), 0.07);
        b.with(paint(0x3b3f58));
        b.cube(v3(0.0, h * 0.42, 0.0), v3(w * 0.74, h * 0.38, 0.635), 0.02);
        for s in [-1.0f32, 1.0] {
            b.at(v3(0.0, h * 0.42, s * 0.640), if s > 0.0 { Quat::IDENTITY } else { turn(PI) });
            b.with(glow(RUNE, 2.0));
            glyph(&mut b, i + 2, if top { 0.80 } else { 0.50 }, true);
            b.pop();
        }
        if top {
            for s in [-1.0f32, 1.0] {
                b.with(worn(c).tint(1.05));
                b.tube(&[v3(s * 0.62, 0.70, 0.0), v3(s * 1.12, 0.95, 0.0), v3(s * 1.38, 1.55, 0.0), v3(s * 1.16, 2.35, 0.0)], &[0.28, 0.25, 0.15, 0.005], 7, 1.0, Vec3::Z, true);
            }
        }
        b.pop();
    }
    // Two stones hold it up.
    for s in [-1.0f32, 1.0] {
        b.at(v3(s * 3.75, -2.25, 0.0), tip(-s * 0.22));
        b.with(worn(c));
        b.cube(Vec3::ZERO, v3(0.78, 1.15, 0.95), 0.09);
        b.with(worn(c).tint(1.1));
        b.cube(v3(0.0, 1.10, 0.0), v3(0.90, 0.13, 1.06), 0.05);
        b.pop();
    }
    b.finish()
}

/// For the riddle: a pillar with two horns and a disc that floats between them, at 2.3 m.
pub fn rune_pillar(sign: u32) -> Mesh {
    let mut b = Builder::new();
    b.with(worn(SAND).tint(0.92));
    b.lathe(&[(0.78, -0.4), (0.78, 0.16), (0.62, 0.22), (0.62, 0.40), (0.52, 0.46)], 8, true);
    b.with(worn(SAND));
    b.lathe(&[(0.46, 0.44), (0.36, 1.42)], 8, true);
    b.with(paint(0x3b3f58));
    b.lathe(&[(0.385, 1.05), (0.43, 1.08), (0.42, 1.24), (0.375, 1.27)], 8, true);
    b.with(worn(SAND).tint(1.08));
    b.lathe(&[(0.36, 1.40), (0.54, 1.54), (0.54, 1.66), (0.0, 1.66)], 8, true);
    for s in [-1.0f32, 1.0] {
        b.with(worn(SAND));
        b.tube(&[v3(s * 0.34, 1.60, 0.0), v3(s * 0.62, 1.95, 0.0), v3(s * 0.66, 2.40, 0.0), v3(s * 0.44, 2.86, 0.0)], &[0.15, 0.14, 0.10, 0.005], 7, 1.0, Vec3::Z, true);
        b.with(paint(GILT));
        b.lathe_at(v3(s * 0.38, 1.62, 0.0), &[(0.17, 0.0), (0.19, 0.05), (0.17, 0.11)], 8);
    }
    let c = v3(0.0, 2.30, 0.0);
    b.with(paint(0x2f3357));
    b.cylinder(c - Vec3::Z * 0.055, c + Vec3::Z * 0.055, 0.40, 0.40, 24, true);
    for s in [1.0f32, -1.0] {
        b.at(c, if s > 0.0 { Quat::IDENTITY } else { turn(PI) });
        b.with(paint(GILT));
        for i in 0..24 {
            let p = |i: i32| v3((i as f32 / 24.0 * TAU).sin() * 0.40, (i as f32 / 24.0 * TAU).cos() * 0.40, 0.05);
            b.beam(p(i), p(i + 1), 0.05, 0.05, Vec3::Z, 0.0);
        }
        b.with(glow(0x9fe4ff, 2.2));
        let z = 0.065;
        let mut line = |a: (f32, f32), c: (f32, f32)| b.beam(v3(a.0, a.1, z), v3(c.0, c.1, z), 0.040, 0.03, Vec3::Z, 0.0);
        match sign {
            0 => {
                // Dawn: a rising sun.
                for i in 0..7 {
                    let a = i as f32 / 6.0 * PI;
                    line((a.cos() * 0.10, a.sin() * 0.10 - 0.08), (a.cos() * 0.24, a.sin() * 0.24 - 0.08));
                }
                line((-0.26, -0.12), (0.26, -0.12));
            }
            1 => {
                // River: three waves.
                for k in 0..3 {
                    let y = 0.15 - k as f32 * 0.16;
                    line((-0.24, y), (-0.08, y + 0.08));
                    line((-0.08, y + 0.08), (0.08, y - 0.02));
                    line((0.08, y - 0.02), (0.24, y + 0.07));
                }
            }
            2 => {
                // Flame.
                line((0.0, 0.28), (-0.18, -0.05));
                line((0.0, 0.28), (0.18, -0.05));
                line((-0.18, -0.05), (0.0, -0.26));
                line((0.18, -0.05), (0.0, -0.26));
                line((0.0, 0.08), (0.0, -0.13));
            }
            _ => {
                // Night: a crescent and a star.
                for i in 0..6 {
                    let (a, c) = (0.7 + i as f32 * 0.65, 0.7 + (i + 1) as f32 * 0.65);
                    line((a.cos() * 0.23 - 0.03, a.sin() * 0.23), (c.cos() * 0.23 - 0.03, c.sin() * 0.23));
                }
                line((0.04, 0.0), (0.22, 0.0));
                line((0.13, -0.09), (0.13, 0.09));
            }
        }
        b.pop();
    }
    b.finish()
}

/// A leaning slab with a few lines of the old writing that still give light.
pub fn stele(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.slab(v3(0.95, 0.24, 0.55), seed + 7, SAND, true);
    b.at(v3(0.0, 0.12, 0.0), Quat::from_rotation_x(-0.10) * tip(r.s() * 0.05));
    let n = |x: f32, y: f32, z: f32| v3(x, y, z).normalize();
    let s = if r.chance(0.5) { 1.0f32 } else { -1.0 };
    let cuts = [
        (Vec3::NEG_Y, 0.1), (Vec3::Z, 0.15), (Vec3::NEG_Z, 0.16), (n(1.0, 0.07, 0.0), 0.62), (n(-1.0, 0.07, 0.0), 0.62),
        (n(0.30 * s, 1.0, 0.0), 2.25), (n(-0.9 * s, 1.0, 0.1), 1.92), (n(0.95 * s, 1.0, 0.0), 2.02),
    ];
    let m = worn(SAND);
    let from = b.mesh.verts.len();
    b.hewn_worn(&cuts, 0.045, &|i, _, edge| m.tint(if edge { 1.18 } else { [0.8, 1.0, 0.9, 0.86, 0.92, 1.0, 1.0, 1.0][i.min(7)] }));
    b.moss(from, &cuts.map(|c| if c.0.y > 0.62 { c } else { (Vec3::Y, 99.0) }));
    b.with(paint(0x3b3f58));
    b.prism(&[v2(-0.40, 0.42), v2(0.40, 0.42), v2(0.40, 1.55), v2(-0.40, 1.55)], 0.145, 0.158);
    for row in 0..4 {
        for col in 0..3 {
            let lit = r.chance(0.62);
            b.with(if lit { glow(RUNE, 1.9) } else { paint(0x6d7196) });
            b.at(v3(-0.25 + 0.25 * col as f32, 1.37 - 0.26 * row as f32, 0.160), Quat::IDENTITY);
            glyph(&mut b, r.below(8), 0.19, true);
            b.pop();
        }
    }
    b.pop();
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halls_are_sound() {
        let mut all: Vec<(&str, Mesh, usize)> = vec![
            ("entry", entry_shell(), 9000), ("passage", passage_shell(), 9000), ("guards", guard_shell(), 24000), ("stair", stair_shell(), 9000), ("hall", hall_shell(), 34000),
            ("pillar", pillar(13.4, 1.25), 1600), ("oculus", oculus(2.0), 2400), ("tile", floor_tile(), 260), ("stairs", stairs(24.0, 6.0), 2000), ("grave", lone_grave(), 12000),
            ("statue", statue(Giant::Whole), 7600), ("way", way(), 60), ("broken statue", statue(Giant::Legs), 3000), ("chest", chest(false), 1500), ("open chest", chest(true), 3200), ("legs", colossus(true), 2600), ("helm", fallen_helm(), 1400), ("tomb", sarcophagus(), 8000), ("brazier", brazier(), 1600),
            ("chandelier", chandelier(12.0), 4000), ("banner", banner(7.0, 1), 1200), ("carpet", carpet(30.0), 800), ("steps", throne_steps(), 3200), ("throne", throne(), 7000),
            ("clock", clock_window(false), 12000), ("hand", clock_hand(6.0, 0.2), 200), ("door", crypt_door(), 3800), ("portal", portal(), 2600), ("gate", gate_ring(SAND), 9000),
            ("column", column(8.0, false, 1), 4800), ("stump", column(3.0, true, 2), 3000), ("beam", architrave(5.4), 2200), ("arch", lone_arch(1.0), 2600), ("dais", dais(), 1800), ("stele", stele(3), 1600),
        ];
        all.extend((0..3).map(|k| ("wall", crypt_wall(7.0, k), 2600)));
        all.extend((0..4).map(|k| ("rune", rune_pillar(k), 1600)));
        all.extend((0..DRAWINGS).map(|k| ("flame", flame(GHOST_FIRE, k), 700)));
        for (name, m, most) in &all {
            assert!(m.verts.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{name} has holes in its numbers");
            assert!(m.tris() <= *most, "{name}: {} triangles", m.tris());
            assert!(m.idx.iter().all(|i| (*i as usize) < m.verts.len()), "{name}");
        }
    }

    #[test]
    fn nobody_can_look_out_of_the_crypt() {
        // From the middle of each room, every direction above the floor ends on something
        // that faces the visitor.
        for (name, m, at, half, wall) in [
            ("entry", entry_shell(), v3(0.0, 1.7, -12.0), 8.0f32, WALLS[0]),
            ("guards", guard_shell(), v3(0.0, 1.7, -16.0), 16.0, WALLS[2]),
            ("hall", hall_shell(), v3(0.0, 1.7, -28.0), 24.0, WALLS[4]),
        ] {
            let tris: Vec<[Vec3; 3]> = m.idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos))).collect();
            let mut open = 0;
            for i in 0..400 {
                let y = (i as f32 + 0.5) / 400.0;
                let a = i as f32 * 2.39996;
                let d = v3((1.0 - y * y).sqrt() * a.cos(), y, (1.0 - y * y).sqrt() * a.sin());
                let hit = tris.iter().any(|[p, q, r]| {
                    let (e, f) = (*q - *p, *r - *p);
                    let h = d.cross(f);
                    let det = e.dot(h);
                    // Only faces that look at us count.
                    if det < 1e-9 {
                        return false;
                    }
                    let s = at - *p;
                    let u = s.dot(h) / det;
                    let c = s.cross(e);
                    let v = d.dot(c) / det;
                    u >= -1e-4 && v >= -1e-4 && u + v <= 1.0002 && f.dot(c) / det > 0.0
                });
                // The panels along the sides are separate models.
                let t = (half / d.x.abs().max(1e-6)).min(1e6);
                let side = at.y + d.y * t < wall && (at.z + d.z * t) < 0.0;
                // So are the doors.
                let door = d.z.abs() > 0.8 && d.y < 0.56;
                if !hit && !side && !door {
                    open += 1;
                }
            }
            assert!(open == 0, "{name}: {open} of 400 looks end in the void");
        }
    }
}
