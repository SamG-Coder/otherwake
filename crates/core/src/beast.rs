//! Creatures that do not stand like people: wolves, slimes and the stone golem.

use crate::body::*;
use crate::cast::Gear;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::scene::{joint, Joint};
use crate::sdf::*;
use crate::tailor::{grid, project};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3};

// ---------------------------------------------------------------- Wolves

pub mod paw {
    pub const PELVIS: usize = 0;
    pub const SPINE: usize = 1;
    pub const CHEST: usize = 2;
    pub const NECK: usize = 3;
    pub const HEAD: usize = 4;
    pub const JAW: usize = 5;
    pub const EAR: [usize; 2] = [6, 7];
    /// First joint of each leg: front left, front right, hind left, hind right.
    pub const LEG: [usize; 4] = [8, 11, 14, 17];
    pub const COUNT: usize = 20;
}

/// Like [`Pose`], made of plain numbers so that it blends.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Stance {
    pub hips: Vec3,
    pub lean: Vec3,
    pub spine: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    /// Paw offsets from standing, metres.
    pub paws: [Vec3; 4],
    /// Paw pitch: positive lifts the heel.
    pub curl: [f32; 4],
    pub jaw: f32,
    /// 1 flattens the ears.
    pub ears: f32,
    pub tail: f32,
}

const NUMS: usize = std::mem::size_of::<Stance>() / 4;

impl Default for Stance {
    fn default() -> Self {
        Stance {
            hips: Vec3::ZERO,
            lean: Vec3::ZERO,
            spine: Vec3::ZERO,
            neck: Vec3::ZERO,
            head: Vec3::ZERO,
            paws: [Vec3::ZERO; 4],
            curl: [0.0; 4],
            jaw: 0.0,
            ears: 0.0,
            tail: 0.0,
        }
    }
}

impl Stance {
    pub fn lerp(&self, o: &Stance, t: f32) -> Stance {
        let (a, b): (&[f32; NUMS], &[f32; NUMS]) = (bytemuck::cast_ref(self), bytemuck::cast_ref(o));
        let mut r = [0.0f32; NUMS];
        for i in 0..NUMS {
            r[i] = a[i] + (b[i] - a[i]) * t;
        }
        bytemuck::cast(r)
    }
}

#[derive(Clone, Debug)]
pub struct Quad {
    pub rest: [Vec3; paw::COUNT],
    /// Ends of the paws.
    pub toes: [Vec3; 4],
    pub tail: Vec<Vec3>,
}

impl Default for Quad {
    fn default() -> Self {
        let v = Vec3::new;
        let mut r = [Vec3::ZERO; paw::COUNT];
        r[paw::PELVIS] = v(0.0, 0.80, 0.40);
        r[paw::SPINE] = v(0.0, 0.83, 0.12);
        r[paw::CHEST] = v(0.0, 0.84, -0.22);
        r[paw::NECK] = v(0.0, 0.93, -0.46);
        r[paw::HEAD] = v(0.0, 1.10, -0.66);
        r[paw::JAW] = v(0.0, 1.065, -0.70);
        let mut toes = [Vec3::ZERO; 4];
        for (i, x) in [-1.0f32, 1.0, -1.0, 1.0].into_iter().enumerate() {
            let l = paw::LEG[i];
            if i < 2 {
                r[paw::EAR[i]] = v(x * 0.060, 1.175, -0.640);
                r[l] = v(x * 0.115, 0.76, -0.36);
                r[l + 1] = v(x * 0.130, 0.49, -0.27);
                r[l + 2] = v(x * 0.125, 0.17, -0.34);
                toes[i] = v(x * 0.125, 0.025, -0.41);
            } else {
                r[l] = v(x * 0.100, 0.76, 0.42);
                r[l + 1] = v(x * 0.130, 0.50, 0.29);
                r[l + 2] = v(x * 0.120, 0.25, 0.53);
                toes[i] = v(x * 0.120, 0.025, 0.45);
            }
        }
        let tail = (0..=5).map(|i| { let t = i as f32 / 5.0; v(0.0, 0.84 - 0.20 * t - 0.10 * t * t, 0.52 + 0.46 * t) }).collect();
        Quad { rest: r, toes, tail }
    }
}

#[derive(Clone, Copy)]
pub struct Gait {
    pub pos: [Vec3; paw::COUNT],
    pub rot: [Quat; paw::COUNT],
}

impl Quad {
    pub const JOINTS: usize = paw::COUNT + 5;

    pub fn solve(&self, p: &Stance) -> Gait {
        use paw::*;
        let r = &self.rest;
        let mut pos = *r;
        let mut rot = [Quat::IDENTITY; COUNT];
        pos[PELVIS] = r[PELVIS] + p.hips;
        rot[PELVIS] = bend(p.lean);
        let chain = [(SPINE, PELVIS, p.spine * 0.5), (CHEST, SPINE, p.spine * 0.5), (NECK, CHEST, p.neck), (HEAD, NECK, p.head), (JAW, HEAD, Vec3::new(p.jaw * 0.52, 0.0, 0.0))];
        for (c, q, b) in chain {
            pos[c] = pos[q] + rot[q] * (r[c] - r[q]);
            rot[c] = rot[q] * bend(b);
        }
        for i in 0..2 {
            let x = SIDE[i];
            pos[EAR[i]] = pos[HEAD] + rot[HEAD] * (r[EAR[i]] - r[HEAD]);
            rot[EAR[i]] = rot[HEAD] * Quat::from_rotation_x(p.ears * 1.0) * Quat::from_rotation_z(-x * p.ears * 0.35);
        }
        for i in 0..4 {
            let l = LEG[i];
            let body = if i < 2 { CHEST } else { PELVIS };
            pos[l] = pos[body] + rot[body] * (r[l] - r[body]);
            // The paw goes where it is told; the ankle follows from its pitch.
            let toe = self.toes[i] + p.paws[i];
            let q = Quat::from_rotation_x(-p.curl[i]);
            let ankle = toe + q * (r[l + 2] - self.toes[i]);
            let (l1, l2) = (r[l].distance(r[l + 1]), r[l + 1].distance(r[l + 2]));
            let pole = Vec3::new(0.0, 0.0, if i < 2 { 1.0 } else { -1.0 });
            let d = ankle - pos[l];
            let len = d.length().clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.998);
            let dir = d.normalize_or(Vec3::NEG_Y);
            let c = ((l1 * l1 + len * len - l2 * l2) / (2.0 * l1 * len)).clamp(-1.0, 1.0);
            let side = (pole - dir * pole.dot(dir)).normalize_or(Vec3::X);
            pos[l + 1] = pos[l] + (dir * c + side * (1.0 - c * c).sqrt()) * l1;
            pos[l + 2] = pos[l] + dir * len;
            let p0 = pole;
            rot[l] = turn(r[l + 1] - r[l], p0, pos[l + 1] - pos[l], pole);
            rot[l + 1] = turn(r[l + 2] - r[l + 1], p0, pos[l + 2] - pos[l + 1], pole);
            rot[l + 2] = q;
        }
        Gait { pos, rot }
    }

    pub fn joints(&self, g: &Gait, world: &Mat4, out: &mut Vec<Joint>) {
        for b in 0..paw::COUNT {
            let m = Mat4::from_rotation_translation(g.rot[b], g.pos[b]) * Mat4::from_translation(-self.rest[b]);
            out.push(joint(&(*world * m)));
        }
    }

    /// The tail as a rig chain, so [`Strings`] can swing it.
    pub fn tail_rig(&self) -> Rig {
        let mut rig = Rig::new(&Build::default());
        rig.rest[0] = self.rest[paw::PELVIS];
        rig.chains.push(Chain { parent: 0, pts: self.tail.clone(), stiff: 7.0, drag: 3.0, gravity: 0.25, wind: 0.2, keep: Keep::Nothing, swing: 0.9, next: None });
        rig
    }
    /// What [`Strings`] needs to know about the hips.
    pub fn tail_solved(&self, g: &Gait, lift: f32) -> Solved {
        let mut s = Solved { pos: [Vec3::ZERO; bone::COUNT], rot: [Quat::IDENTITY; bone::COUNT], mouth: 0.0, lids: 0.0 };
        s.pos[0] = g.pos[paw::PELVIS];
        s.rot[0] = g.rot[paw::PELVIS] * Quat::from_rotation_x(-lift);
        s
    }
}

/// What tells the wolves apart.
struct Coat {
    dark: u32,
    mid: u32,
    pale: u32,
    eye: u32,
    /// Length of the mane.
    mane: f32,
    /// Light in the tips of the fur.
    glow: Option<u32>,
}

/// The pack, its Alpha, and the one that only walks at night.
const COATS: [Coat; 3] = [
    Coat { dark: 0x3d4860, mid: 0x5d6b88, pale: 0xd6dce8, eye: 0xffc42e, mane: 1.0, glow: None },
    Coat { dark: 0x272b3f, mid: 0x424a68, pale: 0xb4bdd2, eye: 0xff4530, mane: 1.22, glow: None },
    Coat { dark: 0x10111d, mid: 0x1c1f38, pale: 0x3a4078, eye: 0xa9e4ff, mane: 1.38, glow: Some(0x6f86ff) },
];

/// A wolf the height of a pony: 0 one of the pack, 1 the Alpha, 2 Nocturne.
/// Drawn rather than groomed: a lean body, big paws, and fur only where it makes the shape,
/// in fat pointed clumps.
pub fn wolf(kind: u8) -> SkinMesh {
    let k = &COATS[kind as usize];
    let (dark, mid, pale) = (k.dark, k.mid, k.pale);
    let q = Quad::default();
    let r = q.rest;
    let v = Vec3::new;
    let b = |i: usize| i as u8;
    let mut f = Field::default();
    f.ball(b(paw::CHEST), v(0.0, 0.755, -0.24), v(0.168, 0.232, 0.290), 0.08);
    f.ball(b(paw::SPINE), v(0.0, 0.825, 0.10), v(0.104, 0.118, 0.300), 0.10);
    f.ball(b(paw::PELVIS), v(0.0, 0.795, 0.40), v(0.122, 0.134, 0.180), 0.09);
    f.limb(b(paw::NECK), v(0.0, 0.860, -0.40), v(0.0, 1.060, -0.610), 0.162, 0.104, 0.10);
    f.ball(b(paw::NECK), v(0.0, 0.850, -0.48), v(0.122, 0.160, 0.120), 0.09);
    for i in 0..4 {
        let x = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let l = paw::LEG[i];
        let t = q.toes[i];
        if i < 2 {
            f.ball(b(l), r[l] + v(-x * 0.010, -0.050, 0.030), v(0.070, 0.160, 0.105), 0.07);
            f.limb(b(l), r[l], r[l + 1], 0.072, 0.050, 0.06);
            f.limb(b(l + 1), r[l + 1], r[l + 2], 0.050, 0.034, 0.03);
        } else {
            f.ball(b(l), r[l] + v(-x * 0.004, -0.110, -0.050), v(0.076, 0.190, 0.140), 0.07);
            f.limb(b(l), r[l], r[l + 1], 0.088, 0.058, 0.06);
            f.limb(b(l + 1), r[l + 1], r[l + 2], 0.052, 0.031, 0.03);
        }
        f.limb(b(l + 2), r[l + 2], t + v(0.0, 0.026, 0.030), 0.033, 0.040, 0.02);
        f.ball(b(l + 2), t + v(0.0, 0.018, -0.004), v(0.060, 0.042, 0.078), 0.02);
        for s in [-1.0f32, 0.0, 1.0] {
            f.ball(b(l + 2), t + v(s * 0.034, 0.010, -0.066 + 0.014 * s.abs()), v(0.021, 0.027, 0.034), 0.008);
        }
        f.carve_block(v(t.x, -0.25, t.z), v(0.11, 0.25, 0.2), Quat::IDENTITY, 0.004);
    }
    let h = r[paw::HEAD];
    let hd = b(paw::HEAD);
    f.ball(hd, h + v(0.0, 0.035, -0.014), v(0.112, 0.090, 0.114), 0.05);
    f.limb(hd, h + v(0.0, 0.012, -0.090), h + v(0.0, -0.020, -0.258), 0.060, 0.036, 0.035);
    f.ball(hd, h + v(0.0, -0.006, -0.278), v(0.027, 0.023, 0.024), 0.012);
    for x in [-1.0f32, 1.0] {
        f.ball(hd, h + v(x * 0.072, -0.008, -0.026), v(0.054, 0.060, 0.066), 0.035);
        // A stern brow over the eye.
        f.ball(hd, h + v(x * 0.040, 0.070, -0.090), v(0.032, 0.015, 0.040), 0.018);
        f.carve(h + v(x * 0.052, 0.042, -0.126), v(0.026, 0.015, 0.020), Quat::from_rotation_z(x * 0.35), 0.010);
        let e = r[paw::EAR[(x > 0.0) as usize]];
        let eb = b(paw::EAR[(x > 0.0) as usize]);
        f.ball_rot(eb, e + v(x * 0.010, 0.020, 0.0), v(0.046, 0.062, 0.020), Quat::from_rotation_z(-x * 0.25), 0.02);
        f.limb(eb, e + v(x * 0.014, 0.040, 0.0), e + v(x * 0.046, 0.172, 0.018), 0.028, 0.003, 0.03);
        f.carve(e + v(x * 0.020, 0.056, -0.026), v(0.022, 0.062, 0.018), Quat::from_rotation_z(-x * 0.25), 0.006);
    }
    let j = r[paw::JAW];
    let mut jaw = Field::default();
    jaw.limb(b(paw::JAW), j + v(0.0, -0.020, -0.020), j + v(0.0, -0.030, -0.200), 0.037, 0.021, 0.02);
    let mut all = f.clone();
    all.prims.extend(jaw.prims.iter().copied());

    // Three flat colours: a dark back and mask, a lighter flank, pale below.
    let ears = [r[paw::EAR[0]], r[paw::EAR[1]]];
    let coat = move |p: Vec3, n: Vec3| {
        let wave = 0.035 * (p.z * 26.0).sin() + 0.02 * (p.z * 61.0).sin();
        let brow = v(p.x.abs() - 0.040, p.y - (h.y + 0.092), p.z - (h.z - 0.092)).length() < 0.021;
        let ear = ears.iter().any(|e| v((p.x - e.x * 1.36) / 0.022, (p.y - e.y - 0.078) / 0.066, 0.0).length() < 1.0);
        let snout = p.z < h.z - 0.10 && p.y < h.y + 0.020 + 0.10 * (h.z - 0.10 - p.z);
        let cheek = p.z < h.z + 0.05 && p.y < h.y - 0.002;
        let under = n.y < -0.30 || p.x.abs() < 0.075 || (p.z < -0.30 && n.z < -0.30);
        let belly = under && p.z > h.z + 0.05 && p.y > 0.50 && p.y < 0.665 + wave + 0.12 * smoothstep(-0.30, -0.55, p.z);
        let sock = p.y < 0.235 + wave * 0.6;
        let c = if ear && n.z < -0.25 { [0xc99a9c, 0x9c6f78, 0x4a4488][kind as usize] }
            else if brow || snout || cheek || belly || sock { pale }
            else if p.y > 0.845 + wave || p.z < h.z + 0.02 { dark }
            else { mid };
        cloth(c)
    };
    let uv = |_: u8| (v(0.0, 0.8, 0.0), Vec3::Z, 0.15);
    let paint = |p: Vec3, n: Vec3| {
        // Nose, and the roof of the mouth, which shows when it is open.
        let palate = n.y < -0.40 && p.x.abs() < 0.034 && p.z < h.z - 0.075 && p.z > h.z - 0.272;
        if p.z < h.z - 0.268 && p.y > h.y - 0.030 { cloth(0x15161c) } else if palate { cloth(0x6e2430) } else { coat(p, n) }
    };
    let mut m = garment(&f, &all, 0.0125 * rough(), 0.05, &uv, None, &paint);
    m.append(garment(&jaw, &all, 0.0090 * rough(), 0.02, &uv, None, &|p, n| if n.y > 0.55 { cloth(0x8a2f3a) } else { coat(p, n) }));

    // ---- Fur: rows of clumps, each lying over the next like tiles.
    let mut g = Rng::new(77);
    let mut fur = Builder::new();
    let mut owner: Vec<([u8; 4], [u8; 4])> = vec![];
    let mut clump = |from: Vec3, dir: Vec3, len: f32, w: f32, curl: f32, c: u32| {
        let (p, n) = project(&f, from);
        let d = (dir - n * dir.dot(n) * 0.75).normalize();
        fur.with(cloth(c));
        let start = fur.mesh.verts.len();
        fur.tuft(p - n * 0.014 - d * len * 0.10, d, n, len, w, curl);
        owner.extend(std::iter::repeat_n(f.weights(p, 0.05), fur.mesh.verts.len() - start));
    };
    // The mane, from the shoulders up to the cheeks.
    let (a, z) = (v(0.0, 0.815, -0.235), v(0.0, 1.085, -0.615));
    let axis = (z - a).normalize();
    let over = Vec3::X.cross(axis).normalize();
    let over = if over.y < 0.0 { -over } else { over };
    for (row, t) in [0.10f32, 0.30, 0.50, 0.69, 0.86].into_iter().enumerate() {
        let n = [15, 15, 15, 14, 13][row];
        for i in 0..n {
            let q = (i as f32 + 0.5 * (row % 2) as f32) / n as f32 * TAU + g.s() * 0.05;
            let out = over * q.cos() + Vec3::X * q.sin();
            let from = a.lerp(z, t) + out * 0.32;
            let up = q.cos();
            let c = if row == 4 && up < -0.05 { pale } else if up > 0.25 { dark } else if up > -0.45 { mid } else { pale };
            let len = [0.200f32, 0.215, 0.210, 0.185, 0.150][row] * g.range(0.88, 1.14) * k.mane;
            clump(from, -axis * 0.9 + out * 0.42 - Vec3::Y * 0.10, len, [0.050f32, 0.052, 0.050, 0.046, 0.040][row], 0.10, c);
        }
    }
    // Along the back, down to the tail.
    for i in 0..9 {
        let z = lerp(-0.12, 0.50, i as f32 / 8.0);
        for x in [-0.055f32, 0.055] {
            clump(v(x + g.s() * 0.012, 1.20, z + if x > 0.0 { 0.034 } else { 0.0 }), v(x * 3.0, 0.24, 1.0), g.range(0.125, 0.155) * k.mane, 0.036 * k.mane, 0.16 + 0.5 * (k.mane - 1.0), dark);
        }
    }
    for x in [-1.0f32, 1.0] {
        // Cheeks, elbows, haunches and belly.
        for (y, z, l) in [(0.030f32, 0.030f32, 0.115f32), (-0.022, 0.022, 0.125), (-0.066, 0.000, 0.105)] {
            clump(h + v(x * 0.30, y, z), v(x * 0.55, -0.22 + y * 2.0, 1.0), l, 0.030, 0.10, pale);
        }
        for (p, d, l, c) in [
            (v(x * 0.30, 0.58, -0.20), v(x * 0.20, -0.62, 1.0), 0.13f32, mid),
            (v(x * 0.30, 0.65, -0.17), v(x * 0.20, -0.42, 1.0), 0.14, mid),
            (v(x * 0.30, 0.55, 0.52), v(x * 0.15, -0.70, 1.0), 0.13, mid),
            (v(x * 0.30, 0.64, 0.56), v(x * 0.20, -0.50, 1.0), 0.15, mid),
            (v(x * 0.30, 0.73, 0.55), v(x * 0.25, -0.30, 1.0), 0.15, dark),
            (v(x * 0.30, 0.80, 0.02), v(x * 0.20, -0.30, 1.0), 0.15, mid),
            (v(x * 0.30, 0.74, 0.16), v(x * 0.20, -0.30, 1.0), 0.14, mid),
        ] {
            clump(p, d, l, 0.040, 0.10, c);
        }
        for i in 0..4 {
            clump(v(x * 0.05, 0.40, lerp(-0.22, 0.24, i as f32 / 3.0)), v(x * 0.1, -0.45, 1.0), 0.12, 0.036, 0.0, pale);
        }
    }
    let mut t = fur.finish().rigid(0);
    if let Some(c) = k.glow {
        // The last hand's breadth of every clump burns with a cold light.
        for x in t.verts.iter_mut().filter(|x| x.v.uv[1] > 0.7) {
            let m = Mat { emissive: 1.4, ..Mat::hex(c, layer::NONE, 0.6) };
            x.v.color = m.pack_color(1.0);
            x.v.mat = m.pack_mat();
        }
    }
    for (x, o) in t.verts.iter_mut().zip(owner) {
        x.joints = o.0;
        x.weights = o.1;
    }
    m.append(t);

    // ---- Eyes that glow, slanted; teeth and claws.
    let mut e = Builder::new();
    for x in [-1.0f32, 1.0] {
        let (c, n) = (h + v(x * 0.051, 0.043, -0.112), v(x * 0.58, 0.12, -0.80).normalize());
        let s = Vec3::Y.cross(n).normalize() * -x;
        let s = if s.z < 0.0 { -s } else { s };
        let u = Vec3::Y - n * n.y;
        // From the inner corner, low by the nose, to the outer one, high towards the ear.
        let lid = |t: f32, top: bool, k: f32| {
            let a = t * 2.0 - 1.0;
            let y = if top { 0.0075 * (1.0 - a * a) } else { -0.0105 * (1.0 - a * a).powf(0.8) };
            c + (s * a * 0.0255 + u * (y + a * 0.0085)) * k + n * 0.013
        };
        for (k, lift, mat) in [(1.42f32, 0.0f32, cloth(0x12131a)), (1.0, 0.0022, Mat { emissive: 1.5, ..Mat::hex(k.eye, layer::NONE, 0.6) })] {
            e.with(mat);
            let mid = e.vert(c + n * (0.0155 + lift), n, Vec2::ZERO);
            let pts: Vec<Vec3> = (0..=12).map(|i| lid(i as f32 / 12.0, true, k)).chain((1..12).rev().map(|i| lid(i as f32 / 12.0, false, k))).collect();
            let ring: Vec<u32> = pts.iter().map(|p| e.vert(*p + n * lift, n, Vec2::ZERO)).collect();
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                e.tri(mid, a, b);
                e.tri(mid, b, a);
            }
        }
        e.with(cloth(0x1c1208));
        for q in [n * 0.0195, n * 0.0196] {
            let (a, d) = (u * 0.0075, s * 0.0024);
            e.quad(c + q - a, c + q + d, c + q + a, c + q - d);
            e.quad(c + q - d, c + q + a, c + q + d, c + q - a);
        }
        e.with(cloth(0xf4efe2));
        for (z, l) in [(-0.244f32, 0.046f32), (-0.212, 0.018), (-0.188, 0.017), (-0.164, 0.015)] {
            let p = h + v(x * (0.022 + (z + 0.244) * 0.25), -0.044, z);
            e.tube(&[p + v(0.0, 0.012, 0.0), p + v(0.0, -l * 0.5, -0.002), p + v(-x * 0.002, -l, 0.004)], &[0.0074, 0.0060, 0.0004], 6, 1.0, Vec3::X, false);
        }
    }
    if kind == 1 {
        // An old quarrel, across the left eye.
        e.with(cloth(0xd9a3a0));
        let c = h + v(-0.051, 0.043, -0.112);
        for (y0, y1) in [(0.052f32, 0.016f32), (-0.014, -0.056)] {
            let p = |y: f32| project(&f, c + v(-0.030 - y * 0.25, y, -0.06)).0 + v(-0.2, 0.0, -0.9) * 0.002;
            e.tube(&[p(y0), p((y0 + y1) * 0.5), p(y1)], &[0.0010, 0.0048, 0.0010], 5, 0.4, Vec3::NEG_Z, false);
        }
    }
    m.append(e.finish().rigid(hd));
    let mut e = Builder::new();
    e.with(cloth(0xf4efe2));
    for x in [-1.0f32, 1.0] {
        for (z, l) in [(-0.190f32, 0.034f32), (-0.160, 0.013), (-0.138, 0.012)] {
            let p = j + v(x * 0.016, -0.012, z);
            e.tube(&[p, p + v(0.0, l * 0.5, 0.0), p + v(0.0, l, 0.003)], &[0.0062, 0.0050, 0.0004], 6, 1.0, Vec3::X, false);
        }
    }
    m.append(e.finish().rigid(b(paw::JAW)));
    for i in 0..4 {
        let t = q.toes[i];
        let mut e = Builder::new();
        e.with(cloth(0x23242c));
        for s in [-1.0f32, 0.0, 1.0] {
            let p = t + v(s * 0.034, 0.012, -0.092 + 0.014 * s.abs());
            e.tube(&[p, p + v(0.0, 0.004, -0.018), p + v(0.0, -0.022, -0.036)], &[0.0080, 0.0066, 0.0004], 6, 1.0, Vec3::X, false);
        }
        m.append(e.finish().rigid(b(paw::LEG[i] + 2)));
    }

    // ---- Tail: a brush of long clumps round a core, dark with a pale tip.
    let base = paw::COUNT as u8;
    let links = q.tail.len() - 1;
    let mut tail = Builder::new();
    let line: Vec<Vec3> = (0..=20).map(|i| curve(&q.tail, i as f32 / 20.0)).collect();
    tail.with(cloth(dark));
    let rad: Vec<f32> = (0..=20).map(|i| { let t = i as f32 / 20.0; 0.040 + 0.040 * (t * PI).sin() - 0.036 * t * t }).collect();
    tail.tube(&line, &rad, 9, 1.0, Vec3::X, true);
    for (row, t) in [0.04f32, 0.22, 0.40, 0.58, 0.74, 0.86].into_iter().enumerate() {
        let n = [7, 8, 8, 8, 7, 5][row];
        let c = curve(&q.tail, t);
        let d = (curve(&q.tail, (t + 0.05).min(1.0)) - curve(&q.tail, (t - 0.05).max(0.0))).normalize();
        let up = d.cross(Vec3::X).normalize();
        for i in 0..n {
            let a = (i as f32 + 0.5 * (row % 2) as f32) / n as f32 * TAU;
            let o = Vec3::X * a.cos() + up * a.sin();
            let r0 = 0.040 + 0.036 * (t * PI).sin();
            tail.with(cloth(if row >= 4 { pale } else if o.y > -0.2 { dark } else { mid }));
            tail.tuft(c + o * r0 * 0.55, d + o * 0.36, o, [0.16f32, 0.19, 0.20, 0.20, 0.20, 0.19][row] * g.range(0.9, 1.12), [0.040f32, 0.046, 0.048, 0.046, 0.042, 0.036][row], -0.14);
        }
    }
    let mut t = tail.finish().rigid(0);
    for x in &mut t.verts {
        let p = Vec3::from(x.v.pos);
        let s = ((p.z - q.tail[0].z) / (q.tail[links].z - q.tail[0].z)).clamp(0.0, 1.0) * links as f32 - 0.5;
        let k = s.max(0.0) as usize;
        let (a, c) = (k.min(links - 1), (k + 1).min(links - 1));
        let y = smoothstep(0.0, 1.0, s.max(0.0) - k as f32);
        let w = if a == c { pack_weights(&[(base + a as u8, 1.0)]) } else { pack_weights(&[(base + a as u8, 1.0 - y), (base + c as u8, y)]) };
        x.joints = w.0;
        x.weights = w.1;
    }
    m.append(t);
    m.ink();
    m
}

// ---------------------------------------------------------------- Slimes

/// Squash-and-stretch numbers of a jelly.
#[derive(Clone, Copy, Debug)]
pub struct Jelly {
    /// Height factor: 1 at rest.
    pub squash: f32,
    /// Sideways offset of the top.
    pub lean: Vec3,
    pub blink: f32,
    pub mouth: f32,
}

impl Default for Jelly {
    fn default() -> Self {
        Jelly { squash: 1.0, lean: Vec3::ZERO, blink: 0.0, mouth: 0.0 }
    }
}

impl Jelly {
    /// Base, middle, top, eyes, mouth.
    pub const JOINTS: usize = 5;
    pub fn joints(&self, world: &Mat4, out: &mut Vec<Joint>) {
        let wide = 1.0 / self.squash.max(0.2).sqrt();
        for (h, w) in [(0.0f32, 1.06f32), (0.32, 1.0), (0.66, 0.96)] {
            let k = h / 0.66;
            let wide = 1.0 + (wide - 1.0) * w * lerp(1.15, 0.8, k);
            let m = Mat4::from_translation(self.lean * k * k + Vec3::Y * h * self.squash) * Mat4::from_scale(Vec3::new(wide, self.squash, wide)) * Mat4::from_translation(Vec3::NEG_Y * h);
            out.push(joint(&(*world * m)));
        }
        for (h, s) in [(0.36f32, Vec3::new(1.0, (1.0 - self.blink).max(0.06), 1.0)), (0.235, Vec3::new(1.0 - 0.2 * self.mouth, 0.35 + self.mouth, 1.0))] {
            let k = h / 0.66;
            let wide = 1.0 + (wide - 1.0) * lerp(1.15, 0.8, k);
            let m = Mat4::from_translation(self.lean * k * k + Vec3::Y * h * self.squash) * Mat4::from_scale(Vec3::new(wide, 1.0, wide)) * Mat4::from_scale(s) * Mat4::from_translation(Vec3::NEG_Y * h);
            out.push(joint(&(*world * m)));
        }
    }
}

fn jelly_shape(d: Vec3) -> Vec3 {
    // A drop that settles onto the ground, with a little curl for a tip.
    let up = d.y.max(0.0);
    let r = 0.46 * (1.0 - 0.20 * up * up);
    let y = if d.y > 0.0 { 0.20 + 0.40 * d.y + 0.17 * up.powi(9) } else { 0.20 + 0.215 * d.y };
    Vec3::new(d.x * r + 0.035 * up.powi(12), y.max(0.004), d.z * r)
}

/// Which joints carry a point of a body that squashes, by its height.
fn by_height(y: f32) -> ([u8; 4], [u8; 4]) {
    let t = (y / 0.66).clamp(0.0, 1.0) * 2.0;
    if t < 1.0 { pack_weights(&[(0, 1.0 - t), (1, t)]) } else { pack_weights(&[(1, 2.0 - t), (2, t - 1.0)]) }
}

/// It looks like a parcel until somebody bends down to it. Hangs on the joints of a slime.
pub fn mimic() -> SkinMesh {
    let v = Vec3::new;
    let (w, h, d) = (0.36f32, 0.265f32, 0.29f32);
    let card = cloth(0xc79a63);
    let mut b = Builder::new();
    b.with(card).cube(v(0.0, h, 0.0), v(w, h, d), 0.012);
    b.with(cloth(0xe8d7a8)).cube(v(0.0, h, 0.0), v(0.050, h + 0.004, d + 0.004), 0.0);
    // The lid stands open like a pair of ears, and one corner has been chewed on.
    for (s, a) in [(1.0f32, 0.62f32), (-1.0, 0.95)] {
        b.at(v(s * w, h * 2.0, 0.0), Quat::from_rotation_z(-s * a));
        b.with(card.tint(1.10)).cube(v(-s * 0.0, 0.110, 0.0), v(0.007, 0.110, d - 0.012), 0.003);
        b.pop();
    }
    b.with(cloth(0x3a2030)).cube(v(0.0, h * 2.0 + 0.001, 0.0), v(w - 0.03, 0.003, d - 0.03), 0.0);
    // Where it says it is from.
    b.at(v(-0.215, 0.120, -d - 0.003), Quat::from_rotation_y(PI) * Quat::from_rotation_z(-0.22));
    b.with(cloth(0xf6f2e6)).cube(Vec3::ZERO, v(0.085, 0.052, 0.002), 0.0);
    b.with(cloth(0xc02a2a));
    for i in 0..3 {
        b.cube(v(-0.004 * i as f32, 0.026 - 0.026 * i as f32, 0.003), v(0.060 - 0.012 * i as f32, 0.0050, 0.001), 0.0);
    }
    b.pop();
    let mut m = b.finish().rigid(0);
    for x in &mut m.verts {
        (x.joints, x.weights) = by_height(x.v.pos[1]);
    }
    let start = m.verts.len();
    // Seen from the front, which is at -Z.
    let front = Quat::from_rotation_y(PI);
    let mut e = Builder::new();
    e.at(v(0.0, 0.385, -d - 0.002), front);
    for s in [-1.0f32, 1.0] {
        let p = |x: f32, y: f32| Vec2::new(s * x, y);
        let turn = |mut l: Vec<Vec2>| { if s < 0.0 { l.reverse() } l };
        e.with(cloth(0x2a1420)).prism(&turn(vec![p(0.050, -0.030), p(0.090, -0.062), p(0.150, -0.056), p(0.190, 0.004), p(0.186, 0.052), p(0.036, -0.012)]), 0.0, 0.004);
        e.with(Mat::glow(0x58c8ff, 2.3)).prism(&turn(vec![p(0.066, -0.026), p(0.096, -0.048), p(0.142, -0.044), p(0.172, 0.004), p(0.170, 0.030)]), 0.004, 0.006);
        e.with(cloth(0x10131c)).prism(&turn(vec![p(0.106, -0.040), p(0.124, -0.040), p(0.122, 0.010), p(0.110, 0.006)]), 0.006, 0.0075);
    }
    e.pop();
    m.append(e.finish().rigid(3));
    // The mouth is as wide as the parcel. Paper has sharp edges.
    let mut e = Builder::new();
    e.at(v(0.0, 0.235, -d - 0.002), front);
    e.with(cloth(0x3b0f1c)).prism(&[Vec2::new(-0.300, 0.030), Vec2::new(-0.240, -0.075), Vec2::new(-0.100, -0.108), Vec2::new(0.100, -0.108), Vec2::new(0.240, -0.075), Vec2::new(0.300, 0.030), Vec2::new(0.180, 0.082), Vec2::new(-0.180, 0.082)], 0.0, 0.004);
    let edge = |x: f32, up: bool| {
        let k = (x / 0.300).abs().min(1.0);
        if up { lerp(0.086, 0.030, k.powi(3)) } else { lerp(-0.110, 0.022, k.powi(3)) }
    };
    e.with(Mat { emissive: 0.35, ..cloth(0xfdf3da) });
    for i in 0..9 {
        let x = -0.248 + 0.062 * i as f32;
        let long = 0.066 - 0.024 * (x / 0.25).powi(2) + if i % 2 == 0 { 0.012 } else { 0.0 };
        let (a, c) = (edge(x - 0.029, true), edge(x + 0.029, true));
        e.prism(&[Vec2::new(x - 0.029, a), Vec2::new(x + 0.004, a.min(c) - long), Vec2::new(x + 0.029, c)], 0.004, 0.0075);
    }
    for i in 0..8 {
        let x = -0.217 + 0.062 * i as f32;
        let long = 0.058 - 0.024 * (x / 0.25).powi(2) + if i % 2 == 1 { 0.010 } else { 0.0 };
        let (a, c) = (edge(x - 0.029, false), edge(x + 0.029, false));
        e.prism(&[Vec2::new(x - 0.029, a), Vec2::new(x + 0.029, c), Vec2::new(x - 0.004, a.max(c) + long)], 0.004, 0.0075);
    }
    e.pop();
    // A tongue of parcel tape, still sticky.
    let pts: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v(0.045 + 0.05 * t * t, 0.175 - 0.150 * t, -d - 0.008 - 0.095 * (t * PI * 0.8).sin()) }).collect();
    e.with(cloth(0xe0483f)).tube(&pts, &[0.040, 0.042, 0.043, 0.044, 0.045, 0.045, 0.043, 0.036, 0.014], 8, 0.22, Vec3::Z, true);
    m.append(e.finish().rigid(4));
    m.ink();
    m.pen(start, 0.0);
    m
}

/// `gel` is the body colour, `core` the nucleus seen through it.
pub fn slime(gel: u32, core: u32) -> SkinMesh {
    let v = Vec3::new;
    let mut b = Builder::new();
    let (g, c) = (hex(gel), hex(core));
    b.blob(5, jelly_shape);
    let mut m = b.finish().rigid(0);
    for x in &mut m.verts {
        let p = Vec3::from(x.v.pos);
        // Painted depth: dark round the core, clear where the light comes out again below
        // and in the thin tip. Bands with clean borders, not a gradient.
        let deep = v(p.x, (p.y - 0.31) * 1.25, 0.0).length();
        let band = |x: f32, at: f32| smoothstep(at - 0.012, at + 0.012, x);
        let foot = 1.0 - band(p.y, 0.085 + 0.018 * (p.x.atan2(p.z) * 5.0).sin());
        let tip = band(p.y, 0.560);
        let col = g.lerp(c, 0.42 * (1.0 - band(deep, 0.235)) + 0.18 * (1.0 - band(deep, 0.345)));
        let col = col.lerp(g.lerp(Vec3::ONE, 0.42), (foot * 0.75).max(tip * 0.65));
        let mat = Mat { emissive: 0.10 + 0.10 * foot + 0.12 * tip, ..Mat::new(col, layer::NONE, 0.5) };
        x.v.color = mat.pack_color(1.0);
        x.v.mat = mat.pack_mat();
        (x.joints, x.weights) = by_height(p.y);
    }
    let front = |x: f32, y: f32, out: f32| {
        // Straight onto the skin of the drop: which part of the ball ended up at this height?
        let (mut lo, mut hi) = (-1.0f32, 1.0f32);
        for _ in 0..20 {
            let m = (lo + hi) * 0.5;
            if jelly_shape(v(0.0, m, 0.0)).y < y { lo = m } else { hi = m }
        }
        let r = 0.46 * (1.0 - 0.20 * lo.max(0.0).powi(2)) * (1.0 - lo * lo).sqrt();
        v(x, y, -(r * r - x * x).max(0.0).sqrt() - out)
    };
    // Something painted onto it: an oval that follows every curve.
    let oval = |b: &mut Builder, at: Vec2, size: Vec2, tilt: f32, out: f32| {
        let (sn, cs) = tilt.sin_cos();
        let rows: Vec<Vec<Vec3>> = (0..=4)
            .map(|i| {
                let r = (i as f32 / 4.0).max(0.02);
                (0..=24).map(|j| { let (s, c) = (j as f32 / 24.0 * TAU).sin_cos(); let q = Vec2::new(c, s) * size * r; front(at.x + q.x * cs - q.y * sn, at.y + q.x * sn + q.y * cs, out) }).collect()
            })
            .collect();
        grid(b, &rows, &|p| v(p.x, (p.y - 0.24) * 0.9, p.z));
    };
    // A window of light, high on one side, with a small one below: jelly in every cartoon.
    let mut e = Builder::new();
    e.with(Mat { emissive: 0.9, ..Mat::new(g.lerp(Vec3::ONE, 0.86), layer::NONE, 0.9) });
    for (x, y, w, h, tilt) in [(-0.205f32, 0.485f32, 0.074f32, 0.036f32, -0.55f32), (-0.285, 0.375, 0.018, 0.024, -0.3), (0.250, 0.150, 0.050, 0.012, 0.35)] {
        oval(&mut e, Vec2::new(x, y), Vec2::new(w, h), -tilt, 0.0016);
    }
    let mut t = e.finish().rigid(1);
    let start = m.verts.len();
    t.verts.iter_mut().for_each(|x| x.weights = [255, 0, 0, 0]);
    m.append(t);
    m.pen(start, 0.0);
    // Eyes and a small mouth.
    let mut e = Builder::new();
    for x in [-1.0f32, 1.0] {
        e.with(cloth(0x10131c));
        oval(&mut e, Vec2::new(x * 0.130, 0.345), Vec2::new(0.042, 0.066), 0.0, 0.0016);
        e.with(Mat { emissive: 1.4, ..cloth(0xffffff) });
        oval(&mut e, Vec2::new(x * 0.130 - 0.013, 0.371), Vec2::new(0.0140, 0.0185), 0.0, 0.0034);
        oval(&mut e, Vec2::new(x * 0.130 + 0.014, 0.317), Vec2::new(0.0060, 0.0080), 0.0, 0.0034);
    }
    let start = m.verts.len();
    m.append(e.finish().rigid(3));
    let mut e = Builder::new();
    e.with(cloth(0x5a1524));
    e.at(front(0.0, 0.235, -0.002), Quat::IDENTITY);
    e.blob(3, |d| d * v(0.058, 0.046 * if d.y > 0.0 { 0.12 } else { 1.0 }, 0.012) + v(0.0, 0.030 * d.x * d.x, 0.0));
    e.pop();
    m.append(e.finish().rigid(4));
    m.ink();
    m.pen(start, 0.0);
    m
}

// ---------------------------------------------------------------- Golem

/// Rough-hewn guardian on a human skeleton, so it can use the same moves.
pub fn golem() -> Body {
    const STONE: [u32; 4] = [0x8f94a4, 0x747c92, 0xa3a7b2, 0x868a96];
    let mut b = Body::new(Build { leg: 0.80, torso: 1.12, arm: 1.32, shoulders: 1.95, hips: 1.55, head: 1.1, low: 0.0, bulk: 1.6, scale: 2.05 });
    let v = Vec3::new;
    let rune = |k: f32| Mat::glow(0xff7f22, k);
    // A block, hewn: a slightly crooked box with all its edges knocked off, and moss on top.
    let chunk = |m: &mut Builder, c: Vec3, half: Vec3, q: Quat, seed: u32, moss: f32| {
        let mut g = Rng::new(seed as u64 * 7 + 3);
        let mut cuts: Vec<(Vec3, f32)> = vec![];
        let mut cut = |d: Vec3, k: f32| {
            // Distance to the corner of the box in this direction, less what was knocked off.
            let n = (d / half).normalize();
            cuts.push((n, half.dot(n.abs()) * k));
        };
        for a in [Vec3::X, Vec3::Y, Vec3::Z] {
            for s in [-1.0f32, 1.0] {
                cut(a * s + v(g.s(), g.s(), g.s()) * 0.10, g.range(0.90, 1.0));
            }
        }
        for (x, y) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            for d in [v(x, y, 0.0), v(x, 0.0, y), v(0.0, x, y)] {
                cut(d + v(g.s(), g.s(), g.s()) * 0.22, g.range(0.80, 0.93));
            }
            for z in [-1.0f32, 1.0] {
                cut(v(x, y, z) + v(g.s(), g.s(), g.s()) * 0.25, g.range(0.72, 0.90));
            }
        }
        m.at(c, q);
        let tone = STONE[g.below(4)];
        m.hewn(&cuts, &|n, p| {
            let top = (q * n).y + 0.25 * noise3(p * 14.0, seed);
            if top > 0.72 && moss > 0.5 { cloth(0x87a650) } else { cloth(tone).tint(if n.y < -0.5 { 0.8 } else { 1.0 }) }
        });
        m.pop();
    };
    let q0 = Quat::IDENTITY;
    let (h, s, c, n) = (b.j(HIPS), b.j(SPINE), b.j(CHEST), b.j(NECK));
    let mut m = Builder::new();
    chunk(&mut m, h + v(0.0, -0.01, 0.0), v(0.20, 0.105, 0.150), q0, 1, 0.0);
    b.attach(HIPS, m);
    let mut m = Builder::new();
    chunk(&mut m, s + v(0.0, 0.055, 0.0), v(0.165, 0.095, 0.130), q0, 2, 0.0);
    b.attach(SPINE, m);
    // Chest: two slabs around the heart.
    let mut m = Builder::new();
    for x in [-1.0f32, 1.0] {
        chunk(&mut m, c + v(x * 0.170, 0.130, 0.005), v(0.142, 0.190, 0.190), Quat::from_rotation_z(x * 0.10), 3 + (x > 0.0) as u32, 0.0);
    }
    chunk(&mut m, c + v(0.0, 0.225, 0.065), v(0.21, 0.120, 0.160), q0, 5, 1.0);
    chunk(&mut m, c + v(0.0, -0.030, -0.050), v(0.095, 0.070, 0.115), q0, 6, 0.0);
    // The heart: a crystal in a dark socket.
    m.with(cloth(0x2a2733));
    m.at(c + v(0.0, 0.105, -0.118), Quat::from_rotation_x(-PI * 0.5));
    m.lathe(&[(0.0, 0.0), (0.086, 0.0), (0.078, 0.042), (0.062, 0.046), (0.054, 0.010), (0.0, 0.006)], 6, true);
    m.pop();
    m.with(Mat { emissive: 2.0, ..Mat::hex(0xffb03a, layer::NONE, 0.5) });
    m.at(c + v(0.0, 0.105, -0.150), Quat::from_rotation_z(0.2));
    m.lathe(&[(0.0, -0.082), (0.044, -0.018), (0.048, 0.020), (0.0, 0.088)], 6, true);
    m.pop();
    // Cracks of light running out from it, like lightning, and forking.
    let face = |x: f32, y: f32| c + v(x, y, -0.181 - 0.010 * (1.0 - (x.abs() - 0.17).abs() * 6.0).max(0.0) + 0.45 * (x.abs() - 0.215).max(0.0));
    for x in [-1.0f32, 1.0] {
        let mut crack = |pts: &[(f32, f32)], w: f32| {
            let p: Vec<Vec3> = pts.iter().map(|p| face(x * p.0, p.1)).collect();
            let n = p.len() - 1;
            let r: Vec<f32> = (0..=n).map(|i| w * (1.0 - i as f32 / n as f32) + 0.0010).collect();
            m.with(rune(1.7));
            m.tube(&p, &r, 4, 0.7, Vec3::Z, true);
        };
        crack(&[(0.066, 0.150), (0.104, 0.186), (0.128, 0.176), (0.172, 0.236), (0.212, 0.232), (0.246, 0.268)], 0.0090);
        crack(&[(0.128, 0.176), (0.166, 0.168), (0.196, 0.186), (0.234, 0.172)], 0.0060);
        crack(&[(0.074, 0.098), (0.122, 0.086), (0.150, 0.108), (0.206, 0.082), (0.254, 0.092)], 0.0080);
        crack(&[(0.062, 0.056), (0.098, 0.016), (0.138, 0.024), (0.170, -0.018), (0.212, -0.022)], 0.0085);
    }
    b.attach(CHEST, m);
    // Head: a small block sunk between the shoulders, two burning eyes under a heavy brow.
    let hc = n + v(0.0, 0.085, -0.050);
    let mut m = Builder::new();
    chunk(&mut m, hc, v(0.082, 0.092, 0.095), q0, 7, 0.0);
    chunk(&mut m, hc + v(0.0, 0.052, -0.030), v(0.094, 0.034, 0.090), Quat::from_rotation_x(0.18), 8, 1.0);
    chunk(&mut m, hc + v(0.0, -0.066, -0.052), v(0.066, 0.030, 0.056), Quat::from_rotation_x(-0.10), 9, 0.0);
    m.with(cloth(0x1d1b24));
    m.cube(hc + v(0.0, 0.000, -0.092), v(0.066, 0.021, 0.018), 0.004);
    for x in [-1.0f32, 1.0] {
        m.with(Mat { emissive: 2.2, ..Mat::hex(0xffb03a, layer::NONE, 0.5) });
        m.at(hc + v(x * 0.032, 0.000, -0.107), Quat::from_rotation_z(x * 0.24));
        m.cube(Vec3::ZERO, v(0.022, 0.0090, 0.006), 0.002);
        m.pop();
    }
    b.attach(HEAD, m);
    for k in 0..2 {
        let x = SIDE[k];
        let (a, e, w) = (b.j(ARM[k]), b.j(FORE[k]), b.j(HAND[k]));
        let d = (w - a).normalize();
        let q = rot_between(Vec3::NEG_Y, d);
        let mut m = Builder::new();
        chunk(&mut m, a + v(x * 0.020, 0.036, 0.0), v(0.142, 0.128, 0.155), Quat::from_rotation_z(-x * 0.35), 10 + k as u32, 1.0);
        chunk(&mut m, a.lerp(e, 0.60), v(0.070, 0.120, 0.076), q, 12 + k as u32, 0.0);
        // Grass that has grown on the shoulder.
        for i in 0..7 {
            m.with(cloth([0x9cbf5c, 0x7fa14a][i % 2]));
            let p = a + v(x * (0.020 + 0.018 * (i as f32 - 3.0)), 0.150 - 0.006 * (i as f32 - 3.0).abs(), -0.03 + 0.02 * (i % 3) as f32);
            m.tuft(p, v(0.12 * (i as f32 - 3.0), 1.0, 0.1 * ((i * 5 % 3) as f32 - 1.0)), Vec3::NEG_Z, 0.050 + 0.012 * (i % 3) as f32, 0.0085, 0.25);
        }
        b.attach(ARM[k], m);
        let mut m = Builder::new();
        chunk(&mut m, e.lerp(w, 0.10), v(0.076, 0.066, 0.082), q, 14 + k as u32, 0.0);
        chunk(&mut m, e.lerp(w, 0.66), v(0.122, 0.158, 0.128), q, 16 + k as u32, 0.0);
        m.with(rune(1.7));
        for i in 0..3 {
            let c = e.lerp(w, 0.45 + 0.19 * i as f32);
            let r: Vec<Vec3> = (0..=6).map(|j| { let a = -1.0 + 2.0 * j as f32 / 6.0; c + q * v(x * a.cos() * 0.124, if j % 2 == 1 { 0.012 } else { -0.006 }, -a.sin() * 0.130) }).collect();
            m.tube(&r, &[0.0010, 0.0065, 0.0085, 0.0090, 0.0085, 0.0065, 0.0010], 4, 0.6, d, true);
        }
        b.attach(FORE[k], m);
        let mut m = Builder::new();
        let palm = d.cross(Vec3::NEG_Z).normalize() * -x;
        let palm = if palm.x * x > 0.0 { -palm } else { palm };
        chunk(&mut m, w + d * 0.070, v(0.082, 0.074, 0.092), q, 18 + k as u32, 0.0);
        for i in 0..3 {
            let z = -0.058 + 0.058 * i as f32;
            chunk(&mut m, w + d * 0.155 + v(0.0, 0.0, z) + palm * 0.018, v(0.032, 0.048, 0.027), q * Quat::from_rotation_z(-x * 0.25), 20 + i, 0.0);
            chunk(&mut m, w + d * 0.205 + v(0.0, 0.0, z) + palm * 0.055, v(0.026, 0.040, 0.024), q * Quat::from_rotation_z(-x * 0.9), 23 + i, 0.0);
        }
        chunk(&mut m, w + d * 0.090 + v(0.0, 0.0, -0.105) + palm * 0.030, v(0.028, 0.052, 0.028), q * Quat::from_rotation_x(0.6), 27, 0.0);
        b.attach(HAND[k], m);
        let (t, sh, f, to) = (b.j(THIGH[k]), b.j(SHIN[k]), b.j(FOOT[k]), b.j(TOE[k]));
        let mut m = Builder::new();
        chunk(&mut m, t.lerp(sh, 0.45), v(0.105, 0.160, 0.115), q0, 30 + k as u32, 0.0);
        b.attach(THIGH[k], m);
        let mut m = Builder::new();
        chunk(&mut m, sh + v(0.0, 0.0, -0.022), v(0.080, 0.070, 0.082), q0, 32 + k as u32, 0.0);
        chunk(&mut m, sh.lerp(f, 0.60), v(0.112, 0.130, 0.118), q0, 34 + k as u32, 0.0);
        b.attach(SHIN[k], m);
        let mut m = Builder::new();
        chunk(&mut m, v(f.x, 0.052, f.z - 0.030), v(0.114, 0.054, 0.126), q0, 36 + k as u32, 0.0);
        b.attach(FOOT[k], m);
        let mut m = Builder::new();
        for i in 0..3 {
            chunk(&mut m, v(to.x - 0.066 + 0.066 * i as f32, 0.038, to.z - 0.034), v(0.032, 0.038, 0.044), q0, 38 + i, 0.0);
        }
        b.attach(TOE[k], m);
    }
    b.mesh.ink();
    b
}

/// Everything the game can put on screen as an actor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Person(crate::cast::Who),
    /// The pack, the Alpha, Nocturne.
    Wolf(u8),
    Slime(u8),
    Golem,
    Gear(Gear),
}

/// Colours of jelly: common, forest, fire, gold. After those comes something that only hops like one.
pub const GELS: [(u32, u32); 5] = [(0x3f9fd8, 0x1b4fa8), (0x6fc05a, 0x2f7a3a), (0xe8843a, 0xb0301e), (0xffcf3a, 0xd98a12), (0xc79a63, 0x7a4a2a)];
/// The number of the thing in the parcel among them.
pub const BOX: u8 = 4;
