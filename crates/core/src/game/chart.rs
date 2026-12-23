//! The map, drawn with ink on paper. Claude keeps it.

use super::command::SHEET;
use crate::math::*;
use crate::terrain::{paths, place};
use crate::world::{in_crypt, World};
use glam::{Vec2, Vec3};

const PAPER: Vec3 = Vec3::new(0.925, 0.895, 0.835);
const INK: Vec3 = Vec3::new(0.27, 0.21, 0.17);

/// The picture, `n` by `n` pixels of RGBA.
pub fn chart(w: &World, n: usize) -> Vec<u8> {
    let (corner, side) = SHEET;
    let px = side / n as f32;
    let at = |i: f32, j: f32| corner + Vec2::new(i, j) * px;
    let t = &w.terrain;
    // Heights once, with a border for slopes.
    let m = n + 2;
    let hs: Vec<f32> = (0..m * m)
        .map(|k| {
            let p = at((k % m) as f32 - 1.0, (k / m) as f32 - 1.0);
            t.height(p.x, p.y)
        })
        .collect();
    let h = |i: usize, j: usize| hs[(j + 1) * m + i + 1];
    let mut img = vec![Vec3::ZERO; n * n];
    for j in 0..n {
        for i in 0..n {
            let y = h(i, j);
            let k = (j + 1) * m + i + 1;
            let g = Vec2::new(hs[k + 1] - hs[k - 1], hs[k + m] - hs[k - m]) / (2.0 * px);
            let p = at(i as f32, j as f32);
            let grain = 0.018 * noise2(p.x * 0.21, p.y * 0.21, 5) + 0.012 * (hash01(i as i32, j as i32, 3) - 0.5) + 0.03 * noise2(p.x * 0.006, p.y * 0.006, 8);
            let mut c = PAPER * (1.0 + grain);
            if y < 0.0 {
                // Water: a wash, with lines that follow the shore.
                c = c.lerp(Vec3::new(0.60, 0.70, 0.72), 0.72 + 0.12 * saturate(-y / 9.0));
                let near = smoothstep(3.2, 0.0, -y);
                let line = (-y * 2.1).fract();
                c = c.lerp(Vec3::new(0.33, 0.44, 0.48), 0.38 * near * smoothstep(0.16, 0.05, line));
            } else {
                // Light from the north-west, like on every map.
                let shade = (g.dot(Vec2::new(0.70, 0.71)) * 1.25).clamp(-0.9, 0.9);
                c = c.lerp(if shade > 0.0 { Vec3::splat(0.99) } else { Vec3::new(0.42, 0.34, 0.27) }, (shade.abs() * 0.42).min(0.5));
                c = c.lerp(Vec3::new(0.74, 0.76, 0.60), 0.32 * smoothstep(0.15, 0.6, t.forest_at(p)));
                let steep = g.length();
                let step = 8.0;
                let off = (y / step - (y / step).round()).abs() * step / steep.max(0.02);
                let every = (y / step).round() as i32 % 5 == 0;
                c = c.lerp(INK, smoothstep(if every { 1.5 } else { 1.0 }, 0.2, off / px) * if every { 0.34 } else { 0.17 });
            }
            // The shore itself.
            let wet = |a: usize, b: usize| h(a.min(n - 1), b.min(n - 1)) < 0.0;
            if wet(i, j) != wet(i + 1, j) || wet(i, j) != wet(i, j + 1) {
                c = c.lerp(INK, 0.62);
            }
            img[j * n + i] = c;
        }
    }
    let mut dot = |p: Vec2, r: f32, c: Vec3, a: f32| {
        let q = (p - corner) / px;
        let r = r / px;
        for j in (q.y - r - 1.0).max(0.0) as usize..((q.y + r + 2.0).max(0.0) as usize).min(n) {
            for i in (q.x - r - 1.0).max(0.0) as usize..((q.x + r + 2.0).max(0.0) as usize).min(n) {
                let d = Vec2::new(i as f32, j as f32).distance(q);
                let k = saturate(r - d + 0.5) * a;
                let o = &mut img[j * n + i];
                *o = o.lerp(c, k);
            }
        }
    };
    // Trees, one mark for many.
    let mut rng = Rng::new(31);
    let cell = 15.0;
    for a in 0..(side / cell) as i32 {
        for b in 0..(side / cell) as i32 {
            let p = corner + (Vec2::new(b as f32, a as f32) + Vec2::new(rng.f(), rng.f())) * cell;
            let y = t.height(p.x, p.y);
            if y > 0.6 && y < 150.0 && t.forest_at(p) > 0.28 + 0.3 * rng.f() && p.distance(place::VILLAGE) > 70.0 {
                let s = rng.range(3.0, 4.4);
                for k in 0..7 {
                    let f = k as f32 / 6.0;
                    dot(p + Vec2::new(0.0, (f - 0.7) * s * 1.9), 0.5 + f * s * 0.42, Vec3::new(0.34, 0.38, 0.27), 0.42);
                }
                dot(p + Vec2::new(0.0, s * 0.95), 0.9, INK, 0.5);
            }
        }
    }
    // Roads: dashes.
    for r in paths() {
        let mut run = 0.0;
        for s in r.pts.windows(2) {
            let l = s[0].distance(s[1]);
            let mut d = 0.0;
            while d < l {
                let p = s[0].lerp(s[1], d / l);
                if (run + d) % 13.0 < 8.5 {
                    dot(p, 1.7, INK, 0.55);
                }
                d += 0.9;
            }
            run += l;
        }
    }
    // Everything with walls.
    for b in w.walls.iter().filter(|b| !in_crypt(Vec3::new(b.c.x, 0.0, b.c.y))) {
        if b.half.max_element() < 0.7 {
            continue;
        }
        let y = b.x.perp();
        let step = px * 0.6;
        let (ni, nj) = ((b.half.x / step).ceil() as i32, (b.half.y / step).ceil() as i32);
        for i in -ni..=ni {
            for j in -nj..=nj {
                let q = b.c + b.x * (i as f32 * step).clamp(-b.half.x, b.half.x) + y * (j as f32 * step).clamp(-b.half.y, b.half.y);
                dot(q, px * 0.62, Vec3::new(0.38, 0.27, 0.21), 0.75);
            }
        }
    }
    // Paper darkens towards its edge.
    img.iter()
        .enumerate()
        .flat_map(|(k, c)| {
            let q = Vec2::new((k % n) as f32, (k / n) as f32) / n as f32 * 2.0 - 1.0;
            let e = smoothstep(0.82, 1.05, q.abs().max_element() + 0.05 * noise2(q.x * 7.0, q.y * 7.0, 9));
            let c = c.lerp(Vec3::new(0.70, 0.60, 0.48), 0.55 * e);
            [unorm8(c.x), unorm8(c.y), unorm8(c.z), 255]
        })
        .collect()
}
