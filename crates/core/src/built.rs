//! One-off structures and set dressing. Fronts face +Z unless noted.

use crate::foliage::boulder;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.9).model(model::FOLIAGE).tint(1.5)
}

pub fn anvil() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0x6d543a, layer::BARK, 0.95).tint(1.4));
    b.lathe(&[(0.34, -0.1), (0.31, 0.52)], 12, false);
    b.with(beam_mat(0x9a7a52));
    b.disc(0.52, 0.31, 12, true);
    b.with(Mat { metal: 1.0, ..Mat::hex(0x5b5d62, layer::METAL, 0.42) });
    b.cube(v3(0.0, 0.56, 0.0), v3(0.21, 0.05, 0.14), 0.015);
    b.cube(v3(0.0, 0.66, 0.0), v3(0.11, 0.07, 0.085), 0.02);
    b.cube(v3(0.02, 0.80, 0.0), v3(0.27, 0.075, 0.105), 0.015);
    b.tube(&[v3(-0.22, 0.81, 0.0), v3(-0.40, 0.825, 0.0), v3(-0.54, 0.85, 0.0)], &[0.078, 0.055, 0.012], 8, 1.0, Vec3::Y, true);
    b.finish()
}

/// How far a string of lanterns hangs through, in lengths of it.
pub const SAG: f32 = 0.055;
/// Height of the poles that hold them.
pub const POLE: f32 = 6.4;

/// A string of paper lanterns between two points, in world directions from `a`.
pub fn lantern_string(span: Vec3, n: u32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let at = |t: f32| span * t - Vec3::Y * (4.0 * t * (1.0 - t)) * span.length() * SAG;
    let pts: Vec<Vec3> = (0..=20).map(|i| at(i as f32 / 20.0)).collect();
    b.with(Mat::hex(0x2a2420, layer::NONE, 0.9));
    b.tube(&pts, &[0.012; 21], 4, 1.0, Vec3::Y, false);
    for i in 1..n {
        let p = at(i as f32 / n as f32);
        let c = *r.pick(&[0xffb24au32, 0xff7f45, 0xffd05a, 0xf4583a]);
        b.at(p, Quat::from_rotation_y(r.f() * TAU));
        b.paper_lantern(r.range(0.34, 0.46), c, 5.5);
        b.pop();
    }
    b.finish()
}

/// Height of a humpback deck, `t` from 0 to 1.
pub fn hump(t: f32) -> f32 {
    // The sine of a half turn is a hair below zero in floats, and has no root there.
    (t * PI).sin().max(0.0).powf(0.8)
}

/// Stone bridge along X, `len` long, rising by `rise` in the middle.
pub fn stone_bridge(len: f32, width: f32, rise: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(31);
    let n = 28;
    let top = |t: f32| hump(t) * rise;
    let a = len * 0.36;
    let low = |x: f32| if x.abs() < a { -2.6 + (rise + 2.05) * (1.0 - (x / a).powi(2)).max(0.0).sqrt() } else { -5.0 };
    let hw = width / 2.0;
    // ---- The way over it: rows of setts, laid across, each a little different.
    let grey = |k: f32| Mat::hex(0xbcb1a0, layer::NONE, 0.92).tint(k);
    let rows = (len / 0.40).round() as i32;
    let over = |x: f32| top((x / len + 0.5).clamp(0.0, 1.0));
    for i in 0..rows {
        let (x0, x1) = (lerp(-0.5, 0.5, i as f32 / rows as f32) * len, lerp(-0.5, 0.5, (i + 1) as f32 / rows as f32) * len);
        b.with(grey(0.50));
        b.quad(v3(x0, over(x0) - 0.03, hw), v3(x1, over(x1) - 0.03, hw), v3(x1, over(x1) - 0.03, -hw), v3(x0, over(x0) - 0.03, -hw));
        let up = v3(over(x0) - over(x1), x1 - x0, 0.0).normalize();
        let mut z = -hw + 0.16 - r.f() * 0.18;
        while z < hw - 0.18 {
            let wide = r.range(0.32, 0.62);
            let (z0, z1) = (z.max(-hw + 0.17), (z + wide).min(hw - 0.17));
            z += wide;
            if z1 - z0 < 0.10 {
                continue;
            }
            let tone = *r.pick(&[0.80f32, 0.88, 0.95, 0.95, 1.02, 1.10]);
            b.with(if r.chance(0.05) { Mat::hex(0xa9a88e, layer::NONE, 0.92).tint(tone) } else { grey(tone) });
            let gap = 0.016;
            let sink = r.f() * 0.012;
            let lay = |x: f32, z: f32, h: f32| v3(x, over(x) + h - sink, z);
            let outer = [lay(x0 + gap, z1 - gap, -0.028), lay(x1 - gap, z1 - gap, -0.028), lay(x1 - gap, z0 + gap, -0.028), lay(x0 + gap, z0 + gap, -0.028)];
            let k = 0.034;
            let inner = [lay(x0 + k + r.f() * 0.02, z1 - k, 0.0), lay(x1 - k, z1 - k - r.f() * 0.02, 0.0), lay(x1 - k - r.f() * 0.02, z0 + k, 0.0), lay(x0 + k, z0 + k + r.f() * 0.02, 0.0)];
            let id = inner.map(|p| b.vert(p, up, Vec2::new(p.x, p.z)));
            b.quad_idx(id[0], id[1], id[2], id[3]);
            for e in 0..4 {
                let f = (e + 1) % 4;
                b.quad(outer[e], outer[f], inner[f], inner[e]);
            }
        }
    }
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (x0, x1) = ((t0 - 0.5) * len, (t1 - 0.5) * len);
        let (y0, y1) = (top(t0), top(t1));
        let (l0, l1) = (low(x0), low(x1));
        for s in [1.0f32, -1.0] {
            // The courses of the wall lie level, whatever the arch does.
            b.with(stone_mat(STONE));
            let z = s * (hw + 0.25);
            let id = [v3(x0, l0, z), v3(x1, l1, z), v3(x1, y1 + 0.1, z), v3(x0, y0 + 0.1, z)].map(|p| b.vert(p, Vec3::Z * s, Vec2::new(p.x * s, p.y)));
            if s > 0.0 {
                b.quad_idx(id[0], id[1], id[2], id[3]);
            } else {
                b.quad_idx(id[1], id[0], id[3], id[2]);
            }
            // Parapet.
            b.with(stone_mat(0xbdb4a4));
            let up = v3(0.0, 0.42, s * hw);
            b.beam(v3(x0, y0, 0.0) + up, v3(x1 + 0.02, y1, 0.0) + up, 0.42, 0.86, Vec3::Y, 0.0);
        }
        b.with(stone_mat(0x8d857a));
        b.ao = 0.5;
        b.quad(v3(x0, l0, -hw - 0.25), v3(x1, l1, -hw - 0.25), v3(x1, l1, hw + 0.25), v3(x0, l0, hw + 0.25));
        b.ao = 1.0;
    }
    // Coping: slabs with a joint between them.
    let slabs = (len / 0.95).round() as i32;
    for i in 0..slabs {
        let (x0, x1) = (lerp(-0.5, 0.5, i as f32 / slabs as f32) * len, lerp(-0.5, 0.5, (i + 1) as f32 / slabs as f32) * len);
        for s in [-1.0f32, 1.0] {
            b.with(Mat::hex(0xc9bfae, layer::NONE, 0.9).tint(r.range(0.86, 1.06)));
            let up = v3(0.0, 0.92, s * hw);
            b.beam(v3(x0 + 0.012, over(x0), 0.0) + up, v3(x1 - 0.012, over(x1), 0.0) + up, 0.56, 0.15, Vec3::Y, 0.03);
        }
    }
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let p = v3(sx * len * 0.5, 0.0, sz * hw);
            b.with(stone_mat(STONE));
            b.cube(p + v3(0.0, 0.2, 0.0), v3(0.42, 1.3, 0.42), 0.04);
            b.with(stone_mat(0xa09789));
            b.cube(p + v3(0.0, 1.56, 0.0), v3(0.52, 0.09, 0.52), 0.03);
            b.at(p + v3(0.0, 2.12, 0.0), Quat::IDENTITY);
            b.lantern(1.05, 18.0);
            b.pop();
        }
    }
    // Arch stones, long and short in turn, and a keystone, on both faces.
    let up = rise + 2.05;
    let on = |a: f32| v3(a.cos() * len * 0.36, -2.6 + up * a.sin(), 0.0);
    // Even steps along the curve, not in angle.
    let fine: Vec<Vec3> = (0..=400).map(|i| on(i as f32 / 400.0 * PI)).collect();
    let mut run = vec![0.0f32];
    for w in fine.windows(2) {
        run.push(run[run.len() - 1] + w[0].distance(w[1]));
    }
    let whole = run[run.len() - 1];
    let along = |d: f32| {
        let i = run.partition_point(|x| *x < d).clamp(1, run.len() - 1);
        fine[i - 1].lerp(fine[i], (d - run[i - 1]) / (run[i] - run[i - 1]).max(1e-5))
    };
    let m = ((whole / 0.50) as i32) | 1;
    for i in 0..m {
        let (p, q) = (along(i as f32 / m as f32 * whole), along((i + 1) as f32 / m as f32 * whole));
        let mid = (p + q) * 0.5;
        let d = (q - p).normalize();
        let key = i == m / 2;
        let out = v3(d.y, -d.x, 0.0);
        for s in [-1.0f32, 1.0] {
            let h = if key { 0.78 } else if i % 2 == 0 { 0.60 } else { 0.46 };
            b.with(Mat::hex(if key { 0xf0e6d2 } else { 0xd6cbb8 }, layer::NONE, 0.88).tint(if key { 1.0 } else { r.range(0.82, 1.04) }));
            let c = mid + out * h * 0.5 + Vec3::Z * s * (hw + 0.25);
            let l = p.distance(q) * 0.5 - 0.014;
            b.beam(c - d * l, c + d * l, if key { 0.32 } else { 0.20 }, h, out, 0.035);
        }
    }
    b.finish()
}

/// Plank bridge along X with rope rails.
pub fn wood_bridge(len: f32, width: f32, rise: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(12);
    let y = |x: f32| hump(x / len + 0.5) * rise;
    let n = (len / 0.27) as i32;
    for i in 0..n {
        let x = -len / 2.0 + (i as f32 + 0.5) * len / n as f32;
        b.with(plank_mat(0xb58a5c).tint(r.range(0.82, 1.12)));
        b.cube(v3(x, y(x) - 0.035 + r.s() * 0.008, r.s() * 0.04), v3(0.122, 0.035, width / 2.0 + r.f() * 0.06), 0.008);
    }
    let m = 10;
    for s in [-1.0f32, 1.0] {
        b.with(beam_mat(0x8a6040));
        for i in 0..m {
            let (x0, x1) = (-len / 2.0 + len * i as f32 / m as f32, -len / 2.0 + len * (i + 1) as f32 / m as f32);
            b.timber(v3(x0, y(x0) - 0.18, s * width * 0.36), v3(x1, y(x1) - 0.18, s * width * 0.36), 0.2);
        }
        for i in 0..=4 {
            let x = -len / 2.0 + len * i as f32 / 4.0;
            let end = i == 0 || i == 4;
            let top = if end { 2.05 } else { 1.12 };
            b.with(beam_mat(0x9c6c42));
            b.cylinder(v3(x, y(x) - 2.6, s * width * 0.5), v3(x, y(x) + top, s * width * 0.5), 0.10, 0.085, 8, true);
            // Rope round the head of each post, and a red cap on it.
            b.with(Mat::hex(0xf0e0b8, layer::NONE, 0.9));
            for k in 0..4 {
                b.cylinder(v3(x, y(x) + 0.80 + 0.055 * k as f32, s * width * 0.5), v3(x, y(x) + 0.845 + 0.055 * k as f32, s * width * 0.5), 0.118, 0.118, 8, true);
            }
            b.with(Mat::hex(0xd8432f, layer::NONE, 0.8));
            b.cylinder(v3(x, y(x) + top, s * width * 0.5), v3(x, y(x) + top + 0.12, s * width * 0.5), 0.125, 0.02, 8, true);
            if end {
                let o = if i == 0 { -1.0f32 } else { 1.0 };
                b.with(beam_mat(0x8a6040));
                b.beam(v3(x, y(x) + 1.88, s * width * 0.5), v3(x + o * 0.42, y(x) + 1.95, s * width * 0.5), 0.06, 0.06, Vec3::Y, 0.0);
                b.at(v3(x + o * 0.38, y(x) + 1.92, s * width * 0.5), Quat::IDENTITY);
                b.paper_lantern(0.34, 0xffb24a, 6.0);
                b.pop();
            }
        }
        b.with(Mat::hex(0xf0e0b8, layer::NONE, 0.9));
        for i in 0..4 {
            let f = |t: f32| {
                let x = -len / 2.0 + len * (i as f32 + t) / 4.0;
                v3(x, lerp(y(-len / 2.0 + len * i as f32 / 4.0), y(-len / 2.0 + len * (i + 1) as f32 / 4.0), t) + 0.98 - 0.22 * (t * PI).sin(), s * width * 0.5)
            };
            let pts: Vec<Vec3> = (0..=8).map(|k| f(k as f32 / 8.0)).collect();
            b.tube(&pts, &[0.036; 9], 5, 1.0, Vec3::Y, false);
            let low: Vec<Vec3> = pts.iter().map(|p| *p - Vec3::Y * 0.42).collect();
            b.tube(&low, &[0.028; 9], 5, 1.0, Vec3::Y, false);
        }
    }
    b.finish()
}

/// How much wider the pier is at its head, and how long that part is.
pub const HEAD: (f32, f32) = (2.45, 6.0);

/// Pier along +X from the origin; the deck is at y = 0, with steps down to the land at -X.
pub fn pier(len: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(31);
    let wood = [0xb58a5c, 0xa67c50, 0xc29a6c];
    let n = (len / 0.27) as i32;
    let half = |x: f32| if x > len - HEAD.1 { HEAD.0 } else { 1.38 };
    for i in 0..n {
        let x = (i as f32 + 0.5) * len / n as f32;
        b.with(plank_mat(*r.pick(&wood)).tint(r.range(0.90, 1.08)));
        b.cube(v3(x, -0.035 + r.s() * 0.008, r.s() * 0.05), v3(0.122, 0.035, half(x) + r.f() * 0.08), 0.008);
    }
    b.with(beam_mat(0x7a5438));
    for s in [-1.0f32, 1.0] {
        b.timber(v3(0.0, -0.17, s * 1.1), v3(len, -0.17, s * 1.1), 0.18);
        b.timber(v3(len - HEAD.1 + 0.1, -0.17, s * 2.1), v3(len, -0.17, s * 2.1), 0.18);
    }
    for i in 0..3 {
        b.with(plank_mat(wood[i]).tint(0.95));
        b.cube(v3(-0.22 - 0.36 * i as f32, -0.24 - 0.22 * i as f32, 0.0), v3(0.20, 0.10, 1.25), 0.01);
    }
    let post = |b: &mut Builder, x: f32, z: f32, top: f32| {
        b.with(beam_mat(0x8a6040));
        b.cylinder(v3(x, -4.5, z), v3(x, top, z), 0.15, 0.125, 9, true);
        if top > 0.3 {
            b.with(Mat::hex(0xf0e0b8, layer::NONE, 0.9));
            for k in 0..5 {
                b.cylinder(v3(x, top - 0.42 + 0.055 * k as f32, z), v3(x, top - 0.375 + 0.055 * k as f32, z), 0.158, 0.158, 9, true);
            }
            b.with(Mat::hex(0xfff4e0, layer::NONE, 0.8));
            b.cylinder(v3(x, top, z), v3(x, top + 0.05, z), 0.15, 0.08, 9, true);
        }
    };
    let m = ((len - HEAD.1) / 3.6) as i32;
    for i in 0..=m {
        let x = 0.3 + (len - HEAD.1 - 0.9) * i as f32 / m as f32;
        for s in [-1.0f32, 1.0] {
            post(&mut b, x, s * 1.36, if i % 2 == 0 { 0.95 } else { 0.06 });
        }
    }
    for x in [len - HEAD.1 + 0.25, len - 0.3] {
        for s in [-1.0f32, 1.0] {
            post(&mut b, x, s * 2.42, 1.05);
        }
    }
    // A ring of rope to tie boats to, and a coil of it.
    for (x, z, rad, k) in [(len - 5.0, -1.95, 0.30, 4), (len - 0.75, 1.75, 0.24, 3)] {
        b.with(Mat::hex(0xe8d29a, layer::NONE, 0.9));
        for j in 0..k {
            let q = rad * (1.0 - 0.07 * j as f32);
            let pts: Vec<Vec3> = (0..=14).map(|i| i as f32 / 14.0 * TAU).map(|a| v3(x + a.cos() * q, 0.045 + 0.075 * j as f32, z + a.sin() * q)).collect();
            b.tube(&pts, &[0.045; 15], 5, 1.0, Vec3::Y, false);
        }
    }
    // Nets drying on a rack.
    let (x0, x1, z) = (len - 4.6, len - 1.9, 2.0);
    b.with(beam_mat(0x9c6c42));
    for x in [x0, x1] {
        b.timber(v3(x, 0.0, z - 0.30), v3(x, 1.75, z), 0.07);
        b.timber(v3(x, 0.0, z + 0.30), v3(x, 1.75, z), 0.07);
    }
    b.timber(v3(x0 - 0.2, 1.70, z), v3(x1 + 0.2, 1.70, z), 0.07);
    b.with(Mat::hex(0x5fa8b8, layer::NONE, 0.9));
    let net = |u: f32, v: f32| v3(lerp(x0 + 0.1, x1 - 0.1, u), 1.70 - v * (1.05 + 0.28 * (u * PI * 2.0).sin()), z - 0.10 - 0.22 * v);
    for k in 0..=9 {
        let u = k as f32 / 9.0;
        for j in 0..5 {
            let (v0, v1) = (j as f32 / 5.0, (j + 1) as f32 / 5.0);
            b.beam(net(u, v0), net(u, v1), 0.022, 0.012, Vec3::Z, 0.0);
            if k > 0 {
                b.beam(net(u - 1.0 / 9.0, v1), net(u, v1), 0.022, 0.012, Vec3::Z, 0.0);
            }
        }
    }
    for k in 0..5 {
        b.with(Mat::hex(if k % 2 == 0 { 0xf0704a } else { 0xfff0d8 }, layer::NONE, 0.8));
        let p = net((k as f32 + 0.5) / 5.0, 1.0);
        b.blob(1, |d| p + d * 0.085);
    }
    b.finish()
}

/// Height of the boards in a boat, which floats 16 cm deep in its own terms.
const FLOOR: f32 = -0.09;

pub fn rowboat() -> Mesh {
    let mut b = Builder::new();
    let n = 14;
    let m = 8;
    let sec = |i: i32, j: i32, inset: f32| {
        let u = i as f32 / n as f32 * 2.0 - 1.0;
        let w = (1.0 - u.abs().powf(2.4)).max(0.0) * 0.72 + 0.015;
        let a = (j as f32 / m as f32 - 0.5) * PI;
        let keel = -0.42 + 0.22 * u * u;
        let rim = 0.22 + 0.20 * u * u;
        let y = lerp(rim, keel, a.cos().max(0.0).powf(0.7));
        v3(u * 1.95 * (1.0 - inset * 0.04), y + inset * 0.05, a.sin() * w * (1.0 - inset * 0.07))
    };
    for (inset, flip) in [(0.0, false), (1.0, true)] {
        b.with(plank_mat(if flip { 0x8b6b47 } else { 0x3f6473 }));
        for i in 0..n {
            for j in 0..m {
                let q = [sec(i, j, inset), sec(i + 1, j, inset), sec(i + 1, j + 1, inset), sec(i, j + 1, inset)];
                if flip {
                    b.quad(q[0], q[1], q[2], q[3]);
                } else {
                    b.quad(q[3], q[2], q[1], q[0]);
                }
            }
        }
    }
    b.with(beam_mat(OAK));
    for x in [-0.8, 0.5] {
        b.cube(v3(x, 0.08, 0.0), v3(0.13, 0.025, 0.58), 0.008);
    }
    for s in [-1.0f32, 1.0] {
        let pts: Vec<Vec3> = (0..=n).map(|i| sec(i, if s > 0.0 { m } else { 0 }, 0.4) + Vec3::Y * 0.02).collect();
        b.tube(&pts, &vec![0.035; n as usize + 1], 6, 1.0, Vec3::Y, true);
    }
    // Boards over the bilge, dry above the water outside.
    b.with(plank_mat(0xa88458));
    let floor = |i: i32| {
        let u = i as f32 / n as f32 * 2.0 - 1.0;
        let w = (1.0 - u.abs().powf(2.4)).max(0.0) * 0.72 + 0.015;
        let (keel, rim) = (-0.42 + 0.22 * u * u, 0.22 + 0.20 * u * u);
        let c = ((rim - FLOOR) / (rim - keel)).clamp(0.0, 1.0).powf(1.0 / 0.7);
        (u * 1.90, (1.0 - c * c).max(0.0).sqrt() * w * 0.96)
    };
    for i in 1..n - 1 {
        let ((x0, z0), (x1, z1)) = (floor(i), floor(i + 1));
        let id = [v3(x0, FLOOR, z0), v3(x1, FLOOR, z1), v3(x1, FLOOR, -z1), v3(x0, FLOOR, -z0)].map(|p| b.vert(p, Vec3::Y, Vec2::new(p.x, p.z)));
        b.quad_idx(id[0], id[1], id[2], id[3]);
    }
    // Stem and stern post close the hull.
    b.with(beam_mat(OAK));
    for s in [-1.0f32, 1.0] {
        b.beam(v3(s * 1.93, -0.24, 0.0), v3(s * 1.97, 0.50, 0.0), 0.09, 0.09, Vec3::X, 0.015);
    }
    b.timber(v3(-1.0, 0.24, -0.5), v3(0.9, 0.30, 0.35), 0.045);
    b.finish()
}

/// Holds up the lantern strings over the square.
pub fn lantern_pole() -> Mesh {
    let mut b = Builder::new();
    b.with(beam_mat(DARK_OAK));
    b.timber(v3(0.0, -0.4, 0.0), v3(0.0, POLE + 0.1, 0.0), 0.14);
    b.with(brass());
    b.lathe(&[(0.0, POLE + 0.05), (0.10, POLE + 0.10), (0.12, POLE + 0.2), (0.0, POLE + 0.34)], 8, false);
    b.finish()
}

pub fn notice_board() -> Mesh {
    let mut b = Builder::new();
    b.with(beam_mat(DARK_OAK));
    for x in [-0.95, 0.95] {
        b.timber(v3(x, -0.3, 0.0), v3(x, 2.15, 0.0), 0.12);
    }
    b.with(plank_mat(OAK));
    b.cube(v3(0.0, 1.35, 0.0), v3(0.92, 0.55, 0.035), 0.01);
    let mut r = Rng::new(9);
    for i in 0..9 {
        let p = v3(-0.68 + (i % 5) as f32 * 0.33 + r.s() * 0.05, 1.55 - (i / 5) as f32 * 0.44 + r.s() * 0.06, 0.042 + 0.002 * i as f32);
        b.at(p, Quat::from_rotation_z(r.s() * 0.13));
        b.with(Mat::hex(*r.pick(&[0xeadfc2, 0xe2d2ab, 0xf0e8d5]), layer::NONE, 0.9));
        let (w, h) = (r.range(0.11, 0.15), r.range(0.13, 0.19));
        b.quad(v3(-w, -h, 0.0), v3(w, -h, 0.0), v3(w, h, 0.0), v3(-w, h, 0.0));
        b.with(Mat::hex(0x8d8063, layer::NONE, 0.9));
        for k in 0..4 {
            let y = h * 0.55 - k as f32 * h * 0.36;
            b.quad(v3(-w * 0.75, y - 0.006, 0.001), v3(w * r.range(0.2, 0.78), y - 0.006, 0.001), v3(w * 0.7, y + 0.006, 0.001), v3(-w * 0.75, y + 0.006, 0.001));
        }
        b.with(Mat::hex(0xb03a2e, layer::NONE, 0.4));
        b.blob(0, |q| v3(0.0, h * 0.86, 0.01) + q * 0.014);
        b.pop();
    }
    b.gable_roof(2.2, 0.6, 2.05, 0.32, 0.12, 0x8a4a34, plank_mat(OAK));
    b.finish()
}

pub fn woodpile() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(3);
    for row in 0..4 {
        for i in 0..(7 - row) {
            let c = v3((i as f32 - (6 - row) as f32 * 0.5) * 0.235, 0.12 + row as f32 * 0.205, 0.0);
            let l = r.range(0.42, 0.5);
            b.with(Mat::hex(0x6d543a, layer::BARK, 0.95).tint(1.5));
            b.cylinder(c - Vec3::Z * l, c + Vec3::Z * l, 0.115, 0.115, 9, false);
            b.with(beam_mat(0xb08d5f));
            b.cylinder(c - Vec3::Z * (l + 0.004), c + Vec3::Z * (l + 0.004), 0.108, 0.108, 9, true);
        }
    }
    b.finish()
}

// ---------------------------------------------------------------- Ruins

// ---------------------------------------------------------------- Camp and den

/// Sharpened trunks in a row along X, tied to two rails, with the odd trophy on top.
pub fn palisade(len: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new((len * 10.0) as u64);
    let n = (len / 0.33) as i32;
    for i in 0..n {
        let x = -len / 2.0 + (i as f32 + 0.5) * len / n as f32;
        let h = r.range(2.0, 2.9);
        let w = len / n as f32 * 0.5 + 0.012;
        b.at(v3(x, -0.4, r.s() * 0.06), Quat::from_rotation_z(r.s() * 0.045));
        b.with(beam_mat(*r.pick(&[0xa87848, 0x966a40, 0xb98a5a, 0x8f6040])));
        b.lathe(&[(w, 0.0), (w * 0.96, h)], 8, false);
        // The cut end is pale; some of them are painted.
        let paint = r.chance(0.18);
        b.with(Mat::hex(if paint { 0xc23b2e } else { 0xe2bd88 }, layer::NONE, 0.9));
        b.lathe(&[(w * 0.96, h), (0.0, h + 0.46)], 8, true);
        b.pop();
    }
    b.with(beam_mat(0xb98a5a));
    for y in [0.62, 1.55] {
        b.beam(v3(-len / 2.0 - 0.1, y, 0.20), v3(len / 2.0 + 0.1, y + r.s() * 0.05, 0.20), 0.09, 0.12, Vec3::Y, 0.012);
        b.with(Mat::hex(0xf0e0b8, layer::NONE, 0.9));
        for i in 0..(len / 1.2) as i32 {
            let x = -len / 2.0 + 0.6 + i as f32 * 1.2;
            for s in [-1.0f32, 1.0] {
                b.beam(v3(x - 0.10 * s, y - 0.12, 0.255), v3(x + 0.10 * s, y + 0.12, 0.255), 0.045, 0.03, Vec3::Z, 0.0);
            }
        }
        b.with(beam_mat(0xb98a5a));
    }
    b.finish()
}

pub fn bonfire() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(10);
    for i in 0..11 {
        let a = i as f32 / 11.0 * TAU;
        let mut m = boulder(&[(20 + i, 0.8, 1.0, [0.0; 3], 0.0)], 0xb0aab4, false, 0.06);
        m.verts.iter_mut().for_each(|v| v.pos = v.pos.map(|c| c * 0.2));
        b.mesh.append(&m, Mat4::from_translation(v3(a.cos() * 0.75, 0.05, a.sin() * 0.75)));
    }
    b.with(Mat::hex(0x2a211b, layer::BARK, 0.95).tint(1.2));
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU + r.s() * 0.2;
        b.cylinder(v3(a.cos() * 0.62, 0.05, a.sin() * 0.62), v3(-a.cos() * 0.08, 0.75, -a.sin() * 0.08), 0.075, 0.06, 7, true);
    }
    b.with(Mat::glow(0xff5a1a, 8.0));
    b.blob(1, |q| v3(0.0, 0.08, 0.0) + q * v3(0.38, 0.10, 0.38));
    b.finish()
}

pub fn totem() -> Mesh {
    let mut b = Builder::new();
    b.with(beam_mat(0xa87848));
    b.timber(v3(0.0, -0.4, 0.0), v3(0.0, 2.6, 0.0), 0.13);
    b.timber(v3(-0.55, 2.0, 0.0), v3(0.55, 2.05, 0.0), 0.09);
    let bone = Mat::hex(0xd8ccb0, layer::NONE, 0.7);
    b.with(bone);
    let c = v3(0.0, 2.55, 0.08);
    b.blob(2, |d| c + d * v3(0.17, 0.19, 0.21) + v3(0.0, -0.08 * (d.z.max(0.0)), 0.13 * d.z.max(0.0) * (1.0 - d.y.max(0.0))));
    b.with(Mat::hex(0x15100d, layer::NONE, 0.9));
    for s in [-1.0f32, 1.0] {
        b.blob(1, |d| c + v3(s * 0.075, 0.01, 0.19) + d * v3(0.045, 0.05, 0.03));
    }
    b.with(bone);
    for s in [-1.0f32, 1.0] {
        b.tube(&[c + v3(s * 0.13, 0.12, 0.0), c + v3(s * 0.34, 0.22, 0.02), c + v3(s * 0.42, 0.46, 0.08)], &[0.055, 0.042, 0.008], 7, 1.0, Vec3::Z, true);
    }
    b.with(cloth(0xb8382a));
    for s in [-1.0f32, 1.0] {
        let x = s * 0.40;
        b.quad(v3(x - 0.13, 1.25, 0.05), v3(x + 0.13, 1.32, 0.05), v3(x + 0.12, 2.0, 0.05), v3(x - 0.12, 2.0, 0.05));
        b.quad(v3(x + 0.13, 1.32, 0.045), v3(x - 0.13, 1.25, 0.045), v3(x - 0.12, 2.0, 0.045), v3(x + 0.12, 2.0, 0.045));
    }
    b.finish()
}

pub fn bones(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.with(Mat::hex(0xcfc3a8, layer::NONE, 0.8));
    for i in 0..6 {
        // Rib cage half sunk in the ground.
        let x = -0.5 + i as f32 * 0.19;
        for s in [-1.0f32, 1.0] {
            let k = 1.0 - (i as f32 - 2.5).abs() * 0.12;
            b.tube(&[v3(x, 0.05, 0.0), v3(x, 0.36 * k, s * 0.26 * k), v3(x + 0.03, 0.30 * k, s * 0.42 * k), v3(x + 0.04, 0.0, s * 0.40 * k)], &[0.028, 0.026, 0.022, 0.012], 6, 1.0, Vec3::X, true);
        }
    }
    b.tube(&[v3(-0.8, 0.04, 0.0), v3(0.0, 0.06, 0.02), v3(0.75, 0.03, 0.0)], &[0.045, 0.05, 0.035], 7, 1.0, Vec3::Y, true);
    for _ in 0..5 {
        let p = v3(r.s() * 1.3, 0.03, r.s() * 1.3);
        let a = r.f() * TAU;
        let d = v3(a.cos(), 0.05, a.sin()) * r.range(0.16, 0.30);
        b.tube(&[p - d, p - d * 0.8, p, p + d * 0.8, p + d], &[0.045, 0.024, 0.02, 0.024, 0.042], 6, 1.0, Vec3::Y, true);
    }
    b.finish()
}

// ---------------------------------------------------------------- Dungeon


