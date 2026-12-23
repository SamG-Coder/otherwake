//! Houses with character: hollow roofs with kicked-up ends, timbered fronts written as a line
//! of letters, dormers, bays and stair towers. Fronts face +Z.

use crate::foliage::{self, leaf};
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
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

pub const TIMBER: u32 = 0x5a3a28;
pub const WOOD: u32 = 0x9c6c42;
pub const ASHLAR: u32 = 0xcdc6ba;
pub const LIGHT_STONE: u32 = 0xe9e2d4;

/// Window glass: the sky by day, lamplight after dark.
pub fn pane(lit: f32) -> Mat {
    Mat { emissive: lit, ..Mat::hex(0xffbe62, layer::PANE, 0.2) }
}
pub fn tiles(c: u32) -> Mat {
    Mat::hex(c, layer::ROOF, 0.82).tint(1.5)
}
pub fn limewash(c: u32) -> Mat {
    Mat::hex(c, layer::PLASTER, 0.92)
}
/// Plain paint without any grain.
pub fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.8)
}
pub fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.9).model(model::FOLIAGE).tint(1.25)
}

/// The colours of a house.
#[derive(Clone, Copy)]
pub struct Paint {
    pub wall: u32,
    pub frame: u32,
    pub sash: u32,
    pub trim: u32,
    pub roof: u32,
}

/// A roof with its ridge along X over walls `w` by `d` that end at height `y`.
#[derive(Clone, Copy)]
pub struct Roof {
    pub w: f32,
    pub d: f32,
    pub y: f32,
    pub rise: f32,
    pub over: f32,
    /// How hollow the slopes are, 0 to about 0.5.
    pub curve: f32,
    /// How far the ends sweep up.
    pub kick: f32,
    /// How much of the gables a small hip cuts off, 0 to 1.
    pub hip: f32,
    pub color: u32,
    pub wall: Option<Mat>,
}

impl Roof {
    fn half(&self) -> f32 {
        self.d / 2.0 + self.over
    }
    fn ends(&self) -> f32 {
        self.w / 2.0 + self.over
    }
    fn g(&self, s: f32) -> f32 {
        s * (1.0 - self.curve) + self.curve * s * s
    }
    fn total(&self) -> f32 {
        self.rise / (1.0 - self.g(self.over / self.half()))
    }
    fn lift(&self, x: f32) -> f32 {
        self.kick * (x.abs() / self.ends()).powi(3)
    }
    /// Height of the underside at `s`, which is 0 at the eaves and 1 at the ridge.
    fn up(&self, x: f32, s: f32) -> f32 {
        self.y + self.rise - self.total() * (1.0 - self.g(s)) + self.lift(x)
    }
    pub fn at(&self, x: f32, z: f32) -> f32 {
        self.up(x, saturate(1.0 - z.abs() / self.half()))
    }
    fn normal(&self, x: f32, s: f32, side: f32) -> Vec3 {
        let fall = self.total() * (1.0 - self.curve + 2.0 * self.curve * s) / self.half();
        let along = 3.0 * self.kick * x.signum() * (x / self.ends()).powi(2) / self.ends();
        v3(-along, 1.0, side * fall).normalize()
    }
    fn hip_len(&self) -> f32 {
        self.total() * (1.0 - self.g(1.0 - self.hip)) / (self.total() / self.half() * 1.25)
    }
    /// Where the slope ends at the top: at the ridge, or lower where the hip cuts in.
    fn top(&self, x: f32) -> f32 {
        let l = self.hip_len().max(1e-3);
        1.0 - self.hip * ((x.abs() - (self.ends() - l)) / l).clamp(0.0, 1.0)
    }
    /// Half the width of the gable at height `y`.
    pub fn reach(&self, y: f32) -> f32 {
        let (mut a, mut b) = (0.0, self.half());
        for _ in 0..20 {
            let m = (a + b) * 0.5;
            if self.at(self.w * 0.5, m) > y { a = m } else { b = m }
        }
        a
    }
}

/// Outline of an opening with a flat round head, counter-clockwise from the lower left.
pub fn round_head(w: f32, h: f32, rise: f32, n: usize) -> Vec<Vec2> {
    let mut v = vec![v2(-w / 2.0, 0.0), v2(w / 2.0, 0.0)];
    v.extend((0..=n).map(|i| {
        let a = i as f32 / n as f32 * PI;
        v2(a.cos() * w / 2.0, h - rise + a.sin() * rise)
    }));
    v
}
/// The same with a pointed head; `h` is the height of the tip.
pub fn pointed_head(w: f32, h: f32, n: usize) -> Vec<Vec2> {
    let spring = h - w * 0.866;
    let mut v = vec![v2(-w / 2.0, 0.0), v2(w / 2.0, 0.0)];
    for i in 0..=n {
        let a = i as f32 / n as f32 * PI / 3.0;
        v.push(v2(-w / 2.0 + w * a.cos(), spring + w * a.sin()));
    }
    for i in 1..=n {
        let a = PI * 2.0 / 3.0 + i as f32 / n as f32 * PI / 3.0;
        v.push(v2(w / 2.0 + w * a.cos(), spring + w * a.sin()));
    }
    v
}

/// Strokes of the capital letters used on signs, in a box 0.6 wide and 1 high.
fn strokes(c: char) -> &'static [(f32, f32, f32, f32)] {
    match c {
        'A' => &[(0.0, 0.0, 0.3, 1.0), (0.3, 1.0, 0.6, 0.0), (0.12, 0.36, 0.48, 0.36)],
        'B' => &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.36, 1.0), (0.36, 1.0, 0.52, 0.78), (0.52, 0.78, 0.36, 0.53), (0.0, 0.53, 0.36, 0.53), (0.36, 0.53, 0.58, 0.28), (0.58, 0.28, 0.36, 0.0), (0.36, 0.0, 0.0, 0.0)],
        'C' => &[(0.57, 0.84, 0.34, 1.0), (0.34, 1.0, 0.09, 0.84), (0.09, 0.84, 0.0, 0.5), (0.0, 0.5, 0.09, 0.16), (0.09, 0.16, 0.34, 0.0), (0.34, 0.0, 0.57, 0.16)],
        'D' => &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.35, 1.0), (0.35, 1.0, 0.6, 0.7), (0.6, 0.7, 0.6, 0.3), (0.6, 0.3, 0.35, 0.0), (0.35, 0.0, 0.0, 0.0)],
        'E' => &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.54, 1.0), (0.0, 0.5, 0.42, 0.5), (0.0, 0.0, 0.54, 0.0)],
        'G' => &[(0.56, 0.86, 0.34, 1.0), (0.34, 1.0, 0.08, 0.86), (0.08, 0.86, 0.0, 0.5), (0.0, 0.5, 0.08, 0.14), (0.08, 0.14, 0.34, 0.0), (0.34, 0.0, 0.58, 0.14), (0.58, 0.14, 0.58, 0.46), (0.58, 0.46, 0.34, 0.46)],
        'I' => &[(0.3, 0.0, 0.3, 1.0), (0.14, 1.0, 0.46, 1.0), (0.14, 0.0, 0.46, 0.0)],
        'L' => &[(0.0, 1.0, 0.0, 0.0), (0.0, 0.0, 0.52, 0.0)],
        'N' => &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.58, 0.0), (0.58, 0.0, 0.58, 1.0)],
        'R' => &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.40, 1.0), (0.40, 1.0, 0.57, 0.78), (0.57, 0.78, 0.40, 0.52), (0.40, 0.52, 0.0, 0.52), (0.25, 0.52, 0.58, 0.0)],
        'S' => &[(0.55, 0.86, 0.34, 1.0), (0.34, 1.0, 0.10, 0.94), (0.10, 0.94, 0.03, 0.74), (0.03, 0.74, 0.52, 0.32), (0.52, 0.32, 0.50, 0.11), (0.50, 0.11, 0.28, 0.0), (0.28, 0.0, 0.02, 0.11)],
        'T' => &[(0.0, 1.0, 0.6, 1.0), (0.3, 1.0, 0.3, 0.0)],
        'H' => &[(0.0, 0.0, 0.0, 1.0), (0.58, 0.0, 0.58, 1.0), (0.0, 0.5, 0.58, 0.5)],
        'K' => &[(0.0, 0.0, 0.0, 1.0), (0.56, 1.0, 0.0, 0.42), (0.20, 0.62, 0.58, 0.0)],
        'O' => &[(0.0, 0.25, 0.0, 0.75), (0.0, 0.75, 0.18, 1.0), (0.18, 1.0, 0.42, 1.0), (0.42, 1.0, 0.6, 0.75), (0.6, 0.75, 0.6, 0.25), (0.6, 0.25, 0.42, 0.0), (0.42, 0.0, 0.18, 0.0), (0.18, 0.0, 0.0, 0.25)],
        'P' => &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.40, 1.0), (0.40, 1.0, 0.57, 0.76), (0.57, 0.76, 0.40, 0.48), (0.40, 0.48, 0.0, 0.48)],
        'W' => &[(0.0, 1.0, 0.14, 0.0), (0.14, 0.0, 0.31, 0.62), (0.31, 0.62, 0.48, 0.0), (0.48, 0.0, 0.62, 1.0)],
        'U' => &[(0.0, 1.0, 0.0, 0.2), (0.0, 0.2, 0.18, 0.0), (0.18, 0.0, 0.42, 0.0), (0.42, 0.0, 0.6, 0.2), (0.6, 0.2, 0.6, 1.0)],
        _ => &[],
    }
}

/// What a sign says to those who cannot read.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sign {
    Mug,
    Leaf,
    Loaf,
    Flask,
    Sword,
}

impl Builder {
    /// Lays a hollow roof with a thick edge, light barge boards and a row of ridge tiles.
    pub fn swept(&mut self, f: &Roof) {
        let (half, ends) = (f.half(), f.ends());
        let th = 0.12;
        let rows = 4;
        let n = ((ends * 2.0 / 0.95).round() as usize).clamp(6, 22);
        let mut xs: Vec<f32> = (0..=n).map(|i| lerp(-ends, ends, i as f32 / n as f32)).collect();
        if f.hip > 0.0 {
            xs.extend([1.0f32, 0.75, 0.5, 0.25].into_iter().flat_map(|k| [ends - f.hip_len() * k, f.hip_len() * k - ends]));
            xs.sort_by(f32::total_cmp);
        }
        let along = |s: f32| -> f32 { (0..6).map(|i| ((s / 6.0 * half).powi(2) + (f.total() * (f.g(s * (i + 1) as f32 / 6.0) - f.g(s * i as f32 / 6.0))).powi(2)).sqrt()).sum() };
        let dark = Mat::hex(f.color, layer::NONE, 0.85).tint(0.46);
        for side in [1.0f32, -1.0] {
            let point = |x: f32, s: f32, off: f32| v3(x, f.up(x, s), side * (1.0 - s) * half) + f.normal(x, s, side) * off;
            for j in 0..rows {
                let mut last = [0u32; 4];
                for (i, &x) in xs.iter().enumerate() {
                    let t = f.top(x);
                    let (s0, s1) = (t.min(j as f32 / rows as f32), t.min((j + 1) as f32 / rows as f32));
                    let (n0, n1) = (f.normal(x, s0, side), f.normal(x, s1, side));
                    self.with(tiles(f.color));
                    let a = self.vert(point(x, s0, th + 0.05), n0, v2(x * side, along(s0)));
                    let b = self.vert(point(x, s1, th), n1, v2(x * side, along(s1)));
                    // Every fourth course or so lies on the next with a lip that throws a line.
                    self.with(dark);
                    let lip = (v3(0.0, 0.25, side) - n0 * n0.dot(v3(0.0, 0.25, side))).normalize();
                    let c = self.vert(point(x, s0, if j == 0 { 0.0 } else { th - 0.02 }), lip, Vec2::ZERO);
                    let d = self.vert(point(x, s0, th + 0.05), lip, Vec2::ZERO);
                    if i > 0 {
                        if side > 0.0 {
                            self.quad_idx(last[0], a, b, last[1]);
                            self.quad_idx(last[2], c, d, last[3]);
                        } else {
                            self.quad_idx(a, last[0], last[1], b);
                            self.quad_idx(c, last[2], last[3], d);
                        }
                    }
                    last = [a, b, c, d];
                }
            }
            // The boards underneath.
            self.with(plank_mat(TIMBER));
            for (j, (k0, k1)) in [(0.0f32, 0.4f32), (0.4, 1.0)].into_iter().enumerate() {
                let mut last = [0u32; 2];
                for (i, &x) in xs.iter().enumerate() {
                    let t = f.top(x);
                    self.ao = if j == 0 { 0.62 } else { 0.5 };
                    let c = self.vert(point(x, t * k0, 0.0), -f.normal(x, t * k0, side), v2(along(t * k0), x));
                    let d = self.vert(point(x, t * k1, 0.0), -f.normal(x, t * k1, side), v2(along(t * k1), x));
                    if i > 0 {
                        if side > 0.0 {
                            self.quad_idx(last[0], last[1], d, c);
                        } else {
                            self.quad_idx(c, d, last[1], last[0]);
                        }
                    }
                    last = [c, d];
                }
            }
            self.ao = 1.0;
            // Rafter ends.
            self.with(beam_mat(TIMBER));
            let m = (f.w / 0.85).round().max(2.0) as i32;
            let sw = f.over / half;
            for i in 0..=m {
                let x = -f.w / 2.0 + f.w * i as f32 / m as f32;
                self.beam(point(x, sw * 1.1, -0.055), point(x, sw * 0.12, -0.055), 0.10, 0.11, f.normal(x, sw, side), 0.0);
            }
            // Barge boards.
            self.with(beam_mat(WOOD));
            for e in [-1.0f32, 1.0] {
                let x = e * ends;
                let t = f.top(x);
                let mut last = point(x, 0.0, th * 0.35);
                for k in 1..=5 {
                    let p = point(x, t * k as f32 / 5.0, th * 0.35);
                    self.beam(last, p, 0.09, 0.30, Vec3::Y, 0.012);
                    last = p;
                }
            }
        }
        // The small hips at the ends.
        if f.hip > 0.0 {
            let x0 = ends - f.hip_len();
            for e in [-1.0f32, 1.0] {
                // Along the very edge where the slopes were cut.
                let at = |k: f32| {
                    let x = e * lerp(x0, ends, k);
                    let s = f.top(x);
                    let q = v3(x, f.up(x, s), (1.0 - s) * half) + f.normal(x, s, 1.0) * (th + 0.012);
                    (q.x, q.y, q.z)
                };
                self.with(tiles(f.color));
                for k in 0..4 {
                    let (a, b) = (at((k + 1) as f32 / 4.0), at(k as f32 / 4.0));
                    let q = [v3(a.0, a.1, a.2 * e), v3(a.0, a.1, -a.2 * e), v3(b.0, b.1, -b.2 * e), v3(b.0, b.1, b.2 * e)];
                    self.quad(q[0], q[1], q[2], q[3]);
                }
                let a = at(1.0);
                self.with(beam_mat(WOOD));
                self.beam(v3(a.0, a.1 - 0.10, -a.2 - 0.05), v3(a.0, a.1 - 0.10, a.2 + 0.05), 0.09, 0.22, Vec3::Y, 0.012);
            }
        }
        // Gable walls follow the hollow slope.
        if let Some(wall) = f.wall {
            for e in [-1.0f32, 1.0] {
                let x = e * f.w / 2.0;
                self.with(wall);
                let t = f.top(x);
                let sw = f.over / half;
                let mut last = (f.y - 0.05, f.d / 2.0);
                for k in 0..=5 {
                    let s = lerp(sw, t, k as f32 / 5.0);
                    let now = (f.up(x, s) + 0.03, (1.0 - s) * half);
                    self.quad(v3(x, last.0, last.1 * e), v3(x, last.0, -last.1 * e), v3(x, now.0, -now.1 * e), v3(x, now.0, now.1 * e));
                    last = now;
                }
            }
        }
        // Ridge tiles, each lying over the next, and a horn at both ends.
        let x1 = if f.hip > 0.0 { ends - f.hip_len() } else { ends };
        let m = (x1 * 2.0 / 0.46).round().max(2.0) as i32;
        let ridge = |x: f32| v3(x, f.up(x, 1.0) + th + 0.03, 0.0);
        self.with(Mat::hex(f.color, layer::NONE, 0.8).tint(0.88));
        for i in 0..m {
            let (a, b) = (lerp(-x1, x1, i as f32 / m as f32), lerp(-x1, x1, (i + 1) as f32 / m as f32));
            self.tube(&[ridge(a), ridge(b + 0.03)], &[0.135, 0.165], 8, 1.0, Vec3::Y, true);
        }
        for e in [-1.0f32, 1.0] {
            let p = ridge(e * x1);
            self.tube(&[p, p + v3(e * 0.16, 0.06, 0.0), p + v3(e * 0.26, 0.22, 0.0), p + v3(e * 0.25, 0.42, 0.0)], &[0.16, 0.14, 0.09, 0.015], 8, 1.0, Vec3::Y, true);
        }
    }

    /// Frame along the sides and the head of an opening, leaving its foot free.
    fn surround(&mut self, outline: &[Vec2], z: f32, w: f32, depth: f32) {
        let mut pts = outline[1..].to_vec();
        pts.push(outline[0]);
        for p in pts.windows(2) {
            if p[0].distance(p[1]) > 0.01 {
                let d = (p[1] - p[0]).normalize() * w * 0.18;
                self.beam((p[0] - d).extend(z), (p[1] + d).extend(z), w, depth, Vec3::Z, 0.014);
            }
        }
    }

    /// A window on a wall whose face is the local XY plane, with stout bars and a deep sill.
    pub fn casement(&mut self, at: Vec3, w: f32, h: f32, p: &Paint, lit: f32, shutters: bool, stone: bool) {
        self.at(at, Quat::IDENTITY);
        self.with(pane(lit));
        self.quad(v3(-w / 2.0, -h / 2.0, 0.02), v3(w / 2.0, -h / 2.0, 0.02), v3(w / 2.0, h / 2.0, 0.02), v3(-w / 2.0, h / 2.0, 0.02));
        if stone {
            self.with(stone_mat(LIGHT_STONE));
            self.cube(v3(0.0, h / 2.0 + 0.17, 0.03), v3(w / 2.0 + 0.26, 0.15, 0.09), 0.02);
            for s in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let l = if k % 2 == 0 { 0.17 } else { 0.11 };
                    self.cube(v3(s * (w / 2.0 + l), (k as f32 - 1.0) * h / 3.0, 0.02), v3(l, h / 6.0 - 0.012, 0.07), 0.0);
                }
            }
        }
        self.with(paint(p.sash));
        let t = 0.085;
        for s in [-1.0f32, 1.0] {
            self.cube(v3(s * (w - t) / 2.0, 0.0, 0.05), v3(t / 2.0, h / 2.0, 0.055), 0.0);
            self.cube(v3(0.0, s * (h - t) / 2.0, 0.05), v3(w / 2.0, t / 2.0, 0.055), 0.0);
        }
        let n = (w / 0.42).round().max(1.0) as i32;
        for i in 1..n {
            self.cube(v3(-w / 2.0 + w * i as f32 / n as f32, 0.0, 0.035), v3(0.024, h / 2.0, 0.03), 0.0);
        }
        let n = (h / 0.46).round().max(1.0) as i32;
        for i in 1..n {
            self.cube(v3(0.0, -h / 2.0 + h * i as f32 / n as f32, 0.034), v3(w / 2.0, 0.022, 0.028), 0.0);
        }
        self.with(if stone { stone_mat(LIGHT_STONE) } else { beam_mat(WOOD) });
        self.cube(v3(0.0, -h / 2.0 - 0.055, 0.10), v3(w / 2.0 + 0.13, 0.055, 0.14), 0.016);
        if !stone {
            self.with(beam_mat(p.frame));
            self.cube(v3(0.0, h / 2.0 + 0.06, 0.05), v3(w / 2.0 + 0.10, 0.065, 0.075), 0.012);
        }
        if shutters {
            for s in [-1.0f32, 1.0] {
                self.at(v3(s * (w / 2.0 + 0.05), 0.0, 0.07), turn(-s * 0.16));
                self.with(plank_mat(p.trim).tint(1.15));
                let k = w * 0.27;
                self.cube(v3(s * k, 0.0, 0.0), v3(k - 0.01, h / 2.0 + 0.03, 0.024), 0.0);
                self.with(paint(p.trim).tint(0.62));
                for y in [-0.32f32, 0.32] {
                    self.cube(v3(s * k, y * h, 0.034), v3(k - 0.03, 0.045, 0.014), 0.0);
                }
                self.beam(v3(s * 0.05, -0.28 * h, 0.034), v3(s * (2.0 * k - 0.05), 0.28 * h, 0.034), 0.07, 0.024, Vec3::Z, 0.0);
                self.pop();
            }
        }
        self.pop();
    }

    /// A small window with a round head, for towers and halls.
    pub fn lancet(&mut self, at: Vec3, w: f32, h: f32, p: &Paint, lit: f32) {
        self.at(at - Vec3::Y * h * 0.5, Quat::IDENTITY);
        let o = round_head(w, h, w * 0.5, 8);
        self.with(pane(lit));
        self.prism(&o, -0.05, 0.02);
        self.with(stone_mat(LIGHT_STONE));
        self.surround(&round_head(w + 0.13, h + 0.065, w * 0.5 + 0.065, 8), 0.03, 0.14, 0.17);
        self.cube(v3(0.0, -0.06, 0.07), v3(w / 2.0 + 0.18, 0.06, 0.12), 0.014);
        self.with(paint(p.sash));
        self.cube(v3(0.0, h * 0.5, 0.03), v3(0.022, h * 0.5, 0.026), 0.0);
        self.cube(v3(0.0, h * 0.42, 0.029), v3(w * 0.5, 0.020, 0.024), 0.0);
        self.pop();
    }

    /// A round-headed plank door with its steps. `at` is the threshold on the wall.
    pub fn arched_door(&mut self, at: Vec3, w: f32, h: f32, p: &Paint, stone: bool, steps: bool) {
        self.at(at, Quat::IDENTITY);
        self.with(plank_mat(p.trim).tint(1.1));
        self.prism(&round_head(w, h, w * 0.36, 8), -0.05, 0.05);
        self.with(iron());
        for y in [0.24f32, 0.70] {
            self.cube(v3(-w * 0.10, h * y, 0.06), v3(w * 0.36, 0.040, 0.012), 0.004);
            self.cube(v3(w * 0.27, h * y, 0.06), v3(0.05, 0.075, 0.012), 0.004);
        }
        let ring: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0 * TAU).map(|a| v3(w * 0.34 + a.cos() * 0.065, h * 0.45 + a.sin() * 0.065, 0.085)).collect();
        self.with(brass());
        self.tube(&ring, &[0.013; 11], 5, 1.0, Vec3::Z, false);
        self.with(pane(5.0));
        self.at(v3(0.0, h * 0.78, 0.052), Quat::from_rotation_x(PI * 0.5));
        self.disc(0.004, 0.14, 12, true);
        self.with(iron());
        self.lathe(&[(0.13, 0.0), (0.19, 0.0), (0.19, 0.03), (0.13, 0.03)], 12, true);
        self.pop();
        let o = round_head(w + 0.17, h + 0.085, w * 0.36 + 0.085, 8);
        if stone {
            // Dressed stones, every other one longer.
            self.with(stone_mat(LIGHT_STONE));
            for s in [-1.0f32, 1.0] {
                for k in 0..5 {
                    let l = if k % 2 == 0 { 0.19 } else { 0.13 };
                    let y = (h - w * 0.36) / 5.0;
                    self.cube(v3(s * (w / 2.0 + l), (k as f32 + 0.5) * y, 0.03), v3(l, y * 0.5 - 0.012, 0.13), 0.018);
                }
            }
            self.surround(&o[1..].iter().copied().filter(|q| q.y > h * 0.55).collect::<Vec<_>>(), 0.03, 0.26, 0.26);
            self.cube(v3(0.0, h + 0.13, 0.05), v3(0.12, 0.20, 0.15), 0.02);
        } else {
            self.with(beam_mat(WOOD));
            self.surround(&o, 0.03, 0.19, 0.24);
        }
        self.with(stone_mat(ASHLAR));
        for k in 0..if steps { 2 } else { 0 } {
            let y = -(k as f32) * 0.19;
            self.cube(v3(0.0, y - 0.45, 0.30 + k as f32 * 0.32), v3(w / 2.0 + 0.32 + 0.10 * k as f32, 0.45, 0.36), 0.03);
        }
        self.pop();
    }

    /// A canted bay standing out from the wall; `at` is the middle of its foot.
    pub fn bay_window(&mut self, at: Vec3, w: f32, h: f32, p: &Paint, lit: f32) {
        self.at(at, Quat::IDENTITY);
        let depth = 0.62;
        let plan = [v2(-w / 2.0, 0.0), v2(-w * 0.31, depth), v2(w * 0.31, depth), v2(w / 2.0, 0.0)];
        let (sill, head) = (0.72, h);
        let pt = |q: Vec2, y: f32| v3(q.x, y, q.y);
        for k in 0..3 {
            let (a, b) = (plan[k], plan[k + 1]);
            self.with(plank_mat(p.trim).tint(1.1));
            self.quad(pt(a, 0.0), pt(b, 0.0), pt(b, sill), pt(a, sill));
            self.with(pane(lit));
            self.quad(pt(a, sill), pt(b, sill), pt(b, head), pt(a, head));
            self.with(paint(p.sash));
            for y in [sill + 0.04, lerp(sill, head, 0.66), head - 0.05] {
                self.beam(pt(a, y), pt(b, y), 0.09, 0.085, Vec3::Y, 0.0);
            }
            let bars = if k == 1 { 3 } else { 1 };
            for i in 1..=bars {
                let q = a.lerp(b, i as f32 / (bars + 1) as f32);
                self.beam(pt(q, sill), pt(q, head), 0.05, 0.06, Vec3::Z, 0.0);
            }
            self.with(beam_mat(WOOD));
            self.beam(pt(a, sill), pt(b, sill), 0.20, 0.09, Vec3::Y, 0.012);
        }
        self.with(beam_mat(p.frame));
        for q in plan {
            self.beam(pt(q, 0.0), pt(q, head), 0.13, 0.13, Vec3::Z, 0.012);
        }
        // Its own little roof.
        let out = |q: Vec2| v2(q.x * 1.10, q.y + if q.y > 0.0 { 0.16 } else { 0.0 });
        self.with(tiles(p.roof));
        for k in 0..3 {
            let (a, b) = (out(plan[k]), out(plan[k + 1]));
            let (c, d) = (v3(b.x * 0.72, head + 0.52, 0.0), v3(a.x * 0.72, head + 0.52, 0.0));
            self.quad(pt(a, head + 0.03), pt(b, head + 0.03), c, d);
        }
        self.with(beam_mat(WOOD));
        for k in 0..3 {
            self.beam(pt(out(plan[k]), head + 0.01), pt(out(plan[k + 1]), head + 0.01), 0.10, 0.12, Vec3::Y, 0.012);
        }
        self.pop();
    }

    /// One storey of a front, bay by bay from the left: `.` bare, `x` `/` `\` braced, `w` window,
    /// `s` with shutters, `f` with a flower box, `a` round-headed, `d` door, `b` bay window.
    /// A `|` at an end says that the wall goes on there and has no corner.
    /// Returns where the flowers go, and how wide.
    #[allow(clippy::too_many_arguments)]
    pub fn front(&mut self, w: f32, y0: f32, y1: f32, z: f32, bays: &str, p: &Paint, stone: bool, r: &mut Rng) -> Vec<(Vec3, f32)> {
        let weight = |c: char| match c {
            '.' => 0.55,
            'x' | '/' | '\\' => 0.9,
            'w' => 1.15,
            's' | 'f' => 1.9,
            'd' => 1.55,
            'b' => 2.5,
            _ => 1.2,
        };
        let on = [bays.starts_with('|'), bays.ends_with('|')];
        let bays = bays.trim_matches('|');
        let sum: f32 = bays.chars().map(weight).sum();
        let h = y1 - y0;
        let zz = z + 0.035;
        let mut boxes = vec![];
        let post = |b: &mut Builder, x: f32, s: f32| {
            b.with(beam_mat(p.frame));
            b.beam(v3(x, y0, zz + 0.006), v3(x, y1, zz + 0.006), s, 0.13, Vec3::Z, 0.016);
        };
        if stone {
            // Corner stones, long and short in turn.
            self.with(stone_mat(LIGHT_STONE));
            let n = (h / 0.42).round() as i32;
            for (e, s) in [-1.0f32, 1.0].into_iter().enumerate() {
                for k in 0..if on[e] { 0 } else { n } {
                    let l = if k % 2 == 0 { 0.27 } else { 0.17 };
                    self.cube(v3(s * (w / 2.0 + 0.03 - l), y0 + (k as f32 + 0.5) * h / n as f32, z), v3(l, h / n as f32 * 0.5 - 0.012, 0.05), 0.0);
                }
            }
        } else {
            self.with(beam_mat(p.frame));
            for (y, s) in [(y0 + 0.11, 0.22), (y1 - 0.13, 0.20)] {
                let past = on.map(|on| if on { 0.0 } else { 0.08 });
                self.beam(v3(-w / 2.0 - past[0], y, zz), v3(w / 2.0 + past[1], y, zz), 0.15, s, Vec3::Y, 0.016);
            }
            post(self, w / 2.0, if on[1] { 0.16 } else { 0.25 });
        }
        let mut x = -w / 2.0;
        for (i, c) in bays.chars().enumerate() {
            let bw = w * weight(c) / sum;
            let mid = x + bw / 2.0;
            if !stone {
                post(self, x, if i == 0 && !on[0] { 0.25 } else { 0.16 });
            }
            let (wh, wy) = ((h * 0.47).clamp(0.8, 1.45), y0 + h * 0.565);
            let mut lit = || if r.chance(0.72) { r.range(3.2, 6.0) } else { 0.35 };
            let brace = |b: &mut Builder, a: Vec2, c: Vec2| {
                b.with(beam_mat(p.frame));
                b.beam(a.extend(zz - 0.012), c.extend(zz - 0.012), 0.15, 0.10, Vec3::Z, 0.014);
            };
            let (l, rr) = (x + 0.10, x + bw - 0.10);
            match c {
                'x' if !stone => {
                    brace(self, v2(l, y0 + 0.2), v2(rr, y1 - 0.2));
                    brace(self, v2(rr, y0 + 0.2), v2(l, y1 - 0.2));
                }
                '/' if !stone => brace(self, v2(l, y0 + 0.2), v2(rr, y1 - 0.2)),
                '\\' if !stone => brace(self, v2(rr, y0 + 0.2), v2(l, y1 - 0.2)),
                'w' | 's' | 'f' | 'a' => {
                    let shut = c == 's' || c == 'f';
                    let ww = if shut { (bw - 0.34) / 2.12 } else { bw - 0.42 }.clamp(0.45, 1.15);
                    if c == 'a' {
                        self.lancet(v3(mid, wy, z), ww.min(0.8), wh * 1.15, p, lit());
                    } else {
                        self.casement(v3(mid, wy, z), ww, wh, p, lit(), shut, stone);
                    }
                    if !stone {
                        // The sill lies on a rail from post to post, and under it two struts
                        // stand against each other.
                        let y = wy - wh / 2.0 - 0.09;
                        self.with(beam_mat(p.frame));
                        self.beam(v3(x, y, zz - 0.004), v3(x + bw, y, zz - 0.004), 0.12, 0.14, Vec3::Y, 0.014);
                        if !shut {
                            brace(self, v2(l + 0.02, y0 + 0.16), v2(mid - 0.07, y - 0.05));
                            brace(self, v2(rr - 0.02, y0 + 0.16), v2(mid + 0.07, y - 0.05));
                        }
                    }
                    if c == 'f' {
                        boxes.push((v3(mid, wy - wh / 2.0 - 0.05, z + 0.20), ww * 1.15));
                    }
                }
                'd' => self.arched_door(v3(mid, y0, z), 1.12, 2.15f32.min(h - 0.35), p, stone, y0 < 1.0),
                'b' => self.bay_window(v3(mid, y0, z), bw - 0.34, h * 0.80, p, 5.0),
                _ => {}
            }
            x += bw;
        }
        boxes
    }

    /// Timbers and a window in the gable that faces +Z at depth `z` under roof `f`.
    pub fn gable(&mut self, f: &Roof, z: f32, p: &Paint, window: f32) {
        self.with(beam_mat(p.frame));
        let zz = z + 0.035;
        let yc = f.y + f.rise * 0.52;
        let c = f.reach(yc);
        self.beam(v3(-c, yc, zz), v3(c, yc, zz), 0.13, 0.18, Vec3::Y, 0.014);
        self.beam(v3(0.0, yc, zz + 0.005), v3(0.0, f.up(f.w * 0.5, f.top(f.w * 0.5)) - 0.05, zz + 0.005), 0.18, 0.13, Vec3::Z, 0.014);
        for s in [-1.0f32, 1.0] {
            let x = window * 0.5 + 0.16;
            self.beam(v3(s * x, f.y - 0.05, zz + 0.004), v3(s * x, yc, zz + 0.004), 0.14, 0.12, Vec3::Z, 0.014);
            let foot = f.reach(f.y + 0.15) * 0.86;
            if foot > x + 0.5 {
                self.beam(v3(s * foot, f.y, zz - 0.01), v3(s * (x + 0.12), yc - 0.05, zz - 0.01), 0.14, 0.10, Vec3::Z, 0.012);
            }
        }
        self.casement(v3(0.0, f.y + f.rise * 0.265, z), window, window * 1.05, p, 4.5, false, false);
    }

    /// A gabled window in the front slope of `f` at `x`; `k` says how far down the slope it
    /// stands, 0 at the ridge and 1 at the eaves.
    pub fn dormer(&mut self, f: &Roof, x: f32, k: f32, w: f32, h: f32, p: &Paint) {
        let z = f.half() * k;
        let base = f.at(x, z) + 0.10;
        let depth = 1.9;
        self.with(limewash(p.wall));
        self.cube(v3(x, base + h / 2.0 - 0.25, z - depth / 2.0), v3(w / 2.0, h / 2.0 + 0.25, depth / 2.0), 0.0);
        self.with(beam_mat(p.frame));
        for s in [-1.0f32, 1.0] {
            self.beam(v3(x + s * w / 2.0, base - 0.1, z + 0.02), v3(x + s * w / 2.0, base + h, z + 0.02), 0.13, 0.12, Vec3::Z, 0.014);
        }
        self.beam(v3(x - w / 2.0 - 0.1, base + 0.02, z + 0.05), v3(x + w / 2.0 + 0.1, base + 0.02, z + 0.05), 0.16, 0.12, Vec3::Y, 0.014);
        self.casement(v3(x, base + h * 0.54, z), w - 0.36, h * 0.72, p, 5.0, false, false);
        let r = Roof { w: depth, d: w + 0.06, y: base + h, rise: w * 0.58, over: 0.24, curve: 0.3, kick: 0.10, hip: 0.0, color: p.roof, wall: Some(limewash(p.wall)) };
        self.at(v3(x, 0.0, z - depth / 2.0), turn(-PI * 0.5));
        self.swept(&r);
        self.pop();
    }

    /// Chimney built up from the ground against a wall, broad at its foot. Returns where the
    /// smoke comes out.
    pub fn stack(&mut self, x: f32, z: f32, top: f32) -> Vec3 {
        self.at(v3(x, 0.0, z), turn(PI * 0.5));
        self.with(stone_mat(0xbab1a6));
        let r = |a: f32, b: f32, y0: f32, y1: f32| [v2(-a, y0), v2(a, y0), v2(b, y1), v2(-b, y1)];
        self.prism(&r(0.72, 0.68, -1.0, 2.1), -0.40, 0.40);
        self.prism(&r(0.68, 0.40, 2.1, 2.8), -0.36, 0.36);
        self.prism(&r(0.40, 0.38, 2.8, top), -0.34, 0.34);
        self.with(stone_mat(LIGHT_STONE));
        self.cube(v3(0.0, top, 0.0), v3(0.48, 0.09, 0.44), 0.025);
        self.cube(v3(0.0, top - 0.55, 0.0), v3(0.43, 0.05, 0.39), 0.015);
        self.with(paint(0xc8693f));
        for s in [-1.0f32, 1.0] {
            self.at(v3(s * 0.19, top + 0.08, 0.0), Quat::IDENTITY);
            self.lathe(&[(0.14, 0.0), (0.105, 0.34), (0.135, 0.37), (0.135, 0.44), (0.09, 0.44), (0.08, 0.1)], 10, true);
            self.pop();
        }
        self.pop();
        v3(x, top + 0.75, z)
    }

    /// A round stair tower with a flared cone and a vane, a little out of true.
    pub fn turret(&mut self, c: Vec2, r: f32, eave: f32, spire: f32, lean: Vec2, p: &Paint) {
        let mut m = Mat4::from_translation(v3(c.x, 0.0, c.y));
        m.y_axis += v3(lean.x, 0.0, lean.y).extend(0.0);
        self.push(m);
        self.with(stone_mat(ASHLAR));
        self.lathe(&[(r + 0.24, -1.0), (r + 0.18, 0.45), (r + 0.03, 0.60), (r, 3.2)], 18, false);
        self.with(stone_mat(LIGHT_STONE));
        self.lathe(&[(r, 3.10), (r + 0.12, 3.15), (r + 0.12, 3.34), (r, 3.38)], 18, true);
        self.with(limewash(p.wall));
        self.lathe(&[(r - 0.02, 3.3), (r + 0.05, eave)], 18, true);
        self.with(beam_mat(p.frame));
        for i in 0..9 {
            let a = (i as f32 + 0.5) / 9.0 * TAU;
            let d = v3(a.sin(), 0.0, a.cos());
            self.beam(d * (r + 0.01) + Vec3::Y * 3.35, d * (r + 0.07) + Vec3::Y * eave, 0.15, 0.10, d, 0.012);
        }
        for y in [lerp(3.3, eave, 0.5), eave - 0.12] {
            self.lathe(&[(r, y - 0.10), (r + 0.11, y - 0.09), (r + 0.11, y + 0.09), (r, y + 0.10)], 18, true);
        }
        for (i, (a, y)) in [(0.35f32, 2.1f32), (0.0, lerp(3.3, eave, 0.26)), (0.70, lerp(3.3, eave, 0.76)), (-0.75, lerp(3.3, eave, 0.76)), (2.094, lerp(3.3, eave, 0.4)), (-1.8, 2.3)].into_iter().enumerate() {
            self.at(Vec3::ZERO, turn(a));
            self.lancet(v3(0.0, y, r + 0.02), 0.44, 0.92, p, if i % 3 == 2 { 0.4 } else { 5.0 });
            self.pop();
        }
        // Flared cone, its foot curling out over the wall.
        self.with(tiles(p.roof));
        self.lathe(&[(r + 0.62, eave - 0.30), (r + 0.26, eave + 0.12), (r * 0.74, eave + spire * 0.26), (r * 0.40, eave + spire * 0.56), (r * 0.14, eave + spire * 0.86), (0.03, eave + spire)], 20, false);
        self.with(Mat::hex(p.roof, layer::NONE, 0.85).tint(0.46));
        self.lathe(&[(r + 0.56, eave - 0.38), (r + 0.63, eave - 0.38), (r + 0.62, eave - 0.29)], 20, true);
        self.with(plank_mat(TIMBER));
        self.ao = 0.6;
        self.lathe(&[(r, eave - 0.06), (r + 0.58, eave - 0.37)], 20, true);
        self.ao = 1.0;
        self.vane(Vec3::Y * (eave + spire - 0.15), 1.0);
        self.pop();
    }

    /// Weather vane on a ball.
    pub fn vane(&mut self, at: Vec3, s: f32) {
        self.at(at, Quat::IDENTITY);
        self.push(Mat4::from_scale(Vec3::splat(s)));
        self.with(brass());
        self.lathe(&[(0.05, 0.0), (0.06, 0.12), (0.13, 0.22), (0.13, 0.30), (0.05, 0.40), (0.02, 0.44), (0.016, 1.15), (0.0, 1.22)], 8, false);
        self.beam(v3(-0.42, 0.92, 0.0), v3(0.40, 0.92, 0.0), 0.03, 0.03, Vec3::Y, 0.0);
        self.prism(&[v2(0.36, 0.80), v2(0.62, 0.92), v2(0.36, 1.04)], -0.012, 0.012);
        self.prism(&[v2(-0.56, 0.78), v2(-0.34, 0.86), v2(-0.34, 0.98), v2(-0.56, 1.06)], -0.012, 0.012);
        self.pop();
        self.pop();
    }

    /// Striped canvas from the wall at height `y0` down to `y1`, `out` in front of it.
    pub fn awning(&mut self, w: f32, y0: f32, y1: f32, z0: f32, out: f32, a: u32, c: u32) {
        let n = ((w / 0.34).round() as i32) | 1;
        for i in 0..n {
            self.with(cloth(if i % 2 == 0 { a } else { c }));
            let (x0, x1) = (-w / 2.0 + w * i as f32 / n as f32, -w / 2.0 + w * (i + 1) as f32 / n as f32);
            let f = |t: f32| (lerp(y0, y1, t) - 0.13 * (t * PI).sin() * (y0 - y1).max(0.3), z0 + out * t);
            for k in 0..4 {
                let (p, q) = (f(k as f32 / 4.0), f((k + 1) as f32 / 4.0));
                self.quad(v3(x0, q.0, q.1), v3(x1, q.0, q.1), v3(x1, p.0, p.1), v3(x0, p.0, p.1));
                self.ao = 0.62;
                self.quad(v3(x1, q.0 - 0.02, q.1), v3(x0, q.0 - 0.02, q.1), v3(x0, p.0 - 0.02, p.1), v3(x1, p.0 - 0.02, p.1));
                self.ao = 1.0;
            }
            // Round scallops along the edge.
            let (mid, half) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
            let mut o: Vec<Vec2> = vec![v2(x1, y1 + 0.01), v2(x0, y1 + 0.01), v2(x0, y1 - 0.10)];
            o.extend((1..6).map(|k| PI + k as f32 / 6.0 * PI).map(|a| v2(mid + a.cos() * half, y1 - 0.10 + a.sin() * half * 0.9)));
            o.push(v2(x1, y1 - 0.10));
            self.prism(&o, z0 + out - 0.012, z0 + out + 0.012);
        }
    }

    /// Lettering, centred on the origin in the XY plane.
    pub fn letters(&mut self, text: &str, h: f32, z: f32) {
        let step = h * 0.86;
        let n = text.chars().count() as f32;
        for (i, c) in text.chars().enumerate() {
            let x = (i as f32 - (n - 1.0) * 0.5) * step - h * 0.3;
            for s in strokes(c) {
                let (a, b) = (v2(s.0, s.1), v2(s.2, s.3));
                let d = (b - a).normalize() * 0.05;
                let at = |q: Vec2| v3(x + q.x * h, (q.y - 0.5) * h, z);
                self.beam(at(a - d), at(b + d), h * 0.15, 0.03, Vec3::Z, 0.0);
            }
        }
    }

    /// The picture on a sign, on the XY plane at `z`, about `s` high.
    pub fn emblem(&mut self, kind: Sign, s: f32, z: f32) {
        let gold = paint(0xffd76a);
        let pale = paint(0xfff4dc);
        let p = |v: &[(f32, f32)]| -> Vec<Vec2> { v.iter().map(|q| v2(q.0, q.1) * s).collect() };
        let disc = |c: Vec2, r: Vec2, n: usize| -> Vec<Vec2> { (0..n).map(|i| i as f32 / n as f32 * TAU).map(|a| c + v2(a.cos() * r.x, a.sin() * r.y)).collect() };
        match kind {
            Sign::Mug => {
                self.with(gold);
                self.prism(&p(&[(-0.24, -0.36), (0.20, -0.36), (0.24, 0.20), (-0.28, 0.20)]), z, z + 0.03);
                let ring: Vec<Vec3> = (0..=8).map(|i| -1.3 + i as f32 / 8.0 * 2.6).map(|a| v3(0.22 + a.cos() * 0.17, -0.08 + a.sin() * 0.17, 0.0) * s + Vec3::Z * (z + 0.015)).collect();
                self.tube(&ring, &[0.045 * s; 9], 6, 1.0, Vec3::Z, false);
                self.with(pale);
                for (x, y, r) in [(-0.20f32, 0.24f32, 0.13f32), (-0.02, 0.30, 0.16), (0.16, 0.24, 0.12)] {
                    self.prism(&disc(v2(x, y) * s, v2(r, r) * s, 12), z, z + 0.04);
                }
            }
            Sign::Leaf => {
                self.with(paint(0x8fd05a));
                for (a, l) in [(0.0f32, 0.62f32), (0.85, 0.44), (-0.85, 0.44)] {
                    let d = v2(a.sin(), a.cos());
                    let e = d.perp();
                    let at = |u: f32, v: f32| (v2(0.0, -0.16) + d * u * l + e * v * l) * s;
                    self.prism(&[at(0.0, 0.0), at(0.35, -0.20), at(0.65, -0.17), at(1.0, 0.0), at(0.65, 0.17), at(0.35, 0.20)], z, z + 0.03);
                }
                self.beam(v3(0.0, -0.44 * s, z + 0.015), v3(0.0, -0.10 * s, z + 0.015), 0.05 * s, 0.03, Vec3::Z, 0.0);
            }
            Sign::Loaf => {
                self.with(gold);
                self.prism(&disc(v2(0.0, -0.04) * s, v2(0.42, 0.26) * s, 18), z, z + 0.035);
                self.with(paint(0xa8622a));
                for x in [-0.2f32, 0.0, 0.2] {
                    self.beam(v3((x - 0.06) * s, -0.12 * s, z + 0.04), v3((x + 0.06) * s, 0.08 * s, z + 0.04), 0.05 * s, 0.02, Vec3::Z, 0.0);
                }
            }
            Sign::Flask => {
                self.with(pale);
                self.prism(&p(&[(-0.08, 0.02), (0.08, 0.02), (0.08, 0.40), (-0.08, 0.40)]), z, z + 0.03);
                self.prism(&p(&[(-0.14, 0.36), (0.14, 0.36), (0.14, 0.44), (-0.14, 0.44)]), z, z + 0.04);
                self.prism(&disc(v2(0.0, -0.16) * s, v2(0.30, 0.28) * s, 16), z, z + 0.03);
                self.with(paint(0x5fc8e8));
                self.prism(&(0..=8).map(|i| PI + i as f32 / 8.0 * PI).map(|a| v2(a.cos() * 0.24, -0.16 + a.sin() * 0.22) * s).collect::<Vec<_>>(), z + 0.03, z + 0.04);
            }
            Sign::Sword => {
                self.with(pale);
                self.prism(&p(&[(-0.07, -0.16), (0.0, -0.48), (0.07, -0.16), (0.07, 0.18), (-0.07, 0.18)]), z, z + 0.03);
                self.with(gold);
                self.prism(&p(&[(-0.24, 0.17), (0.24, 0.17), (0.24, 0.25), (-0.24, 0.25)]), z, z + 0.04);
                self.prism(&p(&[(-0.045, 0.25), (0.045, 0.25), (0.045, 0.42), (-0.045, 0.42)]), z, z + 0.035);
            }
        }
    }

    /// Sign on an iron arm that sticks out of the wall at `at`, turned a little to the street.
    pub fn hanging_sign(&mut self, at: Vec3, kind: Sign, color: u32, yaw: f32) {
        self.at(at, turn(yaw));
        self.with(iron());
        self.timber(v3(0.0, 0.0, -0.1), v3(0.0, 0.0, 1.15), 0.045);
        let curl: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0).map(|t| v3(0.0, -0.52 + 0.50 * (t * PI * 0.5).sin(), 0.02 + 0.72 * (1.0 - (t * PI * 0.5).cos()))).collect();
        self.tube(&curl, &[0.022; 11], 5, 1.0, Vec3::X, true);
        for z in [0.42f32, 0.98] {
            self.timber(v3(0.0, 0.0, z), v3(0.0, -0.22, z), 0.022);
        }
        self.pop();
        self.at(at + turn(yaw) * v3(0.0, -0.82, 0.70), turn(yaw + PI * 0.5));
        let round = |r: f32| -> Vec<Vec2> { (0..24).map(|i| i as f32 / 24.0 * TAU).map(|a| v2(a.cos() * r, a.sin() * r)).collect() };
        self.with(beam_mat(WOOD));
        self.prism(&round(0.60), -0.04, 0.04);
        self.with(paint(color));
        self.prism(&round(0.51), -0.05, 0.05);
        self.emblem(kind, 0.86, 0.05);
        self.at(Vec3::ZERO, turn(PI));
        self.emblem(kind, 0.86, 0.05);
        self.pop();
        self.pop();
    }

    /// Railing with stout posts and flat balusters from `a` to `b`, `h` high.
    pub fn railing(&mut self, a: Vec3, b: Vec3, h: f32) {
        let l = a.distance(b);
        self.with(beam_mat(WOOD));
        self.beam(a + Vec3::Y * h, b + Vec3::Y * h, 0.11, 0.09, Vec3::Y, 0.012);
        self.beam(a + Vec3::Y * 0.16, b + Vec3::Y * 0.16, 0.07, 0.07, Vec3::Y, 0.0);
        for q in [a, b] {
            self.beam(q, q + Vec3::Y * (h + 0.12), 0.12, 0.12, Vec3::Z, 0.014);
        }
        let n = (l / 0.24).round().max(1.0) as i32;
        let d = (b - a) / l;
        for i in 1..n {
            let q = a.lerp(b, i as f32 / n as f32);
            self.beam(q + Vec3::Y * 0.16, q + Vec3::Y * h, 0.10, 0.03, d.cross(Vec3::Y), 0.0);
        }
    }
}

/// A flag that hangs flat against a wall from its own rod: `w` wide, `len` long, swallow-tailed,
/// with a border and a flame. Its face looks along +Z.
pub fn pennant(w: f32, len: f32, color: u32, trim: u32) -> Mesh {
    let mut b = Builder::new();
    b.with(brass());
    b.tube(&[v3(-w * 0.62, 0.0, 0.10), v3(w * 0.62, 0.0, 0.10)], &[0.045, 0.045], 8, 1.0, Vec3::Y, true);
    for s in [-1.0f32, 1.0] {
        b.blob(1, |d| v3(s * w * 0.64, 0.0, 0.10) + d * 0.08);
        b.timber(v3(s * w * 0.42, 0.10, -0.1), v3(s * w * 0.42, 0.02, 0.10), 0.04);
    }
    let rows = 8;
    let strips: [(f32, f32, u32); 3] = [(-0.5, -0.40, trim), (-0.40, 0.40, color), (0.40, 0.5, trim)];
    for (u0, u1, c) in strips {
        for back in [false, true] {
            let cols = if u1 - u0 > 0.5 { 4 } else { 1 };
            for j in 0..rows {
                for i in 0..cols {
                    b.with(if j == rows - 1 { cloth(trim) } else { cloth(c) });
                    let f = |u: f32, t: f32| {
                        // The tail is cut to two points.
                        let cut = 0.16 * (1.0 - (u.abs() * 2.0)) * if t > 0.99 { 1.0 } else { 0.0 };
                        v3(u * w, -len * (t - cut), 0.10 + 0.035 * (u * 9.0 + t * 2.0).sin() * t.sqrt() - if back { 0.012 } else { 0.0 })
                    };
                    let (a, z) = (lerp(u0, u1, i as f32 / cols as f32), lerp(u0, u1, (i + 1) as f32 / cols as f32));
                    let (t0, t1) = (j as f32 / rows as f32, (j + 1) as f32 / rows as f32);
                    let q = [f(a, t1), f(z, t1), f(z, t0), f(a, t0)];
                    let v0 = b.mesh.verts.len();
                    if back {
                        b.quad(q[1], q[0], q[3], q[2]);
                    } else {
                        b.quad(q[0], q[1], q[2], q[3]);
                    }
                    for v in &mut b.mesh.verts[v0..] {
                        v.normal[3] = snorm16(saturate(-v.pos[1] / len) * 0.25);
                    }
                }
            }
        }
    }
    // The lantern flame of the guild.
    b.with(cloth(trim));
    let c = v3(0.0, -len * 0.36, 0.155);
    let flame = [(0.0, -0.36), (0.20, -0.26), (0.25, -0.05), (0.15, 0.12), (0.10, 0.02), (0.02, 0.42), (-0.12, 0.10), (-0.17, 0.20), (-0.25, -0.02), (-0.20, -0.26)];
    let n = flame.len();
    for i in 0..n {
        let at = |k: usize| c + v3(flame[k % n].0, flame[k % n].1, 0.0) * w * 0.85;
        let v0 = b.mesh.verts.len();
        b.tri3(c - Vec3::Y * w * 0.10, at(i), at(i + 1));
        for v in &mut b.mesh.verts[v0..] {
            v.normal = pack_normal(Vec3::Z, 0.09);
        }
    }
    b.finish()
}

/// A finished building with everything the world has to know about it.
pub struct Home {
    pub model: Model,
    /// Boxes that block the way: middle and half size, in house space.
    pub walls: Vec<(Vec2, Vec2)>,
    pub lamps: Vec<Vec3>,
    pub smoke: Vec3,
    /// Middle of the threshold, in house space.
    pub door: Vec2,
}

/// A building under construction, with what grows on it.
pub struct Site {
    pub b: Builder,
    green: Mesh,
    /// How far back from the middle of its wall the chimney stands.
    hearth: f32,
    pub home: Home,
}

impl Site {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let home = Home { model: Model { name: "house", lods: vec![], impostor: 0.0, shell: false }, walls: vec![], lamps: vec![], smoke: Vec3::ZERO, door: Vec2::ZERO };
        Site { b: Builder::new(), green: Mesh::default(), hearth: 0.0, home }
    }
    pub fn finish(self, name: &'static str, far: f32) -> Home {
        let part = Part { solid: self.b.finish(), leafy: self.green };
        Home { model: Model { name, lods: vec![(part, far)], impostor: 0.0, shell: false }, ..self.home }
    }
    /// Masses of leaves (x, height, z, radius) where the builder stands now.
    pub fn plant(&mut self, kind: u8, heart: u32, masses: &[(f32, f32, f32, f32)], seed: u64) {
        let mut m = foliage::shrub("", kind, hex(heart), masses, 1.0, seed);
        let near = std::mem::take(&mut m.lods[0].0.leafy);
        self.green.append(&near, self.b.xf);
    }
    /// A window box full of flowers; `at` is the middle of its upper edge.
    fn flowers(&mut self, at: Vec3, w: f32, seed: u64) {
        let mut r = Rng::new(seed);
        self.b.with(plank_mat(WOOD));
        self.b.cube(at - Vec3::Y * 0.10, v3(w * 0.5, 0.10, 0.12), 0.014);
        self.b.at(at, Quat::IDENTITY);
        let n = (w / 0.26).round().max(2.0) as i32;
        let masses: Vec<_> = (0..n).map(|i| ((i as f32 + 0.5) / n as f32 * w - w * 0.5, 0.02 + r.f() * 0.05, 0.02, 0.17)).collect();
        self.plant(leaf::BUSH, 0x2f6a34, &masses, seed);
        self.b.pop();
        let tones = [[0xff5a4au32, 0xffd24a], [0xff8fb8, 0xffffff], [0xb48cff, 0xffe27a]][(seed % 3) as usize];
        for i in 0..(w * 15.0) as i32 {
            let p = at + v3(r.s() * w * 0.46, 0.06 + r.f() * 0.14, 0.13 + r.f() * 0.07);
            self.b.at(p, Quat::from_euler(glam::EulerRot::XYZ, -0.4 + r.s() * 0.5, r.s() * 0.7, r.f() * TAU));
            self.b.with(paint(tones[(i % 2) as usize]).model(model::FOLIAGE));
            let s = r.range(0.042, 0.060);
            let star: Vec<Vec3> = (0..10).map(|k| (k as f32 / 10.0 * TAU, if k % 2 == 0 { s } else { s * 0.62 })).map(|(a, q)| v3(a.cos() * q, a.sin() * q, 0.0)).collect();
            self.b.facet(&star, Vec3::Z);
            self.b.with(paint(0xffe9a0).model(model::FOLIAGE));
            let eye: Vec<Vec3> = (0..5).map(|k| k as f32 / 5.0 * TAU).map(|a| v3(a.cos() * s * 0.30, a.sin() * s * 0.30, 0.008)).collect();
            self.b.facet(&eye, Vec3::Z);
            self.b.pop();
        }
    }
    fn boxes(&mut self, list: Vec<(Vec3, f32)>, seed: u64) {
        for (i, (at, w)) in list.into_iter().enumerate() {
            self.flowers(at, w, seed + i as u64);
        }
    }
    /// Ivy climbing from the ground: `x` along the wall whose face is at `z`.
    fn ivy(&mut self, x: f32, z: f32, h: f32, seed: u64) {
        let mut r = Rng::new(seed);
        let n = (h / 0.55) as i32;
        let masses: Vec<_> = (0..n).flat_map(|i| {
            let t = i as f32 / n as f32;
            let k = lerp(0.52, 0.30, t);
            let a = (x + r.s() * 0.25 + t * 0.5, 0.25 + t * h, z - 0.12, k);
            let b = (a.0 + r.s() * 0.6, a.1 + 0.2, z - 0.14, k * 0.7);
            [a, b]
        }).collect();
        self.plant(leaf::IVY, 0x2a5a30, &masses, seed);
    }
    fn footing(&mut self, w: f32, d: f32) {
        self.b.with(stone_mat(ASHLAR).tint(0.92));
        self.b.cube(v3(0.0, -0.35, 0.0), v3(w / 2.0 + 0.12, 0.76, d / 2.0 + 0.12), 0.04);
    }
    fn storey(&mut self, w: f32, d: f32, y0: f32, y1: f32, m: Mat) {
        self.b.with(m);
        self.b.cube(v3(0.0, (y0 + y1) / 2.0, 0.0), v3(w / 2.0, (y1 - y0) / 2.0, d / 2.0), 0.0);
    }
    /// The ends of the floor beams under a storey that stands out by `jut`.
    fn joists(&mut self, w: f32, d: f32, y: f32, jut: f32) {
        self.b.with(beam_mat(TIMBER));
        let n = (w / 0.7).round() as i32;
        for i in 0..=n {
            let x = -w / 2.0 + w * i as f32 / n as f32;
            self.b.cube(v3(x, y - 0.10, 0.0), v3(0.075, 0.10, d / 2.0 + jut + 0.05), 0.014);
        }
        self.b.with(plank_mat(TIMBER));
        self.b.ao = 0.55;
        for s in [-1.0f32, 1.0] {
            let (z0, z1) = (s * d * 0.5, s * (d * 0.5 + jut));
            let (a, b) = (z0.min(z1), z0.max(z1));
            let l = w / 2.0 + jut;
            self.b.quad(v3(-l, y + 0.002, a), v3(l, y + 0.002, a), v3(l, y + 0.002, b), v3(-l, y + 0.002, b));
        }
        self.b.ao = 1.0;
    }
    /// Four fronts of one storey: front, right, back, left. A `!` is where the chimney stands,
    /// so that it never hides a window.
    #[allow(clippy::too_many_arguments)]
    fn fronts(&mut self, w: f32, d: f32, y0: f32, y1: f32, bays: [&str; 4], p: &Paint, stone: bool, r: &mut Rng) {
        for (k, bays) in bays.into_iter().enumerate() {
            if bays.is_empty() {
                continue;
            }
            let (width, out) = if k % 2 == 0 { (w, d / 2.0) } else { (d, w / 2.0) };
            self.b.at(Vec3::ZERO, turn(k as f32 * PI * 0.5));
            let parts = match bays.split_once('!') {
                Some((a, b)) => {
                    let at = if k == 1 { self.hearth } else { -self.hearth };
                    let half = if y0 < 1.0 { 0.76 } else { 0.44 };
                    vec![(-width / 2.0, at - half, format!("{a}|")), (at + half, width / 2.0, format!("|{b}"))]
                }
                None => vec![(-width / 2.0, width / 2.0, bays.to_string())],
            };
            for (x0, x1, bays) in parts {
                self.b.at(Vec3::X * (x0 + x1) * 0.5, Quat::IDENTITY);
                let list = self.b.front(x1 - x0, y0, y1, out, &bays, p, stone, r);
                self.boxes(list, r.next_u64() % 1000);
                self.b.pop();
            }
            self.b.pop();
        }
    }
    fn lamp(&mut self, at: Vec3) {
        self.b.with(iron());
        let curl: Vec<Vec3> = [(0.0f32, 0.0f32), (0.16, 0.22), (0.38, 0.27), (0.50, 0.14), (0.46, 0.05)].iter().map(|q| at + v3(0.0, q.1, q.0)).collect();
        self.b.tube(&curl, &[0.026; 5], 6, 1.0, Vec3::X, true);
        self.b.at(at + v3(0.0, 0.10, 0.46), Quat::IDENTITY);
        self.b.lantern(1.15, 14.0);
        self.b.pop();
        self.home.lamps.push(at + v3(0.0, -0.30, 0.62));
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Two storeys with a gabled wing standing out in front.
    Wing,
    /// Two storeys and a round stair tower at the corner.
    Tower,
    /// One storey under a huge half-hipped roof.
    Hat,
    /// Gable to the street, a shop window under an awning.
    Shop(Sign),
    /// An outside stair up to a balcony.
    Stair,
    /// The inn: a long front, a sign, a wing and flowers everywhere.
    Inn,
}

/// Builds a house of the given kind over a floor `w` by `d`.
pub fn home(kind: Kind, w: f32, d: f32, p: Paint, seed: u64) -> Home {
    let mut s = Site::new();
    let mut r = Rng::new(seed);
    let y0 = 0.40;
    let wash = limewash(p.wall);
    let stone = stone_mat(0xd2c9ba);
    let far = 1500.0;
    let roof = |w: f32, d: f32, y: f32, rise: f32| Roof { w, d, y, rise, over: 0.62, curve: 0.34, kick: 0.32, hip: 0.0, color: p.roof, wall: Some(wash) };
    s.footing(w, d);
    // Clear of the window in the gable.
    s.hearth = (d * 0.225).max(1.35);
    let hearth = s.hearth;
    s.home.walls.push((Vec2::ZERO, v2(w / 2.0 + 0.22, d / 2.0 + 0.22)));
    match kind {
        Kind::Wing | Kind::Inn => {
            let inn = kind == Kind::Inn;
            let jut = 0.30;
            let (y1, y2) = (y0 + 2.75, y0 + 5.25);
            s.storey(w, d, y0, y1, stone);
            s.storey(w + jut * 2.0, d + jut * 2.0, y1, y2, wash);
            s.joists(w, d, y1, jut);
            // The wing stands on the left; the front right of it holds the door.
            let (ww, wd) = (3.5, 1.7);
            // In from the corner, so that its eaves do not run past the gable of the house.
            let step = 0.60;
            let wx = -w / 2.0 + ww / 2.0 + step;
            let fw = w / 2.0 - (wx + ww / 2.0);
            let fx = w / 2.0 - fw / 2.0;
            s.b.at(v3(fx, 0.0, 0.0), Quat::IDENTITY);
            let list = s.b.front(fw, y0, y1, d / 2.0, if inn { "sds" } else { "ds" }, &p, true, &mut r);
            s.boxes(list, seed);
            let list = s.b.front(fw + jut, y1, y2, d / 2.0 + jut, if inn { "fxff" } else { "xfx" }, &p, false, &mut r);
            s.boxes(list, seed + 3);
            s.b.pop();
            // The strip between the corner and the wing.
            s.b.at(v3(-w / 2.0 + step * 0.5, 0.0, 0.0), Quat::IDENTITY);
            s.b.front(step, y0, y1, d / 2.0, ".|", &p, true, &mut r);
            s.b.pop();
            let strip = step + jut - 0.22;
            s.b.at(v3(-w / 2.0 - jut + strip * 0.5, 0.0, 0.0), Quat::IDENTITY);
            s.b.front(strip, y1, y2, d / 2.0 + jut, ".|", &p, false, &mut r);
            s.b.pop();
            s.fronts(w, d, y0, y1, ["", "ws!.", "wsw", "sw"], &p, true, &mut r);
            s.fronts(w + jut * 2.0, d + jut * 2.0, y1, y2, ["", "x/w!\\", "xswsx", "/w\\"], &p, false, &mut r);
            // Wing, from the front wall out.
            let z1 = d / 2.0 + wd;
            s.b.at(v3(wx, 0.0, z1 - wd / 2.0 - 0.6), Quat::IDENTITY);
            let depth = wd + 1.2;
            s.footing(ww, depth);
            s.storey(ww, depth, y0, y1, stone);
            s.storey(ww + 0.44, depth + 0.44, y1, y2, wash);
            s.joists(ww, depth, y1, 0.22);
            s.fronts(ww, depth, y0, y1, ["b", ".", "", "."], &p, true, &mut r);
            s.fronts(ww + 0.44, depth + 0.44, y1, y2, ["xfx", "x", "", "x"], &p, false, &mut r);
            s.b.pop();
            let main = roof(w + jut * 2.0, d + jut * 2.0, y2, d * 0.60);
            s.b.swept(&main);
            let len = d / 2.0 + wd + 0.22;
            let wing = Roof { over: 0.5, kick: 0.22, ..roof(len, ww + 0.44, y2, (ww + 0.44) * 0.66) };
            s.b.at(v3(wx, 0.0, len / 2.0), turn(-PI * 0.5));
            s.b.swept(&wing);
            s.b.pop();
            s.b.at(v3(wx, 0.0, 0.0), Quat::IDENTITY);
            s.b.gable(&wing, len, &p, 0.80);
            s.b.pop();
            for e in [-1.0f32, 1.0] {
                s.b.at(Vec3::ZERO, turn(e * PI * 0.5));
                s.b.gable(&main, w / 2.0 + jut, &p, 0.85);
                s.b.pop();
            }
            s.b.dormer(&main, fx + if inn { 1.1 } else { 0.0 }, 0.60, 1.35, 1.15, &p);
            if inn {
                s.b.dormer(&main, fx - 1.7, 0.60, 1.35, 1.15, &p);
                s.b.hanging_sign(v3(wx + ww / 2.0 + 0.10, y1 + 1.15, d / 2.0 + wd + 0.1), Sign::Mug, 0x2f5d3a, 1.0);
                // The name over the door.
                s.b.at(v3(fx, y1 - 0.02, d / 2.0 + jut + 0.16), Quat::IDENTITY);
                s.b.with(plank_mat(TIMBER));
                s.b.cube(Vec3::ZERO, v3(1.05, 0.33, 0.04), 0.02);
                s.b.with(paint(0xffd76a));
                s.b.letters("INN", 0.44, 0.05);
                s.b.pop();
            }
            s.home.smoke = s.b.stack(w / 2.0 + 0.48, -hearth, y2 + d * 0.60 + 0.6);
            s.home.walls.push((v2(wx, d / 2.0 + wd * 0.5), v2(ww / 2.0 + 0.15, wd * 0.5 + 0.15)));
            s.home.walls.push((v2(w / 2.0 + 0.5, -hearth), v2(0.45, 0.75)));
            let dx = fx + if inn { 0.0 } else { -fw * 0.5 + fw * 1.55 / 3.45 * 0.5 };
            s.lamp(v3(dx + 0.95, y0 + 2.05, d / 2.0 + 0.05));
            s.home.door = v2(dx, d / 2.0);
            s.ivy(wx - ww / 2.0 + 0.35, z1 + 0.05, 2.6, seed + 5);
        }
        Kind::Tower => {
            let jut = 0.28;
            let (y1, y2) = (y0 + 2.7, y0 + 5.1);
            s.storey(w, d, y0, y1, wash);
            s.storey(w + jut * 2.0, d + jut * 2.0, y1, y2, wash);
            s.joists(w, d, y1, jut);
            s.fronts(w, d, y0, y1, ["xsd.", "/w\\", "x/w\\x", ".!sx"], &p, false, &mut r);
            s.fronts(w + jut * 2.0, d + jut * 2.0, y1, y2, ["\\fxf.", "xwx", "xsxsx", "/!w\\x"], &p, false, &mut r);
            let main = roof(w + jut * 2.0, d + jut * 2.0, y2, d * 0.62);
            s.b.swept(&main);
            for e in [-1.0f32, 1.0] {
                s.b.at(Vec3::ZERO, turn(e * PI * 0.5));
                s.b.gable(&main, w / 2.0 + jut, &p, 0.85);
                s.b.pop();
            }
            s.b.dormer(&main, -w * 0.20, 0.58, 1.4, 1.2, &p);
            let c = v2(w / 2.0 - 0.15, d / 2.0 + 0.15);
            s.b.turret(c, 1.42, 8.3, 4.9, v2(0.022, 0.010), &p);
            s.home.smoke = s.b.stack(-w / 2.0 - 0.46, -hearth, y2 + d * 0.62 + 0.5);
            s.home.walls.push((c, v2(1.45, 1.45)));
            s.home.walls.push((v2(-w / 2.0 - 0.5, -hearth), v2(0.45, 0.75)));
            s.lamp(v3(-0.10, y0 + 2.0, d / 2.0 + 0.05));
            s.home.door = v2(w * 0.23, d / 2.0);
            s.ivy(w / 2.0 - 0.4, d / 2.0 + 1.62, 3.6, seed + 5);
        }
        Kind::Hat => {
            let y1 = y0 + 2.35;
            s.storey(w, d, y0, y1, wash);
            s.fronts(w, d, y0, y1, ["fdf", "xw!.", "xsxwx", "/s\\"], &p, false, &mut r);
            let main = Roof { over: 0.85, curve: 0.42, kick: 0.50, hip: 0.34, ..roof(w, d, y1, d * 0.88) };
            s.b.swept(&main);
            for e in [-1.0f32, 1.0] {
                s.b.at(Vec3::ZERO, turn(e * PI * 0.5));
                s.b.gable(&main, w / 2.0, &p, 0.95);
                s.b.pop();
            }
            s.b.dormer(&main, 0.0, 0.62, 1.7, 1.25, &p);
            s.home.smoke = s.b.stack(w / 2.0 + 0.46, -hearth, y1 + d * 0.88 + 0.35);
            s.home.walls.push((v2(w / 2.0 + 0.5, -hearth), v2(0.45, 0.75)));
            s.lamp(v3(0.95, y0 + 1.60, d / 2.0 + 0.05));
            s.home.door = v2(0.0, d / 2.0);
            s.ivy(-w / 2.0 + 0.3, d / 2.0 + 0.06, 2.2, seed + 5);
            // A water butt and pots by the door.
            for (x, k) in [(-1.25f32, 0.24f32), (1.55, 0.20), (1.95, 0.15)] {
                s.b.at(v3(x, 0.0, d / 2.0 + 0.55), Quat::IDENTITY);
                s.b.with(paint(0xc8693f));
                s.b.lathe(&[(k * 0.7, -0.1), (k, k * 1.4), (k * 1.12, k * 1.45), (k * 1.12, k * 1.65), (k * 0.9, k * 1.65), (k * 0.9, k * 1.3), (0.0, k * 1.3)], 12, true);
                s.plant(leaf::BUSH, 0x2f6a34, &[(0.0, k * 2.3, 0.0, k * 1.35)], seed + (k * 100.0) as u64);
                s.b.pop();
            }
        }
        Kind::Shop(sign) => {
            // Here `d` is the front to the back; the gable looks at the street.
            let jut = 0.36;
            let (y1, y2) = (y0 + 2.85, y0 + 5.4);
            s.storey(w, d, y0, y1, stone);
            s.storey(w + jut * 2.0, d + jut * 2.0, y1, y2, wash);
            s.joists(w, d, y1, jut);
            s.fronts(w, d, y0, y1, ["db", "wsw", "sw", "w!sw"], &p, true, &mut r);
            s.fronts(w + jut * 2.0, d + jut * 2.0, y1, y2, ["\\fwf/", "xwxwx", "/s\\", "x!wxw"], &p, false, &mut r);
            let main = Roof { hip: 0.22, ..roof(d + jut * 2.0, w + jut * 2.0, y2, w * 0.74) };
            s.b.at(Vec3::ZERO, turn(-PI * 0.5));
            s.b.swept(&main);
            s.b.pop();
            for e in [0.0f32, 1.0] {
                s.b.at(Vec3::ZERO, turn(e * PI));
                s.b.gable(&main, d / 2.0 + jut, &p, 1.05);
                s.b.pop();
            }
            let bx = w / 2.0 - w * 2.5 / 4.05 / 2.0;
            s.b.at(v3(bx, 0.0, 0.0), Quat::IDENTITY);
            s.b.awning(w * 0.62, y1 - 0.12, y1 - 0.62, d / 2.0 + 0.06, 1.35, p.trim, 0xfff4dc);
            s.b.pop();
            s.b.hanging_sign(v3(-w / 2.0 - jut + 0.05, y1 + 1.0, d / 2.0 + jut), sign, p.trim, -0.75);
            s.home.smoke = s.b.stack(-w / 2.0 - 0.46, -hearth, y2 + w * 0.74 + 0.2);
            s.home.walls.push((v2(-w / 2.0 - 0.5, -hearth), v2(0.45, 0.75)));
            s.home.walls.push((v2(bx, d / 2.0 + 0.35), v2(w * 0.26, 0.35)));
            s.lamp(v3(-w / 2.0 + 0.28, y0 + 2.05, d / 2.0 + 0.05));
            s.home.door = v2(-w * 0.31, d / 2.0);
        }
        Kind::Stair => {
            let (y1, y2) = (y0 + 2.7, y0 + 5.15);
            s.storey(w, d, y0, y1, stone);
            s.storey(w, d, y1, y2, wash);
            s.fronts(w, d, y0, y1, ["sds", "", "wsw", ".!sw"], &p, true, &mut r);
            s.fronts(w, d, y1, y2, ["xwdw", "x\\w", "xsxsx", "/!w\\x"], &p, false, &mut r);
            let main = roof(w, d, y2, d * 0.64);
            s.b.swept(&main);
            for e in [-1.0f32, 1.0] {
                s.b.at(Vec3::ZERO, turn(e * PI * 0.5));
                s.b.gable(&main, w / 2.0, &p, 0.85);
                s.b.pop();
            }
            s.b.dormer(&main, w * 0.22, 0.58, 1.35, 1.15, &p);
            // Balcony along the front, stair up the right-hand side.
            let z = d / 2.0 + 1.15;
            s.b.with(plank_mat(WOOD));
            s.b.cube(v3(0.55, y1 - 0.02, d / 2.0 + 0.58), v3(w / 2.0 + 0.55, 0.05, 0.60), 0.012);
            s.b.with(beam_mat(p.frame));
            for x in [-w / 2.0 + 0.15, 0.4, w / 2.0 + 0.95] {
                s.b.timber(v3(x, y1 - 0.13, d / 2.0), v3(x, y1 - 0.13, z + 0.05), 0.14);
                s.b.timber(v3(x, y1 - 0.9, d / 2.0 + 0.03), v3(x, y1 - 0.15, d / 2.0 + 0.85), 0.11);
            }
            s.b.railing(v3(-w / 2.0 + 0.10, y1 + 0.03, z), v3(w / 2.0 + 1.05, y1 + 0.03, z), 0.92);
            s.b.railing(v3(-w / 2.0 + 0.10, y1 + 0.03, z), v3(-w / 2.0 + 0.10, y1 + 0.03, d / 2.0 + 0.08), 0.92);
            let n = 13;
            let (foot, head) = (v3(w / 2.0 + 0.58, 0.05, -d / 2.0 + 0.3), v3(w / 2.0 + 0.58, y1, d / 2.0));
            for i in 0..n {
                let q = foot.lerp(head, (i as f32 + 0.5) / n as f32);
                s.b.with(plank_mat(WOOD));
                s.b.cube(q, v3(0.47, 0.03, 0.17), 0.008);
            }
            s.b.with(beam_mat(p.frame));
            for e in [-0.44f32, 0.44] {
                s.b.beam(foot + v3(e, -0.12, 0.0), head + v3(e, -0.12, 0.0), 0.07, 0.26, Vec3::Y, 0.01);
            }
            s.b.railing(foot + v3(0.44, 0.0, 0.0), head + v3(0.44, 0.02, 0.0), 0.92);
            // Washing on a line.
            s.b.with(paint(0xf0e6d0));
            let (a, b) = (v3(-w / 2.0 + 0.15, y1 + 1.75, z - 0.12), v3(w / 2.0 + 1.0, y1 + 1.70, z - 0.12));
            s.b.with(beam_mat(p.frame));
            s.b.timber(v3(a.x, y1, a.z), a, 0.09);
            s.b.timber(v3(b.x, y1, b.z), b, 0.09);
            s.b.with(paint(0xf0e6d0));
            let line = |t: f32| a.lerp(b, t) - Vec3::Y * 0.9 * t * (1.0 - t);
            s.b.tube(&(0..=8).map(|i| line(i as f32 / 8.0)).collect::<Vec<_>>(), &[0.014; 9], 4, 1.0, Vec3::Y, false);
            for (i, c) in [0xffffffu32, 0x6fa8dc, 0xffffff, 0xe8705a, 0xf6d36b].into_iter().enumerate() {
                let q = line(0.14 + 0.17 * i as f32);
                let (hw, l) = (0.24 + 0.05 * (i % 2) as f32, 0.62 + 0.14 * (i % 3) as f32);
                s.b.with(cloth(c));
                let v0 = s.b.mesh.verts.len();
                s.b.prism(&[v2(q.x - hw, q.y - l), v2(q.x + hw, q.y - l + 0.04), v2(q.x + hw * 0.96, q.y), v2(q.x - hw * 0.96, q.y)], q.z - 0.012, q.z + 0.012);
                if i % 2 == 1 {
                    // A shirt: two sleeves.
                    for e in [-1.0f32, 1.0] {
                        let x = q.x + e * hw;
                        let mut o = vec![v2(x, q.y), v2(x - e * 0.02, q.y - 0.20), v2(x + e * 0.20, q.y - 0.34), v2(x + e * 0.28, q.y - 0.20)];
                        if e > 0.0 {
                            o.reverse();
                            o.rotate_right(1);
                        }
                        s.b.prism(&o, q.z - 0.012, q.z + 0.012);
                    }
                }
                for v in &mut s.b.mesh.verts[v0..] {
                    v.normal[3] = snorm16(saturate((q.y - v.pos[1]) / l) * 0.22);
                }
            }
            s.home.smoke = s.b.stack(-w / 2.0 - 0.46, -hearth, y2 + d * 0.64 + 0.5);
            s.home.walls.push((v2(-w / 2.0 - 0.5, -hearth), v2(0.45, 0.75)));
            s.home.walls.push((v2(w / 2.0 + 0.58, 0.0), v2(0.5, d / 2.0)));
            s.lamp(v3(0.95, y0 + 1.70, d / 2.0 + 0.05));
            s.home.door = v2(0.0, d / 2.0);
        }
    }
    s.finish("house", far)
}

/// Where the banners of the guild hang: to the side, up, and in front of the tower's middle.
pub const BANNER: Vec3 = Vec3::new(4.05, 8.55, 2.15);

/// The Adventurers' Guild: a long hall behind a tall clock-less tower with the flame of the
/// house in a round window over the door.
pub fn guild_hall() -> Home {
    let mut s = Site::new();
    let mut r = Rng::new(5);
    let p = Paint { wall: 0xfff1d6, frame: TIMBER, sash: 0xf6e6c4, trim: 0x9c4a2c, roof: 0x4a76a6 };
    let wash = limewash(p.wall);
    let (w, d) = (18.0, 11.0);
    let (y0, y1, y2) = (0.40, 4.35, 7.5);
    let jut = 0.35;
    s.footing(w, d);
    s.storey(w, d, y0, y1, stone_mat(0xd2c9ba));
    s.storey(w + jut * 2.0, d + jut * 2.0, y1, y2, wash);
    s.joists(w, d, y1, jut);
    for e in [-1.0f32, 1.0] {
        let fw = w / 2.0 - 2.9;
        s.b.at(v3(e * (2.9 + fw / 2.0), 0.0, 0.0), Quat::IDENTITY);
        s.b.front(fw, y0, y1, d / 2.0, "aaa", &p, true, &mut r);
        let list = s.b.front(fw + jut, y1, y2, d / 2.0 + jut, if e < 0.0 { "fxfx" } else { "xfxf" }, &p, false, &mut r);
        s.boxes(list, 20 + (e > 0.0) as u64 * 7);
        s.b.pop();
    }
    s.hearth = 2.2;
    s.fronts(w, d, y0, y1, ["", "as!a", "asasa", "asa"], &p, true, &mut r);
    s.fronts(w + jut * 2.0, d + jut * 2.0, y1, y2, ["", "xfx!fx", "xwxwxwxwx", "xfxfx"], &p, false, &mut r);
    let main = Roof { w: w + jut * 2.0, d: d + jut * 2.0, y: y2, rise: 6.6, over: 0.8, curve: 0.36, kick: 0.75, hip: 0.0, color: p.roof, wall: Some(wash) };
    s.b.swept(&main);
    for e in [-1.0f32, 1.0] {
        s.b.at(Vec3::ZERO, turn(e * PI * 0.5));
        s.b.gable(&main, w / 2.0 + jut, &p, 1.3);
        s.b.pop();
        for x in [4.6f32, 7.4] {
            s.b.dormer(&main, e * x, 0.62, 1.5, 1.4, &p);
        }
    }
    // ---- The tower.
    let (tw, tz) = (2.6, 4.9);
    s.b.at(v3(0.0, 0.0, tz), Quat::IDENTITY);
    s.b.with(stone_mat(0xd9d1c3));
    s.b.cube(v3(0.0, 3.9, 0.0), v3(tw, 5.0, tw), 0.05);
    s.b.with(wash);
    s.b.cube(v3(0.0, 11.2, 0.0), v3(tw + 0.10, 2.35, tw + 0.10), 0.0);
    s.b.with(stone_mat(LIGHT_STONE));
    for (y, k) in [(0.55f32, 0.22f32), (4.7, 0.12), (8.85, 0.24)] {
        s.b.cube(v3(0.0, y, 0.0), v3(tw + k, 0.17, tw + k), 0.04);
    }
    // Battered corner piers.
    for (x, z) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        for (y, h, k) in [(1.5f32, 2.3f32, 0.55f32), (4.6, 1.2, 0.44), (6.9, 1.6, 0.34)] {
            s.b.with(stone_mat(LIGHT_STONE).tint(0.94));
            s.b.cube(v3(x * (tw - 0.05), y, z * (tw - 0.05)), v3(k, h, k), 0.05);
        }
    }
    for k in 0..4 {
        s.b.at(Vec3::ZERO, turn(k as f32 * PI * 0.5));
        let list = s.b.front(tw * 2.0 + 0.2, 8.95, 13.5, tw + 0.10, if k % 2 == 0 { "xfx" } else { "/w\\" }, &p, false, &mut r);
        s.boxes(list, 40 + k);
        // Belfry: two arches a side under a heavy plate.
        s.b.with(beam_mat(p.frame));
        s.b.beam(v3(-tw - 0.2, 13.62, tw), v3(tw + 0.2, 13.62, tw), 0.42, 0.34, Vec3::Y, 0.02);
        s.b.beam(v3(-tw - 0.2, 16.4, tw), v3(tw + 0.2, 16.4, tw), 0.36, 0.34, Vec3::Y, 0.02);
        for x in [-tw + 0.05, 0.0] {
            s.b.timber(v3(x, 13.7, tw - 0.05), v3(x, 16.4, tw - 0.05), if x < -0.1 { 0.40 } else { 0.24 });
        }
        for x in [-tw / 2.0, tw / 2.0] {
            let arc: Vec<Vec3> = (0..=8).map(|i| i as f32 / 8.0 * PI).map(|a| v3(x + a.cos() * 1.02, 15.25 + a.sin() * 0.90, tw - 0.05)).collect();
            for q in arc.windows(2) {
                s.b.beam(q[0], q[1], 0.18, 0.20, Vec3::Z, 0.01);
            }
        }
        s.b.railing(v3(-tw + 0.2, 13.75, tw - 0.02), v3(tw - 0.2, 13.75, tw - 0.02), 0.72);
        s.b.pop();
    }
    s.b.with(plank_mat(TIMBER));
    s.b.cube(v3(0.0, 13.6, 0.0), v3(tw, 0.08, tw), 0.0);
    s.b.cube(v3(0.0, 16.5, 0.0), v3(tw, 0.06, tw), 0.0);
    s.b.with(beam_mat(p.frame));
    s.b.timber(v3(-tw, 16.2, 0.0), v3(tw, 16.2, 0.0), 0.24);
    s.b.with(brass());
    s.b.at(v3(0.0, 14.65, 0.0), Quat::IDENTITY);
    s.b.lathe(&[(0.72, 0.0), (0.66, 0.10), (0.46, 0.50), (0.38, 0.98), (0.20, 1.18), (0.06, 1.24), (0.06, 1.55), (0.0, 1.55)], 18, false);
    s.b.lathe(&[(0.0, 1.05), (0.42, 0.50), (0.68, 0.02), (0.72, 0.0)], 18, false);
    s.b.blob(1, |q| v3(0.0, -0.02, 0.0) + q * 0.13);
    s.b.pop();
    // Spire: a flared pyramid.
    s.b.at(Vec3::Y * 16.45, turn(PI * 0.25));
    let k = 2.0f32.sqrt();
    s.b.with(tiles(p.roof));
    s.b.lathe(&[((tw + 0.85) * k, 0.0), ((tw + 0.25) * k, 0.55), ((tw * 0.66) * k, 2.1), ((tw * 0.36) * k, 4.2), ((tw * 0.13) * k, 6.3), (0.03, 7.6)], 4, true);
    s.b.with(plank_mat(TIMBER));
    s.b.ao = 0.6;
    s.b.lathe(&[(0.0, -0.08), ((tw + 0.85) * k, -0.08)], 4, true);
    s.b.ao = 1.0;
    s.b.with(beam_mat(WOOD));
    s.b.lathe(&[((tw + 0.84) * k, -0.18), ((tw + 0.92) * k, -0.18), ((tw + 0.92) * k, 0.06), ((tw + 0.80) * k, 0.06)], 4, true);
    s.b.pop();
    s.b.vane(v3(0.0, 23.9, 0.0), 1.9);
    // Rose window with the flame.
    s.b.at(v3(0.0, 6.75, tw + 0.02), Quat::IDENTITY);
    let circle = |a: f32, r: f32| v2(a.cos() * r, a.sin() * r);
    s.b.with(stone_mat(LIGHT_STONE));
    for i in 0..20 {
        let (a, b) = (i as f32 / 20.0 * TAU, (i + 1) as f32 / 20.0 * TAU);
        s.b.beam(circle(a - 0.01, 1.42).extend(0.05), circle(b + 0.01, 1.42).extend(0.05), 0.30, 0.34, Vec3::Z, 0.03);
    }
    for i in 0..10 {
        let (a, b) = (i as f32 / 10.0 * TAU, (i + 1) as f32 / 10.0 * TAU);
        s.b.with(Mat { emissive: 3.4, ..Mat::hex(if i % 2 == 0 { 0x4f9be0 } else { 0x7cc4f0 }, layer::NONE, 0.3) });
        let m = (a + b) * 0.5;
        s.b.prism(&[circle(a, 0.66), circle(a, 1.30), circle(m, 1.34), circle(b, 1.30), circle(b, 0.66)], 0.0, 0.05);
        s.b.with(paint(0x3b2a22));
        s.b.beam(circle(a, 0.62).extend(0.06), circle(a, 1.32).extend(0.06), 0.06, 0.08, Vec3::Z, 0.0);
        s.b.beam(circle(a, 0.65).extend(0.06), circle(b, 0.65).extend(0.06), 0.06, 0.08, Vec3::Z, 0.0);
    }
    s.b.with(Mat { emissive: 2.2, ..Mat::hex(0xfff0c8, layer::NONE, 0.3) });
    s.b.prism(&(0..16).map(|i| circle(i as f32 / 16.0 * TAU, 0.63)).collect::<Vec<_>>(), 0.0, 0.05);
    s.b.with(Mat { emissive: 3.0, ..Mat::hex(0xff8a3a, layer::NONE, 0.3) });
    for (k, c) in [(1.0f32, 0xf0642eu32), (0.58, 0xffc24a)] {
        s.b.with(Mat { emissive: 3.0, ..Mat::hex(c, layer::NONE, 0.3) });
        let y = -0.12 * (1.0 - k);
        let q = |x: f32, v: f32| v2(x * k, v * k + y);
        let z = 0.05 + 0.02 * (2.0 - k * 2.0);
        s.b.prism(&[q(0.0, -0.44), q(0.24, -0.32), q(0.29, -0.08), q(0.16, 0.18), q(0.03, 0.50), q(-0.14, 0.20), q(-0.29, -0.06), q(-0.24, -0.32)], z, z + 0.03);
    }
    s.b.pop();
    // Double door in a stepped pointed arch.
    s.b.at(v3(0.0, y0, tw), Quat::IDENTITY);
    s.b.with(paint(0x2a1d18));
    s.b.prism(&pointed_head(2.4, 3.2, 6), -0.2, 0.012);
    s.b.with(plank_mat(p.trim).tint(1.1));
    for e in [-1.0f32, 1.0] {
        let half: Vec<Vec2> = pointed_head(2.3, 3.1, 6).into_iter().filter(|q| q.x * e >= -0.01).map(|q| v2(q.x * 0.985 + e * 0.012, q.y)).collect();
        let mut o = vec![v2(e * 0.012, 0.0)];
        if e > 0.0 {
            o.extend(half);
        } else {
            let k = half.iter().position(|q| q.y < 0.001).unwrap_or(0);
            let mut h = half.clone();
            h.remove(k);
            o.extend(h);
            o.push(v2(-1.13, 0.0));
        }
        s.b.prism(&o, 0.0, 0.10);
    }
    s.b.with(iron());
    for e in [-1.0f32, 1.0] {
        for y in [0.50f32, 1.86] {
            s.b.cube(v3(e * 0.62, y, 0.115), v3(0.40, 0.05, 0.015), 0.005);
            s.b.cube(v3(e * 0.28, y, 0.115), v3(0.06, 0.11, 0.015), 0.005);
        }
        let ring: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0 * TAU).map(|a| v3(e * 0.20 + a.cos() * 0.09, 1.18 + a.sin() * 0.09, 0.15)).collect();
        s.b.with(brass());
        s.b.tube(&ring, &[0.018; 11], 5, 1.0, Vec3::Z, false);
        s.b.with(iron());
    }
    for (k, (g, z)) in [(0.24f32, 0.10f32), (0.74, 0.24)].into_iter().enumerate() {
        s.b.with(stone_mat(if k == 0 { ASHLAR } else { LIGHT_STONE }));
        s.b.surround(&pointed_head(2.4 + g, 3.2 + g * 0.8, 6), z, 0.27, 0.36);
    }
    s.b.with(stone_mat(ASHLAR));
    for k in 0..3 {
        s.b.cube(v3(0.0, -0.45 - 0.14 * k as f32, 0.55 + 0.38 * k as f32), v3(1.95 + 0.3 * k as f32, 0.45, 0.55), 0.03);
    }
    s.b.pop();
    // The name of the house.
    s.b.at(v3(0.0, 4.73, tw + 0.17), Quat::IDENTITY);
    s.b.with(plank_mat(TIMBER));
    s.b.cube(v3(0.0, 0.0, 0.0), v3(1.75, 0.38, 0.05), 0.02);
    s.b.with(paint(0xffd76a));
    s.b.letters("GUILD", 0.52, 0.06);
    s.b.pop();
    s.b.pop();
    for e in [-1.0f32, 1.0] {
        // A pole each for the colours of the house, clear of windows and eaves.
        s.b.with(beam_mat(TIMBER));
        s.b.timber(v3(e * 2.9, BANNER.y, tz + BANNER.z), v3(e * (BANNER.x + 0.85), BANNER.y, tz + BANNER.z), 0.11);
        s.b.timber(v3(e * 3.0, BANNER.y - 0.75, tz + BANNER.z), v3(e * (BANNER.x - 0.25), BANNER.y - 0.05, tz + BANNER.z), 0.08);
        s.b.with(brass());
        s.b.blob(1, |q| v3(e * (BANNER.x + 0.90), BANNER.y, tz + BANNER.z) + q * 0.10);
        s.lamp(v3(e * 2.45, 3.1, tz + tw + 0.45));
        s.plant(leaf::BUSH, 0x2f6a34, &[(e * 4.2, 0.45, d / 2.0 + 0.85, 0.62), (e * 5.3, 0.40, d / 2.0 + 0.80, 0.56), (e * 6.4, 0.44, d / 2.0 + 0.85, 0.60), (e * 7.5, 0.40, d / 2.0 + 0.80, 0.56)], 60);
    }
    s.home.smoke = s.b.stack(w / 2.0 + 0.5, -2.2, y2 + 7.2);
    s.home.walls.push((Vec2::ZERO, v2(w / 2.0 + 0.3, d / 2.0 + 0.3)));
    s.home.walls.push((v2(0.0, tz), v2(tw + 0.55, tw + 0.55)));
    s.home.walls.push((v2(w / 2.0 + 0.5, -2.2), v2(0.45, 0.75)));
    for e in [-1.0f32, 1.0] {
        s.home.walls.push((v2(e * 5.8, d / 2.0 + 0.8), v2(2.2, 0.5)));
    }
    s.finish("guild hall", 1500.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Paint = Paint { wall: 0xfff1d6, frame: TIMBER, sash: 0xf6e6c4, trim: 0x4e7fb5, roof: 0xd9583f };

    #[test]
    fn houses_are_modest_and_upright() {
        for kind in [Kind::Wing, Kind::Tower, Kind::Hat, Kind::Shop(Sign::Loaf), Kind::Stair, Kind::Inn] {
            let h = home(kind, 7.6, 6.4, P, 3);
            let part = &h.model.lods[0].0;
            let (lo, hi) = part.bounds();
            assert!(hi.y > 6.0 && hi.y < 16.0 && lo.y < -0.5, "{kind:?}: {lo} to {hi}");
            assert!(part.solid.verts.iter().chain(&part.leafy.verts).all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{kind:?}");
            let n = part.solid.tris() + part.leafy.tris();
            println!("{kind:?}: {n} triangles, {lo} to {hi}");
            assert!(n < 30_000, "{kind:?}: {n} triangles");
        }
        let g = guild_hall();
        let n = g.model.lods[0].0.solid.tris() + g.model.lods[0].0.leafy.tris();
        println!("guild hall: {n} triangles");
        assert!(n < 60_000, "{n}");
    }

    #[test]
    fn roofs_reach_the_walls_they_cover() {
        let f = Roof { w: 7.0, d: 6.0, y: 5.0, rise: 3.5, over: 0.6, curve: 0.35, kick: 0.3, hip: 0.3, color: 0, wall: None };
        assert!((f.at(0.0, 3.0) - 5.0).abs() < 0.01);
        assert!((f.at(0.0, 0.0) - 8.5).abs() < 0.01);
        assert!(f.at(0.0, 3.6) < 5.0 && f.at(3.6, 0.0) > 8.7);
        assert!((f.at(3.5, f.reach(6.5)) - 6.5).abs() < 0.01);
    }
}
