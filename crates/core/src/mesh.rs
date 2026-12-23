//! Mesh containers and a small procedural modelling kit.

use crate::math::*;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::collections::{HashMap, HashSet};

/// Detail-texture layers, in the order `texsynth.wgsl` bakes them.
pub mod layer {
    pub const GRASS: u8 = 0;
    pub const FOREST: u8 = 1;
    pub const DIRT: u8 = 2;
    pub const ROCK: u8 = 3;
    pub const GRAVEL: u8 = 4;
    pub const SNOW: u8 = 5;
    pub const COBBLE: u8 = 6;
    pub const PLANK: u8 = 7;
    pub const BEAM: u8 = 8;
    pub const PLASTER: u8 = 9;
    pub const BRICK: u8 = 10;
    pub const ROOF: u8 = 11;
    pub const BARK: u8 = 12;
    pub const METAL: u8 = 13;
    pub const CLOTH: u8 = 14;
    pub const LEATHER: u8 = 15;
    pub const COUNT: u32 = 16;
    /// Window glass: the sky by day, lamplight after dark.
    pub const PANE: u8 = 29;
    /// Falling water: UVs in metres, across and down; occlusion is the distance from the torn edge.
    pub const FALLS: u8 = 28;
    /// Untextured glass that is lit after dark.
    pub const LAMP: u8 = 30;
    /// No detail texture.
    pub const NONE: u8 = 31;
}

/// Shading models understood by the lighting pass.
pub mod model {
    pub const STANDARD: u8 = 0;
    /// Thin and translucent: leaves, grass, banners.
    pub const FOLIAGE: u8 = 1;
    /// Subsurface: skin, wax, slime.
    pub const SKIN: u8 = 2;
    /// Hair and cloth sheen.
    pub const HAIR: u8 = 3;
    /// Procedural eyeball.
    pub const EYE: u8 = 4;
    /// Boulders: the texture is laid on from three sides in the shader, without coordinates.
    pub const ROUGH: u8 = 5;
    /// The front of a head: the shader draws eyes, brows and mouth on it. Coordinates are
    /// centimetres-in-metres on the head, seen from the front.
    pub const FACE: u8 = 6;
    /// A lock of hair: `u` runs across it from -1 to 1 (plus four for every lock), `v` is how
    /// high up the head it lies.
    pub const LOCK: u8 = 7;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    /// Normal in xyz; w is the wind weight for foliage.
    pub normal: [i16; 4],
    /// Gamma-2 tint in rgb, baked ambient occlusion in a.
    pub color: [u8; 4],
    /// layer | model << 5, roughness, metallic, emissive.
    pub mat: [u8; 4],
}

/// The size of the biggest spray of leaves there can be, in metres. Also known to scene.wgsl.
pub const SPRAY: f32 = 4.0;

impl Vertex {
    /// A corner of a spray of leaves: see `Mesh::spray`.
    pub fn is_spray(&self) -> bool {
        (16..28).contains(&(self.mat[0] & 31)) && self.mat[3] > 0
    }
}

/// A direction in two bytes, folded out of an octahedron the way `oct_enc` does it.
fn oct8(d: Vec3) -> [u8; 2] {
    let d = d.normalize_or(Vec3::NEG_Y);
    let m = d / (d.x.abs() + d.y.abs() + d.z.abs());
    let p = if m.z >= 0.0 { Vec2::new(m.x, m.y) } else { Vec2::new((1.0 - m.y.abs()) * m.x.signum(), (1.0 - m.x.abs()) * m.y.signum()) };
    [unorm8(p.x * 0.5 + 0.5), unorm8(p.y * 0.5 + 0.5)]
}
fn unoct8(e: [u8; 2]) -> Vec3 {
    let f = Vec2::new(e[0] as f32, e[1] as f32) / 255.0 * 2.0 - 1.0;
    let mut n = Vec3::new(f.x, f.y, 1.0 - f.x.abs() - f.y.abs());
    let t = saturate(-n.z);
    n.x -= t * n.x.signum();
    n.y -= t * n.y.signum();
    n.normalize()
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable, PartialEq)]
pub struct SkinVertex {
    pub v: Vertex,
    pub joints: [u8; 4],
    pub weights: [u8; 4],
    /// Which way the ink line lies, and how thick the pen is (127 is full strength).
    pub hull: [i8; 4],
}

impl SkinVertex {
    pub fn new(v: Vertex, joints: [u8; 4], weights: [u8; 4]) -> Self {
        SkinVertex { v, joints, weights, hull: [0, 0, 0, PEN] }
    }
}
/// Full thickness of the ink line.
pub const PEN: i8 = 127;

/// How a face is drawn, in the order of `face.wgsl`. Lengths are metres on a head of size one.
pub type Features = [[f32; 4]; 10];

/// Surface description used while modelling.
#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub color: Vec3,
    pub layer: u8,
    pub model: u8,
    pub rough: f32,
    pub metal: f32,
    pub emissive: f32,
}

impl Mat {
    pub const fn new(color: Vec3, layer: u8, rough: f32) -> Self {
        Mat { color, layer, model: model::STANDARD, rough, metal: 0.0, emissive: 0.0 }
    }
    pub fn hex(c: u32, layer: u8, rough: f32) -> Self {
        Mat::new(hex(c), layer, rough)
    }
    pub fn metal(c: u32, rough: f32) -> Self {
        Mat { metal: 1.0, ..Mat::new(hex(c), layer::METAL, rough) }
    }
    pub fn glow(c: u32, strength: f32) -> Self {
        Mat { emissive: strength, ..Mat::new(hex(c), layer::NONE, 0.6) }
    }
    pub fn model(mut self, m: u8) -> Self {
        self.model = m;
        self
    }
    pub fn tint(mut self, k: f32) -> Self {
        self.color *= k;
        self
    }
    pub fn emissive(mut self, e: f32) -> Self {
        self.emissive = e;
        self
    }
    pub fn pack_color(&self, ao: f32) -> [u8; 4] {
        let c = self.color.max(Vec3::ZERO);
        [unorm8(c.x.sqrt()), unorm8(c.y.sqrt()), unorm8(c.z.sqrt()), unorm8(ao)]
    }
    pub fn pack_mat(&self) -> [u8; 4] {
        [
            (self.layer & 31) | (self.model << 5),
            unorm8(self.rough),
            unorm8(self.metal),
            // Square-root encoding: fine steps for faint glows, up to 32x.
            unorm8((self.emissive / 32.0).max(0.0).sqrt()),
        ]
    }
}

pub fn pack_normal(n: Vec3, w: f32) -> [i16; 4] {
    [snorm16(n.x), snorm16(n.y), snorm16(n.z), snorm16(w)]
}

pub fn unpack_normal(n: [i16; 4]) -> Vec3 {
    Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32) / 32767.0
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
}

impl Mesh {
    /// Points all over the surface, `n` rows of them on every triangle.
    pub fn scattered(&self, n: usize) -> Vec<Vec3> {
        let mut out = vec![];
        for t in self.idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(self.verts[i as usize].pos));
            for i in 0..=n {
                for j in 0..=n - i {
                    out.push(a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32));
                }
            }
        }
        out
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for v in &self.verts {
            let p = Vec3::from(v.pos);
            let r = if v.is_spray() { v.mat[3] as f32 / 255.0 * SPRAY * 0.55 } else { 0.0 };
            lo = lo.min(p - r);
            hi = hi.max(p + r);
        }
        if self.verts.is_empty() { (Vec3::ZERO, Vec3::ZERO) } else { (lo, hi) }
    }

    /// Turns the last four corners into a spray of leaves, `size` metres across, which the
    /// shader turns towards whoever looks: all four lie where it sits, and what no leaf needs
    /// of its material says which way it hangs and how big it is.
    pub fn spray(&mut self, hang: Vec3, size: f32) {
        let n = self.verts.len();
        let d = oct8(hang);
        for v in &mut self.verts[n - 4..] {
            (v.mat[1], v.mat[2], v.mat[3]) = (d[0], d[1], unorm8(size / SPRAY).max(1));
        }
    }

    pub fn append(&mut self, other: &Mesh, m: Mat4) {
        let base = self.verts.len() as u32;
        let nm = Mat3::from_mat4(m).inverse().transpose();
        self.verts.extend(other.verts.iter().map(|v| {
            let mut v = *v;
            v.pos = m.transform_point3(v.pos.into()).into();
            let w = v.normal[3];
            let n = (nm * unpack_normal(v.normal)).normalize_or(Vec3::Y);
            v.normal = pack_normal(n, 0.0);
            v.normal[3] = w;
            if v.is_spray() {
                let d = oct8(m.transform_vector3(unoct8([v.mat[1], v.mat[2]])));
                (v.mat[1], v.mat[2]) = (d[0], d[1]);
            }
            v
        }));
        self.idx.extend(other.idx.iter().map(|i| i + base));
    }

    pub fn tris(&self) -> usize {
        self.idx.len() / 3
    }

    /// Binds every vertex to one joint.
    pub fn rigid(self, joint: u8) -> SkinMesh {
        SkinMesh {
            verts: self
                .verts
                .into_iter()
                .map(|v| SkinVertex::new(v, [joint, 0, 0, 0], [255, 0, 0, 0]))
                .collect(),
            idx: self.idx,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SkinMesh {
    pub verts: Vec<SkinVertex>,
    pub idx: Vec<u32>,
    /// The same corners with far fewer triangles between them, for shadows.
    pub sketch: [Vec<u32>; 2],
    pub face: Option<Features>,
}

/// How big the cubes are in which a sketch keeps only one corner, in metres.
pub const SKETCH: [f32; 2] = [0.016, 0.05];

impl SkinMesh {
    pub fn append(&mut self, other: SkinMesh) {
        let base = self.verts.len() as u32;
        self.verts.extend(other.verts);
        self.idx.extend(other.idx.into_iter().map(|i| i + base));
        self.face = self.face.or(other.face);
    }
    pub fn tris(&self) -> usize {
        self.idx.len() / 3
    }
    /// Triangles between a few of the corners: one stands for all that lie in the same cube and
    /// hang on the same joint. Up close that is no figure, but its shadow looks the same.
    pub fn sketched(&self, cube: f32) -> Vec<u32> {
        let key = |v: &SkinVertex| {
            let main = (0..4).max_by_key(|k| v.weights[*k]).unwrap();
            let [x, y, z] = v.v.pos.map(|x| (x / cube).floor() as i32);
            [x, y, z, v.joints[main] as i32]
        };
        let keys: Vec<[i32; 4]> = self.verts.iter().map(key).collect();
        let mut cubes: HashMap<[i32; 4], (u32, f32)> = HashMap::with_capacity(self.verts.len() / 3);
        for (i, (v, k)) in self.verts.iter().zip(&keys).enumerate() {
            let middle = (Vec3::new(k[0] as f32, k[1] as f32, k[2] as f32) + 0.5) * cube;
            let d = middle.distance_squared(v.v.pos.into());
            let best = cubes.entry(*k).or_insert((i as u32, d));
            if d < best.1 {
                *best = (i as u32, d);
            }
        }
        let stands: Vec<u32> = keys.iter().map(|k| cubes[k].0).collect();
        let mut seen = HashSet::with_capacity(self.idx.len() / 6);
        let mut out = vec![];
        for t in self.idx.chunks_exact(3) {
            let t = [t[0], t[1], t[2]].map(|i| stands[i as usize]);
            let mut s = t;
            s.sort_unstable();
            if s[0] != s[1] && s[1] != s[2] && seen.insert(s) {
                out.extend(t);
            }
        }
        out
    }
    /// Pen width of everything from vertex `from` on.
    pub fn pen(&mut self, from: usize, k: f32) {
        for v in &mut self.verts[from..] {
            v.hull[3] = (k * PEN as f32).clamp(0.0, 127.0) as i8;
        }
    }
    /// Works out where the ink lines go: outwards from every corner, even where
    /// the shading has a hard edge, so that the line never tears.
    pub fn ink(&mut self) {
        let mut at: HashMap<([i32; 3], u8), Vec3> = HashMap::with_capacity(self.verts.len());
        let key = |v: &SkinVertex| (v.v.pos.map(|x| (x * 5000.0).round() as i32), v.joints[0]);
        for t in self.idx.chunks_exact(3) {
            let q = [0, 1, 2].map(|k| self.verts[t[k] as usize]);
            let p = q.map(|v| Vec3::from(v.v.pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            for k in 0..3 {
                let (a, b) = ((p[(k + 1) % 3] - p[k]).normalize_or_zero(), (p[(k + 2) % 3] - p[k]).normalize_or_zero());
                *at.entry(key(&q[k])).or_default() += n * a.dot(b).clamp(-1.0, 1.0).acos();
            }
        }
        for v in &mut self.verts {
            let own = unpack_normal(v.v.normal);
            let n = at.get(&key(v)).copied().unwrap_or(own).normalize_or(own);
            // Both faces of a thin sheet meet at the same corner: there the shading knows better.
            let n = if n.dot(own) < 0.1 { own } else { n };
            for k in 0..3 {
                v.hull[k] = (n[k] * 127.0).round() as i8;
            }
        }
    }
}

/// Immediate-mode modeller: set a transform and a material, then add shapes.
pub struct Builder {
    pub mesh: Mesh,
    pub xf: Mat4,
    pub mat: Mat,
    pub ao: f32,
    stack: Vec<Mat4>,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Builder {
            mesh: Mesh::default(),
            xf: Mat4::IDENTITY,
            mat: Mat::hex(0x808080, layer::NONE, 0.8),
            ao: 1.0,
            stack: Vec::new(),
        }
    }

    pub fn push(&mut self, m: Mat4) -> &mut Self {
        self.stack.push(self.xf);
        self.xf *= m;
        self
    }
    pub fn pop(&mut self) -> &mut Self {
        self.xf = self.stack.pop().expect("Builder::pop without push");
        self
    }
    pub fn at(&mut self, t: Vec3, r: Quat) -> &mut Self {
        self.push(Mat4::from_rotation_translation(r, t))
    }
    pub fn with(&mut self, mat: Mat) -> &mut Self {
        self.mat = mat;
        self
    }

    pub fn vert(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 {
        let i = self.mesh.verts.len() as u32;
        let wn = (Mat3::from_mat4(self.xf) * n).normalize_or(Vec3::Y);
        self.mesh.verts.push(Vertex {
            pos: self.xf.transform_point3(p).into(),
            uv: uv.into(),
            normal: pack_normal(wn, 0.0),
            color: self.mat.pack_color(self.ao),
            mat: self.mat.pack_mat(),
        });
        i
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.mesh.idx.extend([a, b, c]);
    }
    pub fn quad_idx(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.mesh.idx.extend([a, b, c, a, c, d]);
    }

    /// Flat quad, counter-clockwise when seen from the front. UVs are metres.
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let n = (b - a).cross(d - a).normalize_or((c - b).cross(d - b).normalize_or(Vec3::Y));
        let u = (b - a).normalize_or(Vec3::X);
        let v = n.cross(u);
        let uv = |p: Vec3| Vec2::new((p - a).dot(u), (p - a).dot(v));
        let i0 = self.vert(a, n, uv(a));
        let i1 = self.vert(b, n, uv(b));
        let i2 = self.vert(c, n, uv(c));
        let i3 = self.vert(d, n, uv(d));
        self.quad_idx(i0, i1, i2, i3);
    }

    pub fn tri3(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let u = (b - a).normalize_or(Vec3::X);
        let v = n.cross(u);
        let uv = |p: Vec3| Vec2::new((p - a).dot(u), (p - a).dot(v));
        let i0 = self.vert(a, n, uv(a));
        let i1 = self.vert(b, n, uv(b));
        let i2 = self.vert(c, n, uv(c));
        self.tri(i0, i1, i2);
    }

    /// Box with a one-segment bevel. The bevel shares the face normals, so its
    /// edges catch light as if they were rounded.
    pub fn cube(&mut self, c: Vec3, half: Vec3, bevel: f32) {
        let b = bevel.min(half.min_element() * 0.95).max(0.0);
        let axes = [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::Z, Vec3::X, Vec3::Y),
        ];
        // idx[axis][side][su][sv]
        let mut ix = [[[[0u32; 2]; 2]; 2]; 3];
        for (a, (n, u, v)) in axes.iter().enumerate() {
            for side in 0..2 {
                let s = side as f32 * 2.0 - 1.0;
                for su in 0..2 {
                    for sv in 0..2 {
                        let (fu, fv) = (su as f32 * 2.0 - 1.0, sv as f32 * 2.0 - 1.0);
                        let p = c
                            + *n * (half.dot(*n) * s)
                            + *u * ((half.dot(*u) - b) * fu)
                            + *v * ((half.dot(*v) - b) * fv);
                        // Side faces keep texture "up" along +Y.
                        let q = p - c;
                        let uv = match a {
                            0 => Vec2::new(q.z * -s, q.y),
                            1 => Vec2::new(q.x, q.z),
                            _ => Vec2::new(q.x * s, q.y),
                        };
                        ix[a][side][su][sv] = self.vert(p, *n * s, uv);
                    }
                }
                let i = ix[a][side];
                if side == 1 {
                    self.quad_idx(i[0][0], i[1][0], i[1][1], i[0][1]);
                } else {
                    self.quad_idx(i[0][0], i[0][1], i[1][1], i[1][0]);
                }
            }
        }
        if b <= 0.0 {
            return;
        }
        // Edges: between face (a, sa) and face (a+1, sb) running along axis a+2.
        for a in 0..3 {
            let bx = (a + 1) % 3;
            for sa in 0..2 {
                for sb in 0..2 {
                    // Face a has (u, v) = (a+1, a+2); face b has (u, v) = (a+2, a).
                    let p0 = ix[a][sa][sb][0];
                    let p1 = ix[a][sa][sb][1];
                    let q0 = ix[bx][sb][0][sa];
                    let q1 = ix[bx][sb][1][sa];
                    if sa == sb {
                        self.quad_idx(p0, q0, q1, p1);
                    } else {
                        self.quad_idx(p0, p1, q1, q0);
                    }
                }
            }
        }
        for sx in 0..2 {
            for sy in 0..2 {
                for sz in 0..2 {
                    let px = ix[0][sx][sy][sz];
                    let py = ix[1][sy][sz][sx];
                    let pz = ix[2][sz][sx][sy];
                    if (sx + sy + sz) % 2 == 1 {
                        self.tri(px, py, pz);
                    } else {
                        self.tri(px, pz, py);
                    }
                }
            }
        }
    }

    /// Beam of rectangular section between two points.
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, up: Vec3, bevel: f32) {
        let d = b - a;
        let len = d.length();
        if len < 1e-5 {
            return;
        }
        let rot = look_rot(d, up);
        self.at((a + b) * 0.5, rot);
        self.cube(Vec3::ZERO, Vec3::new(w * 0.5, h * 0.5, len * 0.5), bevel);
        self.pop();
    }

    /// Surface of revolution around +Y. `profile` holds (radius, height) pairs
    /// from bottom to top; smooth-shaded except where `sharp` says otherwise.
    /// The same with a round outline through all the points: metal shows every kink.
    pub fn spun(&mut self, profile: &[(f32, f32)], segs: u32) {
        let at = |i: isize| profile[i.clamp(0, profile.len() as isize - 1) as usize];
        let mut out = vec![profile[0]];
        for i in 0..profile.len() as isize - 1 {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let f = |a: f32, b: f32, c: f32, d: f32, t: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.extend((1..=4).map(|k| { let t = k as f32 * 0.25; (f(a.0, b.0, c.0, d.0, t).max(0.0), f(a.1, b.1, c.1, d.1, t)) }));
        }
        self.lathe(&out, segs, false);
    }

    pub fn lathe(&mut self, profile: &[(f32, f32)], segs: u32, sharp: bool) {
        let n = profile.len();
        let mut along = 0.0;
        let normal_at = |i: usize| -> Vec2 {
            let a = profile[i.saturating_sub(1)];
            let b = profile[(i + 1).min(n - 1)];
            let d = Vec2::new(b.0 - a.0, b.1 - a.1);
            Vec2::new(d.y, -d.x).normalize_or(Vec2::X)
        };
        for i in 0..n - 1 {
            let (r0, y0) = profile[i];
            let (r1, y1) = profile[i + 1];
            let seg = Vec2::new(r1 - r0, y1 - y0);
            let len = seg.length();
            if len < 1e-6 {
                continue;
            }
            let face = Vec2::new(seg.y, -seg.x) / len;
            let (n0, n1) = if sharp { (face, face) } else { (normal_at(i), normal_at(i + 1)) };
            let base = self.mesh.verts.len() as u32;
            let rmax = profile.iter().map(|p| p.0).fold(0.0, f32::max);
            for s in 0..=segs {
                let a = s as f32 / segs as f32 * TAU;
                let (sa, ca) = a.sin_cos();
                let u = a * rmax;
                self.vert(
                    Vec3::new(ca * r0, y0, sa * r0),
                    Vec3::new(ca * n0.x, n0.y, sa * n0.x),
                    Vec2::new(u, along),
                );
                self.vert(
                    Vec3::new(ca * r1, y1, sa * r1),
                    Vec3::new(ca * n1.x, n1.y, sa * n1.x),
                    Vec2::new(u, along + len),
                );
            }
            for s in 0..segs {
                let q = base + s * 2;
                self.quad_idx(q, q + 1, q + 3, q + 2);
            }
            along += len;
        }
    }

    pub fn cylinder(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, segs: u32, caps: bool) {
        let d = b - a;
        let len = d.length();
        if len < 1e-6 {
            return;
        }
        self.at(a, rot_between(Vec3::Y, d));
        self.lathe(&[(ra, 0.0), (rb, len)], segs, true);
        if caps {
            self.disc(0.0, ra, segs, false);
            self.disc(len, rb, segs, true);
        }
        self.pop();
    }

    pub fn disc(&mut self, y: f32, r: f32, segs: u32, up: bool) {
        if r <= 0.0 {
            return;
        }
        let n = if up { Vec3::Y } else { Vec3::NEG_Y };
        let c = self.vert(Vec3::new(0.0, y, 0.0), n, Vec2::ZERO);
        let base = self.mesh.verts.len() as u32;
        for s in 0..=segs {
            let (sa, ca) = (s as f32 / segs as f32 * TAU).sin_cos();
            self.vert(Vec3::new(ca * r, y, sa * r), n, Vec2::new(ca * r, sa * r));
        }
        for s in 0..segs {
            if up {
                self.tri(c, base + s + 1, base + s);
            } else {
                self.tri(c, base + s, base + s + 1);
            }
        }
    }

    /// Smooth tube along a polyline, using parallel transport for the frame.
    /// `squash` flattens the section along its local "up".
    pub fn tube(&mut self, pts: &[Vec3], radii: &[f32], segs: u32, squash: f32, up: Vec3, caps: bool) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let tangent = |i: usize| (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let mut t = tangent(0);
        let mut u = (up - t * up.dot(t)).normalize_or(t.any_orthonormal_vector());
        let base = self.mesh.verts.len() as u32;
        let mut along = 0.0;
        for i in 0..n {
            if i > 0 {
                let t2 = tangent(i);
                u = (rot_between(t, t2) * u).normalize();
                t = t2;
                along += pts[i].distance(pts[i - 1]);
            }
            let r = u.cross(t);
            for s in 0..=segs {
                let (sa, ca) = (s as f32 / segs as f32 * TAU).sin_cos();
                let off = r * (ca * radii[i]) + u * (sa * radii[i] * squash);
                let nn = r * (ca * squash) + u * sa;
                self.vert(
                    pts[i] + off,
                    nn.normalize_or(u),
                    Vec2::new(s as f32 / segs as f32 * TAU * radii[0].max(0.02), along),
                );
            }
        }
        let ring = segs + 1;
        for i in 0..n as u32 - 1 {
            for s in 0..segs {
                let a = base + i * ring + s;
                self.quad_idx(a, a + 1, a + ring + 1, a + ring);
            }
        }
        if caps {
            for (i, flip) in [(0usize, true), (n - 1, false)] {
                if radii[i] < 1e-4 {
                    continue;
                }
                let nn = tangent(i) * if flip { -1.0 } else { 1.0 };
                let c = self.vert(pts[i], nn, Vec2::ZERO);
                let start = self.mesh.verts.len() as u32;
                for s in 0..=segs {
                    let src = self.mesh.verts[(base + i as u32 * ring + s) as usize];
                    let mut v = src;
                    let wn = (Mat3::from_mat4(self.xf) * nn).normalize_or(Vec3::Y);
                    v.normal = pack_normal(wn, 0.0);
                    self.mesh.verts.push(v);
                }
                for s in 0..segs {
                    if flip {
                        self.tri(c, start + s + 1, start + s);
                    } else {
                        self.tri(c, start + s, start + s + 1);
                    }
                }
            }
        }
    }

    /// Unit icosphere passed through `f`, which maps a direction to a position.
    /// Normals are rebuilt from the displaced surface.
    pub fn blob(&mut self, subdiv: u32, f: impl Fn(Vec3) -> Vec3) {
        let (dirs, tris) = icosphere(subdiv);
        let pos: Vec<Vec3> = dirs.iter().map(|d| f(*d)).collect();
        let mut nor = vec![Vec3::ZERO; pos.len()];
        for t in &tris {
            let [a, b, c] = t.map(|i| i as usize);
            let n = (pos[b] - pos[a]).cross(pos[c] - pos[a]);
            nor[a] += n;
            nor[b] += n;
            nor[c] += n;
        }
        let base = self.mesh.verts.len() as u32;
        for i in 0..pos.len() {
            let d = dirs[i];
            let uv = Vec2::new(d.x.atan2(d.z) / TAU, d.y.asin() / PI + 0.5) * 4.0;
            self.vert(pos[i], nor[i].normalize_or(d), uv);
        }
        for t in &tris {
            self.tri(base + t[0], base + t[1], base + t[2]);
        }
    }

    /// Extrudes a convex polygon (counter-clockwise in the XY plane) along Z.
    pub fn prism(&mut self, poly: &[Vec2], z0: f32, z1: f32) {
        let n = poly.len();
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            self.quad(a.extend(z1), a.extend(z0), b.extend(z0), b.extend(z1));
        }
        for (z, front) in [(z1, true), (z0, false)] {
            let nn = if front { Vec3::Z } else { Vec3::NEG_Z };
            let base = self.mesh.verts.len() as u32;
            for p in poly {
                self.vert(p.extend(z), nn, Vec2::new(if front { p.x } else { -p.x }, p.y));
            }
            for i in 1..n as u32 - 1 {
                if front {
                    self.tri(base, base + i, base + i + 1);
                } else {
                    self.tri(base, base + i + 1, base + i);
                }
            }
        }
    }

    /// A block with flat faces: what is left when everything beyond each plane (normal and
    /// distance from the origin) has been struck off. `mat` gets the normal and middle of a face.
    pub fn hewn(&mut self, cuts: &[(Vec3, f32)], mat: &dyn Fn(Vec3, Vec3) -> Mat) {
        for (face, &(n, _)) in cut_faces(cuts).iter().zip(cuts) {
            if face.len() > 2 {
                self.with(mat(n, face.iter().sum::<Vec3>() / face.len() as f32));
                self.facet(face, n);
            }
        }
    }

    /// The same with worn edges: a narrow facet runs along each of them. `mat` gets the number
    /// of the face, its normal, and whether it is such an edge.
    pub fn hewn_worn(&mut self, cuts: &[(Vec3, f32)], worn: f32, mat: &dyn Fn(usize, Vec3, bool) -> Mat) {
        let mut all = cuts.to_vec();
        if worn > 0.0 {
            let faces = cut_faces(cuts);
            for (i, a) in cuts.iter().enumerate() {
                for b in &cuts[i + 1..] {
                    let mut on = faces[i].iter().filter(|p| (b.0.dot(**p) - b.1).abs() < 1e-4 * (1.0 + b.1.abs()));
                    if let (Some(p), Some(q)) = (on.next(), on.next()) {
                        if p.distance(*q) > worn * 2.0 {
                            let n = (a.0 + b.0).normalize_or(a.0);
                            all.push((n, n.dot(*p) - worn * (1.0 - a.0.dot(b.0)).max(0.0).sqrt()));
                        }
                    }
                }
            }
        }
        for (i, (face, &(n, _))) in cut_faces(&all).iter().zip(&all).enumerate() {
            if face.len() > 2 {
                self.with(mat(i, n, i >= cuts.len()));
                self.facet(face, n);
            }
        }
    }

    /// Moss on what has been cut since vertex `from`: it covers the faces `on` (planes in the
    /// current frame) and hangs over their edges in tongues. The shader draws it by how deep
    /// below such a face a point lies, which is kept in the place of the metal.
    pub fn moss(&mut self, from: usize, on: &[(Vec3, f32)]) {
        if on.is_empty() {
            return;
        }
        let back = self.xf.inverse();
        for v in &mut self.mesh.verts[from..] {
            let p = back.transform_point3(Vec3::from(v.pos));
            let below = on.iter().map(|(n, d)| d - n.dot(p)).fold(f32::MAX, f32::min);
            v.mat[2] = unorm8(1.0 - saturate(below / 4.0) * 0.99);
        }
    }

    /// A flat convex face.
    pub fn facet(&mut self, face: &[Vec3], n: Vec3) {
        let u = n.any_orthonormal_vector();
        let w = n.cross(u);
        let ids: Vec<u32> = face.iter().map(|p| self.vert(*p, n, Vec2::new(p.dot(u), p.dot(w)))).collect();
        for k in 1..ids.len() - 1 {
            self.tri(ids[0], ids[k], ids[k + 1]);
        }
    }

    /// A tuft of fur, straw or feathers the way it is drawn: one fat pointed blade with a ridge.
    /// It starts at `base`, runs along `dir`, faces `out`, and `curl` lifts its tip that way.
    pub fn tuft(&mut self, base: Vec3, dir: Vec3, out: Vec3, len: f32, w: f32, curl: f32) {
        const RINGS: [(f32, f32); 6] = [(0.0, 0.62), (0.18, 0.94), (0.38, 1.0), (0.60, 0.78), (0.82, 0.40), (1.0, 0.0)];
        let d0 = dir.normalize_or(Vec3::Y);
        let o0 = (out - d0 * out.dot(d0)).normalize_or(d0.any_orthonormal_vector());
        let side = d0.cross(o0);
        let start = self.mesh.verts.len() as u32;
        for (t, k) in RINGS {
            let p = base + d0 * len * t + o0 * len * curl * t * t;
            let d = (d0 + o0 * curl * 2.0 * t).normalize();
            let o = (o0 - d * o0.dot(d)).normalize_or(o0);
            for (s, h, n) in [(-1.0f32, 0.0f32, o * 0.75 - side * 0.66), (0.0, 0.46, o), (1.0, 0.0, o * 0.75 + side * 0.66), (1.0, 0.0, -o), (-1.0, 0.0, -o)] {
                self.vert(p + side * s * w * k + o * h * w * k, n.normalize(), Vec2::new(s, t));
            }
        }
        for i in 0..RINGS.len() as u32 - 1 {
            for j in [0u32, 1, 3] {
                let a = start + i * 5 + j;
                self.quad_idx(a, a + 1, a + 6, a + 5);
            }
        }
    }

    pub fn finish(self) -> Mesh {
        self.mesh
    }
}

/// A smooth line of `n` pieces through the corners of an outline, for [`Builder::lathe`].
pub fn rounded(profile: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let p: Vec<Vec3> = profile.iter().map(|q| Vec3::new(q.0, q.1, 0.0)).collect();
    (0..=n).map(|i| curve(&p, i as f32 / n as f32)).map(|p| (p.x.max(0.0), p.y)).collect()
}

/// The faces of the convex block cut by these planes; empty where a plane misses it.
pub fn cut_faces(cuts: &[(Vec3, f32)]) -> Vec<Vec<Vec3>> {
    let big = cuts.iter().fold(0.0f32, |a, c| a.max(c.1.abs())) * 4.0;
    let one = |(i, &(n, d)): (usize, &(Vec3, f32))| {
        let u = n.any_orthonormal_vector();
        let w = n.cross(u);
        let mut face = vec![n * d + (u + w) * big, n * d + (w - u) * big, n * d - (u + w) * big, n * d + (u - w) * big];
        for (j, &(m, e)) in cuts.iter().enumerate() {
            if i == j || face.is_empty() {
                continue;
            }
            let mut left = Vec::with_capacity(face.len() + 1);
            for k in 0..face.len() {
                let (a, b) = (face[k], face[(k + 1) % face.len()]);
                let (x, y) = (m.dot(a) - e, m.dot(b) - e);
                if x <= 0.0 {
                    left.push(a);
                }
                if (x < 0.0) != (y < 0.0) && (x - y).abs() > 1e-9 {
                    left.push(a.lerp(b, (x / (x - y)).clamp(0.0, 1.0)));
                }
            }
            face = left;
        }
        face
    };
    cuts.iter().enumerate().map(one).collect()
}

/// Unit icosphere: directions and triangles.
pub fn icosphere(subdiv: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let t = (1.0 + 5f32.sqrt()) / 2.0;
    let mut v: Vec<Vec3> = [
        (-1.0, t, 0.0),
        (1.0, t, 0.0),
        (-1.0, -t, 0.0),
        (1.0, -t, 0.0),
        (0.0, -1.0, t),
        (0.0, 1.0, t),
        (0.0, -1.0, -t),
        (0.0, 1.0, -t),
        (t, 0.0, -1.0),
        (t, 0.0, 1.0),
        (-t, 0.0, -1.0),
        (-t, 0.0, 1.0),
    ]
    .iter()
    .map(|p| Vec3::new(p.0, p.1, p.2).normalize())
    .collect();
    let mut f: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..subdiv {
        let mut mid = std::collections::HashMap::new();
        let mut nf = Vec::with_capacity(f.len() * 4);
        for t in &f {
            let mut m = [0u32; 3];
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                m[k] = *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    v.push(((v[a as usize] + v[b as usize]) * 0.5).normalize());
                    v.len() as u32 - 1
                });
            }
            nf.extend([[t[0], m[0], m[2]], [t[1], m[1], m[0]], [t[2], m[2], m[1]], [m[0], m[1], m[2]]]);
        }
        f = nf;
    }
    (v, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every triangle must face the way its vertex normals point.
    fn check_winding(m: &Mesh, what: &str) {
        let mut bad = 0;
        for t in m.idx.chunks(3) {
            let v = [0, 1, 2].map(|k| m.verts[t[k] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            if n.length() < 1e-9 {
                continue;
            }
            let avg = v.iter().map(|v| unpack_normal(v.normal)).sum::<Vec3>();
            if n.dot(avg) < 0.0 {
                bad += 1;
            }
        }
        assert_eq!(bad, 0, "{what}: {bad} of {} triangles face inwards", m.tris());
    }

    fn build(f: impl FnOnce(&mut Builder)) -> Mesh {
        let mut b = Builder::new();
        f(&mut b);
        b.finish()
    }

    #[test]
    fn shapes_face_outwards() {
        check_winding(&build(|b| b.cube(Vec3::ONE, Vec3::new(1.0, 2.0, 0.5), 0.1)), "bevelled cube");
        check_winding(&build(|b| b.cube(Vec3::ZERO, Vec3::ONE, 0.0)), "plain cube");
        check_winding(&build(|b| b.cylinder(Vec3::ZERO, Vec3::new(1.0, 2.0, 0.3), 0.4, 0.2, 12, true)), "cylinder");
        check_winding(
            &build(|b| b.lathe(&[(0.1, 0.0), (0.6, 0.3), (0.5, 0.9), (0.05, 1.2)], 16, false)),
            "lathe",
        );
        check_winding(
            &build(|b| {
                let p = [Vec3::ZERO, Vec3::new(0.1, 0.5, 0.0), Vec3::new(0.4, 1.0, 0.2)];
                b.tube(&p, &[0.2, 0.15, 0.05], 8, 0.5, Vec3::Z, true)
            }),
            "tube",
        );
        check_winding(&build(|b| b.blob(2, |d| d * 1.5)), "blob");
        check_winding(
            &build(|b| {
                b.prism(&[Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)], -2.0, 2.0)
            }),
            "prism",
        );
    }

    #[test]
    fn cube_is_closed() {
        let m = build(|b| b.cube(Vec3::ZERO, Vec3::ONE, 0.1));
        // Weld by position, then every edge must be shared by two triangles.
        let key = |i: u32| m.verts[i as usize].pos.map(|x| (x * 1000.0).round() as i32);
        let mut edges = std::collections::HashMap::new();
        for t in m.idx.chunks(3) {
            for k in 0..3 {
                let (a, b) = (key(t[k]), key(t[(k + 1) % 3]));
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|c| *c == 2), "open edges in a bevelled cube");
    }
}
