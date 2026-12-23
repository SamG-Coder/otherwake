//! Garments and armour that hug a body: belts, straps, collars, plates, capes.

use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

/// Nearest point on the surface of a field, and the normal there.
pub fn project(f: &Field, p: Vec3) -> (Vec3, Vec3) {
    let mut q = p;
    for _ in 0..12 {
        let d = f.eval(q);
        if d.abs() < 0.0003 {
            break;
        }
        q -= f.normal(q, 0.003) * d * 0.9;
    }
    (q, f.normal(q, 0.004))
}

/// Smooth surface through rows of points, facing the way `out` says.
pub fn grid(b: &mut Builder, rows: &[Vec<Vec3>], out: &dyn Fn(Vec3) -> Vec3) {
    let (n, m) = (rows.len(), rows[0].len());
    let slope = |i: usize, j: usize| {
        let du = rows[(i + 1).min(n - 1)][j] - rows[i.saturating_sub(1)][j];
        let dv = rows[i][(j + 1).min(m - 1)] - rows[i][j.saturating_sub(1)];
        du.cross(dv)
    };
    let turned: f32 = (0..n * m).map(|k| slope(k / m, k % m).dot(out(rows[k / m][k % m]))).sum();
    let s = turned.signum();
    let base = b.mesh.verts.len() as u32;
    for (i, row) in rows.iter().enumerate() {
        for (j, p) in row.iter().enumerate() {
            let g = slope(i, j) * s;
            let g = if g.length_squared() < 1e-12 { out(*p) } else { g };
            b.vert(*p, g.normalize_or(Vec3::Y), Vec2::new(j as f32 / m as f32, i as f32 / n as f32));
        }
    }
    let m = m as u32;
    for i in 0..n as u32 - 1 {
        for j in 0..m - 1 {
            let a = base + i * m + j;
            if s > 0.0 {
                b.quad_idx(a, a + m, a + m + 1, a + 1);
            } else {
                b.quad_idx(a, a + 1, a + m + 1, a + m);
            }
        }
    }
}

/// The line along which a solid cuts through a garment, found from rough guesses.
pub fn seam(on: &Field, cut: Solid, near: impl Iterator<Item = Vec3>) -> Vec<Vec3> {
    let q = Prim { solid: cut, bone: 0, k: 0.01, cut: false };
    let mut v: Vec<Vec3> = near
        .map(|mut p| {
            for _ in 0..30 {
                p -= on.normal(p, 0.003) * on.eval(p);
                p -= q.normal(p) * q.dist(p);
            }
            p
        })
        .collect();
    v.push(v[0]);
    v
}

/// Horizontal ring of points round the body at height `y`; angle 0 is the back.
pub fn ring(c: Vec3, y: f32, r: Vec2, from: f32, to: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let a = lerp(from, to, i as f32 / n as f32) * TAU;
            v3(c.x + a.sin() * r.x, y, c.z + a.cos() * r.y)
        })
        .collect()
}

impl Body {
    /// Flat strap laid along `path` on the surface of `f`, `lift` above it.
    pub fn band(&mut self, f: &Field, path: &[Vec3], w: f32, t: f32, lift: f32, mat: Mat) {
        // What is only a line lies on the folds; a belt lies across them.
        let relief = self.creases(self.fold());
        // The coarser the figure, the further its surface may lie off the true one.
        let lift = if t < 0.0012 { lift + 0.0075 * (self.coarse - 1.0).max(0.0) } else { lift };
        let on: Vec<(Vec3, Vec3)> = path.iter().map(|p| project(f, *p)).map(|(p, n)| (if t < 0.0012 { p + n * relief(p) } else { p }, n)).collect();
        let n = on.len();
        let closed = on[0].0.distance(on[n - 1].0) < 0.004;
        let start = self.mesh.verts.len() as u32;
        let mut along = 0.0;
        for i in 0..n {
            let (p, nn) = on[i];
            let (a, b) = if closed {
                (on[(i + n - 2) % (n - 1)].0, on[(i + 1) % (n - 1)].0)
            } else {
                (on[i.saturating_sub(1)].0, on[(i + 1).min(n - 1)].0)
            };
            let d = (b - a).normalize_or(Vec3::X);
            let side = nn.cross(d).normalize_or(Vec3::Y);
            let (joints, weights) = f.weights(p, 0.03);
            if i > 0 {
                along += p.distance(on[i - 1].0);
            }
            // Rounded rectangle: outer face flat, edges turned in.
            let sec = [(-0.5, 0.0, -0.9, 0.3), (-0.46, 0.8, -0.5, 0.86), (-0.36, 1.0, 0.0, 1.0), (0.36, 1.0, 0.0, 1.0), (0.46, 0.8, 0.5, 0.86), (0.5, 0.0, 0.9, 0.3)];
            for (s, h, ns, nh) in sec {
                let q = p + side * s * w + nn * (lift + h * t);
                let m = if h > 0.9 { mat } else { mat.tint(0.72) };
                let v = Vertex {
                    pos: q.into(),
                    uv: [along, s * w],
                    normal: pack_normal((side * ns + nn * nh).normalize(), 0.0),
                    color: m.pack_color(1.0),
                    mat: m.pack_mat(),
                };
                self.mesh.verts.push(SkinVertex::new(v, joints, weights));
            }
        }
        for i in 0..n as u32 - 1 {
            for k in 0..5 {
                let a = start + i * 6 + k;
                self.mesh.idx.extend([a, a + 6, a + 7, a, a + 7, a + 1]);
            }
        }
    }

    /// Runs `make` in a frame on the surface: +Z out of the body, +Y up.
    pub fn stud(&mut self, f: &Field, p: Vec3, make: impl FnOnce(&mut Builder)) {
        let (q, n) = project(f, p);
        let (joints, weights) = f.weights(q, 0.02);
        let mut b = Builder::new();
        let x = Vec3::Y.cross(n).normalize_or(Vec3::X);
        b.push(Mat4::from_translation(q) * Mat4::from_mat3(Mat3::from_cols(x, n.cross(x), n)));
        make(&mut b);
        let mut m = b.finish().rigid(0);
        for v in &mut m.verts {
            v.joints = joints;
            v.weights = weights;
        }
        self.mesh.append(m);
    }

    pub fn buckle(&mut self, f: &Field, p: Vec3, w: f32, h: f32, lift: f32, mat: Mat) {
        self.stud(f, p, |b| {
            b.with(mat);
            for s in [-1.0f32, 1.0] {
                b.cube(v3(s * (w - 0.003), 0.0, lift), v3(0.003, h, 0.003), 0.0012);
                b.cube(v3(0.0, s * (h - 0.003), lift), v3(w, 0.003, 0.003), 0.0012);
            }
            b.cube(v3(0.0, 0.0, lift + 0.001), v3(w * 0.9, 0.0018, 0.002), 0.0008);
        });
    }

    pub fn pouch(&mut self, f: &Field, p: Vec3, half: Vec3, mat: Mat, clasp: Mat) {
        self.stud(f, p, |b| {
            b.with(mat);
            b.cube(v3(0.0, -half.y * 0.2, half.z), half, half.z * 0.5);
            b.with(mat.tint(0.8));
            b.cube(v3(0.0, half.y * 0.42, half.z * 1.16), v3(half.x * 1.05, half.y * 0.45, half.z * 0.98), half.z * 0.45);
            b.with(clasp);
            b.cube(v3(0.0, half.y * 0.02, half.z * 2.16), v3(0.007, 0.007, 0.003), 0.002);
        });
    }

    /// Borders the hole a capsule has cut for the neck.
    pub fn neckline(&mut self, on: &Field, cut: Solid, w: f32, mat: Mat) {
        let Solid::Limb { a, b, ra, rb } = cut else { return };
        let mut near = vec![];
        for i in 0..14 {
            near.push(a.lerp(b, i as f32 / 14.0) + v3(-lerp(ra, rb, i as f32 / 14.0), 0.0, -0.06));
        }
        for i in 0..=14 {
            let t = i as f32 / 14.0 * PI;
            near.push(b + v3(-t.cos(), 0.0, t.sin() - 0.2) * rb);
        }
        for i in (0..14).rev() {
            near.push(a.lerp(b, i as f32 / 14.0) + v3(lerp(ra, rb, i as f32 / 14.0), 0.0, -0.06));
        }
        near.push(a + v3(0.0, -ra, -0.06));
        let line = seam(on, cut, near.into_iter());
        self.band(on, &line, w, 0.0032, 0.0006, mat);
    }
    /// Borders both armholes, each cut by an ellipsoid.
    pub fn armholes(&mut self, on: &Field, cut: &dyn Fn(usize) -> Solid, w: f32, mat: Mat) {
        for s in 0..2 {
            let Solid::Ball { c, r, rot } = cut(s) else { return };
            let near = (0..28).map(|i| {
                let t = i as f32 / 28.0 * TAU;
                c + v3(-SIDE[s] * r.x * 0.7, r.y * 0.8 * t.cos(), 0.075 * t.sin())
            });
            let line = seam(on, Solid::Ball { c, r, rot }, near);
            self.band(on, &line, w, 0.0032, 0.0006, mat);
        }
    }

    /// Shirt collar folded down: it stands round the neck and falls onto `on`, `back` wide at
    /// the nape and running out to two points, `front` long, at the throat.
    pub fn flaps(&mut self, on: &Field, r: Vec2, h: f32, back: f32, front: f32, gap: f32, mat: Mat) {
        let c = self.j(NECK) + v3(0.0, -0.022, 0.004);
        let n = 26;
        let mut b = Builder::new();
        for s in [-1.0f32, 1.0] {
            let mut stand = vec![vec![], vec![]];
            let mut fall = vec![vec![]; 5];
            for i in 0..=n {
                // From the nape round to the throat.
                let u = i as f32 / n as f32;
                let a = u * (PI - gap);
                let d = v3(s * a.sin(), 0.0, a.cos());
                // Down onto the shirt first: the collar begins where the neck comes out of it.
                let mut foot = c + v3(d.x * r.x, 0.080, d.z * r.y);
                for _ in 0..24 {
                    foot.y -= on.eval(foot).clamp(-0.01, 0.02);
                }
                let c = v3(c.x, foot.y, c.z);
                let top = foot + Vec3::Y * h * lerp(1.0, 0.45, u.powf(2.4));
                let w = lerp(back, front, smoothstep(0.45, 1.0, u));
                let tip = smoothstep(0.72, 1.0, u);
                let out = c + v3(d.x * (r.x + w * 0.85) + s * tip * front * 0.42, -w * lerp(0.30, 0.85, tip), d.z * (r.y + w * 0.85));
                let (q, nn) = project(on, out);
                let q = q + nn * 0.0045;
                let fold = top + d * 0.006 + Vec3::Y * 0.002;
                stand[0].push(top - Vec3::Y * 0.030);
                stand[1].push(top);
                for (k, row) in fall.iter_mut().enumerate() {
                    let t = k as f32 / 4.0;
                    row.push(if k == 0 { top } else { fold.lerp(q, (t - 0.25) / 0.75) + (d * 0.5 + Vec3::Y * 0.5) * 0.010 * (t * PI).sin() });
                }
            }
            b.with(mat.tint(0.75));
            grid(&mut b, &stand, &|p| (c - p) * v3(1.0, 0.0, 1.0));
            b.with(mat);
            grid(&mut b, &fall, &|p| (p - c) * v3(1.0, 0.0, 1.0) + Vec3::Y * 0.02);
            // Its edge, or white lies on white and nobody sees a collar.
            b.with(mat.tint(0.40));
            let edge: Vec<Vec3> = fall[4].iter().zip(&fall[3]).map(|(p, q)| *p + (*p - *q).normalize_or(Vec3::Y) * 0.0004).collect();
            b.tube(&edge, &[0.0011; 27], 5, 1.0, Vec3::Y, true);
        }
        self.attach(CHEST, b);
    }

    /// Ribbon tied in a bow, `w` from the knot to the end of a loop.
    pub fn bow(&mut self, on: &Field, p: Vec3, w: f32, mat: Mat) {
        self.stud(on, p, |b| {
            for x in [-1.0f32, 1.0] {
                b.with(mat);
                let q = |a: f32, c: f32, z: f32| v3(x * a, c, z) * w;
                b.tube(&[q(0.05, 0.0, 0.30), q(0.35, 0.10, 0.42), q(0.75, 0.16, 0.36), q(1.0, 0.12, 0.26)], &[w * 0.10, w * 0.30, w * 0.40, w * 0.24], 10, 0.42, Vec3::Z, true);
                b.with(mat.tint(0.85));
                b.tube(&[q(0.05, -0.05, 0.26), q(0.24, -0.55, 0.24), q(0.40, -1.15, 0.16), q(0.44, -1.50, 0.12)], &[w * 0.09, w * 0.17, w * 0.22, w * 0.20], 8, 0.22, Vec3::Z, true);
            }
            b.with(mat.tint(1.1));
            b.at(v3(0.0, 0.0, w * 0.36), Quat::IDENTITY);
            b.blob(2, |d| d * v3(0.17, 0.19, 0.17) * w);
            b.pop();
        });
    }

    /// Standing collar, open at the throat.
    pub fn collar(&mut self, h: f32, r0: Vec2, flare: f32, gap: f32, out: Mat, inside: Mat, trim: Option<(Mat, f32)>) {
        let c = self.j(NECK) + v3(0.0, -0.045, 0.004);
        let n = 30;
        let mut b = Builder::new();
        let at = |u: f32, v: f32, t: f32| {
            let a = lerp(gap, 1.0 - gap, u) * TAU + PI;
            let front = (u - 0.5).abs() * 2.0;
            // Rises at the back, dips towards the front corners.
            let top = h * lerp(1.0, 0.86, front.powf(3.0));
            let r = r0 * (1.0 + flare * v.powf(1.5)) + t;
            v3(c.x + a.sin() * r.x, c.y + v * top - 0.030 * front * front * (1.0 - v), c.z + a.cos() * r.y - 0.012 * front)
        };
        for (t, m, inner) in [(0.0032, out, false), (-0.0032, inside, true)] {
            b.with(m);
            let base = b.mesh.verts.len() as u32;
            for j in 0..=4 {
                for i in 0..=n {
                    let (u, v) = (i as f32 / n as f32, j as f32 / 4.0);
                    let e = 0.01;
                    let nn = (at((u + e).min(1.0), v, t) - at((u - e).max(0.0), v, t)).cross(at(u, v + e, t) - at(u, v - e, t)).normalize();
                    b.ao = if inner { 0.5 } else { lerp(0.7, 1.0, v) };
                    b.vert(at(u, v, t), if inner { -nn } else { nn }, Vec2::new(u * 0.6, v * h));
                }
            }
            for j in 0..4 {
                for i in 0..n {
                    let a = base + j * (n + 1) + i;
                    if inner {
                        b.quad_idx(a, a + n + 1, a + n + 2, a + 1);
                    } else {
                        b.quad_idx(a, a + 1, a + n + 2, a + n + 1);
                    }
                }
            }
        }
        b.ao = 1.0;
        let (m, r) = trim.unwrap_or((out, 0.0034));
        b.with(m);
        let mut pts: Vec<Vec3> = (0..=4).map(|j| at(0.0, j as f32 / 4.0, 0.0)).collect();
        pts.extend((1..=n).map(|i| at(i as f32 / n as f32, 1.0, 0.0)));
        pts.extend((0..4).rev().map(|j| at(1.0, j as f32 / 4.0, 0.0)));
        let radii = vec![r; pts.len()];
        b.tube(&pts, &radii, 6, 1.0, Vec3::Z, true);
        self.attach(CHEST, b);
    }

    /// Loose rings of cloth round the neck.
    pub fn scarf(&self, f: &mut Field, r: f32, t: f32, up: f32) {
        let c = self.j(NECK) + v3(0.0, up - 0.012, -0.006);
        for (turn, (dy, rr, tt)) in [(0.016, 1.0, 1.0), (-0.020, 1.16, 1.06)].into_iter().enumerate() {
            let n = 12;
            let at = |i: usize| {
                let a = i as f32 / n as f32 * TAU;
                let front = -a.cos();
                // Close to the nape, loose in front.
                let nape = (-front).max(0.0);
                let rr = rr * (1.0 - 0.20 * nape);
                let w = (a * 2.0 + turn as f32 * 2.1).sin() * 0.006;
                c + v3(a.sin() * r * rr, dy - 0.012 * front.max(0.0) * rr + 0.024 * nape + w, a.cos() * r * rr * 0.98 - 0.010 * front.max(0.0))
            };
            for i in 0..n {
                let nape = (i as f32 / n as f32 * TAU).cos().max(0.0);
                let tt = t * tt * (1.0 + 0.12 * ((i * 5 + turn * 3) as f32).sin()) * (1.0 - 0.22 * nape);
                f.limb(if turn == 0 { NECK } else { CHEST }, at(i), at((i + 1) % n), tt, tt, 0.012);
            }
        }
    }

    /// The same rings as cloth one can see: two laps in pleats, the upper lying over the lower,
    /// each tucked in somewhere, and some of the folds drawn in ink.
    pub fn wound(&mut self, r: f32, t: f32, up: f32, mat: Mat) {
        let c = self.j(NECK) + v3(0.0, up - 0.012, -0.006);
        const PLEATS: f32 = 0.92;
        // bone, height, radius, width, dip in front, lean, where it is tucked in, seed
        for (bone, y, wide, high, dip, lean, tucked, seed) in [(CHEST, -0.53 * t, 1.20, 1.32, 1.18 * t, 0.50, 1.95f32, 0.7f32), (NECK, 0.73 * t, 1.0, 1.06, 0.67 * t, 0.05, 4.35, 2.9)] {
            let tuck = move |a: f32| (-(wrap_angle(a - tucked) / 0.55).powi(2)).exp();
            // The pleats run a little askew.
            let drift = move |a: f32| a / TAU + 0.52 * (a + seed).sin() + 0.18 * (2.0 * a + seed * 1.7).sin();
            // Going up from a lip the cloth falls back, until the next lip hangs over it.
            let lip = |x: f32| {
                let f = x.rem_euclid(1.0);
                if f < 0.15 { smoothstep(0.0, 0.15, f) } else { 1.0 - (f - 0.15) / 0.85 }
            };
            let mid = |a: f32| {
                let front = -a.cos();
                let (fr, nape) = (front.max(0.0), (-front).max(0.0));
                let rr = r * wide * (1.0 - 0.18 * nape);
                c + v3(a.sin() * rr, y - dip * fr + 0.024 * nape + 0.007 * (a + seed * 1.6).sin(), a.cos() * rr * 0.98 - 0.010 * fr)
            };
            // `q` runs round the cut: 0 out, a quarter up.
            let at = |a: f32, q: f32| {
                let front = -a.cos();
                let (fr, nape) = (front.max(0.0), (-front).max(0.0));
                let e = v3(a.sin(), 0.0, a.cos());
                let tilt = lean * fr;
                let (u, o) = (Vec3::Y * tilt.cos() - e * tilt.sin(), e * tilt.cos() + Vec3::Y * tilt.sin());
                let (s, k) = q.sin_cos();
                let full = (1.0 - 0.22 * nape) * t;
                let pleat = if k > 0.0 { 0.21 * k.sqrt() * (1.0 - 0.5 * nape) * (lip(s * PLEATS + drift(a)) - 0.5) } else { 0.0 };
                mid(a) + u * s * full * high * (1.0 - 0.32 * tuck(a)) + o * full * (0.74 * k.signum() * k.abs().powf(0.75) * (1.0 - 0.12 * tuck(a)) + pleat)
            };
            let normal = |a: f32, q: f32| {
                let e = 0.02;
                let n = (at(a, q + e) - at(a, q - e)).cross(at(a + e, q) - at(a - e, q)).normalize_or(Vec3::Y);
                if n.dot(at(a, q) - mid(a)) < 0.0 { -n } else { n }
            };
            let mut b = Builder::new();
            b.with(mat);
            // The rows run along the pleats, or their edges come out as saws.
            let (n, m) = (60u32, 66u32);
            for i in 0..=n {
                let a = i as f32 / n as f32 * TAU;
                for j in 0..=m {
                    let q = j as f32 / m as f32 * TAU - drift(a) / PLEATS;
                    b.ao = if q.cos() > 0.05 { lerp(0.62, 1.0, lip(q.sin() * PLEATS + drift(a))) } else { 0.7 };
                    b.vert(at(a, q), normal(a, q), Vec2::new(a, q));
                }
            }
            for i in 0..n {
                for j in 0..m {
                    let k = i * (m + 1) + j;
                    b.quad_idx(k, k + m + 1, k + m + 2, k + 1);
                }
            }
            b.ao = 1.0;
            // Lines along some of the lips, never all the way round.
            b.with(mat.tint(0.34));
            for l in -3..5 {
                let s = |a: f32| (l as f32 + 0.20 - drift(a)) / PLEATS;
                let ok: Vec<f32> = (0..=80).map(|i| lerp(0.30, 1.70, i as f32 / 80.0) * PI).filter(|a| s(*a).abs() < 0.84).collect();
                let Some((a0, a1)) = ok.first().zip(ok.last()) else { continue };
                let h = |k: i32| ((l * 7 + k * 5 + (seed * 10.0) as i32) .rem_euclid(11)) as f32 / 10.0;
                let (a0, a1) = (lerp(*a0, *a1, 0.34 * h(1)), lerp(*a0, *a1, 1.0 - 0.34 * h(2)));
                if a1 - a0 < 0.45 {
                    continue;
                }
                let line: Vec<Vec3> = (0..=28).map(|i| { let a = lerp(a0, a1, i as f32 / 28.0); let q = s(a).clamp(-0.98, 0.98).asin(); at(a, q) + normal(a, q) * 0.0011 }).collect();
                let thick: Vec<f32> = (0..=28).map(|i| (0.056 * t * (i as f32 / 28.0 * PI).sin().max(0.0).powf(0.7)).max(0.00005)).collect();
                b.tube(&line, &thick, 5, 1.0, Vec3::Y, false);
            }
            self.attach(bone, b);
        }
    }

    /// End of a scarf: out of the collar, over its edge and down the back.
    pub fn tail(&mut self, x: f32, under: f32, len: f32, w: f32, links: usize, mat: Mat, wind: f32) {
        let n = self.j(NECK);
        let bend = [(0.000, 0.076), (0.040, 0.098), (0.066, 0.119), (0.0755, 0.140), (0.070, 0.160), (0.048, 0.174)].map(|(y, z)| n + v3(x, y - under, z - under));
        let dir = v3(0.06, -0.96, 0.27).normalize();
        let side = v3(1.0, 0.05, 0.0).normalize();
        let arc: f32 = bend.windows(2).map(|w| w[0].distance(w[1])).sum();
        let whole = arc + len;
        let start = arc / whole;
        let line = |d: f32| if d < arc { curve(&bend, d / arc) } else { bend[5] + dir * (d - arc) };
        let ink = mat.tint(0.34);
        let fold = |u: f32, v0: f32, v1: f32| Cord { mat: ink, r: 0.0019, path: (0..=24).map(|i| { let t = i as f32 / 24.0; Vec2::new(u + 0.05 * (t * PI).sin(), lerp(v0, v1, t)) }).collect(), taper: true };
        self.sheet(
            &Sheet {
                parent: CHEST,
                keep: Keep::Back(0.050),
                swing: 1.35,
                cols: 10,
                rows: links * 5 + 8,
                strings: &[0.5],
                links,
                start,
                hold: 0.06,
                stiff: 0.45,
                drag: 1.5,
                gravity: 0.60,
                wind,
                outside: mat,
                inside: mat.tint(0.86),
                trim: None,
                shade: |_, v| if (v - 0.915).abs() < 0.020 || (v - 0.845).abs() < 0.010 { 0.36 } else { 1.0 },
                size: Vec2::new(w, whole),
                flip: true,
                cords: &[fold(0.24, 0.10, 0.52), fold(0.62, 0.06, 0.36), fold(0.44, 0.80, 0.42), fold(0.80, 0.78, 0.30)],
                ..Sheet::default()
            },
            &|u, v| {
                let q = u * 2.0 - 1.0;
                // Gathered at the collar, wide below, and cut to a point.
                let ww = w * lerp(0.70, 1.0, smoothstep(0.0, 0.7, v));
                let v = v - 0.085 * q.abs() * v.powi(8);
                let d = v * whole;
                let down = (line(d + 0.004) - line(d - 0.004)).normalize();
                let pleats = (q * lerp(6.5, 3.5, smoothstep(0.0, 0.6, v)) + v * 2.0).cos() * lerp(0.007, 0.012, smoothstep(0.05, 0.4, v));
                line(d) + side * q * 0.5 * ww + side.cross(down) * (pleats + ((v * 9.0).sin() * 0.012) * smoothstep(start, start + 0.15, v))
            },
        );
    }

    /// Cape hung from the shoulders.
    pub fn cape(&mut self, k: &Cape) {
        let (a, n) = (self.j(ARM[R]), self.j(NECK));
        let strings: Vec<f32> = (0..k.strings).map(|i| (i as f32 + 0.3) / (k.strings as f32 - 0.4)).collect();
        let (w0, w1, hem, back, folds) = (a.x * k.wide, k.hem_w, k.hem, k.back, k.folds);
        let top = n.y + k.top;
        let (rag, teeth) = (k.rag, k.cols / 4);
        let at = move |u: f32, v: f32| {
            let x = (u - 0.5) * 2.0;
            let w = lerp(w0, w1, smoothstep(0.0, 1.0, v.powf(0.8)));
            // Drapes over the shoulders at the top, folds deepen downwards.
            let over = (1.0 - v).powf(6.0);
            let z = back * smoothstep(0.0, 0.16, v) + 0.028 + (x * folds).cos() * 0.024 * smoothstep(0.05, 0.6, v) - x * x * lerp(0.075, 0.03, v);
            let y = lerp(top, hem + 0.05 * (x * x) * k_curve(v) + rag * torn(u, teeth), v) - 0.052 * x * x * over;
            v3(x * w, y, n.z + z)
        };
        self.sheet(
            &Sheet {
                parent: CHEST,
                cols: k.cols,
                rows: 18,
                strings: &strings,
                links: k.links,
                hold: 0.12,
                stiff: k.stiff,
                drag: 2.2,
                gravity: 0.85,
                wind: k.wind,
                keep: Keep::Legs(0.0),
                swing: 1.05,
                outside: k.outside,
                inside: k.inside,
                trim: k.trim,
                size: Vec2::new(w1, top - hem),
                shade: k.shade,
                flip: true,
                cords: &k.cords,
                ..Sheet::default()
            },
            &at,
        );
        if k.roll > 0.0 {
            let mut b = Builder::new();
            b.with(k.outside);
            let line: Vec<Vec3> = (0..=20).map(|i| at(i as f32 / 20.0, 0.085)).collect();
            let thick: Vec<f32> = (0..=20).map(|i| { let x = i as f32 / 10.0 - 1.0; k.roll * (1.0 + 0.18 * (i % 2) as f32) * (1.0 - 0.45 * x.abs().powf(4.0)) }).collect();
            b.tube(&line, &thick, 8, 0.9, Vec3::Z, true);
            self.attach(CHEST, b);
        }
    }

    /// A pedlar's pack: roll of bedding on top, pan and lantern at the sides, a map sticking out.
    pub fn pack(&mut self) {
        let (n, h, k) = (self.j(NECK), self.j(HIPS), self.build.bulk);
        let (hide, dark, brass) = (leather(0x9a6a3e), leather(0x5e3f26), steel(0xd0a04a, 0.32));
        let back = 0.105 * k + 0.030;
        let (y0, y1) = (h.y + 0.150, n.y - 0.010);
        let (cy, hy) = ((y0 + y1) * 0.5, (y1 - y0) * 0.5);
        let mut b = Builder::new();
        // The bag, fuller below than above, and its lid.
        let c = v3(0.0, cy, back + 0.085);
        b.with(hide);
        b.at(c, Quat::IDENTITY);
        b.blob(4, |d| { let e = |x: f32| x.abs().powf(0.42) * x.signum(); let q = v3(e(d.x), e(d.y), e(d.z)); let l = 1.0 + 0.10 * (-q.y); v3(q.x * 0.135 * l, q.y * hy, q.z * 0.082 * l) });
        b.with(leather(0xb8834e));
        b.at(v3(0.0, hy * 0.62, 0.004), Quat::IDENTITY);
        b.blob(4, |d| { let e = |x: f32| x.abs().powf(0.45) * x.signum(); v3(e(d.x) * 0.142, e(d.y) * hy * 0.46, e(d.z) * 0.090) });
        b.pop();
        for x in [-0.062f32, 0.062] {
            b.with(dark);
            b.cube(v3(x, hy * 0.10, 0.092), v3(0.0115, hy * 0.62, 0.0042), 0.002);
            b.with(brass);
            b.cube(v3(x, -hy * 0.02, 0.098), v3(0.0165, 0.0150, 0.0035), 0.002);
            b.with(dark);
            b.cube(v3(x, -hy * 0.02, 0.1015), v3(0.0090, 0.0080, 0.0020), 0.001);
        }
        // A pocket, with a patch of the colour she had left.
        b.with(leather(0x7f5430));
        b.cube(v3(0.0, -hy * 0.58, 0.090), v3(0.064, hy * 0.27, 0.026), 0.018);
        b.with(cloth(0x2f8a86));
        b.cube(v3(-0.092, -hy * 0.46, 0.084), v3(0.026, 0.026, 0.0030), 0.002);
        // Bedding.
        for (r, m) in [(0.052f32, cloth(0x2f8a86)), (0.030, cloth(0xe8c878))] {
            b.with(m);
            let l = if r > 0.04 { 0.172 } else { 0.180 };
            b.cylinder(v3(-l, hy + r * 0.0 + 0.050, 0.002), v3(l, hy + 0.050, 0.002), r, r, 14, true);
        }
        b.with(dark);
        for x in [-0.085f32, 0.085] {
            b.cylinder(v3(x - 0.010, hy + 0.050, 0.002), v3(x + 0.010, hy + 0.050, 0.002), 0.0555, 0.0555, 14, true);
        }
        // Map.
        b.with(cloth(0xeadfbe));
        b.cylinder(v3(0.098, hy * 0.30, 0.052), v3(0.128, hy + 0.215, 0.070), 0.0170, 0.0170, 10, true);
        b.with(cloth(0xb23a30));
        b.cylinder(v3(0.1195, hy + 0.118, 0.0637), v3(0.1213, hy + 0.134, 0.0649), 0.0186, 0.0186, 10, true);
        // Pan.
        b.with(steel(0x4a4e58, 0.42));
        b.at(v3(-0.158, -hy * 0.10, 0.020), Quat::from_rotation_z(PI * 0.5));
        b.lathe(&[(0.0, 0.0), (0.052, 0.0), (0.062, -0.016), (0.058, -0.016), (0.050, -0.004), (0.0, -0.004)], 16, true);
        b.pop();
        b.with(dark);
        b.beam(v3(-0.156, -hy * 0.10 + 0.058, 0.020), v3(-0.152, -hy * 0.10 + 0.170, 0.020), 0.008, 0.005, Vec3::X, 0.001);
        // Lantern, lit: customers come at any hour.
        b.at(v3(0.168, -hy * 0.30, 0.030), Quat::IDENTITY);
        b.with(brass);
        b.lathe(&[(0.0, 0.062), (0.012, 0.056), (0.030, 0.038), (0.030, 0.032)], 10, true);
        b.lathe(&[(0.030, -0.034), (0.030, -0.042), (0.0, -0.042)], 10, true);
        b.with(Mat::glow(0xffb45a, 1.4));
        b.lathe(&[(0.0, 0.032), (0.022, 0.030), (0.025, 0.0), (0.022, -0.034), (0.0, -0.034)], 10, true);
        b.with(dark);
        b.beam(v3(0.0, 0.060, 0.0), v3(-0.034, 0.105, 0.0), 0.0045, 0.0045, Vec3::Z, 0.001);
        b.pop();
        b.pop();
        self.attach(CHEST, b);
    }

    /// Short cape all round: over the shoulders, then straight down, longer in front and behind.
    pub fn capelet(&mut self, len: f32, out: Mat, inside: Mat, trim: (Mat, f32), cords: &[Cord]) {
        let (a, n, k) = (self.j(ARM[R]), self.j(NECK), self.build.bulk);
        let (rx, rz) = (a.x + 0.062 * k + 0.010, 0.112 * k + 0.030);
        let over = n.y + 0.022 - (a.y + 0.066 * k);
        let down = (self.j(FORE[R]) - a).normalize();
        let up = Vec3::Z.cross(down).normalize();
        let strings: Vec<f32> = (0..12).map(|i| i as f32 / 12.0).collect();
        // What covers the shoulders lies on the arms and goes where they go.
        let arms = |u: f32, v: f32| { let sn = (u * TAU).sin(); sn.signum() * smoothstep(0.42, 0.86, sn.abs()) * smoothstep(0.26, 0.60, v) * 0.92 };
        self.sheet(
            &Sheet { parent: CHEST, cols: 96, rows: 14, strings: &strings, links: 2, wrap: true, hold: 0.66, swing: 0.5, stiff: 7.0, drag: 3.0, gravity: 0.7, wind: 0.35, outside: out, inside, trim: Some(trim), size: Vec2::new(1.2, 0.3), flip: true, cords, arms: Some(&arms), ..Sheet::default() },
            &move |u, v| {
                let t = u * TAU;
                let (sn, cs) = t.sin_cos();
                // Modelled over arms that stand off a little: there it goes down along them.
                let along = saturate((v - 0.24) / 0.76) * (len + 0.030);
                let phi = (cs.atan2(sn.abs()) / 1.13 * 1.62).clamp(-1.7, 1.7);
                let sleeve = v3(a.x, a.y, a.z) + down * along + (up * phi.cos() + Vec3::Z * phi.sin()) * (0.054 * k + 0.021 + 0.012 * along / 0.2);
                let sleeve = v3(sleeve.x * sn.signum(), sleeve.y, sleeve.z);
                let edge = ((sn.abs() / rx).powf(2.3) + (cs.abs() / rz).powf(2.3)).powf(-1.0 / 2.3);
                let q = (v / 0.55).min(1.0);
                let d = saturate((v - 0.40) / 0.60);
                let fold = 1.0 + 0.040 * d * ((t * 7.0).cos() + 0.3 * (t * 14.0).cos());
                let r = lerp(0.060 * k.sqrt() + 0.006, edge, (q * PI * 0.5).sin()) * fold + 0.022 * d;
                let front = cs * cs;
                let y = n.y + 0.022 - lerp(over, over + 0.020, front) * q * q - len * d.powf(1.15) * lerp(0.72, 1.0, front.powf(1.5));
                let plain = v3(n.x + sn * r, y, n.z - 0.010 + cs * r);
                plain.lerp(sleeve, smoothstep(0.40, 0.84, sn.abs()) * smoothstep(0.20, 0.52, v))
            },
        );
    }

    /// Curved plate over a joint: a cap cut from an ellipsoid.
    pub fn cap(&mut self, bone: u8, c: Vec3, r: Vec3, rot: Quat, keep: f32, lip: f32, mat: Mat, edge: Mat) {
        let mut b = Builder::new();
        b.at(c, rot);
        let segs = 26u32;
        let rings = 9;
        let max = keep.acos();
        let at = |i: usize, s: u32, g: f32| {
            let t = i as f32 / rings as f32 * max;
            let a = s as f32 / segs as f32 * TAU;
            v3(t.sin() * a.cos(), t.cos(), t.sin() * a.sin()) * (r + g)
        };
        for inner in [false, true] {
            let g = if inner { -0.004 } else { 0.0 };
            b.with(if inner { mat.tint(0.4) } else { mat });
            let base = b.mesh.verts.len() as u32;
            for i in 0..=rings {
                for s in 0..=segs {
                    let p = at(i, s, g);
                    let n = (p / (r * r)).normalize_or(Vec3::Y);
                    b.vert(p, if inner { -n } else { n }, Vec2::new(p.x, p.z) * 1.4);
                }
            }
            for i in 0..rings as u32 {
                for s in 0..segs {
                    let a = base + i * (segs + 1) + s;
                    let q = [a, a + 1, a + segs + 2, a + segs + 1];
                    if inner {
                        b.quad_idx(q[0], q[3], q[2], q[1]);
                    } else {
                        b.quad_idx(q[0], q[1], q[2], q[3]);
                    }
                }
            }
        }
        b.with(edge);
        let pts: Vec<Vec3> = (0..=segs).map(|s| at(rings, s, 0.0)).collect();
        b.tube(&pts, &vec![lip; pts.len()], 6, 1.0, Vec3::Y, false);
        b.pop();
        self.attach(bone, b);
    }

    /// A pointed plate, ridged down the middle, that starts at `root` and runs along `dir`.
    /// All of it is flat, so that light breaks on it in planes.
    #[allow(clippy::too_many_arguments)]
    pub fn leaf(&mut self, bone: u8, root: Vec3, dir: Vec3, up: Vec3, k: Leaf, lip: f32, mat: Mat, edge: Mat) {
        const AT: [(f32, f32); 5] = [(0.0, 0.76), (0.26, 1.0), (0.56, 0.86), (0.80, 0.48), (1.0, 0.0)];
        let d = dir.normalize();
        let u = (up - d * up.dot(d)).normalize_or(d.any_orthonormal_vector());
        let s = d.cross(u);
        // Across from one edge to the other: how far out, how far down.
        let p = |i: usize, x: f32, y: f32| {
            let (t, w) = AT[i];
            root + d * k.len * (t - 0.10 * x.abs() * w) + u * (k.curl * k.len * t * t - k.drop * y * w) + s * x * w * k.w
        };
        const SEC: [(f32, f32); 5] = [(-1.0, 1.0), (-0.56, 0.26), (0.0, 0.0), (0.56, 0.26), (1.0, 1.0)];
        let mut b = Builder::new();
        for inner in [false, true] {
            b.with(if inner { mat.tint(0.35) } else { mat });
            let g = if inner { u * -0.004 } else { Vec3::ZERO };
            for i in 0..AT.len() - 1 {
                for j in 0..SEC.len() - 1 {
                    let q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| p(i, SEC[j].0, SEC[j].1) + g);
                    let q = if inner { [q[0], q[3], q[2], q[1]] } else { q };
                    if i + 2 == AT.len() {
                        b.tri3(q[0], if inner { q[2] } else { q[1] }, if inner { q[3] } else { q[2] });
                    } else {
                        b.quad(q[0], q[1], q[2], q[3]);
                    }
                }
            }
        }
        if lip > 0.0 {
            b.with(edge);
            let n = AT.len();
            let mut rim: Vec<Vec3> = (0..n).map(|i| p(i, -1.0, 1.0)).collect();
            rim.extend((0..n - 1).rev().map(|i| p(i, 1.0, 1.0)));
            rim.extend(SEC.iter().rev().skip(1).map(|&(x, y)| p(0, x, y)));
            b.tube(&rim, &vec![lip; rim.len()], 5, 1.0, u, false);
        }
        self.attach(bone, b);
    }

    /// Pointed plates over a shoulder, one above the other; the topmost rises to a horn.
    pub fn spaulder(&mut self, s: usize, size: f32, mat: Mat, edge: Mat) {
        let x = SIDE[s];
        let (a, e) = (self.j(ARM[s]), self.j(FORE[s]));
        let d = (e - a).normalize();
        let o = (Vec3::X * x - d * d.x * x).normalize();
        let k = self.build.bulk * size;
        let lip = 0.0046 * k.sqrt();
        self.leaf(ARM[s], a + (d * 0.070 + o * 0.048) * k, d + o * 0.20, o, Leaf { len: 0.185 * k, w: 0.080 * k, drop: 0.062 * k, curl: 0.10 }, lip, mat, edge);
        self.leaf(ARM[s], a + (d * 0.010 + o * 0.060) * k, d + o * 0.42, o, Leaf { len: 0.205 * k, w: 0.096 * k, drop: 0.070 * k, curl: 0.12 }, lip, mat, edge);
        self.leaf(CLAV[s], a + v3(-x * 0.074, 0.060, 0.0) * k, v3(x, 0.06, 0.0), Vec3::Y, Leaf { len: 0.265 * k, w: 0.114 * k, drop: 0.078 * k, curl: 0.30 }, lip, mat, edge);
    }

    /// Attaches something modelled on the surface of a garment, so that it bends with it.
    pub fn lay(&mut self, f: &Field, b: Builder) {
        let mut m = b.finish().rigid(0);
        for v in &mut m.verts {
            (v.joints, v.weights) = f.weights(Vec3::from(v.v.pos), 0.03);
        }
        self.mesh.append(m);
    }

    /// Three overlapping plates over a shoulder.
    pub fn pauldron(&mut self, s: usize, size: f32, mat: Mat, edge: Mat) {
        let x = SIDE[s];
        let a = self.j(ARM[s]);
        let k = self.build.bulk * size;
        for (i, (dx, dy, r, keep, bone)) in [(0.074, -0.082, 0.099, 0.30, ARM[s]), (0.040, -0.044, 0.105, 0.24, ARM[s]), (0.002, 0.004, 0.110, 0.16, CLAV[s])].into_iter().enumerate() {
            let tilt = Quat::from_rotation_z(-x * [0.92, 0.84, 0.42][i]);
            self.cap(bone, a + v3(x * dx, dy + 0.004, 0.0) * k, v3(r * 0.92, r * 0.86, r * 1.02) * k, tilt, keep, 0.0036, mat, edge);
        }
    }

    pub fn boots(&mut self, g: f32, top: f32, mat: Mat, sole: Mat, straps: Option<Mat>) {
        let mut f = Field::default();
        self.feet(&mut f, g, top);
        let k = self.build.bulk.sqrt();
        let mut soles = Field::default();
        for s in 0..2 {
            let (a, t) = (self.j(FOOT[s]), self.j(TOE[s]));
            soles.limb(FOOT[s], v3(a.x, 0.012, a.z + 0.036), v3(t.x, 0.012, t.z), 0.036 * k + g * 0.6, 0.042 * k + g * 0.5, 0.03);
            soles.ball(TOE[s], v3(t.x, 0.012, t.z - 0.030), v3(0.043, 0.026, 0.066) * k + g * 0.4, 0.03);
            soles.carve_block(v3(a.x, 0.024 + 0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.004);
            soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
        }
        self.occlude(&f);
        // Two rings where the leather gives at the ankle.
        let folds = |p: Vec3| {
            let r = |t: f32| (-(t / 0.010) * (t / 0.010)).exp();
            (r(p.y - 0.128 - p.z * 0.35) + 0.7 * r(p.y - 0.158 + p.z * 0.25)) * 0.0045
        };
        self.wear_folded(&f, 0.0095, 0.03, Some(&folds), &move |_, _| mat);
        self.wear(&soles, 0.0095, 0.02, &move |_, _| sole);
        for s in 0..2 {
            let (n, a) = (self.j(SHIN[s]), self.j(FOOT[s]));
            let rim = a.lerp(n, top + 0.02);
            // Folded top.
            let path = ring(rim, rim.y - 0.012, Vec2::splat(0.075), 0.0, 1.0, 16);
            self.band(&f, &path, 0.036, 0.007, 0.0, mat.tint(1.35));
            if let Some(m) = straps {
                for h in [0.22, 0.52f32] {
                    let q = a.lerp(n, top * h + 0.06);
                    self.band(&f, &ring(q, q.y, Vec2::splat(0.07), 0.0, 1.0, 14), 0.018, 0.0035, 0.0, m);
                    let x = SIDE[s];
                    self.buckle(&f, q + v3(x * 0.07, 0.0, -0.01), 0.010, 0.012, 0.005, Mat::metal(0x9a9a98, 0.4));
                }
            }
        }
    }
}

fn k_curve(v: f32) -> f32 {
    v * v
}

pub struct Cape {
    pub top: f32,
    pub hem: f32,
    /// Half width at the shoulders, in shoulder widths, and at the hem in metres.
    pub wide: f32,
    pub hem_w: f32,
    pub back: f32,
    pub folds: f32,
    pub cols: usize,
    pub strings: usize,
    pub links: usize,
    pub stiff: f32,
    pub wind: f32,
    pub outside: Mat,
    pub inside: Mat,
    pub trim: Option<(Mat, f32)>,
    pub shade: fn(f32, f32) -> f32,
    /// How deep the hem is torn.
    pub rag: f32,
    /// Thickness of the roll of cloth across the shoulders that it hangs from.
    pub roll: f32,
    pub cords: Vec<Cord>,
}

/// A plate of armour in the shape of a leaf.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub len: f32,
    /// Half width, and how far the sides fall off.
    pub w: f32,
    pub drop: f32,
    /// How much the point rises, as a part of the length.
    pub curl: f32,
}

/// A blade from `y0` upwards. `shape` holds how far along, then the left and the right edge;
/// `flat` covers the middle `inner` of the width and `edge` the ground rest. Eight clean
/// facets, so that light breaks on it in lines.
pub fn blade(b: &mut Builder, y0: f32, len: f32, thick: f32, inner: f32, shape: &[(f32, f32, f32)], flat: Mat, edge: Mat) {
    let wide = shape.iter().fold(0.0f32, |a, s| a.max(s.1 + s.2));
    let at = |s: &(f32, f32, f32), u: f32, side: f32| {
        let x = if u < 0.0 { u * s.1 } else { u * s.2 };
        let body = ((s.1 + s.2) / wide).max(0.0).sqrt();
        let z = if u.abs() > inner { (1.0 - u.abs()) / (1.0 - inner) } else { lerp(0.55, 1.0, u.abs() / inner) };
        v3(x, y0 + len * s.0, side * thick * 0.5 * body * z)
    };
    for side in [-1.0f32, 1.0] {
        for (m, a, c) in [(edge, -1.0f32, -inner), (flat, -inner, 0.0), (flat, 0.0, inner), (edge, inner, 1.0)] {
            b.with(m);
            for w in shape.windows(2) {
                let q = [at(&w[0], a, side), at(&w[0], c, side), at(&w[1], c, side), at(&w[1], a, side)];
                let q = if side > 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
                if q[2].distance(q[3]) < 1e-4 {
                    b.tri3(q[0], q[1], q[2]);
                } else if q[0].distance(q[1]) < 1e-4 {
                    b.tri3(q[0], q[2], q[3]);
                } else {
                    b.quad(q[0], q[1], q[2], q[3]);
                }
            }
        }
    }
}

/// Everything below the blade: a cross-guard, a wrapped grip around the origin, and a pommel.
pub fn hilt(b: &mut Builder, guard: f32, fittings: Mat, wrap: Mat) {
    let y0 = 0.075;
    b.with(fittings);
    if guard > 0.0 {
        b.tube(&[v3(-guard, y0 + 0.014, 0.0), v3(-guard * 0.5, y0 - 0.002, 0.0), v3(0.0, y0 - 0.004, 0.0), v3(guard * 0.5, y0 - 0.002, 0.0), v3(guard, y0 + 0.014, 0.0)], &[0.0090, 0.0100, 0.0150, 0.0100, 0.0090], 8, 0.9, Vec3::Z, true);
        for s in [-1.0f32, 1.0] {
            b.at(v3(s * guard, y0 + 0.014, 0.0), Quat::IDENTITY);
            b.blob(2, |d| d * 0.0135);
            b.pop();
        }
    }
    b.at(v3(0.0, -0.098, 0.0), Quat::IDENTITY);
    b.blob(2, |d| d * v3(0.023, 0.021, 0.017));
    b.pop();
    b.with(wrap);
    let pts: Vec<Vec3> = (0..=20).map(|i| v3(0.0, lerp(-0.084, y0 - 0.008, i as f32 / 20.0), 0.0)).collect();
    let radii: Vec<f32> = (0..=20).map(|i| 0.0128 + 0.0016 * ((i % 2) as f32) + 0.0015 * (i as f32 / 20.0 * PI).sin()).collect();
    b.tube(&pts, &radii, 9, 0.86, Vec3::Z, false);
}
