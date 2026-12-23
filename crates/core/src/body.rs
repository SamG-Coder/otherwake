//! Anatomy shared by every humanoid: torso, limbs, hands, faces, hair, cloth.

use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::{grid, project};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub(crate) fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.92)
}
pub fn leather(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.62)
}
pub fn skin(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.6).model(model::SKIN)
}
pub fn steel(c: u32, rough: f32) -> Mat {
    Mat { layer: layer::NONE, ..Mat::metal(c, rough) }
}

/// How much bigger than usual everybody's triangles are, in hundredths.
static ROUGH: AtomicU32 = AtomicU32::new(100);
pub(crate) fn rough() -> f32 {
    ROUGH.load(Relaxed) as f32 / 100.0
}
/// Whoever is made from now on has triangles `k` times as big. On a small screen nobody sees that,
/// and a phone has less to carry.
pub fn roughen(k: f32) {
    ROUGH.store((k.clamp(1.0, 1.5) * 100.0) as u32, Relaxed);
}

/// A character under construction.
pub struct Body {
    pub mesh: SkinMesh,
    pub rig: Rig,
    pub build: Build,
    /// Multiplies the size of triangles: 1 for the hero, more for the crowd, and see [`roughen`].
    pub coarse: f32,
    /// Everything solid so far: darkens creases between garments.
    all: Field,
    /// Height of the folds in the cloth that was cut last.
    fold: std::cell::Cell<f32>,
}

impl Body {
    pub fn new(build: Build) -> Body {
        Body { mesh: SkinMesh::default(), rig: Rig::new(&build), build, coarse: rough(), all: Field::default(), fold: Default::default() }
    }
    pub fn j(&self, b: u8) -> Vec3 {
        self.rig.rest[b as usize]
    }

    pub fn fold(&self) -> f32 {
        self.fold.get()
    }

    /// Declares solids before the garments are meshed, for ambient occlusion.
    pub fn occlude(&mut self, f: &Field) {
        self.all.prims.extend(f.prims.iter().map(|p| Prim { k: 0.01, ..*p }).filter(|p| !p.cut));
    }

    pub fn wear(&mut self, f: &Field, voxel: f32, soft: f32, paint: Paint) {
        self.wear_folded(f, voxel, soft, None, paint);
    }

    /// Folds an artist would draw: a few clear ones where cloth is squeezed or pulled, at the
    /// elbow and the cuff, over the belt, at the knee and on top of the boots.
    pub fn creases(&self, amp: f32) -> impl Fn(Vec3) -> f32 + use<> {
        self.fold.set(amp);
        let r = self.rig.rest;
        move |p: Vec3| {
            let j = |b: u8| r[b as usize];
            let s = (p.x > 0.0) as usize;
            let ridge = |t: f32, w: f32| (-(t / w) * (t / w)).exp();
            let (a, e, w) = (j(ARM[s]), j(FORE[s]), j(HAND[s]));
            let d = (w - a).normalize();
            let along = (p - a).dot(d);
            let q = p - a - d * along;
            let mut h: f32 = 0.0;
            if along > 0.03 && q.length() < 0.12 {
                let (l0, l1) = (a.distance(e), a.distance(w));
                let f = q.normalize_or(Vec3::Z);
                // 1 on the inside of the elbow, `v` runs round the arm.
                let (inner, v) = (-f.z, f.dot(d.cross(Vec3::Z)));
                let env = smoothstep(-0.35, 0.6, inner);
                for (o, slope, k) in [(-0.040, 0.022, 0.7), (-0.008, -0.020, 1.0), (0.028, 0.018, 0.9)] {
                    h = h.max(ridge(along - l0 - o - v * slope, 0.0105) * env * k);
                }
                h = h.max(ridge(along - 0.085 - v * 0.040, 0.012) * smoothstep(-0.2, 0.7, inner) * 0.6);
                for (o, k) in [(0.030, 0.75), (0.062, 0.5)] {
                    h = h.max(ridge(along - l1 * 0.93 + o + v * 0.010, 0.010) * k);
                }
            } else if p.y > j(HIPS).y - 0.02 {
                let up = p.y - j(HIPS).y - 0.052;
                for (x, slope) in [(0.030, 0.55), (0.066, 0.25), (0.098, -0.20)] {
                    h = h.max(ridge(p.x.abs() - x - up * slope, 0.0085) * ridge(up - 0.035, 0.040) * 0.85);
                }
                // From the armpit across the chest.
                let y = j(CHEST).y + 0.110;
                h = h.max(ridge(p.y - y - (p.x.abs() - a.x.abs() * 0.80) * 0.75, 0.010) * smoothstep(0.045, 0.09, p.x.abs()) * 0.55);
            } else {
                let (n, f) = (j(SHIN[s]), j(FOOT[s]));
                let c = j(THIGH[s]).lerp(n, 0.5);
                let v = (p.x - c.x) / 0.07;
                for (o, slope, k) in [(0.045, 0.020, 0.55), (0.004, -0.018, 0.85), (-0.040, 0.016, 0.8)] {
                    h = h.max(ridge(p.y - n.y - o - v * slope, 0.0115) * k * smoothstep(-0.075, 0.02, p.z.abs() - 0.03 + 0.02 * v));
                }
                let t = f.y + (n.y - f.y) * 0.78;
                for (o, k) in [(0.0, 1.0), (0.040, 0.65)] {
                    h = h.max(ridge(p.y - t - o - v * 0.012, 0.014) * k);
                }
                // Fanning out from the crotch.
                let y = j(HIPS).y - 0.080;
                h = h.max(ridge(p.y - y + (p.x.abs() - 0.02) * 0.55, 0.010) * smoothstep(0.02, -0.03, p.z) * smoothstep(0.13, 0.05, p.x.abs()) * 0.6);
            }
            h * amp
        }
    }

    pub fn wear_folded(&mut self, f: &Field, voxel: f32, soft: f32, folds: Option<Folds>, paint: Paint) {
        let rig = self.rig.clone();
        let uv = move |b: u8| {
            let r = |b: u8| rig.rest[b as usize];
            for s in 0..2 {
                if (CLAV[s]..=HAND[s]).contains(&b) && b != CLAV[s] {
                    return (r(ARM[s]), (r(HAND[s]) - r(ARM[s])).normalize(), 0.055);
                }
                if (THIGH[s]..=TOE[s]).contains(&b) {
                    return (r(THIGH[s]), Vec3::NEG_Y, 0.085);
                }
            }
            (r(HIPS), Vec3::Y, 0.15)
        };
        let from = self.mesh.verts.len();
        self.mesh.append(garment(f, &self.all, voxel * self.coarse, soft, &uv, folds, paint));
        // Drawn, a chest has a light side and a dark side and is no map of its muscles: the
        // normals of the trunk lean towards those of a plain barrel.
        let (back, top) = (self.j(SPINE).z, self.j(NECK).y);
        for v in &mut self.mesh.verts[from..] {
            let trunk: u32 = (0..4).filter(|i| v.joints[*i] <= CHEST || CLAV.contains(&v.joints[*i])).map(|i| v.weights[i] as u32).sum();
            let (p, n) = (Vec3::from(v.v.pos), unpack_normal(v.v.normal));
            let barrel = Vec3::new(p.x, 0.0, (p.z - back) * 2.1).normalize_or(n);
            let k = 0.72 * trunk as f32 / 255.0 * smoothstep(top - 0.03, top - 0.13, p.y) * smoothstep(0.0, 0.4, n.dot(barrel));
            if k > 0.0 {
                let m = n.lerp(barrel * (1.0 - n.y * n.y).max(0.0).sqrt() + Vec3::Y * n.y, k).normalize_or(n);
                v.v.normal[..3].copy_from_slice(&pack_normal(m, 0.0)[..3]);
            }
        }
    }

    /// Adds a rigid piece modelled in place, in the rest pose.
    pub fn attach(&mut self, bone: u8, b: Builder) {
        self.mesh.append(b.finish().rigid(bone));
    }
    /// Same on both sides: `f` gets the side sign and the side index.
    pub fn pair(&mut self, bones: [u8; 2], f: impl Fn(&mut Builder, f32, usize, Vec3)) {
        for s in 0..2 {
            let mut b = Builder::new();
            f(&mut b, SIDE[s], s, self.j(bones[s]));
            self.attach(bones[s], b);
        }
    }

    /// The lines an artist would draw on a garment: where the sleeves are set in, and round
    /// the forearm at the given parts of its length.
    pub fn seams(&mut self, f: &Field, c: Mat, sleeve: bool, cuffs: &[f32]) {
        let ink = c.tint(0.36);
        for s in 0..2 {
            let (a, e, w) = (self.j(ARM[s]), self.j(FORE[s]), self.j(HAND[s]));
            let d = (e - a).normalize();
            let x = d.cross(Vec3::Z).normalize();
            let arc = |c: Vec3, r: f32, lean: f32, t0: f32, t1: f32| -> Vec<Vec3> { (0..=24).map(|i| { let t = lerp(t0, t1, i as f32 / 24.0) * TAU; c + (x * t.cos() + Vec3::Z * t.sin()) * r + d * lean * t.cos() }).collect() };
            let round = |c: Vec3, r: f32, lean: f32| arc(c, r, lean, 0.0, 1.0);
            if sleeve {
                // Two strokes, up from the armpit in front and behind, that run out on the shoulder.
                for (t0, t1) in [(0.20, 0.47), (0.80, 0.53)] {
                    self.crease(f, &arc(a + d * 0.030, 0.085 * self.build.bulk.max(0.8), 0.022 * -SIDE[s], t0, t1), 0.0026, ink);
                }
            }
            for t in cuffs {
                self.band(f, &round(e.lerp(w, *t), 0.060, 0.0), 0.0046, 0.0010, 0.0003, ink);
            }
        }
    }
    /// A line drawn on cloth where it folds: thick where it begins, gone where it ends.
    pub fn crease(&mut self, f: &Field, path: &[Vec3], r: f32, mat: Mat) {
        let relief = self.creases(self.fold.get());
        let lift = 0.0010 + 0.0050 * (self.coarse - 1.0).max(0.0);
        let on: Vec<(Vec3, Vec3)> = path.iter().map(|p| project(f, *p)).map(|(p, n)| (p + n * relief(p), n)).collect();
        let n = on.len();
        let start = self.mesh.verts.len() as u32;
        for (i, (p, nn)) in on.iter().enumerate() {
            let t = i as f32 / (n - 1) as f32;
            let r = r * (1.0 - t.powf(1.8)).max(0.02) * lerp(0.45, 1.0, smoothstep(0.0, 0.25, t));
            let d = (on[(i + 1).min(n - 1)].0 - on[i.saturating_sub(1)].0).normalize_or(Vec3::Y);
            let side = nn.cross(d).normalize_or(Vec3::X);
            let (joints, weights) = f.weights(*p, 0.03);
            for (x, h) in [(-1.0f32, 0.0f32), (0.0, 0.45), (1.0, 0.0)] {
                let vert = Vertex { pos: (*p + side * x * r + *nn * (lift + h * r)).into(), uv: [0.0, t], normal: pack_normal((*nn + side * x * 0.4).normalize(), 0.0), color: mat.pack_color(1.0), mat: mat.pack_mat() };
                let mut v = SkinVertex::new(vert, joints, weights);
                v.hull[3] = 0;
                self.mesh.verts.push(v);
            }
        }
        for i in 0..n as u32 - 1 {
            for k in 0..2 {
                let q = [0, 3, 4, 1].map(|o| start + i * 3 + k + o);
                self.mesh.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            }
        }
    }
    /// What an artist would draw on trousers: side seams, folds at the crotch and the knees.
    pub fn trousers(&mut self, f: &Field, c: Mat) {
        let ink = c.tint(0.36);
        let k = self.build.bulk;
        let hip = self.j(HIPS);
        for s in 0..2 {
            let x = SIDE[s];
            let (t, n, a) = (self.j(THIGH[s]), self.j(SHIN[s]), self.j(FOOT[s]));
            let line = |p: Vec3, q: Vec3, bow: Vec3| -> Vec<Vec3> { (0..=10).map(|i| { let u = i as f32 / 10.0; p.lerp(q, u) + bow * (u * PI).sin() }).collect() };
            let side: Vec<Vec3> = (0..=20).map(|i| { let u = i as f32 / 20.0; let p = if u < 0.5 { (t + v3(0.0, 0.03, 0.0)).lerp(n, u * 2.0) } else { n.lerp(a, (u - 0.5) * 1.6) }; p + v3(x * 0.2, 0.0, 0.012) }).collect();
            self.band(f, &side, 0.0040, 0.0010, 0.0003, ink);
            for z in [-0.3f32, 0.3] {
                let q = |u: f32, y: f32| v3(u * k, y, z);
                let front = z < 0.0;
                if front {
                    self.crease(f, &line(v3(hip.x, t.y - 0.075 * k, 0.0) + q(x * 0.016, 0.0), t + q(x * 0.040, -0.018), v3(0.0, -0.010, 0.0)), 0.0027, ink);
                    self.crease(f, &line(v3(hip.x, t.y - 0.092 * k, 0.0) + q(x * 0.018, 0.0), t + q(x * 0.018, -0.078), v3(0.0, -0.006, 0.0)), 0.0022, ink);
                    self.crease(f, &line(n + q(x * 0.018, 0.075), t + q(x * 0.010, -0.150), v3(x * 0.006, 0.0, 0.0)), 0.0024, ink);
                }
                let up = if front { 0.0 } else { 0.012 };
                self.crease(f, &line(n + q(-x * 0.052, 0.038 + up), n + q(x * 0.012, 0.016 + up), v3(0.0, -0.006, 0.0)), 0.0026, ink);
                self.crease(f, &line(n + q(x * 0.052, -0.004 + up), n + q(-x * 0.010, -0.026 + up), v3(0.0, -0.006, 0.0)), 0.0026, ink);
                self.crease(f, &line(n + q(-x * 0.048, -0.044 + up), n + q(x * 0.006, -0.058 + up), v3(0.0, -0.004, 0.0)), 0.0020, ink);
            }
        }
    }
    /// Folds where a sleeve bends.
    pub fn elbows(&mut self, f: &Field, c: Mat) {
        let ink = c.tint(0.42);
        let k = self.build.bulk;
        for s in 0..2 {
            let (a, e, w) = (self.j(ARM[s]), self.j(FORE[s]), self.j(HAND[s]));
            let d = (w - a).normalize();
            let out = d.cross(Vec3::Z).normalize() * SIDE[s];
            for z in [-0.12f32, 0.12] {
                let at = |u: f32, y: f32| e + out * u * k + d * y + Vec3::Z * z;
                for (p, q, r) in [((-0.036, -0.020), (0.012, -0.004), 0.0024f32), ((-0.036, 0.006), (0.016, 0.020), 0.0022), ((0.036, 0.026), (-0.006, 0.040), 0.0018)] {
                    let line: Vec<Vec3> = (0..=8).map(|i| { let u = i as f32 / 8.0; at(lerp(p.0, q.0, u), lerp(p.1, q.1, u) + 0.005 * (u * PI).sin()) }).collect();
                    self.crease(f, &line, r, ink);
                }
            }
        }
    }
    /// Points round the forearm of side `s`, a part `t` of the way from elbow to wrist.
    fn round(&self, s: usize, t: f32) -> Vec<Vec3> {
        let (e, w) = (self.j(FORE[s]), self.j(HAND[s]));
        let x = (w - e).normalize().cross(Vec3::Z).normalize();
        (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; e.lerp(w, t) + (x * a.cos() + Vec3::Z * a.sin()) * 0.075 }).collect()
    }
    /// Stripes round both sleeves: how far down the forearm, and how wide.
    pub fn cuffs(&mut self, f: &Field, at: &[(f32, f32)], c: Mat) {
        for s in 0..2 {
            for (t, w) in at {
                self.band(f, &self.round(s, *t), *w, 0.0016, 0.0006, c);
            }
        }
    }
    /// A sleeve rolled up, with the turned part standing off it.
    pub fn turned(&mut self, f: &Field, t: f32, w: f32, c: Mat) {
        for s in 0..2 {
            self.band(f, &self.round(s, t), w, 0.0060, 0.0010, c);
        }
    }
    /// Two seams down the front and two down the back that shape a waist: from a height to a
    /// height, and how far from the middle at each.
    pub fn darts(&mut self, f: &Field, c: Mat, y: (f32, f32), x: (f32, f32)) {
        for s in [-1.0f32, 1.0] {
            for z in [-0.4f32, 0.4] {
                let line: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(s * lerp(x.0, x.1, t.sqrt()) * self.build.shoulders.max(0.8), lerp(y.0, y.1, t), z) }).collect();
                self.band(f, &line, 0.0044, 0.0010, 0.0003, c.tint(0.36));
            }
        }
    }
    /// A square of other cloth sewn on with large stitches.
    pub fn patch(&mut self, f: &Field, p: Vec3, r: f32, turn: f32, c: Mat) {
        let (o, n) = project(f, p);
        let x = Vec3::Y.cross(n).normalize_or(Vec3::X);
        let y = n.cross(x);
        let q = Quat::from_axis_angle(n, turn);
        let on = |a: f32, b: f32, up: f32| { let (s, m) = project(f, o + q * (x * a + y * b) * r + n * 0.01); s + m * up };
        let mut b = Builder::new();
        b.with(c);
        let net: Vec<Vec<Vec3>> = (0..=6).map(|j| (0..=6).map(|i| on(i as f32 / 3.0 - 1.0, j as f32 / 3.0 - 1.0, 0.0032)).collect()).collect();
        grid(&mut b, &net, &|_| n);
        b.with(c.tint(0.34));
        for k in 0..4 {
            for i in 0..4 {
                let t = (i as f32 - 1.5) * 0.52;
                let turn = |a: f32, b: f32| [(a, b), (-b, a), (-a, -b), (b, -a)][k];
                let ((a0, b0), (a1, b1)) = (turn(t, 0.80), turn(t, 1.16));
                b.tube(&[on(a0, b0, 0.0045), on(a1, b1, 0.0020)], &[0.0014, 0.0014], 4, 1.0, n, true);
            }
        }
        self.lay(f, b);
    }
    /// A line down the front from `y0` to `y1` with buttons beside it.
    pub fn placket(&mut self, f: &Field, c: Mat, y: (f32, f32), buttons: usize, b: Mat) {
        let line: Vec<Vec3> = (0..=14).map(|i| v3(0.014, lerp(y.0, y.1, i as f32 / 14.0), -0.4)).collect();
        self.band(f, &line, 0.0046, 0.0010, 0.0003, c.tint(0.36));
        for i in 0..buttons {
            self.stud(f, v3(0.0, lerp(y.0, y.1, (i as f32 + 0.5) / buttons as f32), -0.4), |m| {
                m.with(b);
                m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
                m.lathe(&[(0.0, 0.0048), (0.0062, 0.0040), (0.0078, 0.0)], 12, false);
                m.pop();
            });
        }
    }

    // ------------------------------------------------------------ Anatomy

    /// `g` puffs everything out: a coat is the torso plus a centimetre or two.
    pub fn torso(&self, f: &mut Field, g: f32, female: f32) {
        let b = &self.build;
        let (hips, spine, chest, neck) = (self.j(HIPS), self.j(SPINE), self.j(CHEST), self.j(NECK));
        let t = b.torso;
        let k = b.bulk;
        let sh = b.shoulders * lerp(1.0, 0.94, female);
        f.ball(HIPS, hips + v3(0.0, -0.012, 0.004), v3(0.136 * b.hips.max(k * 0.92) + g, 0.100 * t + g, 0.104 * k + g), 0.05);
        f.ball(SPINE, spine + v3(0.0, 0.03 * t, -0.002), v3(lerp(0.116, 0.106, female) * k + g, 0.120 * t + g, 0.088 * k + g), 0.06);
        f.ball(CHEST, chest + v3(0.0, 0.085 * t, -0.002), v3(lerp(0.150, 0.168, female) * sh * k.sqrt() + g, 0.148 * t + g, 0.104 * k + g), 0.07);
        for s in 0..2 {
            let x = SIDE[s];
            let a = self.j(ARM[s]);
            if female > 0.0 {
                let k = k.sqrt() * female.sqrt();
                f.ball(CHEST, chest + v3(x * 0.052 * k, 0.092 * t, -0.060 * k), v3(0.052, 0.052, 0.044) * k + g, 0.045);
            }
            f.ball(CHEST, chest + v3(x * 0.066 * sh, 0.120 * t, -0.054), v3(0.074, 0.056, 0.046) * k + g, 0.05);
            // The shoulders slope: high at the neck, low and small where the arm begins.
            f.limb(CLAV[s], neck + v3(x * 0.026, -0.022, 0.006), a + v3(-x * 0.034, 0.004, 0.0), 0.046 * k + g * 0.7, 0.042 * k + g * 0.7, 0.06);
            f.ball(CLAV[s], a + v3(-x * 0.016, -0.004, 0.0), v3(0.052, 0.054, 0.055) * k + g, 0.05);
        }
    }

    pub fn sleeves(&self, f: &mut Field, g: f32, cuff: f32, upto: f32) {
        let k = self.build.bulk;
        for s in 0..2 {
            let (a, e, h) = (self.j(ARM[s]), self.j(FORE[s]), self.j(HAND[s]));
            f.ball(ARM[s], a + (e - a) * 0.17, v3(0.053, 0.066, 0.057) * k + g, 0.04);
            f.limb(ARM[s], a, e, 0.048 * k + g, 0.042 * k + g, 0.04);
            if upto > 0.0 {
                let end = e.lerp(h, upto);
                f.limb(FORE[s], e, end, 0.044 * k + g, 0.031 * k + g + cuff, 0.03);
            }
        }
    }

    pub fn legs(&self, f: &mut Field, g: f32) {
        let b = &self.build;
        let k = b.bulk;
        let hips = self.j(HIPS);
        f.ball(HIPS, hips + v3(0.0, -0.03, 0.006), v3(0.130 * b.hips.max(k * 0.92) + g, 0.092 + g, 0.104 * k + g), 0.05);
        for s in 0..2 {
            let (t, n, a) = (self.j(THIGH[s]), self.j(SHIN[s]), self.j(FOOT[s]));
            f.limb(THIGH[s], t + v3(0.0, -0.01, 0.0), n, 0.084 * k + g, 0.054 * k + g, 0.05);
            f.ball(THIGH[s], t + v3(0.0, -0.02, 0.040), v3(0.074, 0.082, 0.070) * k + g, 0.05);
            f.ball(SHIN[s], n + v3(0.0, 0.0, -0.012), Vec3::splat(0.050 * k + g), 0.04);
            f.limb(SHIN[s], n, a, 0.050 * k + g, 0.037 * k + g, 0.04);
            f.ball(SHIN[s], n.lerp(a, 0.30) + v3(0.0, 0.0, 0.020), v3(0.046, 0.105, 0.046) * k + g, 0.05);
        }
    }

    /// Boots or shoes up to `top` (0 ankle … 1 knee).
    pub fn feet(&self, f: &mut Field, g: f32, top: f32) {
        let k = self.build.bulk.sqrt();
        for s in 0..2 {
            let (n, a, t) = (self.j(SHIN[s]), self.j(FOOT[s]), self.j(TOE[s]));
            if top > 0.0 {
                f.limb(SHIN[s], a.lerp(n, top), a, 0.056 * k + g, 0.044 * k + g, 0.02);
            }
            f.limb(FOOT[s], a, v3(a.x, 0.036, a.z + 0.034), 0.042 * k + g * 0.6, 0.034 * k, 0.03);
            f.limb(FOOT[s], v3(a.x, 0.040, a.z + 0.01), v3(t.x, 0.034, t.z + 0.015), 0.040 * k + g * 0.4, 0.038 * k + g * 0.4, 0.035);
            f.ball(TOE[s], v3(t.x, 0.030, t.z - 0.030), v3(0.041, 0.030, 0.062) * k + g * 0.3, 0.03);
            f.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.008);
        }
    }

    /// Frame of a hand: fingers, thumb side, palm.
    pub fn hand_frame(&self, s: usize) -> (Vec3, Vec3, Vec3, Vec3) {
        let d = (self.j(HAND[s]) - self.j(ARM[s])).normalize();
        let thumb = Vec3::NEG_Z;
        let palm = d.cross(thumb).normalize() * -SIDE[s];
        // Point the palm at the body.
        let palm = if palm.x * SIDE[s] > 0.0 { -palm } else { palm };
        (self.j(HAND[s]), d, thumb, palm)
    }

    /// `curl` 0 is an open hand, 1 a fist round a handle. `part`: 0 palm, 1 fingers.
    pub fn hand(&self, f: &mut Field, s: usize, curl: f32, g: f32, part: u8) {
        let k = self.build.bulk.sqrt();
        let (w, e1, e2, e3) = self.hand_frame(s);
        let q = Quat::from_mat3(&Mat3::from_cols(e1, e2, e1.cross(e2)));
        let b = HAND[s];
        if part == 0 {
            f.limb(b, w - e1 * 0.03, w + e1 * 0.02, 0.029 * k + g, 0.027 * k + g, 0.02);
            f.block(b, w + e1 * 0.052, v3(0.042, 0.039, 0.0145) * k + g, q, 0.013 + g, 0.025);
            f.ball(b, w + e1 * 0.034 + e2 * 0.022 + e3 * 0.012, v3(0.021, 0.021, 0.021) * k + g, 0.02);
        }
        let first = part == 0;
        for i in 0..4 {
            let side = 0.0295 - 0.0195 * i as f32;
            let len = [0.92, 1.0, 0.95, 0.78][i];
            let base = w + e1 * (0.088 - 0.004 * (i as f32 - 1.0).abs()) * k + e2 * side * k;
            let a0 = lerp(0.18, 1.05, curl) + 0.05 * i as f32;
            let a1 = a0 + lerp(0.22, 1.55, curl);
            let a2 = a1 + lerp(0.15, 1.00, curl);
            let dir = |a: f32| e1 * a.cos() + e3 * a.sin();
            let p1 = base + dir(a0) * 0.040 * len * k;
            let p2 = p1 + dir(a1) * 0.026 * len * k;
            let p3 = p2 + dir(a2) * 0.020 * len * k;
            let r = 0.0092 * k;
            if first {
                f.limb(b, base - e1 * 0.01, base.lerp(p1, 0.55), r + g, r + g * 0.8, 0.008);
            } else {
                f.limb(b, base, p1, r, r * 0.95, 0.004);
                f.limb(b, p1, p2, r * 0.95, r * 0.88, 0.004);
                f.limb(b, p2, p3, r * 0.88, r * 0.76, 0.004);
            }
        }
        let t0 = w + (e1 * 0.030 + e2 * 0.034 + e3 * 0.012) * k;
        let t1 = t0 + (e1 * lerp(0.034, 0.030, curl) + e2 * lerp(0.020, 0.004, curl) + e3 * lerp(0.012, 0.028, curl)) * k;
        let t2 = t1 + (e1 * lerp(0.026, 0.012, curl) + e2 * lerp(0.006, -0.014, curl) + e3 * lerp(0.010, 0.022, curl)) * k;
        if first {
            f.limb(b, t0, t0.lerp(t1, 0.6), 0.0125 * k + g, 0.0110 * k + g * 0.8, 0.010);
        } else {
            f.limb(b, t0, t1, 0.0115 * k, 0.0105 * k, 0.004);
            f.limb(b, t1, t2, 0.0105 * k, 0.0085 * k, 0.004);
        }
    }

    /// Bare hands in one go.
    pub fn bare_hands(&mut self, curl: [f32; 2], c: u32) {
        let mut f = Field::default();
        for s in 0..2 {
            self.hand(&mut f, s, curl[s], 0.0, 0);
            self.hand(&mut f, s, curl[s], 0.0, 1);
        }
        self.wear(&f, 0.0058, 0.01, &|_, _| skin(c));
    }

    /// Centre of the head in model space.
    pub fn head(&self) -> Vec3 {
        self.j(HEAD) + v3(0.0, 0.117, -0.008) * self.build.head
    }

    // ------------------------------------------------------------ Cloth

    pub fn sheet(&mut self, s: &Sheet, at: &dyn Fn(f32, f32) -> Vec3) {
        let first = self.rig.chains.len();
        let base: Vec<u8> = s
            .strings
            .iter()
            .map(|u| {
                let pts = (0..=s.links).map(|k| at(*u, lerp(s.start, 1.0, k as f32 / s.links as f32))).collect();
                let here = self.rig.chains.len();
                let next = if here + 1 < first + s.strings.len() { Some(here + 1) } else { Some(first).filter(|_| s.wrap) };
                self.rig.chains.push(Chain { parent: s.parent, pts, stiff: s.stiff, drag: s.drag, gravity: s.gravity, wind: s.wind, keep: s.keep, swing: s.swing, next });
                self.rig.chain_base(self.rig.chains.len() - 1)
            })
            .collect();
        let weigh = |u: f32, v: f32| -> ([u8; 4], [u8; 4]) {
            let v = ((v - s.start) / (1.0 - s.start)).max(0.0);
            // Neighbouring strings.
            let n = s.strings.len();
            let (mut a, mut b, mut t) = (0, 0, 0.0);
            if n > 1 {
                if s.wrap {
                    let i = (0..n).rev().find(|&i| s.strings[i] <= u).unwrap_or(n - 1);
                    a = i;
                    b = (i + 1) % n;
                    let hi = if i + 1 == n { s.strings[0] + 1.0 } else { s.strings[i + 1] };
                    let lo = s.strings[i];
                    let u = if u < lo { u + 1.0 } else { u };
                    t = saturate((u - lo) / (hi - lo));
                } else {
                    let i = (0..n - 1).rev().find(|&i| s.strings[i] <= u).unwrap_or(0);
                    a = i;
                    b = i + 1;
                    t = saturate((u - s.strings[i]) / (s.strings[i + 1] - s.strings[i]));
                }
            }
            let x = (v * s.links as f32 - 0.5).clamp(0.0, s.links as f32 - 1.0);
            let k = (x as usize).min(s.links - 1);
            let k1 = (k + 1).min(s.links - 1);
            let y = smoothstep(0.0, 1.0, x - k as f32);
            let held = 1.0 - smoothstep(0.0, s.hold, v);
            let mut w = vec![(s.parent, held)];
            for (c, wc) in [(a, 1.0 - t), (b, t)] {
                for (q, wq) in [(k, 1.0 - y), (k1, y)] {
                    let w1 = (1.0 - held) * wc * wq;
                    if w1 > 0.004 {
                        let bone = base[c] + q as u8;
                        match w.iter_mut().find(|e| e.0 == bone) {
                            Some(e) => e.1 += w1,
                            None => w.push((bone, w1)),
                        }
                    }
                }
            }
            let arm = s.arms.map_or(0.0, |f| f(u, v));
            if arm != 0.0 {
                w.iter_mut().for_each(|e| e.1 *= 1.0 - arm.abs());
                w.push((ARM[(arm > 0.0) as usize], arm.abs()));
            }
            w.sort_by(|a, b| b.1.total_cmp(&a.1));
            pack_weights(&w)
        };
        let normal = |u: f32, v: f32| {
            let e = 0.004;
            let du = at((u + e).min(1.0), v) - at((u - e).max(0.0), v);
            let dv = at(u, (v + e).min(1.0)) - at(u, (v - e).max(0.0));
            let n = du.cross(dv).normalize_or(Vec3::Z);
            if s.flip { -n } else { n }
        };
        for inner in [false, true] {
            let start = self.mesh.verts.len() as u32;
            let mat = if inner { s.inside } else { s.outside };
            for j in 0..=s.rows {
                for i in 0..=s.cols {
                    let (u, v) = (i as f32 / s.cols as f32, j as f32 / s.rows as f32);
                    let n = normal(u, v) * if inner { -1.0 } else { 1.0 };
                    let p = at(u, v) + n * s.thick * 0.5;
                    let (joints, weights) = weigh(u, v);
                    let edge = (s.shade)(u, v);
                    let m = mat.tint(edge);
                    let vert = Vertex {
                        pos: p.into(),
                        uv: [u * s.size.x, v * s.size.y],
                        normal: pack_normal(n, 0.0),
                        color: m.pack_color(if inner { 0.30 } else { lerp(0.75, 1.0, v) }),
                        mat: m.pack_mat(),
                    };
                    self.mesh.verts.push(SkinVertex::new(vert, joints, weights));
                }
            }
            let row = s.cols as u32 + 1;
            for j in 0..s.rows as u32 {
                for i in 0..s.cols as u32 {
                    let q = [0, 1, row + 1, row].map(|o| start + j * row + i + o);
                    let t = if inner != s.flip { [q[0], q[2], q[1], q[0], q[3], q[2]] } else { [q[0], q[1], q[2], q[0], q[2], q[3]] };
                    self.mesh.idx.extend(t);
                }
            }
        }
        // Hems: a thin cord that also hides the gap between the two layers.
        if let Some((mat, r)) = s.trim {
            let mut lines: Vec<Vec<(f32, f32)>> = vec![(0..=s.cols).map(|i| (i as f32 / s.cols as f32, 1.0)).collect()];
            if !s.wrap {
                for u in [0.0, 1.0] {
                    lines.push((0..=s.rows).map(|j| (u, j as f32 / s.rows as f32)).collect());
                }
            }
            for l in lines {
                let start = self.mesh.verts.len() as u32;
                for (i, &(u, v)) in l.iter().enumerate() {
                    let p = at(u, v);
                    let (a, b) = (l[i.saturating_sub(1)], l[(i + 1).min(l.len() - 1)]);
                    let d = (at(b.0, b.1) - at(a.0, a.1)).normalize_or(Vec3::Y);
                    let n = normal(u, v);
                    let side = d.cross(n).normalize_or(Vec3::X);
                    let (joints, weights) = weigh(u, v);
                    for k in 0..5 {
                        let a = k as f32 / 4.0 * TAU;
                        let o = n * a.cos() + side * a.sin();
                        let vert = Vertex { pos: (p + o * r).into(), uv: [0.0, v], normal: pack_normal(o, 0.0), color: mat.pack_color(1.0), mat: mat.pack_mat() };
                        self.mesh.verts.push(SkinVertex::new(vert, joints, weights));
                    }
                }
                for i in 0..l.len() as u32 - 1 {
                    for k in 0..4 {
                        let q = [0, 1, 6, 5].map(|o| start + i * 5 + k + o);
                        self.mesh.idx.extend([q[0], q[2], q[1], q[0], q[3], q[2]]);
                    }
                }
            }
        }
        for c in s.cords {
            let start = self.mesh.verts.len() as u32;
            for (i, q) in c.path.iter().enumerate() {
                let r = c.r * if c.taper { (1.0 - (i as f32 / (c.path.len() - 1) as f32).powf(1.6)).max(0.02) } else { 1.0 };
                let (a, b) = (c.path[i.saturating_sub(1)], c.path[(i + 1).min(c.path.len() - 1)]);
                let n = normal(q.x, q.y);
                let d = (at(b.x, b.y) - at(a.x, a.y)).normalize_or(Vec3::Y);
                let side = d.cross(n).normalize_or(Vec3::X);
                let p = at(q.x, q.y) + n * (s.thick * 0.5 + 0.0006 + 0.08 * c.r);
                let (joints, weights) = weigh(q.x.clamp(0.0, 1.0), q.y);
                for (x, h) in [(-1.0f32, 0.0f32), (0.0, 0.45), (1.0, 0.0)] {
                    let vert = Vertex { pos: (p + (side * x + n * h) * r).into(), uv: [0.0, q.y], normal: pack_normal((n + side * x * 0.4).normalize(), 0.0), color: c.mat.pack_color(1.0), mat: c.mat.pack_mat() };
                    let mut v = SkinVertex::new(vert, joints, weights);
                    v.hull[3] = 0;
                    self.mesh.verts.push(v);
                }
            }
            for i in 0..c.path.len() as u32 - 1 {
                for k in 0..2 {
                    let q = [0, 1, 4, 3].map(|o| start + i * 3 + k + o);
                    self.mesh.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
        }
    }

    /// Sash or ribbon hanging from `a` along `dir`.
    pub fn ribbon(&mut self, parent: u8, a: Vec3, dir: Vec3, side: Vec3, len: f32, w: (f32, f32), links: usize, mat: Mat, wind: f32) {
        let strings = [0.5];
        // The good side is the one that faces away from the body.
        let flip = side.cross(dir).dot((a + dir * len * 0.5 - self.j(parent)) * v3(1.0, 0.0, 1.0)) < 0.0;
        self.sheet(
            &Sheet {
                parent,
                swing: 1.0,
                flip,
                cols: 4,
                rows: links * 5,
                strings: &strings,
                links,
                hold: 0.06,
                stiff: 0.45,
                drag: 1.5,
                gravity: 0.60,
                wind,
                outside: mat,
                inside: mat.tint(0.86),
                trim: None,
                shade: |_, v| if (v - 0.90).abs() < 0.022 || (v - 0.82).abs() < 0.010 { 0.36 } else { 1.0 },
                size: Vec2::new(w.0, len),
                ..Sheet::default()
            },
            &|u, v| {
                let ww = lerp(w.0, w.1, v);
                // A lengthwise fold.
                a + dir * len * v + side * (u - 0.5) * ww + side.cross(dir) * (((u - 0.5) * 7.0 + v * 2.0).cos() * 0.014 * (1.0 - v * 0.4) + (v * 9.0).sin() * 0.012)
            },
        );
    }

    /// Skirt or coat tails between two angles (0 = back, turns, positive to the right).
    pub fn skirt(&mut self, k: &Skirt) {
        let c = self.j(HIPS);
        let strings: Vec<f32> = if k.wrap {
            (0..k.strings).map(|i| i as f32 / k.strings as f32).collect()
        } else {
            (0..k.strings).map(|i| (i as f32 + 0.35) / (k.strings as f32 - 0.3)).collect()
        };
        let (a0, a1, top, hem, r0, r1, folds) = (k.from, k.to, k.top, k.hem, k.r0, k.r1, k.folds);
        let y0 = c.y + top;
        let (rag, teeth) = (k.rag, k.cols / 2);
        self.sheet(
            &Sheet {
                parent: HIPS,
                cols: k.cols * 2,
                rows: 12,
                strings: &strings,
                links: k.links,
                wrap: k.wrap,
                hold: 0.06,
                stiff: k.stiff,
                drag: 3.0,
                gravity: 0.8,
                wind: k.wind,
                keep: Keep::Legs(k.clear),
                outside: k.outside,
                inside: k.inside,
                trim: k.trim,
                size: Vec2::new((a1 - a0).abs() * TAU * r1.x, y0 - hem),
                flip: true,
                cords: &k.cords,
                ..Sheet::default()
            },
            &move |u, v| {
                let a = lerp(a0, a1, u) * TAU;
                // Gathered under the belt, full right below it: at the same depth for every
                // length, so that a short one stays under a long one.
                let deep = v * (y0 - hem);
                // Behind there is more under it than under the belt.
                let seat = 0.024 * smoothstep(-0.45, 0.40, a.cos()) * smoothstep(-0.01, 0.034, deep) * (1.0 - smoothstep(0.14, 0.40, deep));
                let r = (r0.lerp(r1, v) + seat + (r1 - r0) * 0.07 * smoothstep(0.0, 0.12, deep) * (1.0 - v) - 0.013 * (1.0 - smoothstep(0.0, 0.130, deep))) * (1.0 + folds * v * ((a * 8.0).sin() + 0.35 * (a * 16.0 + 0.8).sin()) * 0.050);
                v3(c.x + a.sin() * r.x, lerp(y0, hem + rag * torn(u, teeth), v), c.z + a.cos() * r.y)
            },
        );
    }
}

/// A torn edge: 0 at the points, up to 1 where the tears end, between points in straight lines.
pub(crate) fn torn(u: f32, teeth: usize) -> f32 {
    let x = u * teeth as f32;
    let i = x.floor();
    let t = (x - i) * 2.0 - 1.0;
    let tear = (i as usize + (t > 0.0) as usize) % teeth.max(1);
    t.abs() * (0.45 + 0.55 * ((tear * 7 + 3) % 11) as f32 / 10.0)
}

pub struct Skirt {
    pub from: f32,
    pub to: f32,
    pub top: f32,
    /// Height of the hem above the ground.
    pub hem: f32,
    pub r0: Vec2,
    pub r1: Vec2,
    pub folds: f32,
    pub cols: usize,
    pub strings: usize,
    pub links: usize,
    pub wrap: bool,
    /// Distance to the legs, for layers that lie over others.
    pub clear: f32,
    pub stiff: f32,
    pub wind: f32,
    pub outside: Mat,
    pub inside: Mat,
    pub trim: Option<(Mat, f32)>,
    /// How deep the hem is torn.
    pub rag: f32,
    pub cords: Vec<Cord>,
}

/// A line stitched onto cloth, as wide as `r` to both sides; places are parts of the sheet,
/// across and down.
#[derive(Clone)]
pub struct Cord {
    pub mat: Mat,
    pub r: f32,
    pub path: Vec<Vec2>,
    /// Runs out to a point at its end.
    pub taper: bool,
}

impl Cord {
    /// Straight across at height `v`.
    pub fn level(mat: Mat, r: f32, v: f32) -> Cord {
        Cord { mat, r, path: (0..=96).map(|i| Vec2::new(i as f32 / 96.0, v)).collect(), taper: false }
    }
    /// The lines a skirt falls in: some from the waist, some from the hem, none all the way
    /// and no two alike.
    pub fn folds(mat: Mat, r: f32, n: usize) -> Vec<Cord> {
        let j = |i: usize, k: usize| ((i * 7 + k * 5 + n * 3) % 11) as f32 / 10.0;
        (0..n)
            .map(|i| {
                let u = (i as f32 + 0.5 + 0.55 * (j(i, 0) - 0.5)) / n as f32;
                let (v0, v1) = if i % 2 == 0 { (0.045, lerp(0.30, 0.62, j(i, 1))) } else { (0.985, lerp(0.62, 0.26, j(i, 2))) };
                let bow = (j(i, 3) - 0.5) * 0.10 / n as f32;
                Cord { mat, r, path: (0..=14).map(|k| { let t = k as f32 / 14.0; Vec2::new(u + bow * (t * PI).sin(), lerp(v0, v1, t)) }).collect(), taper: true }
            })
            .collect()
    }
    /// The folds of a cape: broad bands of shade from the shoulders and up from the hem, each
    /// with a line along it.
    pub fn drape(m: Mat, r: f32, n: usize) -> Vec<Cord> {
        let j = |i: usize, k: usize| ((i * 7 + k * 5 + n * 3) % 11) as f32 / 10.0;
        let mut all = vec![];
        for i in 0..n * 2 - 1 {
            let u = (i as f32 + 1.0 + 0.5 * (j(i, 0) - 0.5)) / (n * 2) as f32;
            let (v0, v1) = if i % 2 == 0 { (0.988, lerp(0.36, 0.10, j(i, 1))) } else { (0.03, lerp(0.42, 0.78, j(i, 2))) };
            // They fan out from the shoulders like the cloth itself.
            let line = |off: f32, v0: f32, v1: f32| -> Vec<Vec2> { (0..=16).map(|k| { let t = k as f32 / 16.0; Vec2::new(u + off * (1.0 - t) + (j(i, 3) - 0.5) * 0.030 * (t * PI).sin(), lerp(v0, v1, t)) }).collect() };
            let wide = r * lerp(0.7, 1.25, j(i, 4)) * if i % 2 == 0 { 1.0 } else { 0.62 };
            all.push(Cord { mat: m.tint(0.60), r: wide, path: line(0.0, v0, v1), taper: true });
            all.push(Cord { mat: m.tint(0.30), r: r * 0.13, path: line(if j(i, 5) > 0.5 { 0.9 } else { -0.9 } * wide * 0.8, v0, lerp(v0, v1, 0.90)), taper: true });
        }
        all
    }
    /// Up and down between two heights, `n` times.
    pub fn zigzag(mat: Mat, r: f32, v: (f32, f32), n: usize) -> Cord {
        Cord { mat, r, path: (0..=n * 8).map(|i| { let x = i as f32 / 8.0; Vec2::new(x / n as f32, lerp(v.0, v.1, (x.fract() * 2.0 - 1.0).abs())) }).collect(), taper: false }
    }
    /// A twig with leaves to both sides, `n` pairs of them, `h` high.
    pub fn twig(mat: Mat, r: f32, v: f32, h: f32, n: usize) -> Vec<Cord> {
        let w = 1.0 / n as f32;
        let mut all = vec![Cord { mat, r: r * 0.8, path: (0..=n * 8).map(|i| { let u = i as f32 / (n * 8) as f32; Vec2::new(u, v + h * 0.12 * (u * n as f32 * TAU).sin()) }).collect(), taper: false }];
        for i in 0..n * 2 {
            let u = (i as f32 + 0.5) * 0.5 * w;
            let s = if i % 2 == 0 { -1.0 } else { 1.0 };
            let at = |t: f32, b: f32| Vec2::new(u + w * (0.36 * t + b * 0.5 * s * (t * PI).sin()), v + h * 0.12 * (u * n as f32 * TAU).sin() + s * h * (0.95 * t - b.abs() * 0.0) - b * h * 0.55 * (t * PI).sin() * s);
            let mut path: Vec<Vec2> = (0..=7).map(|j| at(j as f32 / 7.0, 0.17)).collect();
            path.extend((0..7).rev().map(|j| at(j as f32 / 7.0, -0.17)));
            all.push(Cord { mat, r, path, taper: false });
        }
        all
    }
}

pub struct Sheet<'a> {
    pub parent: u8,
    pub cols: usize,
    pub rows: usize,
    /// Where along `u` the simulated strings hang.
    pub strings: &'a [f32],
    pub links: usize,
    pub wrap: bool,
    /// Part of the length that lies still before the strings begin.
    pub start: f32,
    /// Fraction of the length that follows the parent bone.
    pub hold: f32,
    pub thick: f32,
    pub stiff: f32,
    pub drag: f32,
    pub gravity: f32,
    pub wind: f32,
    pub keep: Keep,
    pub swing: f32,
    pub outside: Mat,
    pub inside: Mat,
    pub trim: Option<(Mat, f32)>,
    pub shade: fn(f32, f32) -> f32,
    pub size: Vec2,
    pub flip: bool,
    pub cords: &'a [Cord],
    /// How much of a place goes with the upper arm, left ones counted negative.
    pub arms: Option<&'a dyn Fn(f32, f32) -> f32>,
}

impl Default for Sheet<'_> {
    fn default() -> Self {
        Sheet {
            parent: HIPS,
            cols: 8,
            rows: 10,
            strings: &[0.5],
            links: 4,
            wrap: false,
            start: 0.0,
            hold: 0.15,
            thick: 0.006,
            stiff: 1.0,
            drag: 2.0,
            gravity: 1.0,
            wind: 1.0,
            keep: Keep::Nothing,
            swing: 0.95,
            outside: cloth(0xffffff),
            inside: cloth(0x888888),
            trim: None,
            shade: |_, _| 1.0,
            size: Vec2::ONE,
            flip: false,
            cords: &[],
            arms: None,
        }
    }
}

impl Body {
    /// Something long and limp skinned to its own chain: a tail, a rope.
    pub fn rope(&mut self, parent: u8, pts: Vec<Vec3>, chain: Chain, detail: usize, radius: &dyn Fn(f32) -> f32, mat: &dyn Fn(f32) -> Mat) {
        let links = pts.len() - 1;
        self.rig.chains.push(Chain { parent, pts: pts.clone(), ..chain });
        let base = self.rig.chain_base(self.rig.chains.len() - 1);
        let n = links * detail;
        let mut b = Builder::new();
        let line: Vec<Vec3> = (0..=n).map(|i| curve(&pts, i as f32 / n as f32)).collect();
        let radii: Vec<f32> = (0..=n).map(|i| radius(i as f32 / n as f32)).collect();
        b.with(mat(0.0));
        b.tube(&line, &radii, 10, 1.0, Vec3::X, false);
        let mut m = b.finish().rigid(0);
        for (i, v) in m.verts.iter_mut().enumerate() {
            let t = (i / 11) as f32 / n as f32;
            v.v.color = mat(t).pack_color(1.0);
            let x = (t * links as f32 - 0.5).max(0.0);
            let k = x as usize;
            let (p, q) = (k.min(links - 1), (k + 1).min(links - 1));
            let y = smoothstep(0.0, 1.0, x - k as f32);
            let (j, w) = if p == q { pack_weights(&[(base + p as u8, 1.0)]) } else { pack_weights(&[(base + p as u8, 1.0 - y), (base + q as u8, y)]) };
            v.joints = j;
            v.weights = w;
        }
        self.mesh.append(m);
    }

}

/// Matrix that puts a weapon, modelled blade-up at the origin, into a hand.
pub fn grip(rig: &Rig, s: usize) -> Mat4 {
    let w = rig.rest[HAND[s] as usize];
    let d = (w - rig.rest[ARM[s] as usize]).normalize();
    let y = Vec3::NEG_Z;
    let m = Mat3::from_cols(d, y, d.cross(y));
    let palm = d.cross(Vec3::NEG_Z).normalize() * -SIDE[s];
    let palm = if palm.x * SIDE[s] > 0.0 { -palm } else { palm };
    Mat4::from_translation(w + d * 0.082 + palm * 0.026) * Mat4::from_mat3(m)
}
