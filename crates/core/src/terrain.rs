//! The heightfield: shaped by noise, worn down by simulated rain, then cut and
//! levelled where the level design needs a lake, a river, roads and a village.
//!
//! +X is east, +Z is south. The water surface is y = 0 everywhere.

use crate::math::*;
use glam::{Vec2, Vec3};

/// World edge length in metres.
pub const WORLD: f32 = 4096.0;
/// Height samples per side.
pub const GRID: usize = 2048;
/// Metres between height samples.
pub const CELL: f32 = WORLD / GRID as f32;
/// Biome map samples per side.
pub const BIOME: usize = 1024;

const SEED: u32 = 7331;

/// Named places. The rest of the game refers to these rather than coordinates.
pub mod place {
    use glam::Vec2;
    pub const START: Vec2 = Vec2::new(-300.0, 330.0);
    pub const VILLAGE: Vec2 = Vec2::new(0.0, 20.0);
    pub const LAKE: Vec2 = Vec2::new(345.0, 70.0);
    pub const LAKE_RADII: Vec2 = Vec2::new(245.0, 175.0);
    pub const ISLAND: Vec2 = Vec2::new(300.0, 105.0);
    pub const FOREST: Vec2 = Vec2::new(-340.0, -250.0);
    pub const DEN: Vec2 = Vec2::new(-430.0, -330.0);
    pub const CAMP: Vec2 = Vec2::new(62.0, -262.0);
    pub const RUINS: Vec2 = Vec2::new(120.0, -480.0);
    pub const BRIDGE: Vec2 = Vec2::new(-8.0, -112.0);
    pub const MEADOW: Vec2 = Vec2::new(-150.0, 170.0);
    pub const SPIRE: Vec2 = Vec2::new(520.0, -1180.0);
    pub const FALLS: Vec2 = Vec2::new(-60.0, -660.0);
}

/// Ground height of the levelled places.
pub const VILLAGE_Y: f32 = 5.0;
pub const RUINS_Y: f32 = 44.0;

pub struct Path {
    pub pts: Vec<Vec2>,
    pub half_width: f32,
}

pub fn paths() -> Vec<Path> {
    let v = |a: &[(f32, f32)]| smooth_path(&a.iter().map(|p| Vec2::new(p.0, p.1)).collect::<Vec<_>>(), 4.0);
    vec![
        // Awakening Hill down to the village.
        Path {
            pts: v(&[(-300.0, 326.0), (-262.0, 300.0), (-232.0, 252.0), (-168.0, 226.0), (-112.0, 176.0), (-84.0, 116.0), (-46.0, 74.0), (0.0, 22.0)]),
            half_width: 2.0,
        },
        // Village to the ruins, over the bridge.
        Path {
            pts: v(&[(0.0, 22.0), (-4.0, -30.0), (-7.0, -84.0), (-9.0, -140.0), (-18.0, -196.0), (4.0, -262.0), (34.0, -330.0), (92.0, -392.0), (118.0, -446.0)]),
            half_width: 2.2,
        },
        // Fork into Whisperwood.
        Path {
            pts: v(&[(-14.0, -176.0), (-66.0, -193.0), (-92.0, -193.0), (-118.0, -192.0), (-162.0, -192.0), (-232.0, -226.0), (-318.0, -238.0), (-376.0, -290.0), (-422.0, -322.0)]),
            half_width: 1.6,
        },
        // Village to the pier.
        Path { pts: v(&[(0.0, 22.0), (40.0, 30.0), (84.0, 36.0), (112.0, 40.0)]), half_width: 1.8 },
    ]
}

pub fn river() -> Vec<Vec2> {
    let p = [
        (-60.0, -648.0),
        (-34.0, -560.0),
        (-74.0, -470.0),
        (-128.0, -380.0),
        (-120.0, -270.0),
        (-84.0, -176.0),
        (-34.0, -122.0),
        (40.0, -106.0),
        (104.0, -64.0),
        (176.0, 10.0),
    ];
    smooth_path(&p.map(|p| Vec2::new(p.0, p.1)), 6.0)
}

/// The river, with a circle around every few points of it, so that far places are told apart quickly.
struct River {
    pts: Vec<Vec2>,
    rings: Vec<(Vec2, f32)>,
}

impl River {
    const LINK: usize = 8;

    fn new() -> River {
        let pts = river();
        let rings = (0..pts.len() - 1)
            .step_by(Self::LINK)
            .map(|i| {
                let part = &pts[i..(i + Self::LINK + 1).min(pts.len())];
                let c = part.iter().sum::<Vec2>() / part.len() as f32;
                (c, part.iter().map(|p| p.distance(c)).fold(0.0, f32::max))
            })
            .collect();
        River { pts, rings }
    }
    /// Distance and the position along it, 0 to 1, if it is nearer than `limit`.
    fn near(&self, p: Vec2, limit: f32) -> Option<(f32, f32)> {
        let mut best = (limit, -1.0);
        for (k, (c, r)) in self.rings.iter().enumerate() {
            if p.distance_squared(*c) > (best.0 + r) * (best.0 + r) {
                continue;
            }
            for i in k * Self::LINK..((k + 1) * Self::LINK).min(self.pts.len() - 1) {
                let (d, t) = seg_dist2(p, self.pts[i], self.pts[i + 1]);
                if d < best.0 {
                    best = (d, i as f32 + t);
                }
            }
        }
        (best.1 >= 0.0).then(|| (best.0, best.1 / self.pts.len() as f32))
    }
}

/// Distance to a polyline and the position along it, in points.
fn poly_dist(p: Vec2, pts: &[Vec2]) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    for (i, w) in pts.windows(2).enumerate() {
        let (d, t) = seg_dist2(p, w[0], w[1]);
        if d < best.0 {
            best = (d, i as f32 + t);
        }
    }
    best
}

/// A kind of noise at every point of a row.
fn noise_of(at: &[Vec2], place: impl Fn(Vec2) -> Vec2, noise: impl Fn(&[f32], &[f32], &mut [f32])) -> Vec<f32> {
    let (x, y): (Vec<f32>, Vec<f32>) = at.iter().map(|p| place(*p).into()).unzip();
    let mut out = vec![0.0; at.len()];
    noise(&x, &y, &mut out);
    out
}

/// Heights along a row before anything has shaped them.
fn base_heights(row: &[Vec2]) -> Vec<f32> {
    let warp = |seed: u32| noise_of(row, |p| p / 620.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + seed, o));
    let warp: Vec<Vec2> = warp(11).into_iter().zip(warp(23)).map(Vec2::from).collect();
    let q: Vec<Vec2> = row.iter().zip(&warp).map(|(p, w)| *p + *w * 170.0).collect();
    let hills = noise_of(&q, |q| q / 360.0, |x, y, o| fbm2_many(x, y, 5, 0.47, SEED, o));
    let ridges = noise_of(&q, |q| Vec2::new(q.x / 900.0 + 3.1, q.y / 900.0 - 1.7), |x, y, o| ridged2_many(x, y, 5, SEED + 41, o));
    (0..row.len())
        .map(|i| {
            let (p, ridge) = (row[i], ridges[i]);
            let hills = hills[i] * 34.0 + 17.0;
            // Mountains ring the valley and crowd in from the north.
            let r = p.length() - p.y * 0.24 + warp[i].x * 260.0;
            let m = smoothstep(640.0, 1560.0, r);
            // One of them stands a head above the rest.
            let king = smoothstep(560.0, 0.0, p.distance(Vec2::new(-400.0, -1500.0))).powf(1.4);
            hills * (1.0 - 0.7 * m) + m.powf(1.15) * (55.0 + ridge * 640.0) + king * (150.0 + 190.0 * ridge)
        })
        .collect()
}

/// Rock faces and buttresses along a row, added once the big valleys have been carved.
fn add_crags(row: &[Vec2], h: &mut [f32]) {
    let high: Vec<usize> = (0..row.len()).filter(|i| smoothstep(95.0, 230.0, h[*i]) > 0.0).collect();
    let p: Vec<Vec2> = high.iter().map(|i| row[*i]).collect();
    let shift = |seed: u32| noise_of(&p, |p| p / 140.0, |x, y, o| fbm2_many(x, y, 1, 0.5, SEED + seed, o));
    let q: Vec<Vec2> = p.iter().zip(shift(61).into_iter().zip(shift(62))).map(|(p, w)| *p + Vec2::from(w) * 46.0).collect();
    let faces = noise_of(&q, |q| q / 210.0, |x, y, o| ridged2_many(x, y, 4, SEED + 57, o));
    let steps = noise_of(&q, |q| q / 64.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + 58, o));
    for (k, i) in high.into_iter().enumerate() {
        h[i] += smoothstep(95.0, 230.0, h[i]) * (faces[k] * 62.0 + steps[k] * 13.0 - 24.0);
    }
}

fn lake_field(p: Vec2) -> f32 {
    let q = (p - place::LAKE) / place::LAKE_RADII;
    q.length() + fbm2(p.x / 85.0, p.y / 85.0, 3, 0.5, SEED + 71) * 0.13
}
/// The same where it is below `limit`. Elsewhere, there is mostly no need to work it out.
fn lake_near(p: Vec2, limit: f32) -> Option<f32> {
    let q = (p - place::LAKE) / place::LAKE_RADII;
    (q.length() < limit + 0.18).then(|| lake_field(p)).filter(|l| *l < limit)
}
/// Distance to the island's middle, with a ragged shore, for up to `limit` metres.
fn island_near(p: Vec2, limit: f32, seed: u32) -> Option<f32> {
    let d = p.distance(place::ISLAND);
    (d < limit + 4.0).then(|| d + noise2(p.x / 9.0, p.y / 9.0, SEED + seed) * 3.0).filter(|d| *d < limit)
}

/// Whether anything at all has been shaped here. All of it lies in the middle of the map.
fn shaped(p: Vec2) -> bool {
    p.x > -520.0 && p.x < 880.0 && p.y > -800.0 && p.y < 520.0
}

/// Pulls the terrain towards the lake bed, the river bed and the levelled sites.
fn sculpt(p: Vec2, h: f32, river: &River) -> f32 {
    if shaped(p) { sculpt_here(p, h, river) } else { h.max(-6.0) }
}

fn sculpt_here(p: Vec2, h: f32, river: &River) -> f32 {
    let mut h = h;

    // Awakening Hill: a broad knoll with a clear view north-east.
    let d = p.distance(place::START);
    h = lerp(h, 57.0, smoothstep(170.0, 6.0, d));
    // Keep the ground between the hill and the village low.
    let (d, t) = seg_dist2(p, Vec2::new(-190.0, 210.0), Vec2::new(60.0, 40.0));
    let floor = lerp(24.0, 6.0, t);
    h = lerp(h, h.min(floor + (h - floor) * 0.25), smoothstep(150.0, 50.0, d));

    // Ruins plateau at the foot of the mountains.
    let d = p.distance(place::RUINS);
    h = lerp(h, RUINS_Y, smoothstep(125.0, 52.0, d));
    let d = p.distance(place::CAMP);
    h = lerp(h, 21.0, smoothstep(60.0, 22.0, d));
    let d = p.distance(place::DEN);
    h = lerp(h, 26.0, smoothstep(70.0, 24.0, d));

    // Village shelf by the lake.
    let d = p.distance(place::VILLAGE);
    h = lerp(h, VILLAGE_Y, smoothstep(170.0, 84.0, d));

    // Lake.
    if let Some(l) = lake_near(p, 1.9) {
        let bed = if l < 1.0 { -13.0 * smoothstep(1.0, 0.35, l) - 0.4 } else { (l - 1.0) * 16.0 };
        h = lerp(h, bed.min(h), smoothstep(1.75, 1.05, l));
    }
    // River: a wide valley with a narrow channel.
    if let Some((d, along)) = river.near(p, 130.0) {
        let half = lerp(7.0, 11.0, along) + fbm2(p.x / 22.0, p.y / 22.0, 2, 0.5, SEED + 83) * 2.4;
        let bed = if d < half { lerp(-2.4, -0.5, (d / half).powi(2)) } else { (d - half) * 0.17 - 0.5 };
        h = lerp(h, bed.min(h), smoothstep(112.0, half + 12.0, d));
    }
    // Island with the old tree.
    h = h.max(island_near(p, 40.0, 91).map_or(-6.0, |d| lerp(-6.0, 3.6, smoothstep(40.0, 12.0, d))));
    // Pool under the falls.
    let d = p.distance(place::FALLS + Vec2::new(0.0, 14.0));
    h = lerp(h, -3.5, smoothstep(30.0, 17.0, d));
    h
}

/// Droplet erosion: rain runs downhill, digs where fast and drops silt where slow.
fn erode(h: &mut [f32], n: usize, drops: usize, seed: u64) {
    const RADIUS: i32 = 2;
    // How far away in `h`, and how much of the digging happens there.
    let mut brush = Vec::new();
    for y in -RADIUS..=RADIUS {
        for x in -RADIUS..=RADIUS {
            let d = ((x * x + y * y) as f32).sqrt();
            if d <= RADIUS as f32 {
                brush.push((y as isize * n as isize + x as isize, RADIUS as f32 + 0.5 - d));
            }
        }
    }
    let total: f32 = brush.iter().map(|b| b.1).sum();
    brush.iter_mut().for_each(|b| b.1 /= total);

    let mut rng = Rng::new(seed);
    let grad = |h: &[f32], x: f32, y: f32| -> (f32, f32, f32) {
        let (xi, yi) = (x as usize, y as usize);
        let (u, v) = (x - xi as f32, y - yi as f32);
        let i = yi * n + xi;
        let (up, down) = (&h[i..i + 2], &h[i + n..i + n + 2]);
        let (a, b, c, d) = (up[0], up[1], down[0], down[1]);
        (
            (b - a) * (1.0 - v) + (d - c) * v,
            (c - a) * (1.0 - u) + (d - b) * u,
            a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v,
        )
    };
    let lim = (n - 4) as f32;
    for _ in 0..drops {
        let (mut x, mut y) = (rng.range(3.0, lim), rng.range(3.0, lim));
        let (mut dx, mut dy) = (0.0f32, 0.0f32);
        let (mut speed, mut water, mut silt) = (1.0f32, 1.0f32, 0.0f32);
        for _ in 0..44 {
            let (gx, gy, h0) = grad(h, x, y);
            dx = dx * 0.08 - gx * 0.92;
            dy = dy * 0.08 - gy * 0.92;
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-6 {
                break;
            }
            dx /= len;
            dy /= len;
            let (ox, oy) = (x, y);
            x += dx;
            y += dy;
            if x < 3.0 || y < 3.0 || x >= lim || y >= lim {
                break;
            }
            let (_, _, h1) = grad(h, x, y);
            let dh = h1 - h0;
            let cap = (-dh * speed * water * 4.0).max(0.01);
            let (xi, yi) = (ox as usize, oy as usize);
            if silt > cap || dh > 0.0 {
                let drop = if dh > 0.0 { dh.min(silt) } else { (silt - cap) * 0.3 };
                silt -= drop;
                let (u, v) = (ox - xi as f32, oy - yi as f32);
                let i = yi * n + xi;
                h[i] += drop * (1.0 - u) * (1.0 - v);
                h[i + 1] += drop * u * (1.0 - v);
                h[i + n] += drop * (1.0 - u) * v;
                h[i + n + 1] += drop * u * v;
            } else {
                let dig = ((cap - silt) * 0.3).min(-dh);
                for (away, w) in &brush {
                    h[(yi * n + xi).wrapping_add_signed(*away)] -= dig * w;
                }
                silt += dig;
            }
            speed = (speed * speed - dh * 4.0).max(0.0).sqrt();
            water *= 0.985;
        }
    }
}

fn rain(h: &mut [f32], n: usize, cell: f32, drops: usize, seed: u64) {
    // Erosion works in cell units.
    h.iter_mut().for_each(|v| *v /= cell);
    let before = h.to_vec();
    erode(h, n, drops, seed);
    // Keep part of the old shape: fully eroded slopes turn into rows of flutes.
    h.iter_mut().zip(&before).for_each(|(v, b)| *v = lerp(*b, *v, 0.72) * cell);
}

/// Rock steeper than `talus` slides downhill, which leaves broad faces under the
/// peaks instead of curtains.
fn slump(h: &mut [f32], n: usize, cell: f32, talus: f32, rounds: usize) {
    // What slides from each cell of a row to the next one, and to the three below: right under
    // it, to the right and to the left.
    let mut now: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0; n]);
    let mut above = now.clone();
    let slide = |out: &mut [f32], from: &[f32], to: &[f32], dist: f32| {
        let hold = talus * cell * dist;
        for ((m, a), b) in out.iter_mut().zip(from).zip(to) {
            let diff = a - b;
            let over = diff.abs() - hold;
            *m = if over > 0.0 { over * 0.11 * 1.0f32.copysign(diff) } else { 0.0 };
        }
    };
    for _ in 0..rounds {
        above.iter_mut().for_each(|a| a.fill(0.0));
        for j in 0..n {
            let (top, rest) = h.split_at_mut((j + 1) * n);
            let row = &mut top[j * n..];
            let [next, under, right, left] = &mut now;
            slide(&mut next[..n - 1], &row[..n - 1], &row[1..], 1.0);
            if j + 1 < n {
                let below = &rest[..n];
                slide(under, row, below, 1.0);
                slide(&mut right[..n - 1], &row[..n - 1], &below[1..], 1.414);
                slide(&mut left[1..], &row[1..], &below[..n - 1], 1.414);
            } else {
                [&mut *under, &mut *right, &mut *left].into_iter().for_each(|m| m.fill(0.0));
            }
            // This row is done with: nobody below looks at it any more.
            for i in 0..n {
                let mut d = if i > 0 { above[2][i - 1] } else { 0.0 };
                d += above[1][i];
                d += if i + 1 < n { above[3][i + 1] } else { 0.0 };
                d += if i > 0 { next[i - 1] } else { 0.0 };
                row[i] += d - next[i] - under[i] - right[i] - left[i];
            }
            std::mem::swap(&mut now, &mut above);
        }
    }
}

/// A grid twice as fine as `src`, which is `n` wide. Even samples are kept, odd
/// ones interpolated with a cubic.
fn refine(src: &[f32], n: usize) -> Vec<f32> {
    let c4 = |a: f32, b: f32, c: f32, d: f32| (9.0 * (b + c) - a - d) / 16.0;
    let (m, end) = (n * 2, n - 1);
    // Along the rows, then across them.
    let mut wide = vec![0.0f32; n * m];
    for (row, out) in src.chunks_exact(n).zip(wide.chunks_exact_mut(m)) {
        for x in 0..n {
            out[2 * x] = row[x];
            out[2 * x + 1] = c4(row[x.saturating_sub(1)], row[x], row[(x + 1).min(end)], row[(x + 2).min(end)]);
        }
    }
    let mut fine = vec![0.0f32; m * m];
    for (j, out) in fine.chunks_exact_mut(m).enumerate() {
        let row = |y: usize| &wide[y.min(end) * m..][..m];
        let y = j / 2;
        if j % 2 == 0 {
            out.copy_from_slice(row(y));
        } else {
            let (a, b, c, d) = (row(y.saturating_sub(1)), row(y), row(y + 1), row(y + 2));
            for i in 0..m {
                out[i] = c4(a[i], b[i], c[i], d[i]);
            }
        }
    }
    fine
}

/// The points of row `j` of a grid that is `n` wide and covers the world.
fn row(n: usize, j: usize) -> Vec<Vec2> {
    (0..n).map(|i| Vec2::new(i as f32, j as f32) * (WORLD / n as f32) - WORLD * 0.5).collect()
}

pub struct Terrain {
    pub h: Vec<f32>,
    /// path, forest floor, shore, grass.
    pub biome: Vec<[u8; 4]>,
}

impl Terrain {
    /// Generation runs in stages so a loading screen can breathe between them.
    pub fn stage1() -> Vec<f32> {
        let n = GRID / 4;
        let river = River::new();
        let mut h = vec![0.0f32; n * n];
        for (j, h) in h.chunks_exact_mut(n).enumerate() {
            let row = row(n, j);
            for ((h, base), p) in h.iter_mut().zip(base_heights(&row)).zip(row) {
                *h = sculpt(p, base, &river);
            }
        }
        // Heavy rain on a coarse grid makes valleys that branch.
        rain(&mut h, n, CELL * 4.0, 90_000, 98);
        slump(&mut h, n, CELL * 4.0, 1.12, 40);
        h
    }

    pub fn stage2(coarse: Vec<f32>) -> Vec<f32> {
        let n = GRID / 2;
        let river = River::new();
        let mut h = refine(&coarse, n / 2);
        for (j, h) in h.chunks_exact_mut(n).enumerate() {
            let row = row(n, j);
            add_crags(&row, h);
            for (h, p) in h.iter_mut().zip(row) {
                *h = sculpt(p, *h, &river);
            }
        }
        rain(&mut h, n, CELL * 2.0, 110_000, 99);
        slump(&mut h, n, CELL * 2.0, 1.6, 10);
        h
    }

    pub fn stage3(coarse: Vec<f32>) -> Vec<f32> {
        let n = GRID / 2;
        let river = River::new();
        let mut h = refine(&coarse, n);
        let mut slopes = vec![0.0f32; n];
        for j in 0..GRID {
            if j % 2 == 0 {
                let row = |y: usize| &coarse[y.min(n - 1) * n..][..n];
                let (up, here, down) = (row((j / 2).saturating_sub(1)), row(j / 2), row(j / 2 + 1));
                for x in 0..n {
                    let (dx, dy) = (here[(x + 1).min(n - 1)] - here[x.saturating_sub(1)], down[x] - up[x]);
                    slopes[x] = (dx * dx + dy * dy).sqrt() / (8.0 * CELL / 2.0);
                }
            }
            let row = row(GRID, j);
            let relief = noise_of(&row, |p| p / 17.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + 5, o));
            for (i, p) in row.into_iter().enumerate() {
                let slope = slopes[i / 2];
                // Fine relief, stronger on steep ground.
                let rough = 0.35 + 1.3 * smoothstep(0.45, 1.3, slope);
                let mut v = h[j * GRID + i] + relief[i] * rough;
                // Layers of harder rock stand out as ledges.
                let steep = smoothstep(80.0, 150.0, v) * smoothstep(0.45, 0.95, slope);
                let k = if steep > 0.0 { steep * smoothstep(-0.08, 0.30, noise2(p.x / 105.0, p.y / 105.0, SEED + 7)) * 0.62 } else { 0.0 };
                if k > 0.0 {
                    let step = 21.0;
                    let t = v / step + fbm2(p.x / 95.0, p.y / 95.0, 3, 0.5, SEED + 6) * 3.4;
                    let f = t - t.floor();
                    v += (smoothstep(0.30, 0.92, f) - f) * step * k;
                }
                h[j * GRID + i] = sculpt_final(p, v, &river);
            }
        }
        h
    }

    pub fn stage4(mut h: Vec<f32>) -> Terrain {
        for path in paths() {
            carve_path(&mut h, &path);
        }
        let mut t = Terrain { h, biome: Vec::new() };
        t.biome = t.build_biome();
        t
    }

    pub fn generate() -> Terrain {
        Self::stage4(Self::stage3(Self::stage2(Self::stage1())))
    }

    #[inline]
    fn node(&self, x: i32, y: i32) -> f32 {
        let c = |v: i32| v.clamp(0, GRID as i32 - 1) as usize;
        self.h[c(y) * GRID + c(x)]
    }

    /// Bilinear height, matching what the vertex shader draws.
    /// A bare lawn, for looking at characters.
    pub fn flat() -> Terrain {
        Terrain { h: vec![0.0; GRID * GRID], biome: vec![[255, 0, 0, 0]; BIOME * BIOME] }
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let fx = (x + WORLD * 0.5) / CELL;
        let fz = (z + WORLD * 0.5) / CELL;
        let (xi, zi) = (fx.floor(), fz.floor());
        let (u, v) = (fx - xi, fz - zi);
        let (xi, zi) = (xi as i32, zi as i32);
        lerp(
            lerp(self.node(xi, zi), self.node(xi + 1, zi), u),
            lerp(self.node(xi, zi + 1), self.node(xi + 1, zi + 1), u),
            v,
        )
    }

    pub fn at(&self, p: Vec2) -> Vec3 {
        Vec3::new(p.x, self.height(p.x, p.y), p.y)
    }

    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = CELL;
        Vec3::new(
            self.height(x - e, z) - self.height(x + e, z),
            2.0 * e,
            self.height(x, z - e) - self.height(x, z + e),
        )
        .normalize()
    }

    /// How much of a road there is within a few steps: nothing big grows that close to one.
    pub fn road_near(&self, x: f32, z: f32) -> f32 {
        [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)].iter().map(|o| self.biome_at(x + o.0, z + o.1)[0]).fold(self.biome_at(x, z)[0], f32::max)
    }

    pub fn biome_at(&self, x: f32, z: f32) -> [f32; 4] {
        let k = BIOME as f32 / WORLD;
        let i = (((x + WORLD * 0.5) * k) as i32).clamp(0, BIOME as i32 - 1) as usize;
        let j = (((z + WORLD * 0.5) * k) as i32).clamp(0, BIOME as i32 - 1) as usize;
        self.biome[j * BIOME + i].map(|v| v as f32 / 255.0)
    }

    /// Normals (xz as half floats) for the GPU, one per height sample.
    pub fn normal_map(&self) -> Vec<[u16; 2]> {
        let mut out = vec![[0u16; 2]; GRID * GRID];
        for j in 0..GRID as i32 {
            for i in 0..GRID as i32 {
                // Sobel: smoother than plain differences on a 2 m grid.
                let s = |dx, dy| self.node(i + dx, j + dy);
                let gx = (s(1, -1) + 2.0 * s(1, 0) + s(1, 1)) - (s(-1, -1) + 2.0 * s(-1, 0) + s(-1, 1));
                let gz = (s(-1, 1) + 2.0 * s(0, 1) + s(1, 1)) - (s(-1, -1) + 2.0 * s(0, -1) + s(1, -1));
                let n = Vec3::new(-gx, 8.0 * CELL, -gz).normalize();
                out[j as usize * GRID + i as usize] = [f16(n.x), f16(n.z)];
            }
        }
        out
    }

    /// How wooded a spot is, 0..1. Drives both trees and the ground texture.
    pub fn forest_at(&self, p: Vec2) -> f32 {
        Self::forest(p, fbm2(p.x / 190.0, p.y / 190.0, 4, 0.5, SEED + 201))
    }
    fn forest(p: Vec2, n: f32) -> f32 {
        let wood = smoothstep(330.0, 190.0, p.distance(place::FOREST) + n * 90.0);
        let wild = smoothstep(0.02, 0.20, n) * smoothstep(150.0, 260.0, p.distance(place::VILLAGE));
        let mut f = wood.max(wild * 0.8);
        // Clearings.
        f *= smoothstep(70.0, 130.0, p.distance(place::START));
        f *= smoothstep(105.0, 150.0, p.distance(place::VILLAGE));
        f *= smoothstep(58.0, 80.0, p.distance(place::RUINS));
        f *= smoothstep(18.0, 30.0, p.distance(place::CAMP));
        f *= smoothstep(20.0, 32.0, p.distance(place::DEN));
        f *= smoothstep(60.0, 110.0, p.distance(place::MEADOW));
        f *= smoothstep(26.0, 44.0, p.distance(place::ISLAND));
        // The view from the hill towards the village stays open.
        let (d, _) = seg_dist2(p, place::START, Vec2::new(60.0, 30.0));
        f * smoothstep(34.0, 78.0, d)
    }

    fn build_biome(&self) -> Vec<[u8; 4]> {
        let cell = WORLD / BIOME as f32;
        let mut out = vec![[0u8; 4]; BIOME * BIOME];
        for j in 0..BIOME {
            let row: Vec<Vec2> = row(BIOME, j).into_iter().map(|p| p + 0.5 * cell).collect();
            let woods = noise_of(&row, |p| p / 190.0, |x, y, o| fbm2_many(x, y, 4, 0.5, SEED + 201, o));
            let patches = noise_of(&row, |p| p / 26.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + 331, o));
            for (i, p) in row.into_iter().enumerate() {
                // Every second height lies right in the middle of one of these.
                let at = |dx: i32, dy: i32| self.node(2 * i as i32 + 1 + dx, 2 * j as i32 + 1 + dy);
                let h = at(0, 0);
                let slope = 1.0 - Vec3::new(at(-1, 0) - at(1, 0), 2.0 * CELL, at(0, -1) - at(0, 1)).normalize().y;
                let forest = Self::forest(p, woods[i]);
                let shore = if h > 2.0 { 0.0 } else { smoothstep(1.5, 0.35, h + noise2(p.x / 6.0, p.y / 6.0, SEED + 311) * 0.35) };
                let mut grass = smoothstep(0.24, 0.10, slope) * (1.0 - shore) * smoothstep(300.0, 170.0, h);
                if h < 0.2 {
                    grass = 0.0;
                }
                if grass > 0.0 {
                    grass *= 1.0 - 0.62 * forest;
                    // Patchy height, so meadows are not a lawn.
                    grass *= 0.62 + 0.55 * patches[i].clamp(-0.6, 0.7);
                }
                out[j * BIOME + i] = [0, unorm8(forest), unorm8(shore), unorm8(grass)];
            }
        }
        // Roads: a worn track that thins the grass on both sides.
        let mut mark = |p: Vec2, path: f32, keep: f32| {
            let i = ((p.x + WORLD * 0.5) / cell) as usize;
            let j = ((p.y + WORLD * 0.5) / cell) as usize;
            if i < BIOME && j < BIOME {
                let b = &mut out[j * BIOME + i];
                b[0] = b[0].max(unorm8(path));
                b[3] = (b[3] as f32 * keep) as u8;
            }
        };
        for path in paths() {
            // The grid hands out corners; a texel lies half a cell further on.
            let pts: Vec<Vec2> = path.pts.iter().map(|q| *q - cell * 0.5).collect();
            for_near(&pts, 9.0, cell, |p, d, _| {
                let w = path.half_width;
                // Worn bare as wide as a cart, and the grass comes up to its edge.
                mark(p, smoothstep(w + 1.2, w * 0.25, d), smoothstep(w * 0.55, w + 2.2, d));
            });
        }
        // Village green and squares: trodden earth around the plaza, lawns outside.
        let c = place::VILLAGE;
        let r = 78.0;
        let steps = (r * 2.0 / cell) as i32;
        for j in 0..=steps {
            for i in 0..=steps {
                let p = c - r + Vec2::new(i as f32, j as f32) * cell;
                let d = p.distance(c) + fbm2(p.x / 11.0, p.y / 11.0, 3, 0.5, SEED + 347) * 14.0;
                mark(p, smoothstep(34.0, 16.0, d), smoothstep(20.0, 74.0, d));
            }
        }
        for (c, r, bare) in [(place::RUINS, 34.0f32, 13.6f32), (place::CAMP, 20.0, 8.0), (place::DEN, 31.0, 21.0)] {
            let steps = (r * 2.0 / cell) as i32;
            for j in 0..=steps {
                for i in 0..=steps {
                    let p = c - r + Vec2::new(i as f32, j as f32) * cell;
                    let d = p.distance(c) + noise2(p.x / 5.0, p.y / 5.0, SEED + 353) * r * 0.3;
                    mark(p, 0.75 * smoothstep(r, r * 0.4, d), smoothstep(bare, r, d));
                }
            }
        }
        out
    }
}

/// The last word on levelled ground and water depth, after erosion has moved it.
fn sculpt_final(p: Vec2, h: f32, river: &River) -> f32 {
    if shaped(p) { sculpt_final_here(p, h, river) } else { h }
}

fn sculpt_final_here(p: Vec2, h: f32, river: &River) -> f32 {
    let mut h = h;
    for (c, y, r0, r1) in [
        (place::START, 57.0, 4.0, 13.0),
        (place::VILLAGE, VILLAGE_Y, 74.0, 104.0),
        (place::RUINS, RUINS_Y, 36.0, 62.0),
        (place::CAMP, 21.0, 15.0, 30.0),
        (place::DEN, 26.0, 15.0, 30.0),
    ] {
        let d = p.distance(c);
        if d < r1 {
            // Never fill in the lake or the river next to a site.
            let k = smoothstep(r1, r0, d) * smoothstep(0.98, 1.16, lake_field(p));
            h = lerp(h, y, k * 0.985);
        }
    }
    if let Some(l) = lake_near(p, 1.0) {
        h = h.min(-0.3 - 12.0 * smoothstep(0.98, 0.4, l));
    }
    if let Some((d, along)) = river.near(p, 40.0) {
        let half = lerp(7.0, 11.0, along) + fbm2(p.x / 22.0, p.y / 22.0, 2, 0.5, SEED + 83) * 2.4;
        let bed = if d < half { lerp(-2.2, -0.35, (d / half).powi(2)) } else { (d - half) * 0.30 - 0.35 };
        h = h.min(lerp(bed, h, smoothstep(half + 4.0, half + 24.0, d)));
    }
    // The cliff the brook comes over, in a horseshoe round its pool.
    let q = p - (place::FALLS + Vec2::new(0.0, 14.0));
    let r = q.length();
    if r < 25.0 {
        // Deep right up to the rock, and gently out of the water everywhere else.
        let north = smoothstep(1.5, 0.9, q.x.abs().atan2(-q.y));
        h = h.min(lerp(-2.6, h, smoothstep(lerp(15.0, 20.8, north), lerp(22.5, 24.0, north), r)));
    }
    if r > 21.0 && r < 132.0 && q.y < 30.0 {
        let wild = noise2(p.x / 13.0, p.y / 13.0, SEED + 95) * smoothstep(9.0, 17.0, q.x.abs());
        let side = smoothstep(1.90, 1.00, q.x.abs().atan2(-q.y) + wild * 0.12) * smoothstep(132.0, 92.0, r);
        let rock = crate::wilds::cliff(r + wild * 3.4) * side + 5.0 * smoothstep(47.0, 62.0, r) * side * fbm2(p.x / 27.0, p.y / 27.0, 3, 0.5, SEED + 96);
        // Where there is no cliff, the river has its way out.
        h = h.max(lerp(-8.0, rock, smoothstep(0.0, 0.10, side)));
        // Its bed on top.
        if q.y < -43.0 && r < 96.0 {
            let d = crate::wilds::BROOK.windows(2).map(|w| seg_dist2(q, w[0], w[1]).0).fold(99.0, f32::min);
            h = lerp(h.min(47.4), h, smoothstep(3.6, 8.0, d));
        }
    }
    if let Some(d) = island_near(p, 44.0, 91) {
        h = h.max(lerp(-6.0, 3.4, smoothstep(40.0, 13.0, d)));
    }
    h
}

/// Visits every grid point of spacing `cell` within `r` of a polyline once.
fn for_near(pts: &[Vec2], r: f32, cell: f32, mut f: impl FnMut(Vec2, f32, f32)) {
    let mut seen = std::collections::HashSet::new();
    for c in pts {
        let lo = ((*c - r) / cell).floor();
        let hi = ((*c + r) / cell).ceil();
        for j in lo.y as i32..=hi.y as i32 {
            for i in lo.x as i32..=hi.x as i32 {
                if seen.insert((i, j)) {
                    let p = Vec2::new(i as f32, j as f32) * cell;
                    let (d, t) = poly_dist(p, pts);
                    if d <= r {
                        f(p, d, t);
                    }
                }
            }
        }
    }
}

fn carve_path(h: &mut [f32], path: &Path) {
    let sample = |h: &[f32], p: Vec2| {
        let i = ((p.x + WORLD * 0.5) / CELL).round() as usize;
        let j = ((p.y + WORLD * 0.5) / CELL).round() as usize;
        h[j * GRID + i]
    };
    // A road follows the land, but smooths it along its length.
    let raw: Vec<f32> = path.pts.iter().map(|p| sample(h, *p).max(1.1)).collect();
    let n = raw.len() as i32;
    let prof: Vec<f32> = (0..n)
        .map(|i| {
            let (mut s, mut w) = (0.0, 0.0);
            for k in -7..=7 {
                let g = (-(k * k) as f32 / 18.0).exp();
                s += raw[(i + k).clamp(0, n - 1) as usize] * g;
                w += g;
            }
            s / w
        })
        .collect();
    let half = path.half_width + 0.6;
    for_near(&path.pts, half + 9.0, CELL, |p, d, t| {
        let i = ((p.x + WORLD * 0.5) / CELL).round() as usize;
        let j = ((p.y + WORLD * 0.5) / CELL).round() as usize;
        if i >= GRID || j >= GRID {
            return;
        }
        let k = (t.floor() as usize).min(prof.len() - 2);
        let y = lerp(prof[k], prof[k + 1], t - k as f32);
        let cur = &mut h[j * GRID + i];
        // Leave the river channel open: the bridge carries the road.
        if *cur < 0.6 {
            return;
        }
        *cur = lerp(*cur, y - 0.06, smoothstep(half + 8.0, half, d));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_noise_are_the_same_noise() {
        let mut r = Rng::new(3);
        let (x, y): (Vec<f32>, Vec<f32>) = (0..203).map(|_| (r.range(-90.0, 90.0), r.range(-90.0, 90.0))).unzip();
        let mut out = vec![0.0; 203];
        fbm2_many(&x, &y, 5, 0.47, 12, &mut out);
        assert!((0..203).all(|i| out[i] == fbm2(x[i], y[i], 5, 0.47, 12)));
        ridged2_many(&x, &y, 4, 12, &mut out);
        assert!((0..203).all(|i| out[i] == ridged2(x[i], y[i], 4, 12)));
    }

    #[test]
    fn nothing_is_shaped_outside_of_the_middle() {
        let (mut r, river) = (Rng::new(5), River::new());
        for _ in 0..60_000 {
            let (p, h) = (Vec2::new(r.s(), r.s()) * WORLD * 0.5, r.range(-20.0, 200.0));
            if !shaped(p) {
                assert_eq!((sculpt_here(p, h, &river), sculpt_final_here(p, h, &river)), (h.max(-6.0), h), "at {p}");
            }
        }
    }

    #[test]
    fn places_are_usable() {
        let t = Terrain::generate();
        assert!((t.height(0.0, 20.0) - VILLAGE_Y).abs() < 1.0, "village at {}", t.height(0.0, 20.0));
        assert!((t.at(place::RUINS).y - RUINS_Y).abs() < 1.0);
        assert!(t.at(place::START).y > 45.0);
        assert!(t.at(place::LAKE).y < -8.0, "lake bed at {}", t.at(place::LAKE).y);
        assert!(t.at(place::ISLAND).y > 2.0);
        assert!(t.at(place::BRIDGE).y < 0.0, "the bridge must cross water: {}", t.at(place::BRIDGE).y);
        // Mountains rise all the way round, so nobody walks off the map.
        for k in 0..24 {
            let a = k as f32 / 24.0 * TAU;
            let top = (0..60)
                .map(|i| 900.0 + i as f32 * 18.0)
                .map(|r| t.height(a.cos() * r, a.sin() * r))
                .fold(0.0, f32::max);
            assert!(top > 120.0, "no mountain at angle {k}: {top}");
        }
        // Every road is walkable.
        for (k, path) in paths().iter().enumerate() {
            for w in path.pts.windows(2) {
                let (a, b) = (t.at(w[0]), t.at(w[1]));
                if a.y < 0.7 || b.y < 0.7 {
                    continue;
                }
                let grade = (a.y - b.y).abs() / a.distance(b).max(0.1);
                assert!(grade < 0.62, "path {k} too steep ({grade:.2}) at {:?}", w[0]);
            }
        }
    }
}
