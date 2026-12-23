//! Building blocks for architecture: walls, roofs, windows, doors, lanterns.

use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

pub const OAK: u32 = 0x6b4a2e;
pub const DARK_OAK: u32 = 0x46301f;
pub const PLASTER: u32 = 0xe9dcc0;
pub const STONE: u32 = 0xb5aea2;
pub const IRON: u32 = 0x4a4c50;
pub const BRASS: u32 = 0xc79a4b;

pub fn beam_mat(c: u32) -> Mat {
    Mat::hex(c, layer::BEAM, 0.85).tint(1.5)
}
pub fn plank_mat(c: u32) -> Mat {
    Mat::hex(c, layer::PLANK, 0.82).tint(1.5)
}
pub fn stone_mat(c: u32) -> Mat {
    Mat::hex(c, layer::BRICK, 0.9).tint(1.25)
}
pub fn iron() -> Mat {
    Mat { metal: 0.85, ..Mat::hex(IRON, layer::METAL, 0.55) }
}
pub fn brass() -> Mat {
    Mat { metal: 1.0, ..Mat::hex(BRASS, layer::METAL, 0.38) }
}
/// Glass that glows after dark.
pub fn lamp_glass(strength: f32) -> Mat {
    Mat { emissive: strength, ..Mat::hex(0xffb765, layer::LAMP, 0.25) }
}

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Builder {
    /// Square post or rail between two points, slightly bevelled.
    pub fn timber(&mut self, a: Vec3, b: Vec3, s: f32) {
        let up = if (b - a).normalize_or(Vec3::Y).y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
        self.beam(a, b, s, s, up, s * 0.09);
    }

    /// Window set into a wall whose outer face is the local XY plane.
    pub fn window(&mut self, at: Vec3, w: f32, h: f32, shutters: Option<u32>, lit: f32) {
        self.at(at, Quat::IDENTITY);
        self.with(lamp_glass(lit));
        self.quad(v3(-w / 2.0, -h / 2.0, 0.012), v3(w / 2.0, -h / 2.0, 0.012), v3(w / 2.0, h / 2.0, 0.012), v3(-w / 2.0, h / 2.0, 0.012));
        self.with(beam_mat(DARK_OAK));
        let t = 0.09;
        for s in [-1.0, 1.0] {
            self.cube(v3(s * (w + t) / 2.0, 0.0, 0.03), v3(t / 2.0, h / 2.0 + t, 0.06), 0.012);
            self.cube(v3(0.0, s * (h + t) / 2.0, 0.03), v3(w / 2.0 + t * 1.6, t / 2.0, 0.07 + 0.03 * (1.0 - s)), 0.012);
        }
        // Leaded bars.
        self.with(iron());
        let n = (w / 0.32).round().max(1.0) as i32;
        for i in 1..n {
            let x = -w / 2.0 + w * i as f32 / n as f32;
            self.cube(v3(x, 0.0, 0.02), v3(0.012, h / 2.0, 0.012), 0.0);
        }
        let n = (h / 0.36).round().max(1.0) as i32;
        for i in 1..n {
            let y = -h / 2.0 + h * i as f32 / n as f32;
            self.cube(v3(0.0, y, 0.02), v3(w / 2.0, 0.012, 0.012), 0.0);
        }
        if let Some(c) = shutters {
            for s in [-1.0f32, 1.0] {
                self.at(v3(s * (w / 2.0 + t), 0.0, 0.07), Quat::from_rotation_y(-s * 0.22));
                self.with(plank_mat(c));
                self.cube(v3(s * w * 0.27, 0.0, 0.0), v3(w * 0.26, h / 2.0 + 0.02, 0.018), 0.006);
                self.with(beam_mat(c).tint(0.8));
                for y in [-0.3f32, 0.3] {
                    self.cube(v3(s * w * 0.27, y * h, 0.026), v3(w * 0.25, 0.04, 0.012), 0.004);
                }
                self.pop();
            }
        }
        self.pop();
    }

    /// Plank door with iron bands; the outer face looks along +Z.
    pub fn door(&mut self, at: Vec3, w: f32, h: f32, color: u32) {
        self.at(at, Quat::IDENTITY);
        self.with(plank_mat(color));
        self.cube(v3(0.0, h / 2.0, 0.0), v3(w / 2.0, h / 2.0, 0.045), 0.01);
        self.with(iron());
        for y in [0.22, 0.78] {
            self.cube(v3(0.0, h * y, 0.05), v3(w * 0.46, 0.035, 0.012), 0.004);
        }
        self.with(brass());
        self.at(v3(w * 0.36, h * 0.48, 0.06), Quat::from_rotation_x(PI * 0.5));
        self.lathe(&[(0.012, 0.0), (0.014, 0.03), (0.034, 0.04), (0.036, 0.065), (0.0, 0.08)], 8, false);
        self.pop();
        self.with(beam_mat(DARK_OAK));
        for s in [-1.0, 1.0] {
            self.cube(v3(s * (w / 2.0 + 0.08), h / 2.0, 0.02), v3(0.08, h / 2.0 + 0.02, 0.09), 0.014);
        }
        self.cube(v3(0.0, h + 0.09, 0.03), v3(w / 2.0 + 0.24, 0.09, 0.11), 0.016);
        self.with(stone_mat(STONE));
        self.cube(v3(0.0, -0.08, 0.35), v3(w / 2.0 + 0.25, 0.09, 0.32), 0.02);
        self.pop();
    }

    /// Iron lantern hanging from its ring at the origin.
    pub fn lantern(&mut self, s: f32, glow: f32) {
        let before = self.mat;
        self.push(Mat4::from_scale(Vec3::splat(s)));
        self.with(iron());
        self.lathe(&[(0.0, -0.05), (0.025, -0.06), (0.13, -0.15), (0.135, -0.17), (0.0, -0.17)], 6, true);
        self.lathe(&[(0.0, -0.46), (0.11, -0.46), (0.115, -0.44), (0.105, -0.43), (0.0, -0.43)], 6, true);
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            let p = v3(a.cos() * 0.105, 0.0, a.sin() * 0.105);
            self.timber(p - Vec3::Y * 0.17, p - Vec3::Y * 0.44, 0.014);
        }
        self.with(lamp_glass(glow));
        self.lathe(&[(0.088, -0.43), (0.094, -0.30), (0.088, -0.17)], 6, true);
        self.pop();
        self.with(before);
    }

    /// Gable roof with the ridge along X. The eaves run at height `y`.
    pub fn gable_roof(&mut self, w: f32, d: f32, y: f32, rise: f32, over: f32, color: u32, wall: Mat) {
        let hw = w / 2.0;
        let hd = d / 2.0;
        let slope = rise / hd;
        let n = 8;
        let sag = 0.012 * w;
        let ridge = |x: f32| y + rise - sag * (1.0 - (x / (hw + over)).powi(2));
        // Gable ends.
        self.with(wall);
        for s in [-1.0f32, 1.0] {
            let x = s * hw;
            let (a, b, c) = (v3(x, y, hd * s), v3(x, y, -hd * s), v3(x, y + rise - sag * 0.2, 0.0));
            self.tri3(a, b, c);
        }
        // Tiled slopes, built as courses so the ridge can sag a little.
        let eave = hd + over;
        let ye = y - over * slope;
        let len = (eave * eave + (rise + over * slope).powi(2)).sqrt();
        let th = 0.10;
        for side in [-1.0f32, 1.0] {
            let nrm = v3(0.0, eave, side * (rise + over * slope)).normalize();
            let mut last = [0u32; 4];
            for i in 0..=n {
                let x = -(hw + over) + (w + over * 2.0) * i as f32 / n as f32;
                let r = ridge(x);
                let e = ye - sag * 0.4 * (1.0 - (x / (hw + over)).powi(2));
                self.with(Mat::hex(color, layer::ROOF, 0.82).tint(1.6));
                let a = self.vert(v3(x, e + th, side * eave), nrm, Vec2::new(x * side, 0.0));
                let b = self.vert(v3(x, r + th, 0.0), nrm, Vec2::new(x * side, len));
                self.with(plank_mat(DARK_OAK));
                self.ao = 0.55;
                let c = self.vert(v3(x, e, side * (eave - 0.02)), -nrm, Vec2::new(x, 0.0));
                let d = self.vert(v3(x, r, 0.0), -nrm, Vec2::new(x, len));
                self.ao = 1.0;
                if i > 0 {
                    if side > 0.0 {
                        self.quad_idx(last[0], a, b, last[1]);
                        self.quad_idx(last[2], last[3], d, c);
                    } else {
                        self.quad_idx(a, last[0], last[1], b);
                        self.quad_idx(c, d, last[3], last[2]);
                    }
                }
                last = [a, b, c, d];
            }
            // Eave board.
            self.with(beam_mat(DARK_OAK));
            self.beam(v3(-hw - over, ye + 0.03, side * eave), v3(hw + over, ye + 0.03, side * eave), 0.05, 0.15, Vec3::Y, 0.01);
            // Barge boards on the gables.
            for s in [-1.0f32, 1.0] {
                let x = s * (hw + over);
                self.beam(v3(x, ye + 0.02, side * (eave + 0.03)), v3(x, y + rise + 0.05, 0.0), 0.07, 0.24, Vec3::Y, 0.012);
            }
        }
        // Ridge tiles.
        self.with(Mat::hex(color, layer::ROOF, 0.8).tint(1.2));
        let pts: Vec<Vec3> = (0..=n).map(|i| {
            let x = -(hw + over) + (w + over * 2.0) * i as f32 / n as f32;
            v3(x, ridge(x) + th + 0.02, 0.0)
        }).collect();
        self.tube(&pts, &vec![0.11; n + 1], 8, 0.8, Vec3::Y, true);
    }

    pub fn chimney(&mut self, at: Vec3, w: f32, h: f32) {
        self.with(stone_mat(0xa39a8c));
        self.cube(at + v3(0.0, h / 2.0, 0.0), v3(w / 2.0, h / 2.0, w * 0.42), 0.03);
        self.with(stone_mat(0x8d857a));
        self.cube(at + v3(0.0, h + 0.05, 0.0), v3(w / 2.0 + 0.08, 0.08, w * 0.42 + 0.08), 0.02);
        self.with(Mat::hex(0xa8593a, layer::NONE, 0.85));
        self.at(at + v3(0.0, h + 0.12, 0.0), Quat::IDENTITY);
        self.lathe(&[(0.15, 0.0), (0.12, 0.30), (0.145, 0.33), (0.145, 0.38), (0.10, 0.38), (0.09, 0.10)], 10, true);
        self.pop();
    }

}

pub fn barrel() -> Mesh {
    let mut b = Builder::new();
    b.with(plank_mat(OAK));
    b.lathe(&[(0.27, 0.0), (0.33, 0.22), (0.35, 0.44), (0.33, 0.66), (0.27, 0.88)], 16, false);
    b.disc(0.85, 0.27, 16, true);
    b.with(iron());
    for y in [0.10f32, 0.27, 0.61, 0.78] {
        let r = 0.27 + 0.08 * (1.0 - ((y - 0.44) / 0.44).powi(2)) + 0.006;
        b.lathe(&[(r - 0.004, y - 0.025), (r + 0.008, y - 0.022), (r + 0.008, y + 0.022), (r - 0.004, y + 0.025)], 16, true);
    }
    b.finish()
}

pub fn crate_box() -> Mesh {
    let mut b = Builder::new();
    b.with(plank_mat(0x8a653d));
    b.cube(v3(0.0, 0.36, 0.0), v3(0.34, 0.34, 0.34), 0.01);
    b.with(beam_mat(OAK));
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.cube(v3(x * 0.34, 0.36, z * 0.34), v3(0.045, 0.37, 0.045), 0.008);
    }
    for y in [0.05, 0.67] {
        for k in 0..4 {
            b.at(Vec3::ZERO, Quat::from_rotation_y(k as f32 * PI * 0.5));
            b.cube(v3(0.0, y, 0.355), v3(0.32, 0.045, 0.025), 0.008);
            b.pop();
        }
    }
    b.finish()
}

pub fn fence(len: f32) -> Mesh {
    let mut b = Builder::new();
    b.with(beam_mat(OAK));
    let n = (len / 1.6).round() as i32;
    let mut r = Rng::new(7);
    for i in 0..=n {
        let x = -len / 2.0 + len * i as f32 / n as f32;
        b.timber(v3(x, -0.4, 0.0), v3(x + r.s() * 0.03, 1.02 + r.f() * 0.08, r.s() * 0.04), 0.11);
    }
    for y in [0.42, 0.80] {
        b.beam(v3(-len / 2.0 - 0.1, y + r.s() * 0.03, 0.07), v3(len / 2.0 + 0.1, y + r.s() * 0.03, 0.07), 0.05, 0.11, Vec3::Y, 0.01);
    }
    b.finish()
}

pub fn bench() -> Mesh {
    let mut b = Builder::new();
    b.with(plank_mat(OAK));
    b.cube(v3(0.0, 0.45, 0.0), v3(0.85, 0.035, 0.19), 0.012);
    b.with(beam_mat(DARK_OAK));
    for x in [-0.65, 0.65] {
        b.cube(v3(x, 0.21, 0.0), v3(0.05, 0.22, 0.16), 0.01);
    }
    b.finish()
}

