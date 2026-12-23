//! Characters are modelled as smooth unions of simple solids, one list per garment,
//! and turned into skinned triangles with surface nets.

use crate::math::*;
use crate::mesh::*;
use glam::{Mat3A, Quat, Vec2, Vec3, Vec3A};
use std::cell::RefCell;
#[cfg(test)]
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub enum Solid {
    /// Capsule whose radius runs from `ra` to `rb`.
    Limb { a: Vec3, b: Vec3, ra: f32, rb: f32 },
    Ball { c: Vec3, r: Vec3, rot: Quat },
    Block { c: Vec3, half: Vec3, rot: Quat, round: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub solid: Solid,
    pub bone: u8,
    /// Blend width with what came before.
    pub k: f32,
    /// Carves instead of adding.
    pub cut: bool,
}

impl Prim {
    pub fn dist(&self, p: Vec3) -> f32 {
        match self.solid {
            Solid::Limb { a, b, ra, rb } => {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                (p - a - d * t).length() - lerp(ra, rb, t)
            }
            Solid::Ball { c, r, rot } => {
                let q = rot.inverse() * (p - c);
                let k0 = (q / r).length();
                let k1 = (q / (r * r)).length();
                if k1 < 1e-6 {
                    -r.min_element()
                } else {
                    k0 * (k0 - 1.0) / k1
                }
            }
            Solid::Block { c, half, rot, round } => {
                let q = (rot.inverse() * (p - c)).abs() - half + round;
                q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - round
            }
        }
    }
    /// Which way it is out of this one solid.
    pub fn normal(&self, p: Vec3) -> Vec3 {
        let d = |v: Vec3| self.dist(p + v * 0.002) - self.dist(p - v * 0.002);
        Vec3::new(d(Vec3::X), d(Vec3::Y), d(Vec3::Z)).normalize_or(Vec3::Y)
    }
    fn bounds(&self) -> (Vec3, Vec3) {
        let (c, r) = match self.solid {
            Solid::Limb { a, b, ra, rb } => return (a.min(b) - ra.max(rb), a.max(b) + ra.max(rb)),
            Solid::Ball { c, r, .. } => (c, Vec3::splat(r.max_element())),
            Solid::Block { c, half, .. } => (c, Vec3::splat(half.length())),
        };
        (c - r, c + r)
    }
}

/// A solid laid out so that its distance takes little arithmetic.
#[derive(Clone, Copy)]
enum Quick {
    /// From `a` along `d`, and one over the square of its length.
    Limb { a: Vec3A, d: Vec3A, per: f32, ra: f32, more: f32 },
    /// `m` makes it the unit ball, `s` is one over its radii.
    Ball { c: Vec3A, m: Mat3A, s: Vec3A, least: f32 },
    Block { c: Vec3A, m: Mat3A, half: Vec3A, round: f32 },
}

#[derive(Clone, Copy)]
struct Part {
    shape: Quick,
    k: f32,
    cut: bool,
}

impl Part {
    fn new(q: &Prim) -> Part {
        let shape = match q.solid {
            Solid::Limb { a, b, ra, rb } => Quick::Limb { a: a.into(), d: (b - a).into(), per: 1.0 / (b - a).length_squared().max(1e-9), ra, more: rb - ra },
            Solid::Ball { c, r, rot } => {
                let s = Vec3A::from(1.0 / r);
                Quick::Ball { c: c.into(), m: Mat3A::from_diagonal(s.into()) * Mat3A::from_quat(rot.inverse()), s, least: r.min_element() }
            }
            Solid::Block { c, half, rot, round } => Quick::Block { c: c.into(), m: Mat3A::from_quat(rot.inverse()), half: (half - round).into(), round },
        };
        Part { shape, k: q.k, cut: q.cut }
    }
    #[inline]
    fn dist(&self, p: Vec3A) -> f32 {
        match self.shape {
            Quick::Limb { a, d, per, ra, more } => {
                let q = p - a;
                let t = (q.dot(d) * per).clamp(0.0, 1.0);
                (q - d * t).length() - (ra + more * t)
            }
            Quick::Ball { c, m, s, least } => {
                let q = m * (p - c);
                let (k0, k1) = (q.length(), (q * s).length());
                if k1 < 1e-6 {
                    -least
                } else {
                    k0 * (k0 - 1.0) / k1
                }
            }
            Quick::Block { c, m, half, round } => {
                let q = (m * (p - c)).abs() - half;
                q.max(Vec3A::ZERO).length() + q.max_element().min(0.0) - round
            }
        }
    }
    /// At least this far inside, or below 0.
    fn depth(&self, p: Vec3A) -> f32 {
        match self.shape {
            Quick::Ball { c, m, least, .. } => (1.0 - (m * (p - c)).length()) * least,
            _ => -self.dist(p),
        }
    }
}

/// Smooth union of solids.
#[derive(Default)]
pub struct Field {
    pub prims: Vec<Prim>,
    near: RefCell<Near>,
}

impl Clone for Field {
    fn clone(&self) -> Self {
        Field::of(self.prims.clone())
    }
}

/// Remembers for every small cube of space which solids count there. A point then asks only
/// those, and hears the same as from all of them.
#[derive(Default)]
struct Near {
    parts: Vec<Part>,
    lo: Vec3,
    dim: [usize; 3],
    /// Widest blend.
    k: f32,
    /// From where to where in `list`. Starts at `u32::MAX` while nobody has asked.
    cubes: Vec<(u32, u32)>,
    list: Vec<u16>,
}

const CUBE: f32 = 0.025;

impl Near {
    fn new(prims: &[Prim]) -> Near {
        let (mut lo, mut hi, mut k) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN), 0.0f32);
        for q in prims {
            k = k.max(q.k);
            if !q.cut {
                let (a, b) = q.bounds();
                (lo, hi) = (lo.min(a), hi.max(b));
            }
        }
        (lo, hi) = (lo - 0.10, hi + 0.10);
        let dim = ((hi - lo) / CUBE).ceil().max(Vec3::ONE).to_array().map(|v| v as usize);
        Near { parts: prims.iter().map(Part::new).collect(), lo, dim, k, cubes: vec![(u32::MAX, 0); dim[0] * dim[1] * dim[2]], list: Vec::new() }
    }
    /// Where in `list` the solids stand that count at `p`. None far from all of them.
    fn at(&mut self, p: Vec3) -> Option<(usize, usize)> {
        let q = (p - self.lo) / CUBE;
        if q.min_element() < 0.0 {
            return None;
        }
        let [x, y, z] = q.to_array().map(|v| v as usize);
        if x >= self.dim[0] || y >= self.dim[1] || z >= self.dim[2] {
            return None;
        }
        let i = (z * self.dim[1] + y) * self.dim[0] + x;
        if self.cubes[i].0 == u32::MAX {
            let c = Vec3A::from(self.lo + (Vec3::new(x as f32, y as f32, z as f32) + 0.5) * CUBE);
            let ds: Vec<f32> = self.parts.iter().map(|q| q.dist(c)).collect();
            let least = closest(&self.parts, &ds);
            // Twice from the middle to a corner, and more, because distances to ellipsoids are estimates.
            let far = CUBE * 0.8661 * 3.2 + self.k;
            let start = self.list.len() as u32;
            self.list.extend(self.parts.iter().zip(&ds).enumerate().filter(|(_, (q, d))| **d < if q.cut { far + self.k - least.min(0.0) } else { least + far }).map(|(i, _)| i as u16));
            self.cubes[i] = (start, self.list.len() as u32);
        }
        let (a, b) = self.cubes[i];
        Some((a as usize, b as usize))
    }
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

impl Field {
    pub fn of(prims: Vec<Prim>) -> Field {
        Field { prims, ..Field::default() }
    }
    pub fn limb(&mut self, bone: u8, a: Vec3, b: Vec3, ra: f32, rb: f32, k: f32) -> &mut Self {
        self.push(Solid::Limb { a, b, ra, rb }, bone, k, false)
    }
    pub fn ball(&mut self, bone: u8, c: Vec3, r: Vec3, k: f32) -> &mut Self {
        self.push(Solid::Ball { c, r, rot: Quat::IDENTITY }, bone, k, false)
    }
    pub fn ball_rot(&mut self, bone: u8, c: Vec3, r: Vec3, rot: Quat, k: f32) -> &mut Self {
        self.push(Solid::Ball { c, r, rot }, bone, k, false)
    }
    pub fn block(&mut self, bone: u8, c: Vec3, half: Vec3, rot: Quat, round: f32, k: f32) -> &mut Self {
        self.push(Solid::Block { c, half, rot, round }, bone, k, false)
    }
    pub fn carve(&mut self, c: Vec3, r: Vec3, rot: Quat, k: f32) -> &mut Self {
        self.push(Solid::Ball { c, r, rot }, 0, k, true)
    }
    pub fn carve_block(&mut self, c: Vec3, half: Vec3, rot: Quat, k: f32) -> &mut Self {
        self.push(Solid::Block { c, half, rot, round: 0.0 }, 0, k, true)
    }
    pub fn push(&mut self, solid: Solid, bone: u8, k: f32, cut: bool) -> &mut Self {
        self.prims.push(Prim { solid, bone, k: k.max(1e-4), cut });
        self
    }

    pub fn eval(&self, p: Vec3) -> f32 {
        let mut near = self.near.borrow_mut();
        if near.parts.len() != self.prims.len() {
            *near = Near::new(&self.prims);
        }
        let q = Vec3A::from(p);
        match if self.prims.len() < 6 { None } else { near.at(p) } {
            Some((a, b)) => union(near.list[a..b].iter().map(|i| &near.parts[*i as usize]), q),
            None => union(near.parts.iter(), q),
        }
    }

    pub fn normal(&self, p: Vec3, e: f32) -> Vec3 {
        let d = |v: Vec3| self.eval(p + v * e);
        // Tetrahedron pattern: four samples instead of six.
        let (a, b, c, f) = (Vec3::new(1.0, -1.0, -1.0), Vec3::new(-1.0, -1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0), Vec3::ONE);
        (a * d(a) + b * d(b) + c * d(c) + f * d(f)).normalize_or(Vec3::Y)
    }

    /// Bones that hold a point, by closeness of their solids.
    pub fn weights(&self, p: Vec3, soft: f32) -> ([u8; 4], [u8; 4]) {
        let mut near = self.near.borrow_mut();
        if near.parts.len() != self.prims.len() {
            *near = Near::new(&self.prims);
        }
        let q = Vec3A::from(p);
        let ds: Vec<(u8, f32)> = near.parts.iter().zip(&self.prims).filter(|(q, _)| !q.cut).map(|(a, b)| (b.bone, a.dist(q))).collect();
        let best = ds.iter().map(|d| d.1).fold(f32::MAX, f32::min);
        let mut sum: Vec<(u8, f32)> = Vec::with_capacity(8);
        for (bone, d) in ds {
            // Too far to count.
            if d - best > soft * 3.912 {
                continue;
            }
            let w = (-(d - best) / soft).exp();
            match sum.iter_mut().find(|s| s.0 == bone) {
                // Several solids on one bone must not outvote a single one next to it.
                Some(s) => s.1 = s.1.max(w),
                None => sum.push((bone, w)),
            }
        }
        sum.sort_by(|a, b| b.1.total_cmp(&a.1));
        pack_weights(&sum)
    }
}

/// Keeps the four strongest and makes them add up to exactly 255.
pub fn pack_weights(w: &[(u8, f32)]) -> ([u8; 4], [u8; 4]) {
    let n = w.len().min(4);
    let total: f32 = w[..n].iter().map(|x| x.1).sum::<f32>().max(1e-6);
    let (mut j, mut q) = ([0u8; 4], [0u8; 4]);
    let mut left = 255i32;
    for i in 0..n {
        j[i] = w[i].0;
        let v = ((w[i].1 / total * 255.0).round() as i32).min(left);
        q[i] = v as u8;
        left -= v;
    }
    q[0] = (q[0] as i32 + left).clamp(0, 255) as u8;
    (j, q)
}

/// Distance to the closest solid, from distances to all of them.
fn closest(parts: &[Part], ds: &[f32]) -> f32 {
    parts.iter().zip(ds).filter(|(q, _)| !q.cut).map(|(_, d)| *d).fold(f32::MAX, f32::min)
}

#[inline]
fn union<'a>(parts: impl Iterator<Item = &'a Part>, p: Vec3A) -> f32 {
    let mut d = 1e3f32;
    for q in parts {
        let e = q.dist(p);
        d = if q.cut { -smin(-d, e, q.k) } else { smin(d, e, q.k) };
    }
    d
}

/// Surface-nets polygonisation. Returns points on the surface and triangles.
pub fn polygonize(f: &Field, voxel: f32) -> (Vec<Vec3>, Vec<u32>) {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let mut kmax = 0.0f32;
    for q in f.prims.iter().filter(|q| !q.cut) {
        let (a, b) = q.bounds();
        lo = lo.min(a);
        hi = hi.max(b);
        kmax = kmax.max(q.k);
    }
    lo -= voxel * 2.0 + kmax * 0.25;
    hi += voxel * 2.0 + kmax * 0.25;
    const B: usize = 8;
    let n = ((hi - lo) / voxel).ceil();
    let dim = |v: f32| (v as usize / B + 1) * B + 1;
    let (nx, ny, nz) = (dim(n.x), dim(n.y), dim(n.z));
    let at = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
    let pos = |x: usize, y: usize, z: usize| lo + Vec3::new(x as f32, y as f32, z as f32) * voxel;
    let mut val = vec![1e3f32; nx * ny * nz];
    let reach = voxel * B as f32 * 0.5 * 1.7321 + voxel;
    let mut busy = Vec::new();
    let parts: Vec<Part> = f.prims.iter().map(Part::new).collect();
    // What counts around a point: all of `from` that comes close enough to it.
    let around = |from: &[Part], ds: &[f32], least: f32, reach: f32, out: &mut Vec<Part>| {
        out.clear();
        out.extend(from.iter().zip(ds).filter(|(q, d)| if q.cut { **d < reach * 1.6 + q.k } else { **d < least + reach * 3.2 + kmax }).map(|(q, _)| *q));
    };
    let (mut near, mut here): (Vec<Part>, Vec<Part>) = (Vec::new(), Vec::new());
    let mut ds: Vec<f32> = Vec::new();
    // Half a block, to leave out what is all air or all body.
    const H: usize = B / 2;
    let close = voxel * H as f32 * 0.5 * 1.7321 + voxel;
    for bz in 0..(nz - 1) / B {
        for by in 0..(ny - 1) / B {
            for bx in 0..(nx - 1) / B {
                let c = Vec3A::from(pos(bx * B, by * B, bz * B) + Vec3::splat(voxel * B as f32 * 0.5));
                ds.clear();
                ds.extend(parts.iter().map(|q| q.dist(c)));
                let least = closest(&parts, &ds);
                // Ellipsoid distances are only estimates, hence the extra margin.
                if least > reach * 1.6 + kmax {
                    continue;
                }
                around(&parts, &ds, least, reach, &mut near);
                for h in 0..8 {
                    let (x0, y0, z0) = (bx * B + (h & 1) * H, by * B + (h >> 1 & 1) * H, bz * B + (h >> 2) * H);
                    let c = Vec3A::from(pos(x0, y0, z0) + Vec3::splat(voxel * H as f32 * 0.5));
                    ds.clear();
                    ds.extend(near.iter().map(|q| q.dist(c)));
                    let least = closest(&near, &ds);
                    if least > close * 1.6 + kmax {
                        continue;
                    }
                    around(&near, &ds, least, close, &mut here);
                    let solid = here.iter().all(|q| !q.cut) && here.iter().any(|q| q.depth(c) > close * 1.1);
                    for z in z0..=z0 + H {
                        for y in y0..=y0 + H {
                            for x in x0..=x0 + H {
                                let i = at(x, y, z);
                                if val[i] == 1e3 {
                                    val[i] = if solid { -1.0 } else { union(here.iter(), pos(x, y, z).into()) };
                                }
                            }
                        }
                    }
                }
                busy.push((bx, by, bz));
            }
        }
    }

    let mut verts: Vec<Vec3> = Vec::new();
    let mut index = vec![u32::MAX; val.len()];
    for &(bx, by, bz) in &busy {
        for z in bz * B..(bz + 1) * B {
            for y in by * B..(by + 1) * B {
                for x in bx * B..(bx + 1) * B {
                    let mut c = [0.0f32; 8];
                    let mut inside = 0;
                    for (k, v) in c.iter_mut().enumerate() {
                        *v = val[at(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))];
                        inside += (*v < 0.0) as i32;
                    }
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let mut s = Vec3::ZERO;
                    let mut m = 0.0;
                    for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
                        if (c[a] < 0.0) != (c[b] < 0.0) {
                            let t = c[a] / (c[a] - c[b]);
                            let p = |k: usize| Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
                            s += p(a).lerp(p(b), t);
                            m += 1.0;
                        }
                    }
                    index[at(x, y, z)] = verts.len() as u32;
                    verts.push(pos(x, y, z) + s / m * voxel);
                }
            }
        }
    }
    let mut idx = Vec::new();
    for &(bx, by, bz) in &busy {
        for z in bz * B..(bz + 1) * B {
            for y in by * B..(by + 1) * B {
                for x in bx * B..(bx + 1) * B {
                    let i = at(x, y, z);
                    let a = val[i] < 0.0;
                    let (sx, sy, sz) = (1usize, nx, nx * ny);
                    for (step, u, v) in [(sx, sy, sz), (sy, sz, sx), (sz, sx, sy)] {
                        let b = val[i + step] < 0.0;
                        if a == b || i < u + v {
                            continue;
                        }
                        let [p, q, r, s] = [i - u - v, i - v, i, i - u].map(|k| index[k]);
                        if p.max(q).max(r).max(s) != u32::MAX {
                            if a {
                                idx.extend([p, q, r, p, r, s]);
                            } else {
                                idx.extend([p, r, q, p, s, r]);
                            }
                        }
                    }
                }
            }
        }
    }
    // Slide the points onto the true surface: rounder limbs, crisper edges.
    for v in &mut verts {
        for _ in 0..2 {
            let n = f.normal(*v, voxel * 0.4);
            *v -= n * f.eval(*v).clamp(-voxel, voxel) * 0.9;
        }
    }
    // Where something was cut away, the points nearest to the cut move onto its very edge:
    // hems and necklines come out as clean lines, whatever the grid.
    if f.prims.iter().any(|q| q.cut) {
        let solid = Field::of(f.prims.iter().filter(|q| !q.cut).copied().collect());
        let near = voxel * 0.62;
        for v in &mut verts {
            let Some(q) = f.prims.iter().filter(|q| q.cut).find(|q| q.dist(*v).abs() < near) else { continue };
            if solid.eval(*v).abs() > near {
                continue;
            }
            for _ in 0..7 {
                *v -= solid.normal(*v, voxel * 0.3) * solid.eval(*v);
                *v -= q.normal(*v) * q.dist(*v);
            }
        }
    }
    (verts, idx)
}

/// How a garment is painted: position and normal in the rest pose to a surface.
pub type Paint<'a> = &'a dyn Fn(Vec3, Vec3) -> Mat;
/// Wrinkles: how far the cloth stands off at a point, in metres.
pub type Folds<'a> = &'a dyn Fn(Vec3) -> f32;

/// Texture coordinates: around and along an axis, mirrored so there is no seam.
fn wrap_uv(p: Vec3, a: Vec3, axis: Vec3, r: f32) -> Vec2 {
    let d = p - a;
    let along = d.dot(axis);
    let q = d - axis * along;
    let side = axis.cross(Vec3::Z).normalize_or(Vec3::X);
    let front = side.cross(axis);
    Vec2::new(q.dot(side).atan2(q.dot(front)).abs() * r, along)
}

/// Builds one garment. `all` is everything on the body and only darkens creases.
pub fn garment(f: &Field, all: &Field, voxel: f32, soft: f32, uv_of: &dyn Fn(u8) -> (Vec3, Vec3, f32), folds: Option<Folds>, paint: Paint) -> SkinMesh {
    let (pts, idx) = polygonize(f, voxel);
    let mut out = SkinMesh { verts: Vec::with_capacity(pts.len()), idx, ..Default::default() };
    for p in pts {
        let n = f.normal(p, voxel * 0.5);
        let mut ao = 1.0;
        for (h, w) in [(0.015f32, 0.30f32), (0.04, 0.32), (0.09, 0.30)] {
            ao -= ((h - all.eval(p + n * h)) / h).clamp(0.0, 1.0) * w;
        }
        let (joints, weights) = f.weights(p, soft);
        let (a, axis, r) = uv_of(joints[0]);
        let m = paint(p, n);
        let (mut p, mut n) = (p, n);
        if let Some(h) = folds {
            let (t, e) = (n.any_orthonormal_vector(), voxel * 0.6);
            let b = n.cross(t);
            let slope = |d: Vec3| (h(p + d * e) - h(p - d * e)) / (2.0 * e);
            let (gt, gb, up) = (slope(t), slope(b), h(p));
            p += n * up;
            n = (n - t * gt - b * gb).normalize();
        }
        let v = Vertex {
            pos: p.into(),
            uv: wrap_uv(p, a, axis, r).into(),
            normal: pack_normal(n, 0.0),
            color: m.pack_color(ao.clamp(0.12, 1.0)),
            mat: m.pack_mat(),
        };
        out.verts.push(SkinVertex::new(v, joints, weights));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ball_is_closed_and_round() {
        let mut f = Field::default();
        f.ball(0, Vec3::ZERO, Vec3::splat(0.2), 0.01);
        let (v, idx) = polygonize(&f, 0.03);
        assert!(v.len() > 200);
        for p in &v {
            assert!((p.length() - 0.2).abs() < 0.002, "{}", p.length());
        }
        // Every edge is shared by exactly two triangles, and they face outwards.
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
        for t in idx.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| v[i as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
        }
        assert!(edges.values().all(|e| *e == 0));
    }

    #[test]
    fn weights_add_up() {
        let mut f = Field::default();
        f.limb(1, Vec3::ZERO, Vec3::Y, 0.1, 0.1, 0.02).limb(2, Vec3::Y, Vec3::Y * 2.0, 0.1, 0.1, 0.02);
        let (j, w) = f.weights(Vec3::new(0.1, 1.0, 0.0), 0.05);
        assert_eq!(w.iter().map(|x| *x as u32).sum::<u32>(), 255);
        assert!(j[..2].contains(&1) && j[..2].contains(&2));
        assert!((w[0] as i32 - w[1] as i32).abs() < 12);
    }
}
