//! What stands about in and around the village: fountain, stalls, lamps, gate, mill and forge.
//! Fronts face +Z.

use crate::foliage::leaf;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::Model;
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

impl Builder {
    /// A hanging garment of stone or cloth: like a lathe, but gathered into `folds` that deepen
    /// from the first to the last ring. `from` and `to` are the angles it covers, 0 being +Z.
    pub fn drape(&mut self, profile: &[(f32, f32)], folds: f32, depth: f32, from: f32, to: f32, squash: f32) {
        let n = (((to - from) / TAU) * folds * 6.0).round().clamp(12.0, 96.0) as usize;
        let m = profile.len();
        let at = |i: usize, j: usize| {
            let a = lerp(from, to, i as f32 / n as f32);
            let t = 1.0 - j as f32 / (m - 1) as f32;
            let (r, y) = profile[j];
            let wave = (a * folds + (a * 2.0).sin() * 0.8).cos();
            let r = r * (1.0 + depth * t * wave * (1.0 + 0.3 * wave));
            v3(a.sin() * r, y, a.cos() * r * squash)
        };
        let mut last: Vec<u32> = vec![];
        for i in 0..=n {
            let cur: Vec<u32> = (0..m)
                .map(|j| {
                    let du = at((i + 1).min(n), j) - at(i.saturating_sub(1), j);
                    let dv = at(i, (j + 1).min(m - 1)) - at(i, j.saturating_sub(1));
                    let a = lerp(from, to, i as f32 / n as f32);
                    let wave = (a * folds + (a * 2.0).sin() * 0.8).cos();
                    let t = 1.0 - j as f32 / (m - 1) as f32;
                    self.ao = 1.0 - 0.45 * t * smoothstep(0.2, -1.0, wave);
                    self.vert(at(i, j), du.cross(dv).normalize_or(Vec3::Y), v2(a, profile[j].1))
                })
                .collect();
            if i > 0 {
                for j in 0..m - 1 {
                    self.quad_idx(last[j], cur[j], cur[j + 1], last[j + 1]);
                }
            }
            last = cur;
        }
        self.ao = 1.0;
    }

    /// A long crystal standing on the origin: six sides and an off-centre tip.
    pub fn crystal(&mut self, r: f32, h: f32, seed: u64, mat: &dyn Fn(usize, bool) -> Mat) {
        let mut g = Rng::new(seed);
        let a0 = g.f() * TAU;
        let mut cuts = vec![(Vec3::NEG_Y, 0.0)];
        for i in 0..6 {
            let a = a0 + (i as f32 + g.s() * 0.18) / 6.0 * TAU;
            cuts.push((v3(a.cos(), -0.05, a.sin()).normalize(), r * g.range(0.82, 1.0)));
        }
        for i in 0..5 {
            let a = a0 + 0.4 + (i as f32 + g.s() * 0.2) / 5.0 * TAU;
            let n = v3(a.cos(), g.range(0.42, 0.62), a.sin()).normalize();
            cuts.push((n, n.dot(v3(g.s() * r * 0.25, h, g.s() * r * 0.25))));
        }
        self.hewn_worn(&cuts, r * 0.05, &|i, _, edge| mat(i, edge));
    }

    /// Woven basket with its rim at `h`.
    fn basket(&mut self, r: f32, h: f32) {
        self.with(cloth(0xc99552));
        for k in 0..4 {
            let (a, b) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
            let f = |t: f32| r * (0.78 + 0.22 * t);
            self.lathe(&[(f(a), a * h), (f(b) + 0.012, (a + b) * 0.5 * h), (f(b), b * h)], 12, false);
        }
        self.with(paint(0x9a6530));
        self.lathe(&[(r - 0.025, h - 0.02), (r + 0.025, h - 0.02), (r + 0.025, h + 0.02), (r - 0.025, h + 0.02)], 12, true);
        self.with(paint(0x5a3a20));
        self.disc(h - 0.05, r - 0.02, 12, true);
    }

    fn apple(&mut self, p: Vec3, r: f32, c: u32, stalk: bool) {
        self.with(Mat::hex(c, layer::NONE, 0.4));
        self.blob(1, |d| p + d * v3(r, r * 0.90, r) - Vec3::Y * r * 0.25 * (1.0 - (d.x * d.x + d.z * d.z).sqrt()) * d.y.max(0.0));
        if stalk {
            self.with(paint(0x6a4a2c));
            self.beam(p + Vec3::Y * r * 0.6, p + v3(r * 0.25, r * 1.12, 0.0), r * 0.10, r * 0.10, Vec3::Z, 0.0);
            self.with(Mat::hex(0x6cb544, layer::NONE, 0.7));
            self.tuft(p + v3(r * 0.10, r * 0.85, 0.0), v3(1.0, 0.35, 0.3), Vec3::Y, r * 0.85, r * 0.26, 0.1);
        }
    }

    pub fn sack(&mut self, p: Vec3, r: f32, c: u32) {
        self.with(cloth(c));
        self.at(p, Quat::IDENTITY);
        self.drape(&[(r * 0.55, r * 1.55), (r * 0.28, r * 1.30), (r * 0.80, r * 0.95), (r * 1.02, r * 0.45), (r * 0.92, 0.0)].map(|q| q).iter().rev().copied().collect::<Vec<_>>(), 7.0, 0.05, 0.0, TAU, 0.9);
        self.with(paint(0x6b4426));
        self.lathe(&[(r * 0.27, r * 1.24), (r * 0.36, r * 1.27), (r * 0.36, r * 1.33), (r * 0.27, r * 1.36)], 10, true);
        self.pop();
    }

    /// Potion bottle standing on the origin.
    fn flask(&mut self, p: Vec3, s: f32, c: u32) {
        self.at(p, Quat::IDENTITY);
        self.with(Mat { emissive: 0.7, ..Mat::hex(c, layer::NONE, 0.15) });
        self.lathe(&[(0.0, 0.0), (0.055 * s, 0.0), (0.085 * s, 0.05 * s), (0.080 * s, 0.10 * s), (0.03 * s, 0.155 * s)], 10, false);
        self.with(Mat::hex(0xe8f6ff, layer::NONE, 0.15));
        self.lathe(&[(0.03 * s, 0.155 * s), (0.027 * s, 0.20 * s), (0.038 * s, 0.205 * s), (0.036 * s, 0.22 * s)], 10, false);
        self.with(paint(0xb98a52));
        self.lathe(&[(0.024 * s, 0.21 * s), (0.028 * s, 0.25 * s), (0.0, 0.255 * s)], 8, true);
        self.pop();
    }

    /// Paper lantern hanging from the origin, `s` metres across.
    pub fn paper_lantern(&mut self, s: f32, c: u32, glow: f32) {
        self.push(Mat4::from_scale(Vec3::splat(s)));
        let lamp = |k: f32| Mat { emissive: glow, ..Mat::hex(c, layer::LAMP, 0.6) }.tint(k);
        let black = paint(0x2c2320);
        self.with(black);
        self.lathe(&[(0.0, 0.0), (0.20, 0.0), (0.22, -0.09), (0.0, -0.09)].map(|q| (q.0, q.1)).iter().rev().copied().collect::<Vec<_>>(), 12, true);
        // Paper over hoops: every band bulges, the light sits in the middle.
        let n = 7;
        let r = |t: f32| 0.20 + 0.30 * (t * PI).sin().max(0.0).powf(0.62);
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let m = (a + b) * 0.5;
            let y = |t: f32| -1.02 + 0.94 * t;
            self.with(lamp(lerp(0.62, 1.12, (m * PI).sin())));
            self.lathe(&[(r(a), y(a)), (r(m) + 0.018, y(m)), (r(b), y(b))], 16, false);
        }
        self.with(black);
        self.lathe(&[(0.0, -1.10), (0.20, -1.10), (0.21, -1.01), (0.0, -1.01)], 12, true);
        self.with(paint(0xd8452f));
        self.lathe(&[(0.0, -1.12), (0.035, -1.14), (0.02, -1.22), (0.05, -1.26), (0.065, -1.52), (0.0, -1.52)].iter().rev().copied().collect::<Vec<_>>(), 8, false);
        self.pop();
    }

    /// A sword standing on its point at the origin, `len` long.
    pub fn plain_sword(&mut self, len: f32, w: f32, grip: u32, guard: u32) {
        let steel = |k: f32| Mat { metal: 0.25, ..Mat::hex(0xd9e2ee, layer::NONE, 0.35) }.tint(k);
        let hilt = len * 0.20;
        let l = len - hilt;
        let edge = [(0.0f32, 0.0f32), (w * 0.5, w * 1.1), (w * 0.5, l), (-w * 0.5, l), (-w * 0.5, w * 1.1)];
        for s in [-1.0f32, 1.0] {
            // Two bevels a side, one light and one dark.
            for (e, k) in [(1.0f32, 1.0f32), (-1.0, 0.72)] {
                self.with(steel(k));
                let p = |x: f32, y: f32, z: f32| v3(x * e, y, z * s);
                let q = [p(0.0, 0.0, 0.0), p(edge[1].0, edge[1].1, 0.0), p(edge[2].0, edge[2].1, 0.0), p(0.0, l, 0.016), p(0.0, w * 1.1, 0.016)];
                let mut o = q.to_vec();
                if e * s < 0.0 {
                    o.reverse();
                }
                let n = v3(e * 0.32, 0.0, s).normalize();
                self.facet(&o, n);
            }
        }
        self.with(Mat { metal: 0.4, ..Mat::hex(guard, layer::NONE, 0.4) });
        self.beam(v3(-w * 1.9, l + 0.015, 0.0), v3(0.0, l + 0.035, 0.0), 0.05, 0.045, Vec3::Y, 0.008);
        self.beam(v3(0.0, l + 0.035, 0.0), v3(w * 1.9, l + 0.015, 0.0), 0.05, 0.045, Vec3::Y, 0.008);
        self.blob(1, |d| v3(0.0, len, 0.0) + d * 0.036);
        self.with(Mat::hex(grip, layer::LEATHER, 0.8).tint(1.3));
        self.cylinder(v3(0.0, l + 0.04, 0.0), v3(0.0, len - 0.02, 0.0), 0.020, 0.017, 8, false);
    }
}

/// Fountain with two bowls and a hooded maiden who holds up the lantern of the village.
/// The lantern hangs at (0.46, 4.55, 0.30).
pub fn fountain() -> Mesh {
    let mut b = Builder::new();
    let water = Mat::hex(0x4cc4dc, layer::NONE, 0.15);
    let foam = Mat { emissive: 0.25, ..Mat::hex(0xecfbff, layer::NONE, 0.5) };
    // Basin: sixteen sides, a deep rim and piers.
    b.with(stone_mat(ASHLAR));
    b.lathe(&[(2.95, -0.5), (2.95, 0.10), (2.72, 0.16), (2.62, 0.24), (2.62, 0.60)], 16, true);
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(2.62, 0.58), (2.84, 0.64), (2.86, 0.80), (2.78, 0.86), (2.40, 0.86), (2.34, 0.80), (2.34, 0.40)], 16, true);
    for i in 0..8 {
        b.at(Vec3::ZERO, turn(i as f32 / 8.0 * TAU + PI / 16.0));
        b.cube(v3(0.0, 0.36, 2.60), v3(0.20, 0.30, 0.12), 0.03);
        b.with(brass());
        b.at(v3(0.0, 0.42, 2.73), Quat::from_rotation_x(PI * 0.5));
        b.lathe(&[(0.10, 0.0), (0.09, 0.03), (0.0, 0.05)], 10, false);
        b.pop();
        b.with(stone_mat(LIGHT_STONE));
        b.pop();
    }
    b.with(water);
    b.disc(0.64, 2.36, 32, true);
    // Foot, second bowl.
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(0.86, 0.3), (0.80, 0.78), (0.52, 0.92), (0.40, 1.10), (0.44, 1.28), (0.72, 1.42), (1.18, 1.56), (1.32, 1.72), (1.32, 1.84), (1.24, 1.88), (1.12, 1.80), (1.08, 1.70)], 16, false);
    b.with(water);
    b.disc(1.78, 1.14, 24, true);
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(0.62, 1.60), (0.62, 1.98), (0.54, 2.04), (0.54, 2.16), (0.0, 2.16)], 8, true);
    // Eight jets with a ring where they fall.
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        b.with(stone_mat(ASHLAR));
        b.beam(d * 1.14 + Vec3::Y * 1.86, d * 1.44 + Vec3::Y * 1.88, 0.16, 0.10, Vec3::Y, 0.02);
        let arc: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0).map(|t| d * (1.42 + 0.52 * t) + Vec3::Y * (1.90 + 0.18 * t - 1.44 * t * t)).collect();
        b.with(Mat { emissive: 0.15, ..Mat::hex(0xa8ebf8, layer::NONE, 0.2) });
        b.tube(&arc, &[0.050, 0.052, 0.054, 0.056, 0.058, 0.062, 0.068, 0.078, 0.10], 7, 0.7, Vec3::Y, true);
        b.with(foam);
        let c = d * 1.94;
        for (r, w) in [(0.10f32, 0.10f32), (0.30, 0.035), (0.46, 0.022)] {
            b.at(v3(c.x, 0.646, c.z), Quat::IDENTITY);
            b.lathe(&[(r - w, 0.004), (r, 0.004)].iter().rev().copied().collect::<Vec<_>>(), 16, true);
            b.pop();
        }
        for k in 0..5 {
            let q = c + v3((k as f32 * 1.26).cos(), 0.0, (k as f32 * 1.26).sin()) * 0.09;
            b.blob(1, |n| v3(q.x, 0.66, q.z) + n * v3(0.055, 0.045, 0.055));
        }
    }
    // The maiden.
    let y = 2.16;
    let marble = |k: f32| Mat::hex(0xf3eddf, layer::NONE, 0.8).tint(k);
    b.at(v3(0.0, y, 0.0), Quat::IDENTITY);
    b.with(marble(0.96));
    b.drape(&[(0.47, 0.0), (0.42, 0.18), (0.31, 0.55), (0.215, 0.92), (0.165, 1.08), (0.195, 1.22), (0.205, 1.34), (0.13, 1.44), (0.062, 1.49)], 11.0, 0.13, 0.0, TAU, 0.86);
    b.with(marble(0.88));
    b.lathe(&[(0.172, 1.05), (0.190, 1.08), (0.186, 1.12), (0.168, 1.13)], 16, true);
    b.with(marble(1.0));
    b.lathe(&[(0.060, 1.45), (0.052, 1.54)], 10, false);
    // Face: a small egg with a chin, brow and nose, in the shade of the hood.
    let head = v3(0.0, 1.66, 0.02);
    b.blob(3, |d| {
        let chin = smoothstep(0.1, -0.9, d.y);
        head + d * v3(0.112 * (1.0 - 0.44 * chin), 0.138, 0.116 * (1.0 - 0.16 * chin)) + v3(0.0, 0.0, 0.020 * (-(d.x * 7.0).powi(2) - ((d.y + 0.12) * 6.0).powi(2)).exp() + 0.012 * chin)
    });
    b.with(paint(0x6f6a86));
    for s in [-1.0f32, 1.0] {
        // Closed eyes: a drawn line with lashes at its end, and a fine brow.
        let arc: Vec<Vec3> = (0..=6).map(|i| i as f32 / 6.0).map(|t| head + v3(s * lerp(0.020, 0.074, t), -0.022 - 0.018 * (t * PI).sin(), 0.122 - 0.030 * t * t)).collect();
        b.tube(&arc, &[0.003, 0.006, 0.007, 0.007, 0.007, 0.006, 0.003], 5, 1.0, Vec3::Y, false);
        let brow: Vec<Vec3> = (0..=4).map(|i| i as f32 / 4.0).map(|t| head + v3(s * lerp(0.024, 0.070, t), 0.030 + 0.010 * (t * PI).sin(), 0.119 - 0.026 * t * t)).collect();
        b.tube(&brow, &[0.002, 0.004, 0.004, 0.003, 0.001], 4, 1.0, Vec3::Y, false);
    }
    b.tube(&[head + v3(-0.020, -0.079, 0.112), head + v3(0.0, -0.085, 0.118), head + v3(0.020, -0.079, 0.112)], &[0.002, 0.005, 0.002], 5, 1.0, Vec3::Y, false);
    // Hair falling out of the hood.
    b.with(marble(0.93));
    for s in [-1.0f32, 1.0] {
        for (k, l) in [(0.0f32, 0.58f32), (1.0, 0.46), (2.0, 0.34)] {
            let p = head + v3(s * (0.100 + 0.008 * k), 0.062, 0.062 - 0.026 * k);
            b.tuft(p, v3(s * 0.05, -1.0, 0.09).normalize(), v3(s * 0.8, 0.0, 0.6).normalize(), l, 0.030, 0.06);
        }
        for (x, l) in [(0.012f32, 0.085f32), (0.040, 0.105), (0.070, 0.125)] {
            b.tuft(head + v3(s * x, 0.124 - x * 0.35, 0.078 - x * 0.25), v3(s * (0.25 + x * 5.0), -0.85, 0.30).normalize(), v3(s * x * 5.0, 0.25, 1.0).normalize(), l, 0.021, 0.06);
        }
    }
    // Hood: a shell open to the front, drawn out to a point behind.
    b.with(marble(0.90));
    let shell = |k: f32| {
        move |d: Vec3| {
            let back = smoothstep(0.1, -1.0, d.z);
            let open = smoothstep(0.18, 0.62, d.z) * smoothstep(-1.0, -0.2, d.y);
            let r = v3(0.180, 0.212, 0.184) * k;
            head + v3(0.0, 0.010, -0.012) + d * r + v3(0.0, 0.05 * back * d.y.max(0.0), -0.10 * back * (0.4 + d.y.max(0.0))) + v3(d.x * 0.05, 0.0, -0.13) * open
        }
    };
    b.blob(3, shell(1.0));
    // Cloak from the shoulders, open in front, and a collar that joins hood and cloak.
    b.drape(&[(0.66, 0.0), (0.60, 0.22), (0.47, 0.70), (0.345, 1.12), (0.285, 1.32), (0.20, 1.46), (0.125, 1.55)], 13.0, 0.15, 0.62, TAU - 0.62, 0.92);
    b.with(marble(0.70));
    b.push(Mat4::from_scale(v3(0.955, 1.0, 0.955)));
    b.drape(&[(0.125, 1.55), (0.20, 1.46), (0.285, 1.32), (0.345, 1.12), (0.47, 0.70), (0.60, 0.22), (0.66, 0.0)], 1.0, 0.0, 0.62, TAU - 0.62, 0.92);
    b.pop();
    b.with(brass());
    b.blob(1, |d| v3(0.0, 1.43, 0.165) + d * v3(0.035, 0.045, 0.02));
    // Right arm raised with the lantern, left hand on the heart.
    b.with(marble(1.0));
    let sleeve = |b: &mut Builder, pts: &[Vec3], r: &[f32]| b.tube(pts, r, 10, 1.0, Vec3::X, true);
    sleeve(&mut b, &[v3(0.17, 1.34, 0.03), v3(0.30, 1.46, 0.12), v3(0.36, 1.70, 0.20)], &[0.080, 0.078, 0.105]);
    sleeve(&mut b, &[v3(-0.17, 1.33, 0.03), v3(-0.27, 1.13, 0.13), v3(-0.13, 1.16, 0.22)], &[0.080, 0.080, 0.090]);
    sleeve(&mut b, &[v3(0.355, 1.68, 0.195), v3(0.385, 1.86, 0.235), v3(0.40, 1.99, 0.255)], &[0.040, 0.034, 0.029]);
    sleeve(&mut b, &[v3(-0.14, 1.165, 0.215), v3(-0.04, 1.215, 0.225)], &[0.034, 0.027]);
    for (c, d) in [(v3(0.405, 2.035, 0.262), v3(0.25, 0.9, 0.2)), (v3(0.01, 1.235, 0.222), v3(1.0, 0.35, 0.1))] {
        b.blob(1, |n| c + n * v3(0.036, 0.042, 0.030));
        for k in 0..4 {
            let q = c + v3(0.014 * (k as f32 - 1.5), 0.004, 0.014);
            b.tube(&[q, q + d.normalize() * 0.045, q + d.normalize() * 0.062 + v3(0.0, 0.0, 0.022)], &[0.012, 0.010, 0.007], 5, 1.0, Vec3::X, true);
        }
    }
    b.pop();
    // Lantern on a staff hook, with three crystals round it.
    b.with(brass());
    b.tube(&[v3(0.41, 4.05, 0.24), v3(0.40, 4.36, 0.27), v3(0.40, 4.72, 0.29), v3(0.43, 4.84, 0.30), v3(0.47, 4.80, 0.30)], &[0.022, 0.022, 0.020, 0.018, 0.014], 7, 1.0, Vec3::X, true);
    b.at(v3(0.46, 4.86, 0.30), Quat::IDENTITY);
    b.lantern(1.45, 26.0);
    b.pop();
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.5;
        b.at(v3(0.46 + a.cos() * 0.44, 4.36 + 0.10 * (a * 2.0).sin(), 0.30 + a.sin() * 0.44), Quat::from_rotation_z(0.25));
        for s in [1.0f32, -1.0] {
            b.with(Mat { emissive: 2.0, ..Mat::hex(if s > 0.0 { 0xffd88a } else { 0xffa04a }, layer::NONE, 0.2) });
            for k in 0..4 {
                let q = |k: i32| k as f32 * PI * 0.5;
                let (p, r) = (v3(q(k).cos() * 0.055, 0.0, q(k).sin() * 0.055), v3(q(k + 1).cos() * 0.055, 0.0, q(k + 1).sin() * 0.055));
                if s > 0.0 { b.tri3(r, p, Vec3::Y * 0.15) } else { b.tri3(p, r, Vec3::NEG_Y * 0.15) }
            }
        }
        b.pop();
    }
    b.finish()
}

/// Goods on a stall.
#[derive(Clone, Copy, PartialEq)]
pub enum Trade {
    Greens,
    Trinkets,
    Bread,
}

pub fn stall(trade: Trade) -> Model {
    let mut s = Site::new();
    let (a, c) = match trade {
        Trade::Greens => (0xd8452f, 0xfff4dc),
        Trade::Trinkets => (0x3f7fb8, 0xfff4dc),
        Trade::Bread => (0xe8a23a, 0xfff4dc),
    };
    let mut r = Rng::new(a as u64);
    let b = &mut s.b;
    let w = 1.55;
    b.with(beam_mat(WOOD));
    for (x, z, h) in [(-w, 0.75, 2.20), (w, 0.75, 2.20), (-w, -0.80, 2.72), (w, -0.80, 2.72)] {
        b.timber(v3(x, -0.3, z), v3(x, h, z), 0.12);
        b.timber(v3(x, h - 0.55, z), v3(x * 0.72, h - 0.05, z), 0.07);
    }
    for (z, h) in [(0.75, 2.20), (-0.80, 2.72)] {
        b.timber(v3(-w - 0.15, h, z), v3(w + 0.15, h, z), 0.10);
    }
    for x in [-w, w] {
        b.timber(v3(x, 2.71, -1.0), v3(x, 2.02, 1.1), 0.08);
    }
    b.awning(w * 2.0 + 0.7, 2.98, 2.14, -1.02, 2.35, a, c);
    // Counter with a cloth over its edge.
    b.with(plank_mat(WOOD));
    b.cube(v3(0.0, 0.90, 0.30), v3(w + 0.08, 0.045, 0.52), 0.014);
    b.with(plank_mat(0x7c5232));
    b.cube(v3(0.0, 0.43, 0.70), v3(w - 0.04, 0.44, 0.03), 0.0);
    for x in [-w + 0.03, w - 0.03] {
        b.cube(v3(x, 0.43, 0.28), v3(0.03, 0.44, 0.42), 0.0);
    }
    b.with(cloth(a));
    b.cube(v3(0.0, 0.952, 0.30), v3(w + 0.10, 0.008, 0.54), 0.0);
    let n = 9;
    for i in 0..n {
        let (x0, x1) = (lerp(-w - 0.1, w + 0.1, i as f32 / n as f32), lerp(-w - 0.1, w + 0.1, (i + 1) as f32 / n as f32));
        b.with(cloth(if i % 2 == 0 { a } else { c }));
        b.prism(&[v2(x0, 0.95), v2((x0 + x1) * 0.5, 0.66), v2(x1, 0.95)], 0.836, 0.852);
    }
    // Lantern under the front beam, slate with prices.
    b.at(v3(-w * 0.55, 2.15, 0.78), Quat::IDENTITY);
    b.paper_lantern(0.30, if trade == Trade::Bread { 0xffc25a } else { 0xff8f4a }, 5.0);
    b.pop();
    b.at(v3(w + 0.02, 0.60, 0.95), turn(0.35) * Quat::from_rotation_x(-0.12));
    b.with(beam_mat(WOOD));
    b.cube(Vec3::ZERO, v3(0.25, 0.36, 0.025), 0.01);
    b.with(paint(0x2c3a38));
    b.cube(v3(0.0, 0.0, 0.012), v3(0.21, 0.32, 0.02), 0.0);
    b.with(paint(0xf6f2e4));
    for k in 0..4 {
        let y = 0.22 - 0.13 * k as f32;
        b.beam(v3(-0.16, y, 0.034), v3(0.02 + 0.05 * (k % 2) as f32, y, 0.034), 0.018, 0.004, Vec3::Z, 0.0);
        b.beam(v3(0.10, y, 0.034), v3(0.16, y, 0.034), 0.018, 0.004, Vec3::Z, 0.0);
    }
    b.pop();
    let top = 0.96;
    match trade {
        Trade::Greens => {
            for (i, (x, tone)) in [(-1.18f32, 0xd8352fu32), (-0.46, 0xf0a22e), (1.12, 0x9ac83e)].into_iter().enumerate() {
                b.at(v3(x, top, 0.32), Quat::from_rotation_x(0.16));
                b.basket(0.30, 0.17);
                for k in 0..14 {
                    let a = k as f32 * 2.39996;
                    let d = (k as f32 / 14.0).sqrt() * 0.22;
                    b.apple(v3(a.cos() * d, 0.24 - d * 0.32 + 0.03 * r.f(), a.sin() * d), if i == 1 { 0.066 } else { 0.074 }, tone, k % 4 == 1);
                }
                b.pop();
            }
            // Pumpkin.
            for (p, q) in [(v3(0.32, top + 0.12, 0.28), 0.19f32), (v3(0.62, top + 0.09, 0.52), 0.13)] {
                b.with(Mat::hex(0xf0842c, layer::NONE, 0.5));
                b.blob(3, |d| {
                    let k = 1.0 - 0.10 * (d.x.atan2(d.z) * 8.0).cos().max(0.0).powi(2);
                    p + d * v3(q * k, q * 0.74, q * k)
                });
                b.with(paint(0x5a7a34));
                b.tube(&[p + Vec3::Y * q * 0.62, p + v3(0.01, q * 0.95, 0.0), p + v3(0.05, q * 1.12, 0.0)], &[0.03, 0.022, 0.018], 6, 1.0, Vec3::X, true);
            }
            // Cabbages in a box on the ground, carrots hanging.
            b.at(v3(-0.75, 0.0, 1.28), turn(0.12));
            b.with(plank_mat(WOOD));
            b.cube(v3(0.0, 0.17, 0.0), v3(0.46, 0.19, 0.28), 0.0);
            b.pop();
            for (i, x) in [-1.0f32, -0.74, -0.48].into_iter().enumerate() {
                let p = v3(x, 0.42, 1.25 + 0.05 * (i % 2) as f32);
                b.with(Mat::hex(0xa6d45a, layer::NONE, 0.7));
                b.blob(2, |d| p + d * 0.13);
                b.with(Mat::hex(0x5fa03e, layer::NONE, 0.7));
                for k in 0..6 {
                    let a = k as f32 / 6.0 * TAU + i as f32;
                    let o = v3(a.sin(), 0.15, a.cos()).normalize();
                    b.tuft(p + o * 0.10 - Vec3::Y * 0.10, (o * 0.55 + Vec3::Y).normalize(), o, 0.20, 0.20, 0.10);
                }
            }
            for i in 0..5 {
                let p = v3(0.72 + 0.10 * i as f32, 2.10, 0.80);
                b.with(Mat::hex(0xf07a28, layer::NONE, 0.6));
                b.tube(&[p - Vec3::Y * 0.10, p - Vec3::Y * 0.17, p - Vec3::Y * (0.36 + 0.04 * (i % 2) as f32)], &[0.024, 0.033, 0.004], 7, 1.0, Vec3::X, true);
                b.with(Mat::hex(0x5fa83e, layer::NONE, 0.7));
                for k in 0..3 {
                    b.tuft(p - Vec3::Y * 0.11, v3((k as f32 - 1.0) * 0.3, 1.0, 0.1).normalize(), Vec3::Z, 0.16, 0.045, 0.05);
                }
            }
            b.sack(v3(1.18, 0.0, 1.22), 0.27, 0xc9a56a);
        }
        Trade::Trinkets => {
            let tones = [0xf0506eu32, 0x4fc8f0, 0x8adf5a, 0xb878f0, 0xffc83a, 0x5af0c8];
            // A stepped shelf of potions.
            b.with(plank_mat(0x7c5232));
            b.cube(v3(-0.62, top + 0.09, 0.12), v3(0.72, 0.09, 0.14), 0.01);
            for i in 0..12 {
                let row = i / 6;
                let x = -1.18 + 0.225 * (i % 6) as f32;
                b.flask(v3(x, top + 0.18 * (1 - row) as f32, 0.12 + 0.30 * row as f32), 1.1 + 0.5 * r.f(), tones[(i * 5 + row) % 6]);
            }
            // Bolts of cloth, a scroll, a crystal ball.
            for (i, c) in [0xb8432fu32, 0x3f8f86, 0xe8b23a].into_iter().enumerate() {
                b.with(cloth(c));
                let y = top + 0.07 + 0.115 * (i / 2) as f32;
                let z = 0.06 + 0.14 * (i % 2) as f32 + 0.07 * (i / 2) as f32;
                b.cylinder(v3(0.35, y, z), v3(1.02, y, z), 0.068, 0.068, 12, true);
                b.with(paint(0xfff4dc));
                for x in [0.345f32, 1.025] {
                    b.cylinder(v3(x - 0.004, y, z), v3(x + 0.004, y, z), 0.03, 0.03, 8, true);
                }
            }
            b.with(brass());
            b.at(v3(1.28, top, 0.42), Quat::IDENTITY);
            b.lathe(&[(0.11, 0.0), (0.10, 0.03), (0.05, 0.05), (0.07, 0.09)], 12, false);
            b.pop();
            b.with(Mat { emissive: 0.8, ..Mat::hex(0x9ad8ff, layer::NONE, 0.1) });
            b.blob(2, |d| v3(1.28, top + 0.18, 0.42) + d * 0.115);
            b.with(paint(0xf6e8c4));
            b.cylinder(v3(0.45, top + 0.035, 0.56), v3(0.86, top + 0.035, 0.50), 0.034, 0.034, 10, true);
            // Charms on strings from the beam: moon, star, bell.
            for i in 0..5 {
                let p = v3(0.10 + 0.32 * i as f32, 2.12, 0.80);
                b.with(paint(0x4a3a2c));
                b.beam(p, p - Vec3::Y * (0.18 + 0.07 * (i % 2) as f32), 0.008, 0.008, Vec3::X, 0.0);
                let q = p - Vec3::Y * (0.26 + 0.07 * (i % 2) as f32);
                b.with(if i % 2 == 0 { brass() } else { paint(0xbfe2ff) });
                let star: Vec<Vec3> = (0..10).map(|k| (k as f32 / 10.0 * TAU, if k % 2 == 0 { 0.085 } else { 0.036 })).map(|(a, s)| q + v3(a.sin() * s, a.cos() * s, 0.0)).collect();
                b.facet(&star.iter().rev().copied().collect::<Vec<_>>(), Vec3::Z);
                b.facet(&star, Vec3::NEG_Z);
            }
            // A rug over the side.
            b.with(cloth(0x8a3f6a));
            b.cube(v3(-w - 0.08, 1.45, -0.05), v3(0.012, 0.62, 0.52), 0.0);
            b.with(cloth(0xf0c050));
            for y in [-0.45f32, 0.0, 0.45] {
                b.cube(v3(-w - 0.09, 1.45 + y, -0.05), v3(0.012, 0.05, 0.52), 0.0);
            }
            b.with(plank_mat(0x7c5232));
            b.cube(v3(0.95, 0.20, 1.20), v3(0.32, 0.20, 0.22), 0.012);
            b.with(brass());
            b.cube(v3(0.95, 0.27, 1.425), v3(0.06, 0.07, 0.012), 0.0);
        }
        Trade::Bread => {
            for (i, x) in [-1.12f32, -0.42].into_iter().enumerate() {
                b.at(v3(x, top, 0.32), Quat::from_rotation_x(0.16));
                b.basket(0.32, 0.15);
                for k in 0..7 {
                    let a = k as f32 * 2.39996;
                    let d = (k as f32 / 7.0).sqrt() * 0.20;
                    let p = v3(a.cos() * d, 0.20 - d * 0.2, a.sin() * d);
                    b.with(Mat::hex(if i == 0 { 0xe0a050 } else { 0xf0c070 }, layer::NONE, 0.7));
                    b.blob(1, |n| p + n * v3(0.115, 0.075, 0.085));
                    b.with(paint(0xfbe6b4));
                    b.beam(p + v3(-0.05, 0.070, 0.0), p + v3(0.05, 0.070, 0.01), 0.014, 0.012, Vec3::Y, 0.0);
                }
                b.pop();
            }
            // Long loaves standing in a barrel, a cheese, a pie.
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                let p = v3(1.08 + a.cos() * 0.10, 0.62, 1.22 + a.sin() * 0.10);
                b.with(Mat::hex(0xd89244, layer::NONE, 0.7));
                b.tube(&[p, p + v3(a.cos() * 0.07, 0.42, a.sin() * 0.07), p + v3(a.cos() * 0.11, 0.74, a.sin() * 0.11)], &[0.05, 0.058, 0.03], 8, 1.0, Vec3::X, true);
            }
            b.at(v3(1.08, 0.0, 1.22), Quat::IDENTITY);
            b.basket(0.24, 0.66);
            b.pop();
            b.with(Mat::hex(0xffd24a, layer::NONE, 0.5));
            b.at(v3(0.36, top, 0.34), Quat::IDENTITY);
            let wedge: Vec<Vec2> = std::iter::once(Vec2::ZERO).chain((0..=14).map(|i| 0.45 + i as f32 / 14.0 * (TAU - 0.9)).map(|a| v2(a.sin(), a.cos()) * 0.22)).collect();
            for i in 1..wedge.len() - 1 {
                b.prism_up(&[wedge[0], wedge[i + 1], wedge[i]], 0.0, 0.14);
            }
            b.pop();
            b.at(v3(0.92, top, 0.32), Quat::IDENTITY);
            b.with(Mat::hex(0xd89244, layer::NONE, 0.7));
            b.lathe(&[(0.17, 0.0), (0.24, 0.07), (0.25, 0.09), (0.21, 0.10), (0.12, 0.13), (0.0, 0.14)], 16, false);
            b.with(paint(0xb8323f));
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU;
                b.blob(1, |d| v3(a.cos() * 0.11, 0.135, a.sin() * 0.11) + d * 0.03);
            }
            b.pop();
            // Hams and sausages from the beam.
            for i in 0..4 {
                let p = v3(0.15 + 0.36 * i as f32, 2.12, 0.80);
                b.with(paint(0x4a3a2c));
                b.beam(p, p - Vec3::Y * 0.12, 0.010, 0.010, Vec3::X, 0.0);
                b.with(Mat::hex(if i % 2 == 0 { 0xc0503a } else { 0xe08a5a }, layer::NONE, 0.5));
                if i % 2 == 0 {
                    b.tube(&[p - Vec3::Y * 0.11, p - v3(0.03, 0.20, 0.0), p - v3(0.0, 0.34, 0.0), p - v3(-0.05, 0.42, 0.0)], &[0.02, 0.042, 0.042, 0.015], 8, 1.0, Vec3::X, true);
                } else {
                    b.blob(2, |d| p - Vec3::Y * 0.28 + d * v3(0.09, 0.14, 0.07) + v3(0.0, 0.05 * d.y.max(0.0), 0.0) - v3(d.x, 0.0, d.z) * 0.05 * d.y.max(0.0));
                }
            }
            b.sack(v3(-1.12, 0.0, 1.24), 0.27, 0xe8dcc0);
        }
    }
    s.finish("stall", 300.0).model
}

impl Builder {
    /// Extrudes a convex polygon in the XZ plane upwards; its points run clockwise seen from above.
    fn prism_up(&mut self, poly: &[Vec2], y0: f32, y1: f32) {
        self.push(Mat4::from_rotation_x(-PI * 0.5));
        let p: Vec<Vec2> = poly.iter().map(|q| v2(q.x, -q.y)).collect();
        self.prism(&p, y0, y1);
        self.pop();
    }
}

/// Lamp post with one or two big lanterns on curled iron arms. They hang 0.66 m out at 2.6 m.
pub fn lamp_post(double: bool) -> Mesh {
    let mut b = Builder::new();
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(0.34, -0.4), (0.34, 0.10), (0.27, 0.18), (0.20, 0.34), (0.20, 0.46), (0.0, 0.46)], 8, true);
    b.with(beam_mat(TIMBER));
    b.lathe(&[(0.105, 0.4), (0.085, 3.10)], 8, false);
    b.with(iron());
    for y in [0.52f32, 1.55, 2.42] {
        b.lathe(&[(0.10, y - 0.04), (0.125, y - 0.03), (0.125, y + 0.03), (0.10, y + 0.04)], 8, true);
    }
    b.with(brass());
    b.lathe(&[(0.09, 3.08), (0.13, 3.13), (0.13, 3.18), (0.05, 3.24), (0.07, 3.32), (0.0, 3.52)], 8, false);
    for s in if double { vec![-1.0f32, 1.0] } else { vec![1.0] } {
        b.with(iron());
        let arm: Vec<Vec3> = [(0.06f32, 2.42f32), (0.16, 2.74), (0.36, 3.00), (0.58, 3.02), (0.70, 2.90), (0.66, 2.78)].iter().map(|q| v3(s * q.0, q.1, 0.0)).collect();
        b.tube(&arm, &[0.036, 0.034, 0.032, 0.030, 0.026, 0.020], 7, 1.0, Vec3::Z, true);
        let curl: Vec<Vec3> = (0..=9).map(|i| i as f32 / 9.0).map(|t| (t * 5.0, 0.13 * (1.0 - t * 0.75))).map(|(a, r)| v3(s * (0.24 + a.cos() * r), 2.66 + a.sin() * r, 0.0)).collect();
        b.tube(&curl, &[0.018; 10], 5, 1.0, Vec3::Z, true);
        b.at(v3(s * 0.66, 2.84, 0.0), Quat::IDENTITY);
        b.lantern(1.55, 22.0);
        b.pop();
    }
    b.finish()
}

/// Road gate over a road along Z: battered piers, a beam that sweeps up at both ends, a name
/// on chains and two paper lanterns.
pub fn gate_arch() -> Model {
    let mut s = Site::new();
    let b = &mut s.b;
    for e in [-1.0f32, 1.0] {
        b.at(v3(e * 3.3, 0.0, 0.0), Quat::IDENTITY);
        b.with(stone_mat(ASHLAR));
        let taper = |b: &mut Builder, r0: f32, r1: f32, y0: f32, y1: f32| {
            b.at(Vec3::ZERO, turn(PI * 0.25));
            let k = 2.0f32.sqrt();
            b.lathe(&[(r0 * k, y0), (r1 * k, y1), (0.0, y1)], 4, true);
            b.pop();
        };
        taper(b, 0.86, 0.60, -1.2, 2.9);
        b.with(stone_mat(LIGHT_STONE));
        b.cube(v3(0.0, 0.22, 0.0), v3(0.92, 0.16, 0.92), 0.04);
        b.cube(v3(0.0, 2.98, 0.0), v3(0.78, 0.13, 0.78), 0.04);
        b.cube(v3(0.0, 1.62, 0.0), v3(0.745, 0.07, 0.745), 0.02);
        // Side wall, a little lower than a grown man.
        b.with(stone_mat(ASHLAR).tint(0.95));
        b.cube(v3(e * 2.2, 0.0, 0.0), v3(1.6, 1.25, 0.26), 0.03);
        b.with(stone_mat(LIGHT_STONE));
        for k in 0..5 {
            b.cube(v3(e * (0.95 + 0.62 * k as f32), 1.32, 0.0), v3(0.29, 0.09, 0.34), 0.03);
        }
        b.pop();
        b.with(beam_mat(TIMBER));
        b.timber(v3(e * 3.3, 3.0, 0.0), v3(e * 3.3, 5.35, 0.0), 0.40);
        b.tube(&(0..=6).map(|i| i as f32 / 6.0 * PI * 0.5).map(|a| v3(e * (3.3 - 1.3 * (1.0 - a.cos())), 3.7 + 1.35 * a.sin(), 0.0)).collect::<Vec<_>>(), &[0.10; 7], 8, 1.0, Vec3::Z, true);
        b.with(brass());
        for y in [3.35f32, 5.0] {
            b.cube(v3(e * 3.3, y, 0.0), v3(0.225, 0.05, 0.225), 0.012);
        }
    }
    // Two beams, the upper one swept up like a pair of horns.
    b.with(beam_mat(0x7a3b26));
    let sweep = |x: f32| 5.42 + 0.42 * (x / 4.9).abs().powi(3);
    let n = 14;
    for i in 0..n {
        let (x0, x1) = (lerp(-4.9, 4.9, i as f32 / n as f32), lerp(-4.9, 4.9, (i + 1) as f32 / n as f32));
        b.beam(v3(x0 - 0.01, sweep(x0), 0.0), v3(x1 + 0.01, sweep(x1), 0.0), 0.46, 0.36, Vec3::Y, 0.0);
    }
    b.timber(v3(-3.9, 4.72, 0.0), v3(3.9, 4.72, 0.0), 0.26);
    b.with(beam_mat(TIMBER));
    b.timber(v3(0.0, 4.8, 0.0), v3(0.0, 5.3, 0.0), 0.24);
    b.swept(&Roof { w: 9.4, d: 0.7, y: 5.62, rise: 0.85, over: 0.50, curve: 0.35, kick: 0.46, hip: 0.0, color: 0xd9583f, wall: None });
    // The name.
    b.with(iron());
    for x in [-1.35f32, 1.35] {
        for k in 0..5 {
            let y = 4.56 - 0.075 * k as f32;
            b.cube(v3(x, y, 0.0), if k % 2 == 0 { v3(0.030, 0.042, 0.010) } else { v3(0.010, 0.042, 0.030) }, 0.0);
        }
    }
    b.with(beam_mat(WOOD));
    b.cube(v3(0.0, 3.90, 0.0), v3(1.95, 0.36, 0.055), 0.03);
    b.with(paint(0x3a2a20));
    b.cube(v3(0.0, 3.90, 0.0), v3(1.84, 0.27, 0.063), 0.0);
    for e in [0.0f32, 1.0] {
        b.at(v3(0.0, 3.90, 0.0), turn(e * PI));
        b.with(paint(0xffd76a));
        b.letters("LANTERNREST", 0.33, 0.075);
        b.pop();
    }
    for e in [-1.0f32, 1.0] {
        b.with(iron());
        b.timber(v3(e * 2.45, 4.62, 0.0), v3(e * 2.45, 4.42, 0.0), 0.03);
        b.at(v3(e * 2.45, 4.45, 0.0), Quat::IDENTITY);
        b.paper_lantern(0.72, 0xff7a3a, 6.0);
        b.pop();
    }
    s.plant(leaf::IVY, 0x2a5a30, &[(-3.9, 0.35, 0.55, 0.50), (-4.0, 0.95, 0.42, 0.42), (-3.8, 1.55, 0.40, 0.36), (-3.65, 2.1, 0.36, 0.30), (-4.9, 1.15, 0.10, 0.42), (-5.7, 1.2, 0.0, 0.36), (-5.3, 0.4, 0.3, 0.45)], 71);
    s.plant(leaf::IVY, 0x2a5a30, &[(3.95, 0.3, 0.5, 0.45), (4.6, 1.2, 0.1, 0.40), (5.6, 0.5, 0.25, 0.46), (6.3, 1.1, 0.0, 0.34)], 72);
    s.plant(leaf::BUSH, 0x2f6a34, &[(-6.6, 0.42, 0.55, 0.60), (6.7, 0.40, 0.5, 0.56), (4.9, 0.32, 0.65, 0.44)], 73);
    s.finish("gate arch", 700.0).model
}

/// Tower of the windmill with its gallery and boat-shaped cap. The hub is at (0, 10.3, 3.15).
pub fn windmill_tower() -> Model {
    let mut s = Site::new();
    let p = Paint { wall: 0xfff6e0, frame: TIMBER, sash: 0xf6e6c4, trim: 0xc8433a, roof: 0xd9583f };
    let b = &mut s.b;
    b.with(stone_mat(ASHLAR));
    b.lathe(&[(3.7, -1.2), (3.45, 0.4), (3.25, 2.6)], 24, false);
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(3.25, 2.5), (3.42, 2.55), (3.42, 2.78), (3.1, 2.80)], 24, true);
    b.with(limewash(p.wall));
    b.lathe(&[(3.05, 2.7), (2.62, 5.4), (2.30, 8.1), (2.18, 9.6)], 24, false);
    b.with(beam_mat(p.frame));
    for (r, y) in [(2.86f32, 4.0f32), (2.50, 6.6), (2.22, 9.25)] {
        b.lathe(&[(r - 0.05, y - 0.12), (r + 0.11, y - 0.11), (r + 0.09, y + 0.11), (r - 0.05, y + 0.12)], 24, true);
    }
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        for w in [(3.06f32, 2.8f32), (2.62, 5.4), (2.30, 8.1), (2.19, 9.6)].windows(2) {
            b.beam(d * w[0].0 + Vec3::Y * w[0].1, d * w[1].0 + Vec3::Y * w[1].1, 0.20, 0.13, d, 0.0);
        }
    }
    for (y, a) in [(5.3f32, 0.0f32), (5.3, PI), (7.8, 1.57), (7.8, -1.57), (7.7, 0.0)] {
        b.at(Vec3::ZERO, turn(a));
        let r = lerp(3.05, 2.18, (y - 2.7) / 6.9);
        b.lancet(v3(0.0, y, r - 0.03), 0.56, 1.05, &p, 5.0);
        b.pop();
    }
    // Door on the ground, another one on to the gallery.
    b.at(v3(0.0, 0.0, 0.0), Quat::IDENTITY);
    b.with(stone_mat(LIGHT_STONE));
    b.cube(v3(0.0, 1.05, 3.02), v3(0.98, 1.65, 0.42), 0.04);
    b.arched_door(v3(0.0, 0.25, 3.44), 1.2, 2.15, &p, true, true);
    b.pop();
    // Gallery.
    let (gy, gr) = (2.95, 4.35);
    b.with(plank_mat(WOOD));
    b.lathe(&[(3.0, gy - 0.07), (gr, gy - 0.07), (gr, gy), (3.0, gy)], 24, true);
    for i in 0..12 {
        let q = |i: i32, r: f32, y: f32| v3((i as f32 / 12.0 * TAU).sin() * r, y, (i as f32 / 12.0 * TAU).cos() * r);
        b.railing(q(i, gr - 0.10, gy), q(i + 1, gr - 0.10, gy), 0.82);
        b.with(beam_mat(p.frame));
        // None in front of the door.
        if i != 0 {
            b.beam(q(i, 3.30, 1.75), q(i, gr - 0.15, gy - 0.12), 0.15, 0.15, Vec3::Y, 0.012);
        }
        b.beam(q(i, 3.05, gy - 0.14), q(i, gr - 0.05, gy - 0.14), 0.13, 0.13, Vec3::Y, 0.0);
    }
    // Cap: a hull turned upside down, longer to the front.
    b.with(beam_mat(p.frame));
    b.lathe(&[(2.18, 9.5), (2.62, 9.62), (2.62, 9.86), (2.2, 9.9)], 24, true);
    b.at(v3(0.0, 0.0, 0.18), turn(-PI * 0.5));
    let cap = Roof { w: 4.3, d: 3.9, y: 10.0, rise: 2.7, over: 0.62, curve: -0.35, kick: 0.30, hip: 0.0, color: p.roof, wall: Some(plank_mat(WOOD)) };
    b.swept(&cap);
    b.pop();
    b.with(plank_mat(WOOD));
    b.cube(v3(0.0, 9.95, 0.18), v3(1.95, 0.16, 2.15), 0.0);
    // Shaft with a collar.
    b.with(beam_mat(TIMBER));
    b.cylinder(v3(0.0, 10.25, 1.6), v3(0.0, 10.3, 3.10), 0.30, 0.26, 12, true);
    b.with(iron());
    b.cylinder(v3(0.0, 10.28, 2.45), v3(0.0, 10.28, 2.62), 0.40, 0.40, 12, true);
    b.vane(v3(0.0, 13.0, -2.4), 1.5);
    for (x, k) in [(1.9f32, 0.34f32), (2.5, 0.28), (-2.0, 0.32)] {
        let z = (3.75f32 * 3.75 - x * x).max(0.0).sqrt() + 0.15;
        b.sack(v3(x, 0.0, z), k, 0xe8dcc0);
    }
    s.home.walls.push((v2(0.0, 0.0), v2(1.0, 1.0)));
    s.finish("windmill", 2400.0).model
}

/// Sails of the windmill, turning about Z at the origin, 5.9 m long: a lattice half covered
/// with red-hemmed canvas.
pub fn windmill_sails() -> Mesh {
    let mut b = Builder::new();
    b.with(beam_mat(TIMBER));
    b.cylinder(v3(0.0, 0.0, -0.35), v3(0.0, 0.0, 0.34), 0.42, 0.38, 10, true);
    b.with(brass());
    b.at(Vec3::Z * 0.33, Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.26, 0.0), (0.22, 0.14), (0.0, 0.26)], 10, false);
    b.pop();
    for k in 0..4 {
        b.at(Vec3::ZERO, Quat::from_rotation_z(k as f32 * PI * 0.5));
        b.with(beam_mat(TIMBER));
        b.timber(v3(0.0, 0.2, 0.0), v3(0.0, 5.9, 0.02), 0.20);
        b.with(beam_mat(WOOD));
        for i in 0..10 {
            let y = 1.25 + i as f32 * 0.50;
            b.beam(v3(-0.55, y, 0.05), v3(1.45, y, 0.16), 0.05, 0.05, Vec3::Y, 0.0);
        }
        for (x, z) in [(-0.55f32, 0.05f32), (0.70, 0.12), (1.45, 0.16)] {
            b.beam(v3(x, 1.2, z), v3(x, 5.8, z), 0.06, 0.06, Vec3::Z, 0.0);
        }
        // Canvas, bellied by the wind, on the broad side.
        let f = |u: f32, v: f32| v3(lerp(0.09, 1.43, u), lerp(1.30, 5.72, v), 0.17 + 0.05 * u + 0.20 * (u * PI).sin() * (v * PI).sin().max(0.0).powf(0.6));
        // One smooth sheet for the light, however it is cut.
        let face = |u: f32, v: f32| (f(u + 0.02, v) - f(u - 0.02, v)).cross(f(u, v + 0.02) - f(u, v - 0.02)).normalize();
        for i in 0..3 {
            for j in 0..8 {
                b.with(Mat::hex(if j == 0 || j == 7 { 0xd94f3d } else { 0xfff6e0 }, layer::NONE, 0.9).model(model::FOLIAGE));
                let (u0, u1) = (i as f32 / 3.0, (i + 1) as f32 / 3.0);
                // A narrow hem at both ends, six even strips between.
                let cut = |j: i32| if j <= 0 { 0.0 } else if j >= 8 { 1.0 } else { 0.07 + (j - 1) as f32 * 0.143 };
                let (t0, t1) = (cut(j), cut(j + 1));
                let q = [(u0, t0), (u1, t0), (u1, t1), (u0, t1)];
                for (side, back) in [(1.0f32, 0.0f32), (-1.0, -0.02)] {
                    let id = q.map(|(u, v)| b.vert(f(u, v) + Vec3::Z * back, face(u, v) * side, v2(u, v)));
                    if side > 0.0 { b.quad_idx(id[0], id[1], id[2], id[3]) } else { b.quad_idx(id[1], id[0], id[3], id[2]) }
                }
            }
        }
        b.pop();
    }
    b.finish()
}

/// Open-fronted forge: a heavy roof on four posts, hearth with hood and chimney, bellows.
/// The fire is at (-1.6, 1.05, -1.4).
pub fn forge() -> Model {
    let mut s = Site::new();
    let b = &mut s.b;
    b.with(Mat::hex(0xb8b0a6, layer::COBBLE, 0.95).tint(1.2));
    b.cube(v3(0.0, -0.45, 0.0), v3(3.5, 0.55, 2.8), 0.03);
    b.with(beam_mat(TIMBER));
    for (x, z) in [(-3.0f32, 2.3f32), (3.0, 2.3), (-3.0, -2.3), (3.0, -2.3)] {
        b.with(stone_mat(LIGHT_STONE));
        b.cube(v3(x, 0.25, z), v3(0.26, 0.22, 0.26), 0.03);
        b.with(beam_mat(TIMBER));
        b.timber(v3(x, 0.4, z), v3(x, 3.05, z), 0.26);
        b.timber(v3(x, 2.2, z), v3(x * 0.74, 2.95, z), 0.13);
        b.timber(v3(x, 2.2, z), v3(x, 2.95, z * 0.66), 0.13);
    }
    for z in [-2.3f32, 2.3] {
        b.timber(v3(-3.4, 3.05, z), v3(3.4, 3.05, z), 0.24);
    }
    for x in [-3.0f32, 0.0, 3.0] {
        b.timber(v3(x, 3.18, -2.5), v3(x, 3.18, 2.5), 0.20);
    }
    b.swept(&Roof { w: 6.4, d: 5.0, y: 3.18, rise: 2.5, over: 0.72, curve: 0.34, kick: 0.40, hip: 0.0, color: 0x7f6a72, wall: Some(plank_mat(WOOD)) });
    // Back wall of planks with a window band.
    b.with(plank_mat(WOOD));
    b.cube(v3(0.0, 1.55, -2.40), v3(3.0, 1.50, 0.06), 0.0);
    b.cube(v3(2.98, 1.0, -1.1), v3(0.06, 0.95, 1.2), 0.0);
    // Hearth and hood.
    b.with(stone_mat(0xbab1a6));
    b.cube(v3(-1.6, 0.48, -1.50), v3(1.15, 0.50, 0.80), 0.05);
    b.with(stone_mat(LIGHT_STONE));
    b.cube(v3(-1.6, 1.0, -1.50), v3(1.22, 0.07, 0.87), 0.03);
    b.with(paint(0x241c1c));
    b.cube(v3(-1.6, 1.075, -1.40), v3(0.86, 0.02, 0.56), 0.0);
    let mut r = Rng::new(4);
    for i in 0..34 {
        let a = i as f32 * 2.39996;
        let d = (i as f32 / 34.0).sqrt();
        let p = v3(-1.6 + a.cos() * d * 0.74, 1.10 + 0.12 * (1.0 - d), -1.40 + a.sin() * d * 0.48);
        b.with(if r.chance(0.6) { Mat::glow(if d < 0.5 { 0xffb03a } else { 0xff5a1a }, 3.2) } else { paint(0x2a2020) });
        let k = r.range(0.06, 0.10);
        b.blob(0, |q| p + q * k);
    }
    b.with(stone_mat(0xa89f96));
    let hood = |b: &mut Builder, r: [(f32, f32, f32); 2]| {
        // From (half width, half depth, height) to the next.
        let c = v3(-1.6, 0.0, -1.62);
        let q = |k: usize, sx: f32, sz: f32| c + v3(r[k].0 * sx, r[k].2, r[k].1 * sz);
        for (a, z) in [((-1.0, 1.0), (1.0, 1.0)), ((1.0, 1.0), (1.0, -1.0)), ((1.0, -1.0), (-1.0, -1.0)), ((-1.0, -1.0), (-1.0, 1.0))] {
            b.quad(q(0, a.0, a.1), q(0, z.0, z.1), q(1, z.0, z.1), q(1, a.0, a.1));
        }
    };
    hood(b, [(1.22, 0.86, 2.02), (1.22, 0.86, 2.20)]);
    hood(b, [(1.22, 0.86, 2.20), (0.46, 0.42, 3.30)]);
    hood(b, [(0.46, 0.42, 3.30), (0.44, 0.40, 6.4)]);
    b.with(paint(0x1c1616));
    b.quad(v3(-2.82, 2.02, -2.48), v3(-0.38, 2.02, -2.48), v3(-0.38, 2.02, -0.76), v3(-2.82, 2.02, -0.76));
    for x in [-2.7f32, -0.5] {
        b.with(stone_mat(0xa89f96));
        b.cube(v3(x, 1.5, -2.2), v3(0.14, 0.55, 0.20), 0.02);
    }
    b.with(stone_mat(LIGHT_STONE));
    b.cube(v3(-1.6, 6.4, -1.62), v3(0.56, 0.09, 0.52), 0.02);
    b.with(paint(0xc8693f));
    b.at(v3(-1.6, 6.46, -1.62), Quat::IDENTITY);
    b.lathe(&[(0.20, 0.0), (0.15, 0.34), (0.19, 0.38), (0.19, 0.46), (0.13, 0.46), (0.12, 0.1)], 10, true);
    b.pop();
    // Bellows beside it.
    b.at(v3(0.05, 1.02, -1.45), Quat::from_rotation_z(0.10));
    for (y, c) in [(-0.16f32, 0x9c6c42u32), (0.20, 0x9c6c42)] {
        b.with(plank_mat(c));
        let o: Vec<Vec2> = vec![v2(-0.50, 0.03), v2(-0.10, 0.24), v2(0.38, 0.26), v2(0.52, 0.0), v2(0.38, -0.26), v2(-0.10, -0.24), v2(-0.50, -0.03)];
        b.push(Mat4::from_rotation_translation(Quat::from_rotation_z(y * 0.45), Vec3::Y * y));
        b.prism_up(&o, 0.0, 0.05);
        b.pop();
    }
    b.with(Mat::hex(0xa8543a, layer::LEATHER, 0.8).tint(1.3));
    for k in 0..3 {
        let y = -0.09 + 0.09 * k as f32;
        b.at(v3(0.12, y, 0.0), Quat::IDENTITY);
        b.lathe(&[(0.22, 0.0), (0.27, 0.045), (0.22, 0.09)], 12, true);
        b.pop();
    }
    b.with(iron());
    b.cylinder(v3(-0.45, 0.0, 0.0), v3(-0.85, -0.02, 0.0), 0.05, 0.035, 8, true);
    b.pop();
    b.with(beam_mat(TIMBER));
    b.timber(v3(0.15, 0.0, -1.45), v3(0.15, 0.80, -1.45), 0.12);
    // Water trough: a real one, with water in it.
    b.with(plank_mat(0x7c5232));
    for (c, h) in [(v3(1.55, 0.34, -1.52), v3(0.66, 0.26, 0.04)), (v3(1.55, 0.34, -2.08), v3(0.66, 0.26, 0.04)), (v3(0.93, 0.34, -1.80), v3(0.04, 0.26, 0.28)), (v3(2.17, 0.34, -1.80), v3(0.04, 0.26, 0.28))] {
        b.cube(c, h, 0.0);
    }
    b.with(Mat::hex(0x4cb8d0, layer::NONE, 0.15));
    b.quad(v3(0.96, 0.52, -1.56), v3(2.14, 0.52, -1.56), v3(2.14, 0.52, -2.04), v3(0.96, 0.52, -2.04));
    // Tools on the wall.
    b.with(beam_mat(TIMBER));
    b.timber(v3(0.5, 2.42, -2.28), v3(2.9, 2.42, -2.28), 0.09);
    let tool = Mat::hex(0x7c8494, layer::NONE, 0.6);
    for i in 0..6 {
        let c = v3(0.65 + i as f32 * 0.40, 2.36, -2.20);
        match i % 3 {
            0 => {
                b.with(paint(0xe3b06c));
                b.timber(c + v3(0.0, 0.02, 0.0), c + v3(0.0, -0.72, 0.0), 0.055);
                b.with(tool);
                b.cube(c + v3(0.0, -0.10, 0.0), v3(0.15, 0.075, 0.07), 0.02);
            }
            1 => {
                // Tongs.
                b.with(tool);
                for s in [-1.0f32, 1.0] {
                    b.tube(&[c + v3(s * 0.015, 0.0, 0.0), c + v3(s * 0.055, -0.10, 0.0), c + v3(0.0, -0.22, 0.012 * s), c + v3(-s * 0.035, -0.45, 0.012 * s), c + v3(-s * 0.075, -0.74, 0.0)], &[0.020, 0.022, 0.026, 0.019, 0.017], 6, 1.0, Vec3::Z, true);
                }
            }
            _ => {
                let shoe: Vec<Vec3> = (0..=12).map(|k| { let a = -0.75 + k as f32 / 12.0 * (PI + 1.5); c + v3(a.cos() * 0.115, -0.16 + a.sin() * 0.135, 0.0) }).collect();
                b.with(tool);
                b.tube(&shoe, &[0.034; 13], 6, 0.5, Vec3::Z, true);
            }
        }
    }
    // A gable over the front beam with the shield of the house in it.
    let gable = Roof { w: 3.0, d: 2.7, y: 3.26, rise: 1.75, over: 0.42, curve: 0.34, kick: 0.22, hip: 0.0, color: 0x7f6a72, wall: Some(plank_mat(WOOD)) };
    b.at(v3(0.0, 0.0, 1.46), turn(-PI * 0.5));
    b.swept(&gable);
    b.pop();
    b.with(beam_mat(TIMBER));
    b.timber(v3(-1.5, 3.22, 2.96), v3(1.5, 3.22, 2.96), 0.20);
    for e in [-1.0f32, 1.0] {
        b.timber(v3(e * 1.32, 3.12, 2.2), v3(e * 1.32, 3.12, 3.0), 0.16);
    }
    b.at(v3(0.0, 4.02, 3.02), Quat::IDENTITY);
    for e in [-1.0f32, 1.0] {
        b.at(v3(-e * 0.50, -0.55, 0.03), Quat::from_rotation_z(-e * 0.78));
        b.plain_sword(1.45, 0.11, 0x7a3b26, 0xe0b040);
        b.pop();
    }
    let shield: Vec<Vec2> = [(0.0, 0.50), (-0.44, 0.40), (-0.46, 0.0), (-0.28, -0.38), (0.0, -0.58), (0.28, -0.38), (0.46, 0.0), (0.44, 0.40)].map(|q| v2(q.0, q.1)).to_vec();
    b.with(paint(0xe8b23a));
    b.prism(&shield, 0.05, 0.11);
    b.with(paint(0xc8433a));
    b.prism(&shield.iter().map(|q| *q * 0.84).collect::<Vec<_>>(), 0.10, 0.13);
    b.emblem(Sign::Sword, 0.62, 0.13);
    b.pop();
    // Coal.
    for i in 0..14 {
        let a = i as f32 * 2.39996;
        let d = (i as f32 / 14.0).sqrt() * 0.42;
        b.with(paint(0x2c2a30).tint(r.range(0.7, 1.4)));
        let k = r.range(0.10, 0.17);
        b.blob(0, |q| v3(-2.55 + a.cos() * d, 0.16 + 0.22 * (1.0 - d * 2.0), 0.15 + a.sin() * d) + q * k);
    }
    s.finish("forge", 500.0).model
}

impl Builder {
    pub fn lathe_at(&mut self, at: Vec3, profile: &[(f32, f32)], segs: u32) {
        self.at(at, Quat::IDENTITY);
        self.lathe(profile, segs, true);
        self.pop();
    }
}

pub fn weapon_rack() -> Mesh {
    let mut b = Builder::new();
    b.with(beam_mat(WOOD));
    for x in [-1.0f32, 1.0] {
        b.timber(v3(x, -0.2, 0.05), v3(x, 1.62, -0.14), 0.12);
        b.timber(v3(x, 0.0, -0.45), v3(x, 0.95, -0.08), 0.09);
    }
    b.timber(v3(-1.12, 1.30, -0.10), v3(1.12, 1.30, -0.10), 0.09);
    b.timber(v3(-1.12, 0.30, 0.02), v3(1.12, 0.30, 0.02), 0.09);
    for (i, (l, w, grip, guard)) in [(1.15f32, 0.085f32, 0x7a3b26u32, 0xe0b040u32), (1.42, 0.12, 0x2f5d7c, 0xb8c4d4), (1.05, 0.075, 0x3d6b45, 0xe0b040), (1.55, 0.15, 0x5a2f4a, 0x8a94a8), (1.20, 0.09, 0x7a3b26, 0xb8c4d4)].into_iter().enumerate() {
        b.at(v3(-0.76 + i as f32 * 0.38, 0.18, 0.13), Quat::from_rotation_x(-0.155));
        b.plain_sword(l, w, grip, guard);
        b.pop();
    }
    b.finish()
}

/// Way-stone: rest, save, travel. A tall split crystal with the spark rune in the gap, shards
/// adrift above it. The front faces +Z.
/// Where the ball and the pin of the needle are on the measuring stone, and how far its dial leans.
pub const BALL: Vec3 = Vec3::new(0.0, 1.255, -0.155);
pub const DIAL: Vec3 = Vec3::new(0.0, 0.905, 0.10);
pub const LEAN: f32 = 0.87;

/// The stone that says what somebody is worth: a ball of glass on a pillar, and under it a dial
/// with six letters. The needle is a thing of its own.
pub fn assayer(broken: bool) -> Mesh {
    let mut b = Builder::new();
    b.with(stone_mat(ASHLAR));
    b.lathe(&[(0.31, -0.4), (0.31, 0.07), (0.26, 0.12), (0.26, 0.20), (0.18, 0.25), (0.0, 0.25)], 8, true);
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(0.145, 0.22), (0.120, 0.31), (0.105, 0.62), (0.135, 0.72), (0.185, 0.78), (0.185, 0.84), (0.0, 0.84)], 8, true);
    b.with(brass());
    b.lathe(&[(0.10, 0.44), (0.142, 0.46), (0.142, 0.50), (0.10, 0.52)], 8, true);
    // The dial.
    b.at(DIAL, Quat::from_rotation_x(-LEAN));
    let half = |r: f32, low: f32| -> Vec<Vec2> { (0..=20).map(|i| i as f32 / 20.0 * PI).map(|a| v2(a.cos() * r, a.sin() * r)).chain([v2(-r, -low), v2(r, -low)]).collect() };
    b.with(brass());
    b.prism(&half(0.285, 0.070), -0.050, 0.0);
    b.with(Mat::hex(0xfdf3dc, layer::NONE, 0.5));
    b.prism(&half(0.258, 0.045), 0.0, 0.007);
    for (i, c) in "EDCBAS".chars().enumerate() {
        b.push(Mat4::from_rotation_z((75.0 - 30.0 * i as f32).to_radians()));
        b.with(paint(if c == 'S' { 0xc8433a } else { 0x2f2430 }));
        b.push(Mat4::from_translation(v3(0.0, 0.212, 0.0)));
        b.letters(&c.to_string(), 0.060, 0.0);
        b.pop();
        b.cube(v3(0.0, 0.162, 0.008), v3(0.004, 0.012, 0.003), 0.0);
        if i < 5 {
            b.push(Mat4::from_rotation_z((-15.0f32).to_radians()));
            b.cube(v3(0.0, 0.164, 0.008), v3(0.0025, 0.008, 0.003), 0.0);
            b.pop();
        }
        b.pop();
    }
    b.pop();
    // The ball, in three claws.
    b.at(BALL, Quat::IDENTITY);
    let r = 0.125;
    b.with(brass());
    b.lathe(&[(0.050, -0.44), (0.030, -0.36), (0.030, -0.21), (0.066, -0.155), (0.072, -0.128), (0.0, -0.112)], 10, false);
    for i in 0..3 {
        let a = (i as f32 + 0.5) / 3.0 * TAU;
        let q = |h: f32, out: f32| v3(a.sin() * out, h, a.cos() * out);
        b.tube(&[q(-0.140, 0.060), q(-0.105, 0.108), q(-0.045, 0.134), q(0.012, 0.136), q(0.040, 0.124)], &[0.016, 0.014, 0.012, 0.009, 0.004], 6, 1.0, Vec3::Y, true);
    }
    let glass = |k: f32, e: f32| Mat { emissive: e, ..Mat::hex(0xa9cdf0, layer::NONE, 0.2) }.tint(k);
    if broken {
        // What is left stands in the claws like an egg cup.
        let edge = |q: Vec3| {
            let a = q.x.atan2(q.z);
            0.006 + 0.034 * (a * 3.0 + 0.6).sin() + 0.022 * (a * 7.0).sin()
        };
        b.with(glass(0.86, 0.10));
        b.blob(3, |q| {
            let top = edge(q);
            let p = q * r;
            if p.y > top { v3(p.x, top - 0.05 * (1.0 - (q.x * q.x + q.z * q.z).sqrt()), p.z) } else { p }
        });
    } else {
        b.with(glass(1.0, 0.34));
        b.blob(3, |q| q * r);
    }
    b.pop();
    if broken {
        let mut g = Rng::new(41);
        for i in 0..11 {
            // On the dial, on the foot, and in the grass.
            let a = g.f() * TAU;
            let (p, k) = match i {
                0..=2 => (v3(-0.12 + 0.11 * i as f32, 0.985 - 0.02 * i as f32, 0.045 + 0.02 * i as f32), 0.7),
                3..=5 => (v3(a.sin() * 0.22, 0.13, a.cos() * 0.22), 1.0),
                _ => (v3(a.sin() * g.range(0.40, 0.75), 0.03, a.cos() * g.range(0.40, 0.75)), 1.2),
            };
            b.at(p, Quat::from_rotation_y(g.f() * TAU) * Quat::from_rotation_z(1.25));
            b.crystal(0.017 * k, 0.075 * k, 50 + i as u64, &|j, e| glass(if e { 1.5 } else { [0.85, 1.05, 0.95][j % 3] }, 0.16));
            b.pop();
        }
    }
    b.finish()
}

/// The needle of the measuring stone, straight up from its pin.
pub fn needle() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0xc8433a));
    b.prism(&[v2(-0.010, -0.040), v2(0.010, -0.040), v2(0.007, 0.05), v2(0.0, 0.158), v2(-0.007, 0.05)], -0.003, 0.003);
    b.with(brass());
    b.blob(1, |q| q * v3(0.019, 0.019, 0.011));
    b.finish()
}

/// What Maren has hung on it since.
pub fn assayer_note() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0x6a4a2c, layer::NONE, 0.9));
    for e in [-1.0f32, 1.0] {
        b.beam(v3(e * 0.10, 0.60, 0.185), v3(e * 0.055, 0.775, 0.190), 0.007, 0.007, Vec3::Z, 0.0);
    }
    b.at(v3(0.0, 0.545, 0.180), Quat::from_rotation_z(-0.07));
    b.with(Mat::hex(0xf0e3c4, layer::NONE, 0.9));
    b.cube(Vec3::ZERO, v3(0.135, 0.072, 0.006), 0.004);
    b.with(paint(0x3b2a22));
    b.letters("OUT", 0.085, 0.004);
    b.pop();
    b.finish()
}

pub fn waystone() -> Mesh {
    let mut b = Builder::new();
    b.with(stone_mat(ASHLAR));
    b.lathe(&[(1.25, -0.5), (1.25, 0.06), (1.05, 0.12), (1.05, 0.24), (0.0, 0.24)], 12, true);
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(0.74, 0.2), (0.74, 0.36), (0.66, 0.40), (0.0, 0.40)], 8, true);
    let tones = [0.92f32, 0.70, 1.10, 0.82, 1.22, 0.76, 1.02, 0.88, 1.16, 0.80, 1.28, 0.95];
    let rock = |i: usize, edge: bool| Mat { emissive: 0.12, ..Mat::hex(0x7d78a8, layer::NONE, 0.4) }.tint(if edge { 1.9 } else { tones[i % 12] });
    for (x, r, h, lean, seed) in [(-0.31f32, 0.30f32, 2.45f32, 0.05f32, 3u64), (0.32, 0.26, 2.00, -0.06, 8), (-0.52, 0.15, 0.95, 0.24, 12), (0.52, 0.16, 0.80, -0.26, 15), (0.08, 0.13, 0.62, 0.02, 21)] {
        let z = if seed == 21 { 0.36 } else { 0.0 };
        b.at(v3(x, 0.30, z), Quat::from_rotation_z(lean) * Quat::from_rotation_x(if seed == 21 { 0.3 } else { 0.0 }));
        b.crystal(r, h, seed, &rock);
        b.pop();
    }
    // The light between the halves, and the rune hanging in it.
    let glow = |c: u32, k: f32| Mat { emissive: k, ..Mat::hex(c, layer::NONE, 0.3) };
    b.with(glow(0xffa24a, 2.4));
    b.lathe(&[(0.10, 0.40), (0.075, 0.9), (0.05, 1.5), (0.0, 2.25)], 6, true);
    for e in [0.0f32, 1.0] {
        b.at(v3(0.0, 1.62, 0.0), turn(e * PI));
        let z = 0.335;
        b.with(glow(0xffb36b, 2.4));
        for i in 0..24 {
            let q = |i: i32| v3((i as f32 / 24.0 * TAU).sin() * 0.36, (i as f32 / 24.0 * TAU).cos() * 0.36, z);
            if i % 6 != 5 {
                b.beam(q(i), q(i + 1), 0.026, 0.016, Vec3::Z, 0.0);
            }
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            let d = v3(a.sin(), a.cos(), 0.0);
            let l = if i % 2 == 0 { 0.28 } else { 0.19 };
            let n = v3(d.y, -d.x, 0.0) * 0.032;
            b.facet(&[d * 0.06 - n + Vec3::Z * z, d * l + Vec3::Z * z, d * 0.06 + n + Vec3::Z * z], Vec3::Z);
            b.facet(&[d * 0.06 + n + Vec3::Z * z, d * l + Vec3::Z * z, d * 0.06 - n + Vec3::Z * z], Vec3::NEG_Z);
        }
        b.pop();
    }
    // Shards adrift.
    for (i, (x, y, z, k)) in [(-0.05f32, 2.86f32, 0.05f32, 0.13f32), (0.34, 2.52, -0.10, 0.10), (-0.50, 2.45, 0.12, 0.09), (0.62, 1.95, 0.16, 0.075), (-0.72, 1.72, -0.12, 0.07)].into_iter().enumerate() {
        b.at(v3(x, y, z), Quat::from_euler(glam::EulerRot::XYZ, 0.3 * i as f32, 0.7 * i as f32, 0.35 - 0.2 * i as f32));
        b.push(Mat4::from_scale(v3(1.0, 1.0, 1.0)));
        b.crystal(k * 0.55, k * 2.0, 30 + i as u64, &|j, edge| if edge { glow(0xffd9a0, 2.0) } else { Mat { emissive: 0.5, ..Mat::hex(0xa79fe0, layer::NONE, 0.3) }.tint(tones[j % 12]) });
        b.pop();
        b.pop();
    }
    b.finish()
}

pub fn well() -> Mesh {
    let mut b = Builder::new();
    b.with(stone_mat(ASHLAR));
    b.lathe(&[(1.06, -0.4), (0.98, 0.10), (0.96, 0.76)], 16, true);
    b.lathe(&[(0.70, 0.80), (0.70, 0.30)], 16, true);
    b.with(stone_mat(LIGHT_STONE));
    b.lathe(&[(0.96, 0.72), (1.06, 0.75), (1.06, 0.88), (0.98, 0.92), (0.72, 0.92), (0.68, 0.86), (0.70, 0.78)], 16, true);
    b.with(Mat::hex(0x2f8fae, layer::NONE, 0.12));
    b.disc(0.42, 0.71, 16, true);
    b.with(beam_mat(TIMBER));
    for s in [-1.0f32, 1.0] {
        b.timber(v3(s * 0.88, 0.86, 0.0), v3(s * 0.88, 2.35, 0.0), 0.16);
        b.timber(v3(s * 0.88, 1.85, 0.0), v3(s * 0.88, 2.30, 0.44), 0.09);
        b.timber(v3(s * 0.88, 1.85, 0.0), v3(s * 0.88, 2.30, -0.44), 0.09);
    }
    // Windlass with rope and a crank, bucket on the rim.
    b.with(beam_mat(WOOD));
    b.cylinder(v3(-0.86, 1.58, 0.0), v3(0.86, 1.58, 0.0), 0.095, 0.095, 10, false);
    b.with(paint(0xd8b878));
    for i in 0..7 {
        let x = -0.21 + 0.07 * i as f32;
        b.cylinder(v3(x - 0.033, 1.58, 0.0), v3(x + 0.033, 1.58, 0.0), 0.125, 0.125, 10, true);
    }
    // The rope hangs through between the drum and the bucket.
    let hang = |t: f32| v3(0.02, 1.50, 0.12).lerp(v3(0.04, 0.96, 0.34), t).lerp(v3(0.04, 0.96, 0.34).lerp(v3(0.10, 1.34, 0.82), t), t);
    b.tube(&(0..=12).map(|i| hang(i as f32 / 12.0)).collect::<Vec<_>>(), &[0.018; 13], 5, 1.0, Vec3::X, false);
    b.with(iron());
    b.tube(&[v3(0.86, 1.58, 0.0), v3(1.10, 1.58, 0.0), v3(1.12, 1.30, 0.0), v3(1.34, 1.28, 0.0)], &[0.026; 4], 6, 1.0, Vec3::Z, true);
    b.at(v3(0.10, 0.92, 0.82), Quat::IDENTITY);
    b.with(plank_mat(WOOD));
    b.lathe(&[(0.13, 0.0), (0.17, 0.28)], 12, false);
    b.with(iron());
    for y in [0.05f32, 0.22] {
        let r = 0.13 + 0.04 * y / 0.28 + 0.004;
        b.lathe(&[(r, y - 0.018), (r + 0.010, y - 0.016), (r + 0.010, y + 0.016), (r, y + 0.018)], 12, true);
    }
    b.tube(&(0..=8).map(|i| i as f32 / 8.0 * PI).map(|a| v3(a.cos() * 0.17, 0.27 + a.sin() * 0.15, 0.0)).collect::<Vec<_>>(), &[0.010; 9], 5, 1.0, Vec3::Z, false);
    b.with(Mat::hex(0x4cc4dc, layer::NONE, 0.12));
    b.disc(0.24, 0.16, 12, true);
    b.pop();
    b.swept(&Roof { w: 1.9, d: 1.3, y: 2.30, rise: 0.95, over: 0.34, curve: 0.34, kick: 0.20, hip: 0.0, color: 0xd9583f, wall: Some(plank_mat(WOOD)) });
    b.finish()
}

pub fn cart() -> Mesh {
    let mut b = Builder::new();
    let wheel = |b: &mut Builder, c: Vec3| {
        b.with(beam_mat(WOOD));
        let at = |i: i32, r: f32| c + v3((i as f32 / 16.0 * TAU).cos(), (i as f32 / 16.0 * TAU).sin(), 0.0) * r;
        for i in 0..16 {
            b.beam(at(i, 0.50), at(i + 1, 0.50), 0.09, 0.10, Vec3::Z, 0.0);
        }
        for i in 0..4 {
            b.beam(at(i * 4 + 2, 0.48), at(i * 4 + 10, 0.48), 0.06, 0.05, Vec3::Z, 0.0);
            b.beam(at(i * 4, 0.48), at(i * 4 + 8, 0.48), 0.06, 0.05, Vec3::Z, 0.0);
        }
        b.with(iron());
        for i in 0..16 {
            b.beam(at(i, 0.555), at(i + 1, 0.555), 0.11, 0.022, Vec3::Z.cross(at(i, 1.0) - c), 0.0);
        }
        b.cylinder(c - Vec3::Z * 0.11, c + Vec3::Z * 0.11, 0.10, 0.10, 10, true);
    };
    for s in [-1.0f32, 1.0] {
        wheel(&mut b, v3(-0.1, 0.56, s * 0.84));
    }
    b.with(iron());
    b.cylinder(v3(-0.1, 0.56, -0.95), v3(-0.1, 0.56, 0.95), 0.045, 0.045, 8, true);
    b.with(beam_mat(TIMBER));
    for s in [-1.0f32, 1.0] {
        b.timber(v3(-1.25, 0.72, s * 0.48), v3(1.2, 0.72, s * 0.48), 0.10);
        b.timber(v3(1.1, 0.72, s * 0.48), v3(2.75, 0.62, s * 0.42), 0.085);
        b.cube(v3(-0.1, 0.63, s * 0.48), v3(0.14, 0.10, 0.07), 0.0);
    }
    b.timber(v3(2.70, 0.62, -0.50), v3(2.70, 0.62, 0.50), 0.07);
    // A prop so that it stands level.
    b.timber(v3(2.0, 0.62, 0.0), v3(2.15, -0.05, 0.0), 0.07);
    b.timber(v3(1.9, 0.665, -0.45), v3(1.9, 0.665, 0.45), 0.07);
    b.with(plank_mat(WOOD));
    b.cube(v3(0.0, 0.80, 0.0), v3(1.25, 0.04, 0.66), 0.0);
    for s in [-1.0f32, 1.0] {
        for y in [0.94f32, 1.12] {
            b.cube(v3(0.0, y, s * 0.68), v3(1.25, 0.075, 0.025), 0.0);
        }
        b.cube(v3(s * 1.25, 1.02, 0.0), v3(0.025, 0.18, 0.66), 0.0);
        b.with(beam_mat(TIMBER));
        for x in [-1.15f32, 0.0, 1.15] {
            b.timber(v3(x, 0.76, s * 0.72), v3(x, 1.28, s * 0.73), 0.06);
        }
        b.with(plank_mat(WOOD));
    }
    for (x, z, k, c) in [(-0.80f32, -0.26f32, 0.37f32, 0xd8b878u32), (-0.78, 0.30, 0.34, 0xe8dcc0), (-0.18, -0.10, 0.39, 0xe8dcc0), (0.34, 0.30, 0.33, 0xd8b878)] {
        b.sack(v3(x, 0.84, z), k, c);
    }
    b.at(v3(0.78, 0.84, -0.18), Quat::IDENTITY);
    b.basket(0.33, 0.46);
    for k in 0..10 {
        let a = k as f32 * 2.39996;
        let d = (k as f32 / 10.0).sqrt() * 0.23;
        b.apple(v3(a.cos() * d, 0.53 - d * 0.3, a.sin() * d), 0.07, 0xd8352f, k % 4 == 1);
    }
    b.pop();
    b.finish()
}

/// Straw sticking out of a surface point.
/// Straw as a brush would put it: one flat stroke through three points that lie on something,
/// thickest at the middle one, `w` to either side.
fn stroke(b: &mut Builder, q: [Vec3; 3], n: Vec3, w: f32) {
    let side = (q[2] - q[0]).cross(n).normalize_or(Vec3::X) * w;
    let id = [q[0], q[1] + side, q[2], q[1] - side].map(|p| b.vert(p, n, Vec2::ZERO));
    b.tri(id[0], id[1], id[2]);
    b.tri(id[0], id[2], id[3]);
}

const STRAW: [f32; 5] = [0.74, 0.90, 1.0, 1.10, 1.26];
fn gold(k: f32) -> Mat {
    Mat::hex(0xf2c95c, layer::NONE, 0.95).tint(1.12 * k)
}

/// A rolled bale on its side, bound with twine.
pub fn hay_bale() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(12);
    let (rad, half) = (0.66f32, 0.62f32);
    b.at(v3(0.0, rad, 0.0), Quat::from_rotation_z(-PI * 0.5));
    b.with(gold(0.90));
    b.lathe(&[(rad - 0.09, -half), (rad - 0.02, -half + 0.05), (rad, -half + 0.14), (rad, half - 0.14), (rad - 0.02, half - 0.05), (rad - 0.09, half)], 28, false);
    b.pop();
    let on = |x: f32, a: f32, q: f32| v3(x, rad + a.cos() * q, a.sin() * q);
    // Wound straw: strokes round the roll.
    for i in 0..230 {
        let (x, a, l) = (r.s() * (half - 0.07), r.f() * TAU, r.range(0.35, 0.80));
        let q = rad + 0.012 - 0.03 * smoothstep(half - 0.16, half, x.abs());
        b.with(gold(STRAW[i % 5]));
        let dx = r.s() * 0.05;
        // Bent over the roll, in two halves.
        let at = |t: f32| on(x + dx * t, a + l * (t - 0.5), q);
        let n = v3(0.0, a.cos(), a.sin());
        stroke(&mut b, [at(0.0), at(0.5), at(1.0)], n, r.range(0.012, 0.026));
    }
    for s in [-1.0f32, 1.0] {
        // The roll seen from its end: one long winding, darker where the layers meet.
        let x = s * (half + 0.002);
        b.with(gold(0.98));
        b.at(v3(x - s * 0.002, rad, 0.0), Quat::from_rotation_z(-s * PI * 0.5));
        b.lathe(&[(rad - 0.085, 0.0), (0.0, 0.0)], 28, true);
        b.pop();
        let (turns, m) = (5.0f32, 120);
        for (tone, w, shift) in [(0.72f32, 0.020f32, 0.0f32), (1.20, 0.014, 0.050)] {
            b.with(gold(tone));
            let at = |t: f32, side: f32| {
                let q = lerp(0.03, rad - 0.11, t) + shift * smoothstep(0.0, 0.1, t) + side * w * (0.55 + 0.45 * (t * 61.0).sin());
                on(x + s * 0.004, s * t * turns * TAU, q)
            };
            for i in 0..m {
                let (t0, t1) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
                // Broken here and there, as a hand would draw it.
                if (i * 7 + (shift * 100.0) as i32 * 3) % 23 < 3 {
                    continue;
                }
                let id = [at(t0, -1.0), at(t0, 1.0), at(t1, 1.0), at(t1, -1.0)].map(|p| b.vert(p, Vec3::X * s, Vec2::ZERO));
                b.quad_idx(id[0], id[1], id[2], id[3]);
                b.quad_idx(id[3], id[2], id[1], id[0]);
            }
        }
        b.with(paint(0x9a5a2c));
        for i in 0..28 {
            let q = |i: i32| on(s * 0.30, i as f32 / 28.0 * TAU, rad + 0.018);
            b.beam(q(i), q(i + 1), 0.035, 0.02, q(i) - v3(s * 0.30, rad, 0.0), 0.0);
        }
        // Loose ends round the rim.
        for i in 0..26 {
            let a = i as f32 / 26.0 * TAU + r.s() * 0.1;
            if a.cos() < -0.75 {
                continue;
            }
            b.with(gold(STRAW[(i % 3 + 2) as usize]));
            let n = v3(s * 0.7, a.cos(), a.sin()).normalize();
            let p = on(s * (half - 0.05), a, rad - 0.03);
            b.tuft(p, (n + r.unit3() * 0.8).normalize(), n, r.range(0.07, 0.15), 0.009, 0.2);
        }
    }
    b.finish()
}

/// A haystack on its pole, 2.7 m high: straw combed down over straw, ragged at the foot.
pub fn haystack() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(13);
    b.with(beam_mat(WOOD));
    b.timber(v3(0.0, 1.8, 0.0), v3(0.05, 3.15, 0.02), 0.10);
    // Outline from the ground up.
    let rad = |y: f32| 1.52 * (1.0 - (y / 2.86).clamp(0.0, 1.0).powf(2.1)).max(0.0).sqrt() * smoothstep(-0.9, 0.5, y);
    let at = |a: f32, y: f32, out: f32| v3(a.sin() * (rad(y) + out), y, a.cos() * (rad(y) + out));
    b.with(gold(0.84));
    let mut prof: Vec<(f32, f32)> = (0..=12).map(|i| -0.3 + i as f32 * 0.262).map(|y| (rad(y), y)).collect();
    prof.push((0.0, 2.88));
    b.lathe(&prof, 28, false);
    // Row over row from the foot up, so that the upper ones lie on top.
    for j in 0..11 {
        let y = 0.34 + 0.24 * j as f32;
        let n = (rad(y - 0.2).max(0.3) * 24.0) as i32;
        for i in 0..n {
            let a = (i as f32 + r.s() * 0.6) / n as f32 * TAU;
            let y1 = (y + r.s() * 0.10).min(2.84);
            let l = r.range(0.34, 0.66);
            let lean = r.s() * 0.10;
            let lift = 0.022 + 0.004 * (j % 3) as f32;
            let q = [at(a, y1, lift * 0.4), at(a + lean * 0.5, y1 - l * 0.5, lift), at(a + lean, (y1 - l).max(-0.05), lift + r.range(0.0, 0.05))];
            let n = v3(a.sin(), 0.35 + 0.4 * smoothstep(1.4, 2.8, y1), a.cos()).normalize();
            b.with(gold(*r.pick(&STRAW)));
            stroke(&mut b, q, n, r.range(0.022, 0.050));
        }
    }
    // The foot frays.
    for i in 0..40 {
        let a = (i as f32 + r.s() * 0.4) / 40.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        b.with(gold(STRAW[(i % 4) as usize]));
        b.tuft(at(a, 0.22, 0.0), (o * 0.9 - Vec3::Y * 0.6 + r.unit3() * 0.3).normalize(), Vec3::Y, r.range(0.20, 0.36), 0.026, -0.2);
    }
    // A cap of straw tied round the pole.
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        b.with(gold(if i % 3 == 0 { 1.2 } else { 1.0 }));
        b.tuft(Vec3::Y * 2.98 + o * 0.03, (o * 0.62 - Vec3::Y).normalize(), o, r.range(0.55, 0.75), 0.085, 0.08);
    }
    b.with(paint(0x9a5a2c));
    b.lathe(&[(0.10, 2.80), (0.15, 2.83), (0.13, 2.90), (0.08, 2.92)], 10, true);
    b.finish()
}

/// Trestle table outside the inn with two benches and what is left of a good evening.
pub fn inn_table(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.with(plank_mat(WOOD));
    for k in 0..4 {
        b.cube(v3(0.0, 0.76, -0.33 + 0.22 * k as f32), v3(0.95, 0.03, 0.105), 0.010);
    }
    for z in [-0.80f32, 0.80] {
        b.cube(v3(0.0, 0.44, z), v3(0.92, 0.03, 0.15), 0.012);
    }
    b.with(beam_mat(TIMBER));
    for x in [-0.68f32, 0.68] {
        for s in [-1.0f32, 1.0] {
            b.timber(v3(x, 0.0, s * 0.42), v3(x, 0.74, -s * 0.18), 0.075);
            b.timber(v3(x, 0.0, s * 0.80), v3(x, 0.42, s * 0.80), 0.085);
        }
        b.timber(v3(x, 0.40, -0.92), v3(x, 0.40, 0.92), 0.06);
    }
    let top = 0.79;
    for k in 0..4 {
        let at = v3(-0.66 + 0.42 * k as f32 + r.s() * 0.08, top, if k % 2 == 0 { -0.18 } else { 0.20 });
        b.at(at, turn(r.f() * TAU));
        b.with(plank_mat(0xb07a48));
        b.lathe(&[(0.052, 0.0), (0.056, 0.125)], 10, true);
        b.with(brass());
        for y in [0.022f32, 0.100] {
            b.lathe(&[(0.054, y - 0.008), (0.060, y - 0.007), (0.060, y + 0.007), (0.054, y + 0.008)], 10, true);
        }
        b.tube(&[v3(0.05, 0.10, 0.0), v3(0.098, 0.090, 0.0), v3(0.098, 0.040, 0.0), v3(0.05, 0.028, 0.0)], &[0.010; 4], 5, 1.0, Vec3::Z, true);
        b.with(paint(0xfff6e0));
        for (x, z, q) in [(0.0f32, 0.0f32, 0.046f32), (0.026, 0.014, 0.030), (-0.022, 0.020, 0.032)] {
            b.blob(1, |d| v3(x, 0.128, z) + d * v3(q, q * 0.7, q));
        }
        b.pop();
    }
    b.at(v3(0.22, top, -0.02), Quat::IDENTITY);
    b.with(paint(0xf3ead6));
    b.lathe(&[(0.08, 0.0), (0.150, 0.022), (0.146, 0.026), (0.0, 0.012)], 16, false);
    b.with(Mat::hex(0xd89244, layer::NONE, 0.7));
    b.blob(2, |d| v3(0.0, 0.055, 0.0) + d * v3(0.105, 0.055, 0.065));
    b.pop();
    b.at(v3(-0.10, top, 0.02), Quat::IDENTITY);
    b.with(iron());
    b.lathe(&[(0.05, 0.0), (0.045, 0.014), (0.012, 0.020), (0.012, 0.05)], 10, false);
    b.with(paint(0xfff1d0));
    b.cylinder(v3(0.0, 0.05, 0.0), v3(0.0, 0.14, 0.0), 0.016, 0.015, 8, true);
    b.with(Mat { emissive: 6.0, ..Mat::hex(0xffb24a, layer::LAMP, 0.5) });
    b.tuft(v3(0.0, 0.142, 0.0), Vec3::Y, Vec3::Z, 0.045, 0.010, 0.0);
    b.pop();
    b.finish()
}

/// A run of clipped hedge along X.
pub fn hedge(len: f32, seed: u64) -> Model {
    let n = (len / 0.62).round() as i32;
    let mut r = Rng::new(seed);
    let masses: Vec<_> = (0..n).map(|i| ((i as f32 + 0.5) / n as f32 * len - len * 0.5, 0.42 + r.s() * 0.05, r.s() * 0.05, 0.50 + r.f() * 0.07)).collect();
    let mut m = crate::foliage::shrub("hedge", leaf::BUSH, Vec3::new(0.030, 0.110, 0.055), &masses, 170.0, seed);
    m.name = "hedge";
    m
}

/// Flat stones leading to a door, 0 to `n`, along -Z from the origin.
pub fn stepping_stones(n: i32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(31);
    for i in 0..n {
        let p = v3(r.s() * 0.16, 0.0, -(i as f32) * 0.78);
        let k = 7;
        let a0 = r.f() * TAU;
        let o: Vec<Vec2> = (0..k)
            .map(|j| {
                let a = -(a0 + (j as f32 + r.s() * 0.22) / k as f32 * TAU);
                let (rx, rz) = (r.range(0.38, 0.48), r.range(0.28, 0.35));
                v2(a.cos() * rx, a.sin() * rz)
            })
            .collect();
        b.with(Mat::hex(0xd6cfc2, layer::ROCK, 0.9).tint(r.range(1.6, 2.0)));
        b.at(p, Quat::IDENTITY);
        b.prism_up(&o, -0.4, 0.055);
        b.pop();
    }
    b.finish()
}

/// A bed of herbs or flowers in a low frame, 2.4 by 1.1 m.
pub fn flower_bed(seed: u64) -> Model {
    let mut s = Site::new();
    let mut r = Rng::new(seed);
    s.b.with(stone_mat(LIGHT_STONE));
    for (c, h) in [(v3(0.0, 0.05, 0.55), v3(1.25, 0.15, 0.07)), (v3(0.0, 0.05, -0.55), v3(1.25, 0.15, 0.07)), (v3(1.2, 0.05, 0.0), v3(0.07, 0.15, 0.5)), (v3(-1.2, 0.05, 0.0), v3(0.07, 0.15, 0.5))] {
        s.b.cube(c, h, 0.02);
    }
    s.b.with(paint(0x6b4a33));
    s.b.quad(v3(-1.2, 0.13, 0.5), v3(1.2, 0.13, 0.5), v3(1.2, 0.13, -0.5), v3(-1.2, 0.13, -0.5));
    let masses: Vec<_> = (0..10).map(|i| (-1.0 + (i % 5) as f32 * 0.5 + r.s() * 0.08, 0.24 + r.f() * 0.08, if i < 5 { -0.25 } else { 0.25 }, r.range(0.24, 0.31))).collect();
    s.plant(leaf::BUSH, 0x2f6a34, &masses, seed);
    let tones = [[0xff5a4au32, 0xffd24a, 0xffffff], [0xff8fb8, 0xffffff, 0xb48cff], [0x6fa8ff, 0xffffff, 0xffe27a]][(seed % 3) as usize];
    for i in 0..46 {
        let m = masses[r.below(10)];
        let d = v3(r.s(), 0.65 + r.f() * 0.6, r.s()).normalize();
        s.b.at(v3(m.0, m.1, m.2) + d * v3(m.3, m.3 * 0.82, m.3) * 1.06, rot_between(Vec3::Z, d) * Quat::from_rotation_z(r.f() * TAU));
        let k = r.range(0.05, 0.075);
        s.b.with(paint(tones[i % 3]).model(model::FOLIAGE));
        let star: Vec<Vec3> = (0..10).map(|j| (j as f32 / 10.0 * TAU, if j % 2 == 0 { k } else { k * 0.62 })).map(|(a, q)| v3(a.cos() * q, a.sin() * q, 0.0)).collect();
        s.b.facet(&star, Vec3::Z);
        s.b.with(paint(0xffe9a0).model(model::FOLIAGE));
        s.b.facet(&(0..5).map(|j| j as f32 / 5.0 * TAU).map(|a| v3(a.cos() * k * 0.3, a.sin() * k * 0.3, 0.008)).collect::<Vec<_>>(), Vec3::Z);
        s.b.pop();
    }
    s.finish("flower bed", 120.0).model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Part;

    #[test]
    fn everything_in_the_square_is_sound() {
        let solid = |m: Mesh| Part::solid(m);
        let first = |m: Model| m.lods.into_iter().next().expect("one level").0;
        let all: Vec<(&str, Part, usize)> = vec![
            ("fountain", solid(fountain()), 26_000),
            ("greens", first(stall(Trade::Greens)), 16_000),
            ("trinkets", first(stall(Trade::Trinkets)), 12_000),
            ("bread", first(stall(Trade::Bread)), 12_000),
            ("lamp", solid(lamp_post(true)), 2_500),
            ("gate", first(gate_arch()), 16_000),
            ("mill", first(windmill_tower()), 14_000),
            ("sails", solid(windmill_sails()), 3_000),
            ("forge", first(forge()), 14_000),
            ("rack", solid(weapon_rack()), 2_500),
            ("waystone", solid(waystone()), 4_000),
            ("well", solid(well()), 5_000),
            ("cart", solid(cart()), 8_000),
            ("bale", solid(hay_bale()), 5_000),
            ("stack", solid(haystack()), 6_000),
            ("bed", first(flower_bed(3)), 4_000),
            ("table", solid(inn_table(3)), 4_000),
            ("stones", solid(stepping_stones(5)), 400),
            ("bridge", solid(crate::built::stone_bridge(24.0, 5.0, 1.6)), 22_000),
            ("boat", solid(crate::built::rowboat()), 4_000),
        ];
        for (name, part, most) in all {
            let n = part.solid.tris() + part.leafy.tris();
            println!("{name}: {n} triangles");
            assert!(part.solid.verts.iter().chain(&part.leafy.verts).all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{name} has a hole in its numbers");
            assert!(n < most, "{name}: {n} triangles");
        }
    }
}
