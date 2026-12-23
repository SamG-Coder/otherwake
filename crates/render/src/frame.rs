//! Per-frame numbers: the uniform block every shader sees, camera maths,
//! shadow cascades and culling volumes.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use otherwake_core::scene::{Env, View};

pub const NEAR: f32 = 0.07;
pub const CASCADES: usize = 4;
/// View depth at which each cascade ends.
pub const SPLITS: [f32; 4] = [14.0, 52.0, 175.0, 620.0];
/// How far towards the sun to look for things that cast shadows.
const CASTER_RANGE: f32 = 2600.0;

/// Mirrors `Frame` in common.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Frame {
    pub view_proj: Mat4,
    pub view_proj_clean: Mat4,
    pub prev_view_proj: Mat4,
    pub view: Mat4,
    pub cam: Vec4,
    pub cam_right: Vec4,
    pub cam_up: Vec4,
    pub cam_fwd: Vec4,
    pub size: Vec4,
    pub jitter: Vec4,
    pub light_dir: Vec4,
    pub light_col: Vec4,
    pub sun_dir: Vec4,
    pub moon_dir: Vec4,
    pub ambient: Vec4,
    pub fog: Vec4,
    pub fog_col: Vec4,
    pub wind: Vec4,
    pub mood: Vec4,
    pub scan: Vec4,
    pub scan_col: Vec4,
    pub shadow_mat: [Mat4; 4],
    pub shadow_far: Vec4,
    pub shadow_texel: Vec4,
    pub push: [Vec4; 8],
    pub tiles: Vec4,
    pub window: Vec4,
    pub dial: Vec4,
    pub impact: Vec4,
    pub impact_col: Vec4,
    pub lens: Vec4,
    pub hero: Vec4,
}

/// Mirrors `Atmo` in atmo.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Atmo {
    pub sun: Vec4,
    pub night: Vec4,
    pub light: Vec4,
    pub light_col: Vec4,
    pub indoor: Vec4,
}

#[derive(Clone, Copy)]
pub struct Cam {
    pub pos: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    pub tan: Vec2,
    pub view: Mat4,
    pub proj: Mat4,
}

impl Cam {
    pub fn new(v: &View, aspect: f32) -> Self {
        let ty = (v.fov * 0.5).tan();
        Cam {
            pos: v.pos,
            right: v.rot * Vec3::X,
            up: v.rot * Vec3::Y,
            fwd: v.rot * Vec3::NEG_Z,
            tan: Vec2::new(ty * aspect, ty),
            view: Mat4::from_rotation_translation(v.rot, v.pos).inverse(),
            // Depth is NEAR / distance: precise far away, and no far plane.
            proj: Mat4::from_cols(
                Vec4::X / (ty * aspect),
                Vec4::Y / ty,
                Vec4::NEG_W,
                Vec4::Z * NEAR,
            ),
        }
    }
    pub fn view_proj(&self, jitter: Vec2) -> Mat4 {
        let mut p = self.proj;
        // w = -z, so this shifts every pixel by the same amount.
        p.z_axis.x -= jitter.x;
        p.z_axis.y -= jitter.y;
        p * self.view
    }
    pub fn frustum(&self) -> Frustum {
        let plane = |n: Vec3| n.normalize().extend(0.0);
        let f = self.fwd;
        let mut p = [
            plane(f + self.right / self.tan.x * 1.0),
            plane(f - self.right / self.tan.x * 1.0),
            plane(f + self.up / self.tan.y * 1.0),
            plane(f - self.up / self.tan.y * 1.0),
            f.extend(0.0),
        ];
        for q in &mut p {
            q.w = -q.truncate().dot(self.pos);
        }
        Frustum { planes: p }
    }
}

/// Planes with inward normals.
#[derive(Clone, Copy)]
pub struct Frustum {
    planes: [Vec4; 5],
}

/// Something that can tell whether a box or a sphere might be visible.
pub trait Volume {
    fn sphere(&self, c: Vec3, r: f32) -> bool;
    fn aabb(&self, lo: Vec3, hi: Vec3) -> bool;
}

impl Volume for Frustum {
    #[inline]
    fn sphere(&self, c: Vec3, r: f32) -> bool {
        let c = c.extend(1.0);
        self.planes.iter().all(|p| p.dot(c) > -r)
    }
    #[inline]
    fn aabb(&self, lo: Vec3, hi: Vec3) -> bool {
        self.planes.iter().all(|p| {
            let n = p.truncate();
            let v = Vec3::select(n.cmpge(Vec3::ZERO), hi, lo);
            n.dot(v) + p.w > 0.0
        })
    }
}

/// The prism of light that falls on one shadow cascade.
#[derive(Clone, Copy, Default)]
pub struct Beam {
    right: Vec3,
    up: Vec3,
    dir: Vec3,
    center: Vec3,
    half: f32,
}

impl Volume for Beam {
    #[inline]
    fn sphere(&self, c: Vec3, r: f32) -> bool {
        let q = c - self.center;
        let h = self.half + r;
        let d = q.dot(self.dir);
        q.dot(self.right).abs() < h && q.dot(self.up).abs() < h && d > -h && d < CASTER_RANGE
    }
    #[inline]
    fn aabb(&self, lo: Vec3, hi: Vec3) -> bool {
        self.sphere((lo + hi) * 0.5, (hi - lo).length() * 0.5)
    }
}

pub struct Cascades {
    pub mat: [Mat4; CASCADES],
    pub texel: [f32; CASCADES],
    pub beam: [Beam; CASCADES],
}

impl Default for Cascades {
    fn default() -> Self {
        Cascades { mat: [Mat4::IDENTITY; 4], texel: [1.0; 4], beam: [Beam::default(); 4] }
    }
}

impl Cascades {
    /// Fits cascade `i` around its slice of the view. The box never changes size
    /// and moves in whole texels, so shadow edges do not crawl.
    pub fn fit(&mut self, i: usize, cam: &Cam, light: Vec3, res: u32) {
        let far = SPLITS[i];
        let near = if i == 0 { NEAR } else { SPLITS[i - 1] * 0.9 };
        let t2 = cam.tan.length_squared();
        // Smallest sphere around the slice, centred on the view axis.
        let z = ((far + near) * 0.5 * (1.0 + t2)).min(far);
        let r = ((far - z).powi(2) + far * far * t2).sqrt().ceil();
        let c = cam.pos + cam.fwd * z;
        let up0 = if light.y.abs() > 0.98 { Vec3::Z } else { Vec3::Y };
        let right = up0.cross(light).normalize();
        let up = light.cross(right);
        let texel = r * 2.0 / res as f32;
        let snap = |v: f32| (v / texel).floor() * texel;
        let center = right * snap(c.dot(right)) + up * snap(c.dot(up)) + light * c.dot(light);
        let view = Mat4::from_cols(right.extend(0.0), up.extend(0.0), light.extend(0.0), center.extend(1.0)).inverse();
        // Looking along -light: near plane out towards the sun.
        let (n, f) = (-CASTER_RANGE, r + 60.0);
        let proj = Mat4::from_cols(Vec4::X / r, Vec4::Y / r, Vec4::Z / (n - f), Vec4::new(0.0, 0.0, n / (n - f), 1.0));
        self.mat[i] = proj * view;
        self.texel[i] = texel;
        self.beam[i] = Beam { right, up, dir: light, center, half: r };
    }
}

/// Sunlight left after crossing the atmosphere. Same model as atmo.wgsl.
pub fn sun_transmittance(h_km: f32, mu: f32) -> Vec3 {
    const RG: f32 = 6360.0;
    const RT: f32 = 6460.0;
    let r = RG + h_km;
    let horizon = -(1.0 - (RG / r).powi(2)).max(0.0).sqrt();
    let vis = otherwake_core::math::smoothstep(horizon - 0.006, horizon + 0.012, mu);
    if vis <= 0.0 {
        return Vec3::ZERO;
    }
    let d = -r * mu + (r * r * (mu * mu - 1.0) + RT * RT).max(0.0).sqrt();
    let mut od = Vec3::ZERO;
    let n = 40;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 * d;
        let h = ((r * r + t * t + 2.0 * r * mu * t).sqrt() - RG).max(0.0);
        let ray = Vec3::new(5.802e-3, 13.558e-3, 33.1e-3) * (-h / 8.0).exp();
        let mie = Vec3::splat((3.996e-3 + 4.40e-3) * (-h / 1.2).exp());
        let ozone = Vec3::new(0.650e-3, 1.881e-3, 0.085e-3) * (1.0 - (h - 25.0).abs() / 15.0).max(0.0);
        od += (ray + mie + ozone) * (d / n as f32);
    }
    Vec3::new((-od.x).exp(), (-od.y).exp(), (-od.z).exp()) * vis
}

/// Which light rules the sky, and how strongly.
pub struct SkyLight {
    pub dir: Vec3,
    pub color: Vec3,
    pub night: f32,
}

pub const SUN_POWER: f32 = 10.0;

pub fn sky_light(e: &Env, height: f32) -> SkyLight {
    use otherwake_core::math::smoothstep;
    let sun = e.sun.normalize();
    let night = smoothstep(0.05, -0.09, sun.y);
    let sun_col = sun_transmittance((height / 1000.0).max(0.01), sun.y) * SUN_POWER * (1.0 - 0.35 * e.clouds * e.clouds);
    let moon = e.moon.normalize();
    // The moon only takes over once the sun has gone, so shadows never jump while visible.
    let moon_k = smoothstep(-0.055, -0.12, sun.y) * smoothstep(0.02, 0.2, moon.y);
    let moon_col = Vec3::new(0.21, 0.43, 0.74) * 1.45 * moon_k;
    if sun.y > -0.055 {
        // Low sun: keep the shadow projection sane.
        SkyLight { dir: Vec3::new(sun.x, sun.y.max(0.035), sun.z).normalize(), color: sun_col, night }
    } else {
        SkyLight { dir: moon, color: moon_col, night }
    }
}

pub fn halton(mut i: u32, base: u32) -> f32 {
    let mut f = 1.0;
    let mut r = 0.0;
    while i > 0 {
        f /= base as f32;
        r += f * (i % base) as f32;
        i /= base;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    fn cam() -> Cam {
        let v = View { pos: Vec3::new(3.0, 5.0, -7.0), rot: Quat::from_rotation_y(0.7), fov: 1.0 };
        Cam::new(&v, 16.0 / 9.0)
    }

    #[test]
    fn frustum_keeps_what_projects_on_screen() {
        let c = cam();
        let f = c.frustum();
        let vp = c.view_proj(Vec2::ZERO);
        let mut rng = otherwake_core::math::Rng::new(1);
        for _ in 0..4000 {
            let p = c.pos + Vec3::new(rng.s(), rng.s(), rng.s()) * 60.0;
            let q = vp * p.extend(1.0);
            let inside = q.w > 0.0 && q.x.abs() < q.w && q.y.abs() < q.w;
            assert_eq!(inside, f.sphere(p, 0.0), "{p}");
            if inside {
                assert!(f.aabb(p - 0.5, p + 0.5));
            }
        }
    }

    #[test]
    fn depth_is_near_over_distance() {
        let c = cam();
        let p = c.pos + c.fwd * 25.0 + c.right * 3.0;
        let q = c.view_proj(Vec2::ZERO) * p.extend(1.0);
        assert!((q.z / q.w - NEAR / 25.0).abs() < 1e-6);
    }

    #[test]
    fn cascades_cover_their_slice() {
        let c = cam();
        let mut s = Cascades::default();
        for i in 0..CASCADES {
            s.fit(i, &c, Vec3::new(0.3, 0.5, 0.2).normalize(), 2048);
            let near = if i == 0 { NEAR } else { SPLITS[i - 1] };
            for z in [near, SPLITS[i]] {
                for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let p = c.pos + (c.fwd + c.right * c.tan.x * x + c.up * c.tan.y * y) * z;
                    let q = s.mat[i] * p.extend(1.0);
                    assert!(q.x.abs() <= 1.001 && q.y.abs() <= 1.001 && q.z > 0.0 && q.z < 1.0, "cascade {i}: {q}");
                }
            }
        }
    }

    #[test]
    fn noon_sun_is_white_and_sunset_is_red() {
        let noon = sun_transmittance(0.05, 0.9);
        let dusk = sun_transmittance(0.05, 0.03);
        assert!(noon.min_element() > 0.6, "{noon}");
        assert!(dusk.x > dusk.z * 4.0, "{dusk}");
    }
}
