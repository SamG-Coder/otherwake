//! Two places that are not in the valley: a crossing in a big city on a rainy night, and the office
//! one comes to afterwards. Both lie far outside the map, like the crypt.

use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::Env;
use crate::sdf::{polygonize, Field};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

pub const CITY: Vec3 = Vec3::new(-6000.0, 0.0, 0.0);
pub const DESK: Vec3 = Vec3::new(-6000.0, 0.0, 3000.0);
/// How high the pavement lies above the road. The renderer knows it as well: see water.wgsl.
pub const KERB: f32 = 0.14;
/// Half the width of the street one walks along, and of the one that crosses it.
pub const STREET: f32 = 4.5;
pub const ROAD: f32 = 6.0;
/// Where the houses begin.
const FRONT: f32 = 8.3;
/// The door in the floor of the office: half its width, and where its middle is.
const HOLE: f32 = 0.70;
pub const TRAP: Vec3 = Vec3::new(0.0, 0.0, 1.35);

pub fn city(x: f32, y: f32, z: f32) -> Vec3 {
    CITY + Vec3::new(x, y, z)
}
pub fn desk(x: f32, y: f32, z: f32) -> Vec3 {
    DESK + Vec3::new(x, y, z)
}
/// Neither the valley nor the crypt.
pub fn away(p: Vec3) -> bool {
    p.x < -4000.0
}
pub fn at_desk(p: Vec3) -> bool {
    away(p) && p.z > 1500.0
}
pub fn floor(p: Vec3) -> f32 {
    let l = p - CITY;
    if !at_desk(p) && l.x.abs() > STREET && l.z.abs() > ROAD { KERB } else { 0.0 }
}

/// The air of either place. The key light belongs to the scene, which moves it about.
pub fn env(eye: Vec3) -> Env {
    let night = Env { indoor: true, sun: Vec3::new(0.35, -0.70, 0.30), window: Vec4::new(eye.x, 4000.0, eye.z, 1.0e5), shafts: 0.0, ..Env::default() };
    if at_desk(eye) {
        Env {
            ambient: Vec3::new(0.165, 0.150, 0.245),
            fog_density: 0.0105,
            fog_falloff: 0.012,
            fog_color: Vec3::new(0.012, 0.012, 0.034),
            key: Vec3::new(-0.42, 1.0, 0.60).normalize(),
            key_color: Vec3::new(1.00, 0.86, 0.66) * 2.6,
            wetness: 2.0,
            ..night
        }
    } else {
        Env {
            ambient: Vec3::new(0.092, 0.118, 0.250),
            fog_density: 0.0075,
            fog_falloff: 0.010,
            fog_color: Vec3::new(0.030, 0.040, 0.098),
            key: Vec3::new(0.38, 1.0, -0.46).normalize(),
            key_color: Vec3::new(0.40, 0.56, 1.00) * 1.7,
            wetness: 1.0,
            rain: 1.0,
            ..night
        }
    }
}

// ---------------------------------------------------------------- Letters

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A letter as lines on a grid that is two wide and four high.
fn glyph(c: char) -> Vec<Vec<Vec2>> {
    let l = |s: &[(f32, f32)]| s.iter().map(|&(x, y)| Vec2::new(x, y)).collect::<Vec<_>>();
    match c.to_ascii_uppercase() {
        'A' => vec![l(&[(0.0, 0.0), (0.0, 3.0), (0.6, 4.0), (1.4, 4.0), (2.0, 3.0), (2.0, 0.0)]), l(&[(0.0, 1.7), (2.0, 1.7)])],
        'B' => vec![l(&[(0.0, 0.0), (0.0, 4.0), (1.5, 4.0), (2.0, 3.5), (2.0, 2.6), (1.5, 2.1), (0.0, 2.1)]), l(&[(1.5, 2.1), (2.0, 1.6), (2.0, 0.5), (1.5, 0.0), (0.0, 0.0)])],
        'C' => vec![l(&[(2.0, 3.4), (1.5, 4.0), (0.5, 4.0), (0.0, 3.4), (0.0, 0.6), (0.5, 0.0), (1.5, 0.0), (2.0, 0.6)])],
        'D' => vec![l(&[(0.0, 0.0), (0.0, 4.0), (1.2, 4.0), (2.0, 3.2), (2.0, 0.8), (1.2, 0.0), (0.0, 0.0)])],
        'E' => vec![l(&[(2.0, 4.0), (0.0, 4.0), (0.0, 0.0), (2.0, 0.0)]), l(&[(0.0, 2.1), (1.6, 2.1)])],
        'F' => vec![l(&[(2.0, 4.0), (0.0, 4.0), (0.0, 0.0)]), l(&[(0.0, 2.1), (1.6, 2.1)])],
        'G' => vec![l(&[(2.0, 3.4), (1.5, 4.0), (0.5, 4.0), (0.0, 3.4), (0.0, 0.6), (0.5, 0.0), (1.5, 0.0), (2.0, 0.6), (2.0, 1.8), (1.1, 1.8)])],
        'H' => vec![l(&[(0.0, 0.0), (0.0, 4.0)]), l(&[(2.0, 0.0), (2.0, 4.0)]), l(&[(0.0, 2.1), (2.0, 2.1)])],
        'I' => vec![l(&[(1.0, 0.0), (1.0, 4.0)])],
        'K' => vec![l(&[(0.0, 0.0), (0.0, 4.0)]), l(&[(2.0, 4.0), (0.0, 1.8)]), l(&[(0.7, 2.5), (2.0, 0.0)])],
        'L' => vec![l(&[(0.0, 4.0), (0.0, 0.0), (2.0, 0.0)])],
        'M' => vec![l(&[(0.0, 0.0), (0.0, 4.0), (1.0, 2.2), (2.0, 4.0), (2.0, 0.0)])],
        'N' => vec![l(&[(0.0, 0.0), (0.0, 4.0), (2.0, 0.0), (2.0, 4.0)])],
        'O' | '0' => vec![l(&[(0.5, 0.0), (0.0, 0.6), (0.0, 3.4), (0.5, 4.0), (1.5, 4.0), (2.0, 3.4), (2.0, 0.6), (1.5, 0.0), (0.5, 0.0)])],
        'P' => vec![l(&[(0.0, 0.0), (0.0, 4.0), (1.5, 4.0), (2.0, 3.5), (2.0, 2.4), (1.5, 1.9), (0.0, 1.9)])],
        'R' => vec![l(&[(0.0, 0.0), (0.0, 4.0), (1.5, 4.0), (2.0, 3.5), (2.0, 2.4), (1.5, 1.9), (0.0, 1.9)]), l(&[(1.0, 1.9), (2.0, 0.0)])],
        'S' => vec![l(&[(2.0, 3.4), (1.5, 4.0), (0.5, 4.0), (0.0, 3.5), (0.0, 2.6), (0.5, 2.1), (1.5, 1.9), (2.0, 1.4), (2.0, 0.5), (1.5, 0.0), (0.5, 0.0), (0.0, 0.6)])],
        'T' => vec![l(&[(0.0, 4.0), (2.0, 4.0)]), l(&[(1.0, 4.0), (1.0, 0.0)])],
        'U' => vec![l(&[(0.0, 4.0), (0.0, 0.6), (0.5, 0.0), (1.5, 0.0), (2.0, 0.6), (2.0, 4.0)])],
        'V' => vec![l(&[(0.0, 4.0), (1.0, 0.0), (2.0, 4.0)])],
        'W' => vec![l(&[(0.0, 4.0), (0.5, 0.0), (1.0, 2.4), (1.5, 0.0), (2.0, 4.0)])],
        'X' => vec![l(&[(0.0, 0.0), (2.0, 4.0)]), l(&[(0.0, 4.0), (2.0, 0.0)])],
        'Y' => vec![l(&[(0.0, 4.0), (1.0, 2.0), (2.0, 4.0)]), l(&[(1.0, 2.0), (1.0, 0.0)])],
        '1' => vec![l(&[(0.4, 3.2), (1.1, 4.0), (1.1, 0.0)])],
        '2' => vec![l(&[(0.0, 3.4), (0.5, 4.0), (1.5, 4.0), (2.0, 3.4), (2.0, 2.6), (0.0, 0.0), (2.0, 0.0)])],
        '4' => vec![l(&[(1.5, 0.0), (1.5, 4.0), (0.0, 1.2), (2.0, 1.2)])],
        '8' => vec![l(&[(0.5, 2.1), (0.0, 2.7), (0.0, 3.5), (0.5, 4.0), (1.5, 4.0), (2.0, 3.5), (2.0, 2.7), (1.5, 2.1), (0.5, 2.1), (0.0, 1.5), (0.0, 0.5), (0.5, 0.0), (1.5, 0.0), (2.0, 0.5), (2.0, 1.5), (1.5, 2.1)])],
        '9' => vec![l(&[(0.0, 0.5), (0.5, 0.0), (1.5, 0.0), (2.0, 0.6), (2.0, 3.4), (1.5, 4.0), (0.5, 4.0), (0.0, 3.4), (0.0, 2.4), (0.5, 1.9), (2.0, 1.9)])],
        ',' => vec![l(&[(0.6, 0.4), (0.3, -0.6)])],
        '-' => vec![l(&[(0.4, 2.0), (1.6, 2.0)])],
        '>' => vec![l(&[(0.0, 3.4), (1.8, 2.0), (0.0, 0.6)])],
        _ => vec![],
    }
}

/// How wide a word is, in heights of a letter.
fn width(text: &str) -> f32 {
    text.chars().count() as f32 * 0.72 - 0.22
}

impl Builder {
    /// Writes on the local XY plane, centred on the origin, `h` high. `down`: one letter under the
    /// other. `r`: half the thickness of the strokes; tubes of light, or flat bars if `flat`.
    pub fn tubes(&mut self, text: &str, h: f32, down: bool, r: f32, flat: bool) {
        let n = text.chars().count() as f32;
        let k = h / 4.0;
        for (i, c) in text.chars().enumerate() {
            let at = if down { Vec2::new(-k, (n * 0.5 - i as f32 - 1.0) * h * 1.28 + 0.14 * h) } else { Vec2::new((i as f32 * 0.72 - width(text) * 0.5) * h, -h * 0.5) };
            for s in glyph(c) {
                let pts: Vec<Vec3> = s.iter().map(|q| (at + *q * k).extend(0.0)).collect();
                if flat {
                    for w in pts.windows(2) {
                        let d = (w[1] - w[0]).normalize_or(Vec3::X) * r * 0.9;
                        self.beam(w[0] - d, w[1] + d, r * 2.0, r * 0.7, Vec3::Z, 0.0);
                    }
                } else {
                    self.tube(&pts, &vec![r; pts.len()], 5, 1.0, Vec3::Z, true);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- Houses

/// A light that comes with a model: place, reach, colour.
pub type Glow = (Vec3, f32, Vec3);

const PINK: u32 = 0xff4f9a;
const TEAL: u32 = 0x35e6d2;
const AMBER: u32 = 0xffb13d;
const CORAL: u32 = 0xff6a4d;
const VIOLET: u32 = 0x9a6bff;
const ICE: u32 = 0x9fd8ff;
const RED: u32 = 0xff3a35;

/// Behind curtains and blinds: warm, white, cold, and now and then a television.
const ROOMS: [(u32, f32); 6] = [(0xffd08a, 0.85), (0xffe6b8, 0.95), (0xdfeeff, 0.90), (0xffb870, 0.70), (0x8fb8ff, 0.55), (0xffc9a0, 0.75)];

fn wall(c: u32) -> Mat {
    Mat::hex(c, layer::PLASTER, 0.85).tint(1.15)
}
fn dark_glass() -> Mat {
    Mat::hex(0x101a30, layer::NONE, 0.35)
}
fn trim(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.7)
}

/// A pane in the front of a house: lit or not, with a sill, and with whatever hangs behind it.
fn pane(b: &mut Builder, at: Vec3, w: f32, h: f32, lit: Option<(u32, f32)>, r: &mut Rng) {
    let m = lit.map_or(dark_glass(), |(c, s)| Mat::glow(c, s));
    b.with(m).quad(at + v(-w * 0.5, -h * 0.5, 0.0), at + v(w * 0.5, -h * 0.5, 0.0), at + v(w * 0.5, h * 0.5, 0.0), at + v(-w * 0.5, h * 0.5, 0.0));
    let Some((c, s)) = lit else {
        // The sky and the signs across the street in the glass.
        b.with(Mat::glow(0x2c4c86, 0.16));
        let x = r.range(-0.3, 0.1) * w;
        b.quad(at + v(x, -h * 0.5, 0.004), at + v(x + w * 0.16, -h * 0.5, 0.004), at + v(x + w * 0.34, h * 0.5, 0.004), at + v(x + w * 0.18, h * 0.5, 0.004));
        return;
    };
    match r.below(5) {
        // A blind, half down.
        0 | 1 => {
            let k = r.range(0.25, 0.7);
            b.with(Mat::glow(c, s * 0.62));
            b.quad(at + v(-w * 0.5, h * (0.5 - k), 0.006), at + v(w * 0.5, h * (0.5 - k), 0.006), at + v(w * 0.5, h * 0.5, 0.006), at + v(-w * 0.5, h * 0.5, 0.006));
        }
        // Curtains.
        2 | 3 => {
            b.with(Mat::glow(c, s * 0.5));
            for q in [-1.0f32, 1.0] {
                let (x0, x1) = (q * w * 0.5, q * w * r.range(0.18, 0.34));
                let (x0, x1) = (x0.min(x1), x0.max(x1));
                b.quad(at + v(x0, -h * 0.5, 0.006), at + v(x1, -h * 0.5, 0.006), at + v(x1, h * 0.5, 0.006), at + v(x0, h * 0.5, 0.006));
            }
        }
        // Somebody still up.
        _ => {
            b.with(trim(0x141420));
            let x = r.range(-0.25, 0.25) * w;
            b.cube(at + v(x, -h * 0.5 + 0.30, 0.006), v(0.21, 0.30, 0.004), 0.0);
            b.push(Mat4::from_translation(at + v(x, -h * 0.5 + 0.72, 0.008)));
            b.disc_up(0.125);
            b.pop();
        }
    }
}

impl Builder {
    /// A flat round thing that faces +Z.
    fn disc_up(&mut self, r: f32) {
        self.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        self.disc(0.0, r, 14, true);
        self.pop();
    }
    /// The box of an air conditioner with its fan, looking along +Z.
    fn cooler(&mut self, at: Vec3) {
        self.with(trim(0xa9b2bf)).cube(at, v(0.40, 0.29, 0.15), 0.02);
        self.push(Mat4::from_translation(at + v(-0.09, 0.0, 0.152)));
        self.with(trim(0x2a3140)).disc_up(0.22);
        self.pop();
    }
    /// A sign that stands out from the wall, readable from both ends of the street.
    fn neon_sign(&mut self, at: Vec3, text: &str, h: f32, back: u32, ink: u32, glow: f32, lights: &mut Vec<Glow>) {
        let long = text.chars().count() as f32 * h * 1.28 + h * 0.5;
        self.at(at, Quat::IDENTITY);
        self.with(trim(0x1a1c26));
        for y in [-0.36f32, 0.36] {
            self.cube(v(0.0, long * y, -h * 0.55), v(0.03, 0.03, h * 0.35), 0.0);
        }
        self.cube(Vec3::ZERO, v(0.095, long * 0.5 + 0.05, h * 0.50 + 0.05), 0.02);
        self.with(Mat::glow(back, if back == 0 { 0.0 } else { 0.55 }));
        self.cube(Vec3::ZERO, v(0.105, long * 0.5, h * 0.50), 0.01);
        self.with(Mat::glow(ink, glow));
        for s in [-1.0f32, 1.0] {
            self.at(v(s * 0.135, 0.0, 0.0), Quat::from_rotation_y(s * PI * 0.5));
            self.tubes(text, h, true, h * 0.055, false);
            self.pop();
        }
        self.pop();
        let c = hex(if back == 0 { ink } else { back });
        lights.push((at + v(0.0, -long * 0.25, 0.9), 11.0, c * 9.0));
    }
    /// A sign flat on the wall.
    fn plate(&mut self, at: Vec3, text: &str, h: f32, back: Option<(u32, f32)>, ink: u32, glow: f32) {
        self.at(at, Quat::IDENTITY);
        let w = width(text) * h;
        if let Some((c, s)) = back {
            self.with(trim(0x1a1c26)).cube(v(0.0, 0.0, -0.04), v(w * 0.5 + h * 0.42, h * 0.78, 0.07), 0.015);
            self.with(Mat::glow(c, s)).cube(v(0.0, 0.0, 0.0), v(w * 0.5 + h * 0.34, h * 0.70, 0.045), 0.01);
        }
        self.with(Mat::glow(ink, glow));
        self.at(v(0.0, 0.0, 0.075), Quat::IDENTITY);
        self.tubes(text, h, false, h * 0.058, false);
        self.pop();
        self.pop();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Office,
    Flats,
    Narrow,
}

/// A house with its front on the local XY plane, looking along +Z.
fn house(w: f32, d: f32, floors: usize, style: Style, color: u32, seed: u64, signs: &[(&str, u32, u32)]) -> (Mesh, Vec<Glow>) {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let mut lights = vec![];
    let (first, high) = (3.6, if style == Style::Office { 3.5 } else { 3.0 });
    let h = first + floors as f32 * high + 0.5;
    b.with(wall(color)).cube(v(0.0, h * 0.5, -d * 0.5), v(w * 0.5, h * 0.5, d * 0.5), 0.0);
    // The edge of the roof and what stands on it.
    b.with(wall(color).tint(0.8)).cube(v(0.0, h + 0.2, -d * 0.5), v(w * 0.5 + 0.12, 0.28, d * 0.5 + 0.12), 0.03);
    b.with(trim(0x39415a));
    if r.chance(0.6) {
        let x = r.range(-0.25, 0.25) * w;
        b.cylinder(v(x, h + 1.1, -d * 0.4), v(x, h + 2.8, -d * 0.4), 1.05, 1.05, 14, true);
        b.lathe(&[(0.0, 0.0)], 3, false);
        for (dx, dz) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
            b.timber(v(x + dx, h, -d * 0.4 + dz), v(x + dx, h + 1.2, -d * 0.4 + dz), 0.10);
        }
    }
    b.timber(v(w * 0.32, h, -1.2), v(w * 0.32, h + 3.4, -1.2), 0.06);
    b.timber(v(w * 0.32 - 0.6, h + 3.0, -1.2), v(w * 0.32 + 0.6, h + 3.0, -1.2), 0.04);

    for f in 0..floors {
        let y = first + f as f32 * high;
        let busy = r.f();
        match style {
            Style::Office => {
                let n = (w / 1.65).floor() as i32;
                let step = (w - 0.7) / n as f32;
                let room = ROOMS[1 + r.below(2)];
                b.with(trim(0x232a3e)).cube(v(0.0, y + 1.75, 0.0), v(w * 0.5 - 0.25, 0.86, 0.05), 0.0);
                for i in 0..n {
                    let x = (i as f32 + 0.5) * step - (w - 0.7) * 0.5;
                    let on = busy > 0.45 && r.chance(0.82) || r.chance(0.08);
                    pane(&mut b, v(x, y + 1.75, 0.055), step - 0.12, 1.56, on.then_some(room), &mut r);
                }
                b.with(wall(color).tint(1.25)).cube(v(0.0, y + 0.72, 0.05), v(w * 0.5, 0.13, 0.13), 0.02);
            }
            Style::Flats => {
                let n = (w / 3.4).floor().max(1.0) as i32;
                let step = w / n as f32;
                for i in 0..n {
                    let x = (i as f32 + 0.5) * step - w * 0.5;
                    let on = r.chance(0.42);
                    let room = ROOMS[r.below(6)];
                    pane(&mut b, v(x - 0.25, y + 1.22, 0.02), 1.75, 2.05, on.then_some(room), &mut r);
                    b.with(trim(0x8a93a6));
                    for q in [-1.15f32, -0.25, 0.65] {
                        b.cube(v(x + q, y + 1.22, 0.035), v(0.03, 1.03, 0.02), 0.0);
                    }
                    // A balcony with a railing, a box that hums and, on one in three, washing nobody took in.
                    b.with(wall(color).tint(1.2)).cube(v(x, y + 0.06, 0.55), v(step * 0.5 - 0.04, 0.09, 0.58), 0.015);
                    b.with(wall(color).tint(0.95)).cube(v(x, y + 0.60, 1.10), v(step * 0.5 - 0.04, 0.44, 0.035), 0.01);
                    b.with(trim(0x9aa4b8)).cube(v(x, y + 1.16, 1.10), v(step * 0.5 - 0.04, 0.025, 0.035), 0.01);
                    b.with(wall(color).tint(0.9)).cube(v(x - step * 0.5, y + 1.0, 0.55), v(0.04, 1.0, 0.56), 0.0);
                    if r.chance(0.6) {
                        b.cooler(v(x + step * 0.30, y + 0.46, 0.62));
                    }
                    if r.chance(0.33) {
                        b.with(trim(0xc8d0dc)).cube(v(x, y + 2.12, 0.9), v(step * 0.4, 0.014, 0.014), 0.0);
                        for k in 0..3 {
                            let c = [0xb9c7e6, 0xd98a7a, 0x7fb3a8, 0xe8ddc4][r.below(4)];
                            b.with(trim(c)).cube(v(x - 0.7 + 0.55 * k as f32, y + 1.72, 0.9), v(0.2, 0.36, 0.012), 0.0);
                        }
                    }
                }
            }
            Style::Narrow => {
                let c = [PINK, TEAL, AMBER, VIOLET, ICE, CORAL][r.below(6)];
                let room = if busy > 0.35 { Some(if r.chance(0.5) { (c, 0.50) } else { ROOMS[r.below(3)] }) } else { None };
                b.with(trim(0x1c2233)).cube(v(-0.35, y + 1.55, 0.0), v(w * 0.5 - 0.75, 1.02, 0.05), 0.0);
                let n = ((w - 1.6) / 1.2).round().max(1.0) as i32;
                let step = (w - 1.6) / n as f32;
                for i in 0..n {
                    let x = (i as f32 + 0.5) * step - (w - 1.6) * 0.5 - 0.35;
                    pane(&mut b, v(x, y + 1.55, 0.055), step - 0.08, 1.92, room, &mut r);
                }
                if r.chance(0.5) {
                    b.cooler(v(w * 0.5 - 0.62, y + 0.9, 0.18));
                }
                b.with(wall(color).tint(0.75)).cube(v(0.0, y + 0.22, 0.03), v(w * 0.5, 0.05, 0.05), 0.0);
            }
        }
    }
    // Pipes down the front.
    b.with(trim(0x59627a));
    b.cylinder(v(-w * 0.5 + 0.16, 0.0, 0.10), v(-w * 0.5 + 0.16, h, 0.10), 0.055, 0.055, 7, false);
    // At street level: a shutter, a doorway with a lamp, or a shop that is still open.
    let door = r.range(-0.2, 0.2) * w;
    let shop = r.chance(0.45);
    let s = w * 0.5 - 0.5;
    if shop {
        b.with(trim(0x161a28)).cube(v(0.0, 1.45, 0.02), v(s, 1.35, 0.05), 0.0);
        b.with(Mat::glow(0xffe2b0, 0.85)).cube(v(0.0, 1.55, 0.05), v(s - 0.12, 1.12, 0.03), 0.0);
        b.with(trim(0x161a28));
        let n = (s * 2.0 / 1.1).round().max(2.0) as i32;
        for i in 0..=n {
            b.cube(v(-s + 2.0 * s * i as f32 / n as f32, 1.45, 0.09), v(0.035, 1.3, 0.03), 0.0);
        }
        b.cube(v(0.0, 1.15, 0.09), v(s, 0.03, 0.03), 0.0);
        lights.push((v(0.0, 1.7, 1.6), 8.0, Vec3::new(1.0, 0.72, 0.42) * 7.0));
    } else {
        b.with(trim(0x4a5468)).cube(v(0.0, 1.35, 0.03), v(s, 1.35, 0.03), 0.0);
        b.with(trim(0x3b4457));
        for i in 0..13 {
            b.cube(v(0.0, 0.10 + 0.20 * i as f32, 0.062), v(s, 0.018, 0.012), 0.0);
        }
        b.with(trim(0x12151f)).cube(v(door, 1.1, 0.05), v(0.52, 1.1, 0.05), 0.0);
        b.with(Mat::glow(0xdfeeff, 1.4)).cube(v(door, 2.42, 0.16), v(0.32, 0.05, 0.09), 0.01);
        lights.push((v(door, 2.2, 0.7), 5.0, Vec3::new(0.75, 0.88, 1.0) * 4.0));
    }
    // An awning.
    if r.chance(0.6) {
        let c = [0x8a3340, 0x2f5a78, 0x3f6a54, 0x6d5a8c][r.below(4)];
        b.with(trim(c));
        b.prism(&[Vec2::new(-s, 2.95), Vec2::new(s, 2.95), Vec2::new(s, 3.0), Vec2::new(-s, 3.0)], 0.0, 0.1);
        b.quad(v(-s, 2.72, 1.15), v(s, 2.72, 1.15), v(s, 3.05, 0.05), v(-s, 3.05, 0.05));
        b.quad(v(-s, 2.52, 1.15), v(s, 2.52, 1.15), v(s, 2.72, 1.15), v(-s, 2.72, 1.15));
        b.quad(v(s, 2.70, 1.15), v(-s, 2.70, 1.15), v(-s, 3.03, 0.05), v(s, 3.03, 0.05));
    }
    for (i, &(text, back, ink)) in signs.iter().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let size = if text.len() > 5 { 0.72 } else { 0.95 };
        let long = text.len() as f32 * size * 1.28 + size * 0.5;
        let y = first + 0.7 + long * 0.5 + 0.5 * i as f32;
        b.neon_sign(v(side * (w * 0.5 - 0.30), y, size * 0.95), text, size, back, ink, if back == 0 { 2.6 } else { 0.05 }, &mut lights);
    }
    (b.finish(), lights)
}

/// The shop that never closes. Its light is the brightest thing in the street.
fn mart() -> (Mesh, Vec<Glow>) {
    let mut b = Builder::new();
    let mut r = Rng::new(24);
    let (w, d) = (13.0f32, 8.0f32);
    let (hw, top) = (w * 0.5, 3.15);
    // A room one can look into.
    b.with(Mat::glow(0xc9d3dc, 0.34)).quad(v(-hw, 0.02, -d), v(-hw, 0.02, 0.0), v(hw, 0.02, 0.0), v(hw, 0.02, -d));
    b.with(Mat::glow(0xf4f8ff, 0.95)).quad(v(-hw, top, 0.0), v(-hw, top, -d), v(hw, top, -d), v(hw, top, 0.0));
    b.with(Mat::glow(0xb9c9d2, 0.40)).quad(v(-hw, 0.0, -d), v(hw, 0.0, -d), v(hw, top, -d), v(-hw, top, -d));
    b.quad(v(-hw, 0.0, 0.0), v(-hw, 0.0, -d), v(-hw, top, -d), v(-hw, top, 0.0));
    b.quad(v(hw, 0.0, -d), v(hw, 0.0, 0.0), v(hw, top, 0.0), v(hw, top, -d));
    let goods = [0xe85d5d, 0xf0b13c, 0x4fb286, 0x4c8fd6, 0xb77bd6, 0xf4f0e2, 0xf58fae, 0x6fd3d8];
    for (row, z) in [(0, -2.2f32), (1, -4.4), (2, -7.7)] {
        let tall = if row == 2 { 2.2 } else { 1.35 };
        let (x0, x1) = (-hw + 1.3 + row as f32 * 0.4, hw - 3.6);
        b.with(Mat::glow(0x8f9ba8, 0.26)).cube(v((x0 + x1) * 0.5, tall * 0.5, z), v((x1 - x0) * 0.5, tall * 0.5, 0.30), 0.01);
        for level in 0..(tall / 0.34) as i32 {
            let mut x = x0 + 0.05;
            while x < x1 - 0.2 {
                let k = r.range(0.07, 0.17);
                let h = r.range(0.14, 0.25);
                if r.chance(0.93) {
                    b.with(Mat::glow(goods[r.below(8)], 0.55)).cube(v(x + k, 0.16 + 0.34 * level as f32 + h * 0.5, z + 0.31), v(k * 0.92, h * 0.5, 0.05), 0.0);
                }
                x += k * 2.0;
            }
        }
    }
    // Cold drinks along the wall, behind glass, in every colour there is.
    let side = 0.16 - hw;
    b.with(Mat::glow(0x59646f, 0.34)).cube(v(side, 1.18, -4.1), v(0.16, 1.18, 3.3), 0.0);
    for i in 0..5 {
        let z = -1.42 - 1.32 * i as f32;
        b.with(Mat::glow(0xdff3ff, 1.15)).cube(v(side + 0.17, 1.16, z), v(0.012, 0.98, 0.57), 0.0);
        for level in 0..4 {
            let y = 0.34 + 0.46 * level as f32;
            b.with(Mat::glow(0x7f8c99, 0.40)).cube(v(side + 0.19, y - 0.02, z), v(0.018, 0.012, 0.56), 0.0);
            let c = goods[r.below(8)];
            for k in 0..7 {
                let c = if r.chance(0.7) { c } else { goods[r.below(8)] };
                let h = r.range(0.11, 0.16);
                b.with(Mat::glow(c, 0.75)).cube(v(side + 0.21, y + h, z - 0.46 + 0.153 * k as f32), v(0.022, h, 0.052), 0.012);
                b.with(Mat::glow(0xf7f7f2, 0.70)).cube(v(side + 0.233, y + h * 0.9, z - 0.46 + 0.153 * k as f32), v(0.002, h * 0.35, 0.050), 0.0);
            }
        }
        b.with(Mat::glow(0x2c3440, 0.20)).cube(v(side + 0.24, 1.16, z + 0.62), v(0.016, 1.02, 0.035), 0.0);
    }
    // A stripe round the room, and light in rows.
    for (c, y) in [(0x1fb5a8, 2.62f32), (CORAL, 2.74)] {
        b.with(Mat::glow(c, 0.62));
        b.cube(v(0.0, y, -d + 0.01), v(hw, 0.05, 0.01), 0.0);
        b.cube(v(0.01 - hw, y, -d * 0.5), v(0.01, 0.05, d * 0.5), 0.0);
        b.cube(v(hw - 0.01, y, -d * 0.5), v(0.01, 0.05, d * 0.5), 0.0);
    }
    b.with(Mat::glow(0xffffff, 2.6));
    for i in 0..5 {
        for z in [-1.7f32, -4.0, -6.3] {
            b.cube(v(-5.0 + 2.5 * i as f32, top - 0.02, z), v(0.78, 0.012, 0.085), 0.0);
        }
    }
    // The till, and somebody behind it who has seen everything, and is on volume nine.
    b.with(Mat::glow(0xf2f4f6, 0.60)).cube(v(hw - 1.6, 0.52, -2.4), v(1.1, 0.52, 0.36), 0.02);
    b.with(Mat::glow(0x3aa8a0, 0.42)).cube(v(hw - 1.6, 1.30, -3.25), v(0.24, 0.32, 0.12), 0.06);
    b.with(Mat::glow(0x3aa8a0, 0.38));
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(hw - 1.6 + s * 0.22, 1.56, -3.24), v(hw - 1.6 + s * 0.27, 1.36, -3.08), v(hw - 1.6 + s * 0.15, 1.52, -2.90)], &[0.062, 0.055, 0.050], 8, 1.0, Vec3::Y, true);
        b.at(v(hw - 1.6, 1.71, -2.90), Quat::from_rotation_y(s * 0.30));
        b.with(Mat::glow(if s < 0.0 { 0xf2c14c } else { CORAL }, 0.75)).cube(v(s * 0.085, 0.0, 0.0), v(0.083, 0.125, 0.007), 0.0);
        b.with(Mat::glow(0xfaf6ec, 0.80)).cube(v(s * 0.085, 0.055, 0.008), v(0.060, 0.022, 0.002), 0.0);
        b.with(trim(0x2a2230)).cube(v(s * 0.085, -0.035, 0.008), v(0.045, 0.045, 0.002), 0.0);
        b.pop();
        b.with(Mat::glow(0xe9b998, 0.60)).cube(v(hw - 1.6 + s * 0.15, 1.62, -2.885), v(0.028, 0.034, 0.022), 0.014);
        b.with(Mat::glow(0x3aa8a0, 0.38));
    }
    b.with(Mat::glow(0xe9b998, 0.60));
    b.push(Mat4::from_translation(v(hw - 1.6, 1.80, -3.22)) * Mat4::from_scale(v(0.115, 0.14, 0.115)));
    b.blob(2, |d| d);
    b.pop();
    b.with(trim(0x241c24));
    b.push(Mat4::from_translation(v(hw - 1.6, 1.86, -3.25)) * Mat4::from_scale(v(0.13, 0.12, 0.125)));
    b.blob(2, |d| d);
    b.pop();
    // Glass front: posts, a door that slides, notices.
    b.with(trim(0xc9d2dc));
    for i in 0..=8 {
        let x = -hw + w * i as f32 / 8.0;
        b.cube(v(x, top * 0.5, 0.0), v(0.045, top * 0.5, 0.05), 0.0);
    }
    b.cube(v(0.0, 2.52, 0.0), v(hw, 0.04, 0.05), 0.0);
    b.cube(v(0.0, 0.10, 0.0), v(hw, 0.10, 0.06), 0.0);
    let ads = [(-5.28f32, 1.62f32, 0xff8f6b, 0xfff2d8), (-4.96, 1.56, 0xffe08a, 0xd9573a), (-3.92, 1.66, 0x8fe0d0, 0xf7f7f2), (-2.32, 1.60, 0xf7f7f2, 0x3f7fd0), (3.52, 1.64, 0xf58fae, 0xfff6e0), (3.84, 1.54, 0xbfd8ff, 0xf0b13c)];
    for (i, (x, y, c, ink)) in ads.into_iter().enumerate() {
        b.at(v(x, y, 0.055), Quat::from_rotation_z(0.03 * (i as f32 * 2.3).sin()));
        b.with(Mat::glow(c, 0.62)).cube(Vec3::ZERO, v(0.135, 0.19, 0.004), 0.0);
        // Something round, something loud, and a price.
        b.with(Mat::glow(ink, 0.70));
        b.push(Mat4::from_translation(v(0.0, 0.025, 0.006)) * Mat4::from_rotation_x(PI * 0.5));
        b.disc(0.0, 0.082, 4 + 5 * (i as u32 % 3), true);
        b.pop();
        b.cube(v(0.0, 0.150, 0.005), v(0.110, 0.020, 0.002), 0.0);
        b.with(trim(0x3a3a46));
        b.cube(v(-0.030, -0.100, 0.005), v(0.080, 0.007, 0.002), 0.0);
        b.cube(v(-0.045, -0.126, 0.005), v(0.065, 0.007, 0.002), 0.0);
        b.with(Mat::glow(0xe04a3a, 0.70)).cube(v(0.075, -0.142, 0.006), v(0.045, 0.026, 0.002), 0.0);
        b.pop();
    }
    // It has been that kind of day.
    b.at(v(-0.9, 2.02, 0.055), Quat::IDENTITY);
    b.with(Mat::glow(0xfff6e0, 0.72)).cube(Vec3::ZERO, v(0.66, 0.20, 0.004), 0.0);
    b.with(trim(0xb8352c));
    b.at(v(0.0, 0.075, 0.008), Quat::IDENTITY);
    b.tubes("UMBRELLAS", 0.115, false, 0.0105, true);
    b.pop();
    b.at(v(0.0, -0.085, 0.008), Quat::IDENTITY);
    b.tubes("SOLD OUT", 0.115, false, 0.0105, true);
    b.pop();
    b.pop();
    // The band over it: its own colours, its own name.
    b.with(Mat::glow(0xf6f8fa, 1.05)).cube(v(0.0, 3.62, 0.18), v(hw + 0.15, 0.48, 0.30), 0.03);
    b.with(Mat::glow(0x1fb5a8, 0.90)).cube(v(0.0, 3.30, 0.19), v(hw + 0.16, 0.075, 0.30), 0.0);
    b.with(Mat::glow(CORAL, 0.95)).cube(v(0.0, 3.98, 0.19), v(hw + 0.16, 0.075, 0.30), 0.0);
    b.with(Mat::glow(0x14655f, 0.30));
    b.at(v(0.0, 3.64, 0.50), Quat::IDENTITY);
    b.tubes("MIDNIGHT MART", 0.44, false, 0.042, true);
    b.pop();
    // More house on top.
    b.with(wall(0x4d5674)).cube(v(0.0, 7.2, -d * 0.5 - 0.2), v(hw + 0.1, 3.1, d * 0.5), 0.0);
    for f in 0..2 {
        for i in 0..5 {
            let on = r.chance(0.35);
            let room = ROOMS[r.below(6)];
            pane(&mut b, v(-5.2 + 2.6 * i as f32, 5.8 + 2.9 * f as f32, -0.17), 1.5, 1.4, on.then_some(room), &mut r);
        }
    }
    // Outside: a mat, bins, a rack of umbrellas somebody will take by mistake.
    b.with(trim(0x343c4c)).cube(v(1.0, 0.012, 0.75), v(1.0, 0.012, 0.55), 0.0);
    for i in 0..3 {
        b.with(trim([0x5f6b7c, 0x4e7f8a, 0x7a6a58][i])).cube(v(4.6 + 0.62 * i as f32, 0.45, 0.42), v(0.27, 0.45, 0.24), 0.03);
        b.with(trim(0x10141c)).cube(v(4.6 + 0.62 * i as f32, 0.72, 0.67), v(0.15, 0.06, 0.01), 0.0);
    }
    b.with(trim(0x8f98a6));
    for y in [0.18f32, 0.62] {
        b.cube(v(-1.4, y, 0.45), v(0.42, 0.012, 0.13), 0.0);
    }
    for i in 0..6 {
        let x = -1.74 + 0.135 * i as f32;
        b.with(trim([0xdfe8f2, 0x24304a, 0xdfe8f2, 0x3a2c48, 0xdfe8f2, 0x203a3a][i]));
        b.cylinder(v(x, 0.05, 0.45), v(x + 0.02, 0.72, 0.42), 0.018, 0.042, 6, true);
    }
    let cold = Vec3::new(0.82, 0.95, 1.06);
    let lights = vec![(v(-3.6, 2.5, 1.7), 13.0, cold * 17.0), (v(3.4, 2.5, 1.7), 13.0, cold * 17.0), (v(0.0, 3.0, -2.8), 10.0, cold * 6.0)];
    (b.finish(), lights)
}

/// Six stools, one cook, red lanterns.
fn noodles() -> (Mesh, Vec<Glow>) {
    let (mut m, mut lights) = house(8.4, 8.0, 3, Style::Narrow, 0x5b4a5a, 91, &[]);
    let mut b = Builder::new();
    // Slats and a door that is always a little open.
    b.with(plank_mat(0x6b4630)).cube(v(0.0, 1.5, 0.12), v(4.1, 1.5, 0.06), 0.0);
    b.with(Mat::glow(0xffc070, 1.05)).cube(v(-0.6, 1.62, 0.19), v(3.0, 0.72, 0.02), 0.0);
    b.with(plank_mat(0x4a2f22));
    for i in 0..=14 {
        b.cube(v(-3.6 + 6.0 * i as f32 / 14.0, 1.62, 0.225), v(0.028, 0.76, 0.025), 0.0);
    }
    b.with(Mat::glow(0xffb050, 0.95)).cube(v(3.3, 1.12, 0.19), v(0.42, 1.04, 0.02), 0.0);
    // Cloth over the way in: five strips with a mark on each.
    for i in 0..5 {
        let x = -0.6 - 2.4 + 1.2 * i as f32;
        b.with(trim(0xb02a30)).cube(v(x, 2.40, 0.46), v(0.56, 0.40, 0.014), 0.0);
        b.with(trim(0xf3e6cf));
        b.push(Mat4::from_translation(v(x, 2.38, 0.478)));
        b.disc_up(0.20);
        b.with(trim(0xb02a30));
        b.push(Mat4::from_translation(v(0.0, 0.0, 0.006)));
        b.disc_up(0.13);
        b.pop();
        b.pop();
    }
    b.with(plank_mat(0x4a2f22)).cube(v(-0.6, 2.86, 0.46), v(3.1, 0.035, 0.035), 0.0);
    // Lanterns.
    for (i, x) in [-3.75f32, 2.72, 3.95].into_iter().enumerate() {
        let y = 2.30 - 0.1 * (i % 2) as f32;
        b.at(v(x, y, 0.62), Quat::IDENTITY);
        b.with(Mat::glow(0xff4a30, 1.05));
        b.spun(&[(0.10, -0.32), (0.20, -0.24), (0.235, 0.0), (0.20, 0.24), (0.10, 0.32)], 14);
        b.with(trim(0x17131a));
        b.cylinder(v(0.0, -0.37, 0.0), v(0.0, -0.31, 0.0), 0.11, 0.11, 12, true);
        b.cylinder(v(0.0, 0.31, 0.0), v(0.0, 0.37, 0.0), 0.11, 0.11, 12, true);
        b.cylinder(v(0.0, 0.37, 0.0), v(0.0, 0.80, 0.0), 0.008, 0.008, 4, false);
        b.pop();
        lights.push((v(x, y, 1.0), 6.0, Vec3::new(1.0, 0.28, 0.14) * 7.0));
    }
    b.plate(v(-0.4, 3.50, 0.20), "RAMEN", 0.62, Some((0xffe9c4, 0.85)), 0xb02a30, 0.10);
    // Crates and a bicycle that has been here since spring.
    b.with(trim(0xd9a62e));
    for i in 0..3 {
        b.cube(v(-3.5, 0.17 + 0.31 * i as f32, 0.75), v(0.30, 0.15, 0.21), 0.02);
    }
    b.push(Mat4::from_translation(v(1.5, 0.0, 0.85)));
    bicycle(&mut b);
    b.pop();
    lights.push((v(-0.6, 1.7, 1.5), 9.0, Vec3::new(1.0, 0.62, 0.28) * 11.0));
    m.append(&b.finish(), Mat4::IDENTITY);
    (m, lights)
}

fn bicycle(b: &mut Builder) {
    let ring = |b: &mut Builder, x: f32| {
        let pts: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; v(x + a.cos() * 0.33, 0.34 + a.sin() * 0.33, 0.0) }).collect();
        b.with(trim(0x15171f)).tube(&pts, &[0.020; 19], 5, 1.0, Vec3::Z, false);
        b.with(trim(0x8d96a4));
        for i in 0..5 {
            let a = i as f32 / 5.0 * PI;
            let d = v(a.cos(), a.sin(), 0.0) * 0.32;
            b.tube(&[v(x, 0.34, 0.0) - d, v(x, 0.34, 0.0) + d], &[0.003; 2], 3, 1.0, Vec3::Z, false);
        }
    };
    ring(b, -0.52);
    ring(b, 0.52);
    b.with(trim(0x3b8f94));
    let (a, c, s, h) = (v(-0.52, 0.34, 0.0), v(-0.05, 0.30, 0.0), v(-0.18, 0.78, 0.0), v(0.36, 0.82, 0.0));
    for (p, q) in [(a, c), (a, s), (c, s), (s, h), (c, h), (h, v(0.52, 0.34, 0.0))] {
        b.tube(&[p, q], &[0.017; 2], 6, 1.0, Vec3::Z, true);
    }
    b.tube(&[h, v(0.33, 0.98, 0.0)], &[0.014; 2], 6, 1.0, Vec3::Z, true);
    b.tube(&[v(0.22, 0.99, -0.26), v(0.34, 1.0, -0.12), v(0.34, 1.0, 0.12), v(0.22, 0.99, 0.26)], &[0.012; 4], 6, 1.0, Vec3::Y, true);
    b.with(trim(0x17131a)).cube(v(-0.20, 0.86, 0.0), v(0.13, 0.028, 0.07), 0.02);
    b.with(trim(0x8d96a4)).cube(v(0.62, 0.86, 0.0), v(0.15, 0.10, 0.15), 0.01);
}

/// Cold tea at any hour.
fn vending(c: u32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(c as u64);
    b.with(trim(c)).cube(v(0.0, 0.93, 0.0), v(0.50, 0.90, 0.36), 0.025);
    b.with(Mat::glow(0xeaf6ff, 1.15)).cube(v(0.0, 1.27, 0.355), v(0.44, 0.46, 0.012), 0.0);
    let cans = [0xe2413e, 0x2f7fd1, 0x3aa76d, 0xf0a63a, 0x7b4a2d, 0x8a5fd0, 0xf2f2f2, 0x1d2a4a];
    for row in 0..3 {
        for i in 0..8 {
            let at = v(-0.375 + 0.107 * i as f32, 0.94 + 0.295 * row as f32, 0.385);
            b.with(Mat::glow(cans[r.below(8)], 0.55));
            b.cylinder(at, at + Vec3::Y * 0.165, 0.034, 0.034, 8, true);
            b.with(Mat::glow(if r.chance(0.85) { 0x3fd0ff } else { RED }, 1.2)).cube(at + v(0.0, -0.045, 0.0), v(0.030, 0.012, 0.012), 0.0);
        }
    }
    b.with(trim(0x141821)).cube(v(-0.08, 0.36, 0.362), v(0.30, 0.10, 0.012), 0.01);
    b.with(trim(0x9aa6b4)).cube(v(0.33, 0.62, 0.365), v(0.08, 0.13, 0.012), 0.0);
    b.with(Mat::glow(0x62ff9a, 1.3)).cube(v(0.33, 0.70, 0.380), v(0.045, 0.018, 0.004), 0.0);
    b.finish()
}

/// Concrete, a can that hums, arms for the wires.
fn pole() -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x6a7082)).cylinder(Vec3::ZERO, v(0.0, 9.4, 0.0), 0.17, 0.12, 12, true);
    b.with(trim(0x4a5164));
    for (y, half) in [(8.9f32, 0.95f32), (8.2, 0.80)] {
        b.cube(v(0.0, y, 0.14), v(half, 0.05, 0.05), 0.0);
        b.with(trim(0xd6dbe4));
        for x in [-1.0f32, -0.45, 0.45, 1.0] {
            b.cylinder(v(x * half * 0.95, y + 0.05, 0.14), v(x * half * 0.95, y + 0.20, 0.14), 0.045, 0.030, 7, true);
        }
        b.with(trim(0x4a5164));
    }
    b.with(trim(0x767e92)).cylinder(v(0.36, 6.55, 0.0), v(0.36, 7.45, 0.0), 0.25, 0.25, 12, true);
    b.cube(v(0.16, 7.0, 0.0), v(0.10, 0.06, 0.05), 0.0);
    b.with(trim(0x3b4254)).cube(v(-0.22, 4.9, 0.05), v(0.13, 0.22, 0.10), 0.01);
    // The warning stripes at the foot.
    for i in 0..5 {
        b.with(trim(if i % 2 == 0 { 0xe2b52c } else { 0x1b1d26 })).cylinder(v(0.0, 0.7 + 0.18 * i as f32, 0.0), v(0.0, 0.88 + 0.18 * i as f32, 0.0), 0.178, 0.177, 12, false);
    }
    for i in 0..9 {
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        b.with(trim(0x4a5164)).cube(v(0.0, 2.6 + 0.45 * i as f32, s * 0.2), v(0.012, 0.012, 0.07), 0.0);
    }
    b.finish()
}

/// Wires between poles that stand `step` apart along Z, `n` of them, one bundle per arm.
fn wires(step: f32, n: i32) -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x0c0e16));
    let mut r = Rng::new(5);
    for i in 0..n {
        for (x, y) in [(-0.90f32, 9.1f32), (-0.42, 9.1), (0.42, 9.1), (0.90, 9.1), (-0.76, 8.4), (0.76, 8.4), (-0.30, 6.3), (0.05, 5.9)] {
            let sag = r.range(0.30, 0.62);
            let pts: Vec<Vec3> = (0..=10).map(|k| { let t = k as f32 / 10.0; v(x, y - 4.0 * sag * t * (1.0 - t), -(i as f32 + t) * step) }).collect();
            b.tube(&pts, &[if y < 7.0 { 0.028 } else { 0.016 }; 11], 4, 1.0, Vec3::Y, false);
        }
    }
    b.finish()
}

/// A lamp that leans out over the road, along +Z.
fn street_lamp() -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x424a60));
    b.tube(&[Vec3::ZERO, v(0.0, 5.6, 0.0), v(0.0, 6.3, 0.25), v(0.0, 6.6, 0.9), v(0.0, 6.65, 1.7)], &[0.085, 0.060, 0.052, 0.045, 0.040], 8, 1.0, Vec3::X, true);
    b.cylinder(Vec3::ZERO, v(0.0, 0.5, 0.0), 0.13, 0.12, 10, true);
    b.cube(v(0.0, 6.64, 1.95), v(0.15, 0.05, 0.36), 0.02);
    b.with(Mat::glow(0xe6f2ff, 3.2)).cube(v(0.0, 6.58, 1.95), v(0.12, 0.015, 0.31), 0.0);
    b.finish()
}

/// White rails along the kerb, running along Z.
fn rails(len: f32) -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0xd3dae4));
    let n = (len / 2.2).round() as i32;
    for i in 0..=n {
        let z = -len * 0.5 + len * i as f32 / n as f32;
        b.cylinder(v(0.0, 0.0, z), v(0.0, 0.82, z), 0.034, 0.034, 8, true);
    }
    for y in [0.42f32, 0.78] {
        b.tube(&[v(0.0, y, -len * 0.5), v(0.0, y, len * 0.5)], &[0.028; 2], 7, 1.0, Vec3::Y, true);
    }
    b.finish()
}

/// The two pictures of the light for people on foot. `go`: the green man walks.
fn signal(go: bool) -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x232838)).cube(v(0.0, 0.0, 0.0), v(0.19, 0.38, 0.11), 0.02);
    for (up, on, c) in [(true, !go, 0xff3b30), (false, go, 0x2ff0a0)] {
        let y = if up { 0.18 } else { -0.18 };
        b.with(if on { Mat::glow(c, 0.42) } else { trim(0x10131c) }).cube(v(0.0, y, 0.105), v(0.145, 0.145, 0.012), 0.01);
        b.with(if on { Mat::glow(c, 3.4) } else { trim(0x1c2230) });
        // A little figure: head, body, arms, legs.
        let f = |b: &mut Builder, p: Vec2, q: Vec2| b.beam(v(p.x, y + p.y, 0.125), v(q.x, y + q.y, 0.125), 0.026, 0.010, Vec3::Z, 0.0);
        b.cube(v(0.0, y + 0.088, 0.125), v(0.020, 0.020, 0.005), 0.0);
        let p = Vec2::new;
        if up {
            f(&mut b, p(0.0, 0.055), p(0.0, -0.02));
            for s in [-1.0f32, 1.0] {
                f(&mut b, p(s * 0.030, 0.05), p(s * 0.034, -0.02));
                f(&mut b, p(s * 0.012, -0.02), p(s * 0.014, -0.105));
            }
        } else {
            f(&mut b, p(0.0, 0.055), p(0.0, -0.02));
            f(&mut b, p(0.0, 0.045), p(-0.055, 0.0));
            f(&mut b, p(0.0, 0.045), p(0.055, 0.010));
            f(&mut b, p(0.0, -0.02), p(-0.050, -0.105));
            f(&mut b, p(0.0, -0.02), p(0.055, -0.100));
        }
    }
    b.with(trim(0x232838));
    for y in [0.36f32, 0.0] {
        b.cube(v(0.0, y - 0.005, 0.20), v(0.17, 0.010, 0.10), 0.0);
    }
    b.finish()
}

/// A post for it.
fn signal_post() -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x59627a)).cylinder(Vec3::ZERO, v(0.0, 3.3, 0.0), 0.075, 0.065, 10, true);
    b.cube(v(0.0, 2.72, 0.06), v(0.05, 0.05, 0.07), 0.0);
    // The button nobody believes in.
    b.with(trim(0xe0b52c)).cube(v(0.0, 1.10, 0.09), v(0.085, 0.13, 0.05), 0.01);
    b.with(Mat::glow(RED, 1.5)).cube(v(0.0, 1.14, 0.145), v(0.030, 0.030, 0.006), 0.0);
    b.finish()
}

/// Lights for cars on a long arm. They are green, which is the whole problem.
fn car_signal() -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x59627a));
    b.tube(&[Vec3::ZERO, v(0.0, 5.7, 0.0), v(0.0, 6.0, 0.4), v(0.0, 6.0, 4.2)], &[0.10, 0.075, 0.065, 0.05], 8, 1.0, Vec3::X, true);
    for s in [-1.0f32, 1.0] {
        b.with(trim(0x232838)).cube(v(s * 0.13, 5.78, 3.7), v(0.11, 0.20, 0.62), 0.04);
        for (i, c) in [(0, 0xff3b30), (1, 0xffc23a), (2, 0x2ff0c0)] {
            b.at(v(s * 0.245, 5.78, 4.08 - 0.38 * i as f32), Quat::from_rotation_y(s * PI * 0.5));
            b.with(if i == 2 { Mat::glow(c, 3.0) } else { trim(0x3a2a2a) }).disc_up(0.145);
            b.pop();
        }
    }
    b.finish()
}

/// The ground: asphalt, paint, pavements with their yellow line, drains.
fn ground() -> Mesh {
    let mut b = Builder::new();
    let far = 120.0;
    let flat = |b: &mut Builder, x0: f32, z0: f32, x1: f32, z1: f32, y: f32| b.quad(v(x0, y, z1), v(x1, y, z1), v(x1, y, z0), v(x0, y, z0));
    let road = Mat::hex(0x31374a, layer::NONE, 0.8);
    // In pieces, so that light and distance have something to hold on to.
    b.with(road);
    for i in -20..20 {
        let (a, c) = (i as f32 * 6.0, (i + 1) as f32 * 6.0);
        flat(&mut b, a, -ROAD, c, ROAD, 0.0);
        if a >= ROAD || c <= -ROAD {
            flat(&mut b, -STREET, a, STREET, c, 0.0);
        }
    }
    // Mended places.
    let mut r = Rng::new(12);
    for _ in 0..26 {
        let (x, z) = (r.range(-4.0, 1.5), r.range(-60.0, 60.0));
        let (w, l) = (r.range(0.8, 2.4), r.range(0.8, 5.0));
        b.with(road.tint(r.range(0.78, 1.16)));
        flat(&mut b, x, z, (x + w).min(STREET - 0.1), z + l, 0.002);
    }
    let paint = Mat::hex(0xd5dbe6, layer::NONE, 0.7);
    b.with(paint);
    // Bars across each arm of the crossing.
    for s in [-1.0f32, 1.0] {
        for i in 0..10 {
            let x = -4.05 + 0.9 * i as f32;
            flat(&mut b, x - 0.225, s * 8.0 - 1.5, x + 0.225, s * 8.0 + 1.5, 0.004);
        }
        for i in 0..13 {
            let z = -5.4 + 0.9 * i as f32;
            flat(&mut b, s * 6.5 - 1.5, z - 0.225, s * 6.5 + 1.5, z + 0.225, 0.004);
        }
        // And two rows from corner to corner.
        for i in 0..11 {
            let t = -5.0 + i as f32;
            let c = v(t * 0.72 * s, 0.004, t * 0.92);
            let q = Quat::from_rotation_y(s * 0.66);
            let (dx, dz) = (q * Vec3::X * 1.35, q * Vec3::Z * 0.22);
            if c.x.abs() < 4.6 && c.z.abs() < 5.6 {
                b.quad(c - dx + dz, c + dx + dz, c + dx - dz, c - dx - dz);
            }
        }
        // Where cars should stop, and the line between the two directions.
        flat(&mut b, -STREET + 0.2, s * 10.4 - 0.2, STREET - 0.2, s * 10.4 + 0.2, 0.004);
        flat(&mut b, s * 9.6 - 0.2, -ROAD + 0.2, s * 9.6 + 0.2, ROAD - 0.2, 0.004);
        for i in 0..18 {
            let q = 13.0 + 6.0 * i as f32;
            flat(&mut b, -0.07, s * q - 1.5, 0.07, s * q + 1.5, 0.004);
            flat(&mut b, s * q - 1.5, -0.07, s * q + 1.5, 0.07, 0.004);
        }
        flat(&mut b, s * (STREET - 0.42) - 0.06, 12.0, s * (STREET - 0.42) + 0.06, far, 0.004);
        flat(&mut b, s * (STREET - 0.42) - 0.06, -far, s * (STREET - 0.42) + 0.06, -12.0, 0.004);
    }
    // Pavements: four corners, each with a kerb.
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let slab = Mat::hex(0x59617a, layer::NONE, 0.8);
            let (x0, x1) = if sx > 0.0 { (STREET, FRONT + 0.6) } else { (-FRONT - 0.6, -STREET) };
            let (z0, z1) = if sz > 0.0 { (ROAD, far) } else { (-far, -ROAD) };
            b.with(slab);
            flat(&mut b, x0, z0, x1, z1, KERB);
            let (z2, z3) = if sz > 0.0 { (ROAD, 9.9) } else { (-9.9, -ROAD) };
            let (x2, x3) = if sx > 0.0 { (x1, far) } else { (-far, x0) };
            flat(&mut b, x2, z2, x3, z3, KERB);
            // Joints.
            b.with(slab.tint(0.62));
            let mut q = ROAD + 0.6;
            while q < 74.0 {
                flat(&mut b, x0, sz * q - 0.008, x1, sz * q + 0.008, KERB + 0.002);
                q += 0.6;
            }
            for i in 1..6 {
                let x = sx * (STREET + 0.62 * i as f32);
                flat(&mut b, x - 0.008, z0, x + 0.008, z1, KERB + 0.002);
            }
            let mut q = FRONT + 0.8;
            while q < 46.0 {
                flat(&mut b, sx * q - 0.008, z2, sx * q + 0.008, z3, KERB + 0.002);
                q += 0.6;
            }
            // The kerb stones, a shade lighter.
            b.with(Mat::hex(0x8c94aa, layer::NONE, 0.7));
            let half = v(0.09, KERB * 0.5 + 0.002, (far - ROAD) * 0.5);
            b.cube(v(sx * (STREET + 0.09), KERB * 0.5 + 0.002, sz * (far + ROAD) * 0.5), half, 0.012);
            b.cube(v(sx * (far + STREET) * 0.5, KERB * 0.5 + 0.002, sz * (ROAD + 0.09)), v((far - STREET) * 0.5, KERB * 0.5 + 0.002, 0.09), 0.012);
            // The yellow line for those who cannot see it, and a field of studs before the crossing.
            let yellow = Mat::hex(0xd9a72c, layer::NONE, 0.7);
            let x = sx * 6.6;
            b.with(yellow);
            flat(&mut b, x - 0.15, if sz > 0.0 { 7.4 } else { -far }, x + 0.15, if sz > 0.0 { far } else { -7.4 }, KERB + 0.004);
            flat(&mut b, sx * 5.6 - 0.75, sz * 6.85 - 0.30, sx * 5.6 + 0.75, sz * 6.85 + 0.30, KERB + 0.004);
            b.with(yellow.tint(0.70));
            for i in 0..90 {
                let z = sz * (7.6 + 0.6 * i as f32);
                flat(&mut b, x - 0.15, z - 0.012, x + 0.15, z + 0.012, KERB + 0.006);
            }
            for i in 0..3 {
                flat(&mut b, x - 0.095 + 0.08 * i as f32, if sz > 0.0 { 7.4 } else { -60.0 }, x - 0.065 + 0.08 * i as f32, if sz > 0.0 { 60.0 } else { -7.4 }, KERB + 0.006);
            }
        }
    }
    // Lids and drains.
    for (x, z) in [(1.9f32, 19.0f32), (-2.6, 34.5), (2.4, -17.0), (-1.4, 3.4), (18.0, 2.1)] {
        b.push(Mat4::from_translation(v(x, 0.004, z)));
        b.with(road.tint(0.55)).disc(0.0, 0.36, 24, true);
        b.with(road.tint(0.85)).disc(0.002, 0.30, 24, true);
        b.with(road.tint(0.55));
        for i in -2..=2 {
            let q = 0.11 * i as f32;
            b.quad(v(-0.25, 0.004, q + 0.02), v(0.25, 0.004, q + 0.02), v(0.25, 0.004, q - 0.02), v(-0.25, 0.004, q - 0.02));
        }
        b.pop();
    }
    b.finish()
}

/// The line that crosses the street further on, running along X.
fn viaduct() -> Mesh {
    let mut b = Builder::new();
    let steel = trim(0x3f5570);
    b.with(steel).cube(v(0.0, 6.6, 0.0), v(70.0, 0.55, 3.4), 0.0);
    b.with(trim(0x4d6684));
    for s in [-1.0f32, 1.0] {
        b.cube(v(0.0, 6.6, s * 3.45), v(70.0, 0.72, 0.10), 0.0);
        for i in -34..=34 {
            b.cube(v(i as f32 * 2.0, 6.6, s * 3.56), v(0.06, 0.70, 0.05), 0.0);
        }
        b.cube(v(0.0, 7.25, s * 3.5), v(70.0, 0.07, 0.22), 0.0);
    }
    b.with(trim(0x5a6074));
    for x in [-26.0f32, -9.4, 9.4, 26.0] {
        for z in [-2.2f32, 2.2] {
            b.cube(v(x, 3.0, z), v(0.55, 3.05, 0.55), 0.05);
        }
    }
    // Rails and masts.
    b.with(trim(0x9aa6b8));
    for z in [-0.6f32, 0.6] {
        b.cube(v(0.0, 7.25, z), v(70.0, 0.06, 0.035), 0.0);
    }
    b.with(steel);
    for i in -3..=3 {
        let x = i as f32 * 18.0;
        b.timber(v(x, 7.2, -3.0), v(x, 12.4, -3.0), 0.16);
        b.timber(v(x, 12.0, -3.0), v(x, 12.0, 0.8), 0.09);
    }
    b.with(trim(0x0c0e16)).tube(&[v(-70.0, 11.7, 0.0), v(70.0, 11.7, 0.0)], &[0.02; 2], 4, 1.0, Vec3::Y, false);
    b.finish()
}

/// The last train: four carriages along X, all lit, nearly empty.
fn train() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(3);
    for c in 0..4 {
        b.at(v((c as f32 - 1.5) * 17.6, 0.0, 0.0), Quat::IDENTITY);
        b.with(trim(0xa8b4c4)).cube(v(0.0, 1.95, 0.0), v(8.6, 1.35, 1.4), 0.10);
        b.with(trim(0x2b3346)).cube(v(0.0, 0.45, 0.0), v(8.2, 0.25, 1.2), 0.0);
        b.with(trim(0x6d7a8c)).cube(v(0.0, 3.38, 0.0), v(8.3, 0.12, 1.15), 0.04);
        for s in [-1.0f32, 1.0] {
            b.with(Mat::glow(0x2fbfae, 0.55)).cube(v(0.0, 1.22, s * 1.41), v(8.5, 0.10, 0.01), 0.0);
            for i in 0..13 {
                let x = -7.5 + 1.25 * i as f32;
                let door = i % 4 == 2;
                b.with(Mat::glow(0xfff0c8, if door { 1.0 } else { 1.35 })).cube(v(x, if door { 1.95 } else { 2.25 }, s * 1.41), v(if door { 0.36 } else { 0.52 }, if door { 0.95 } else { 0.50 }, 0.012), 0.0);
                if r.chance(0.16) && !door {
                    b.with(trim(0x1c1c28)).cube(v(x + 0.1, 2.02, s * 1.425), v(0.17, 0.26, 0.004), 0.0);
                }
            }
        }
        b.pop();
    }
    b.finish()
}

/// Everything behind the first row of houses: towers with a few hundred windows each.
fn skyline() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(77);
    for i in 0..46 {
        let a = i as f32 / 46.0 * TAU + r.s() * 0.05;
        let dist = r.range(66.0, 150.0);
        let c = v(a.sin() * dist, 0.0, a.cos() * dist);
        if c.x.abs() < 13.0 || c.z.abs() < 15.0 {
            // Down the streets one looks into the distance, and there it ends in a tower.
            if dist < 118.0 {
                continue;
            }
        }
        let h = r.range(20.0, 46.0) * (0.75 + dist / 150.0);
        let (w, d) = (r.range(6.0, 13.0), r.range(6.0, 13.0));
        b.at(c, Quat::from_rotation_y((a / (PI * 0.5)).round() * PI * 0.5));
        let color = [0x2b3352, 0x323a5c, 0x262e4a, 0x3a3f62][r.below(4)];
        b.with(trim(color)).cube(v(0.0, h * 0.5, 0.0), v(w, h * 0.5, d), 0.0);
        let room = ROOMS[r.below(5)];
        let full = r.range(0.25, 0.60);
        let (sx, sy) = (r.range(1.5, 2.4), r.range(2.6, 3.4));
        for (n, half) in [(Quat::IDENTITY, (w, d)), (Quat::from_rotation_y(PI * 0.5), (d, w)), (Quat::from_rotation_y(-PI * 0.5), (d, w)), (Quat::from_rotation_y(PI), (w, d))] {
            // Only the sides that can be seen from the crossing.
            let facing = (Quat::from_rotation_y((a / (PI * 0.5)).round() * PI * 0.5) * n * Vec3::Z).dot(-c.normalize());
            if facing < 0.05 {
                continue;
            }
            b.at(Vec3::ZERO, n);
            let (nx, ny) = ((half.0 * 2.0 / sx) as i32, (h / sy) as i32);
            for iy in 1..ny {
                let row = r.f();
                for ix in 0..nx {
                    if r.f() > full * if row > 0.7 { 1.6 } else { 0.8 } {
                        continue;
                    }
                    let (x, y) = ((ix as f32 + 0.5) * sx - half.0, iy as f32 * sy);
                    let k = r.range(0.45, 0.85);
                    b.with(Mat::glow(room.0, room.1 * k));
                    let z = half.1 + 0.03;
                    b.quad(v(x - sx * 0.34, y, z), v(x + sx * 0.34, y, z), v(x + sx * 0.34, y + sy * 0.52, z), v(x - sx * 0.34, y + sy * 0.52, z));
                }
            }
            b.pop();
        }
        if h > 42.0 {
            b.with(Mat::glow(RED, 4.0));
            for (x, z) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
                b.cube(v(x * w * 0.92, h + 0.5, z * d * 0.92), v(0.28, 0.28, 0.28), 0.0);
            }
        }
        b.pop();
    }
    b.finish()
}

/// It looks along +Z. It was never late in its life.
pub fn truck() -> Mesh {
    let mut b = Builder::new();
    let white = trim(0xdfe5ee);
    let cab = trim(0x1f6f78);
    // The box.
    b.with(white).cube(v(0.0, 2.12, -2.35), v(1.22, 1.32, 2.95), 0.05);
    b.with(trim(0x8791a3));
    for y in [0.84f32, 3.40] {
        b.cube(v(0.0, y, -2.35), v(1.25, 0.05, 2.97), 0.0);
    }
    for (x, z) in [(-1.0f32, 0.58f32), (1.0, 0.58), (-1.0, -5.28), (1.0, -5.28)] {
        b.cube(v(x * 1.22, 2.12, z), v(0.05, 1.32, 0.05), 0.0);
    }
    // Its name on both sides, and what it promises.
    for s in [-1.0f32, 1.0] {
        b.at(v(s * 1.235, 2.0, -2.35), Quat::from_rotation_y(s * PI * 0.5));
        b.with(trim(CORAL)).tubes("FATE EXPRESS", 0.62, false, 0.062, true);
        b.with(trim(0x1f6f78));
        b.at(v(0.0, -0.66, 0.0), Quat::IDENTITY);
        b.tubes("STRAIGHT TO YOU", 0.20, false, 0.022, true);
        b.pop();
        for i in 0..3 {
            b.cube(v(-2.1 + 0.2 * i as f32, 0.80 - 0.13 * i as f32, 0.0), v(0.55 - 0.1 * i as f32, 0.030, 0.012), 0.0);
        }
        b.pop();
    }
    // The cab, a little lower than the box.
    b.with(cab);
    let side = [Vec2::new(-0.72, 0.55), Vec2::new(0.86, 0.55), Vec2::new(0.92, 1.45), Vec2::new(0.70, 2.62), Vec2::new(-0.72, 2.72)];
    b.at(v(0.0, 0.0, 1.42), Quat::from_rotation_y(-PI * 0.5));
    b.prism(&side, -1.14, 1.14);
    b.pop();
    // Windscreen with two wipers, side windows, a visor.
    let glass = Mat::glow(0x21365c, 0.22);
    b.with(glass);
    b.quad(v(-1.0, 1.52, 2.352), v(1.0, 1.52, 2.352), v(0.94, 2.46, 2.170), v(-0.94, 2.46, 2.170));
    b.with(Mat::glow(0x6f9bd8, 0.40)).quad(v(-0.75, 1.54, 2.36), v(-0.35, 1.54, 2.36), v(0.12, 2.44, 2.185), v(-0.24, 2.44, 2.185));
    b.with(trim(0x0f1118));
    for x in [-0.55f32, 0.40] {
        b.beam(v(x, 1.50, 2.375), v(x + 0.42, 2.05, 2.275), 0.02, 0.02, Vec3::Z, 0.0);
    }
    for s in [-1.0f32, 1.0] {
        b.with(glass).cube(v(s * 1.142, 1.98, 1.50), v(0.012, 0.40, 0.46), 0.0);
        b.with(trim(0x0f1118));
        // Mirrors.
        b.timber(v(s * 1.14, 2.3, 2.05), v(s * 1.42, 2.25, 2.22), 0.03);
        b.cube(v(s * 1.45, 1.98, 2.22), v(0.10, 0.27, 0.035), 0.02);
    }
    b.with(trim(0x174f57)).cube(v(0.0, 2.70, 1.98), v(1.12, 0.07, 0.26), 0.02);
    for i in 0..5 {
        b.with(Mat::glow(0xffa53a, 2.4)).cube(v(-0.9 + 0.45 * i as f32, 2.80, 2.12), v(0.085, 0.035, 0.05), 0.01);
    }
    // The grille: a face, if one is in that mood.
    b.with(trim(0x12151e)).cube(v(0.0, 1.13, 2.30), v(0.72, 0.17, 0.06), 0.01);
    b.with(trim(0xb9c3d2));
    for i in 0..3 {
        b.cube(v(0.0, 1.02 + 0.11 * i as f32, 2.365), v(0.70, 0.014, 0.012), 0.0);
    }
    b.with(trim(0x9aa4b4)).cube(v(0.0, 0.62, 2.36), v(1.18, 0.15, 0.13), 0.04);
    b.with(trim(0xf2f4f6)).cube(v(0.0, 0.62, 2.50), v(0.26, 0.085, 0.010), 0.0);
    for s in [-1.0f32, 1.0] {
        b.with(trim(0xc9d2de)).cube(v(s * 0.90, 1.02, 2.31), v(0.21, 0.15, 0.075), 0.03);
        b.with(Mat::glow(0xfff6dc, 24.0)).cube(v(s * 0.90, 1.02, 2.385), v(0.165, 0.105, 0.012), 0.02);
        b.with(Mat::glow(0xffa53a, 2.0)).cube(v(s * 1.10, 0.84, 2.33), v(0.055, 0.045, 0.05), 0.01);
    }
    // Wheels.
    for (x, z) in [(1.0f32, 1.45f32), (-1.0, 1.45), (1.0, -3.6), (-1.0, -3.6)] {
        b.with(trim(0x12131a)).cylinder(v(x * 0.82, 0.46, z), v(x * 1.14, 0.46, z), 0.46, 0.46, 18, true);
        b.with(trim(0xa8b2c0)).cylinder(v(x * 1.13, 0.46, z), v(x * 1.155, 0.46, z), 0.24, 0.22, 12, true);
    }
    b.with(trim(0x171a24)).cube(v(0.0, 0.66, -1.6), v(0.9, 0.14, 3.4), 0.0);
    // What one sees when it has passed.
    for s in [-1.0f32, 1.0] {
        b.with(Mat::glow(RED, 3.0)).cube(v(s * 0.95, 0.74, -5.32), v(0.17, 0.07, 0.02), 0.0);
    }
    b.finish()
}

// ---------------------------------------------------------------- The office

fn wood() -> Mat {
    plank_mat(0x7a4d33)
}

/// A long counter; whoever serves stands behind it, at −Z.
fn counter() -> Mesh {
    let mut b = Builder::new();
    b.with(wood()).cube(v(0.0, 0.52, 0.0), v(1.95, 0.52, 0.34), 0.02);
    b.with(plank_mat(0x5c3726)).cube(v(0.0, 1.08, 0.04), v(2.08, 0.045, 0.46), 0.02);
    b.cube(v(0.0, 0.06, 0.03), v(1.98, 0.06, 0.37), 0.01);
    for i in 0..4 {
        b.with(plank_mat(0x8d5b3c)).cube(v(-1.44 + 0.96 * i as f32, 0.55, 0.345), v(0.40, 0.34, 0.012), 0.012);
        b.with(plank_mat(0x6b4230)).cube(v(-1.44 + 0.96 * i as f32, 0.55, 0.352), v(0.32, 0.26, 0.012), 0.012);
    }
    // A lamp with a coral shade.
    b.at(v(-1.55, 1.125, 0.0), Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.0, 0.0), (0.13, 0.0), (0.12, 0.025), (0.03, 0.045), (0.018, 0.08), (0.018, 0.34), (0.0, 0.35)], 14, false);
    b.with(Mat::glow(0xff8a5c, 1.05));
    b.lathe(&[(0.20, 0.30), (0.115, 0.50)], 16, false);
    b.lathe(&[(0.115, 0.50), (0.20, 0.30)], 16, false);
    b.with(Mat::glow(0xffe8c4, 2.4)).cylinder(v(0.0, 0.33, 0.0), v(0.0, 0.42, 0.0), 0.045, 0.045, 8, true);
    b.pop();
    // The bell.
    b.at(v(0.72, 1.125, 0.18), Quat::IDENTITY);
    b.with(iron()).cylinder(Vec3::ZERO, v(0.0, 0.015, 0.0), 0.075, 0.075, 16, true);
    b.with(brass());
    b.spun(&[(0.070, 0.018), (0.066, 0.045), (0.040, 0.072), (0.010, 0.082), (0.010, 0.094), (0.0, 0.096)], 16);
    b.pop();
    // Papers: in, out, and lost.
    let mut r = Rng::new(9);
    for (x, n) in [(-1.13f32, 24), (-0.88, 9), (1.72, 5)] {
        for i in 0..n {
            b.with(Mat::hex([0xf1ead8, 0xe6dcc2, 0xf6f2e6, 0xd9e2e8][r.below(4)], layer::NONE, 0.9));
            b.at(v(x + r.s() * 0.012, 1.130 + 0.011 * i as f32, -0.05 + r.s() * 0.012), Quat::from_rotation_y(r.s() * 0.10));
            b.cube(Vec3::ZERO, v(0.105, 0.005, 0.148), 0.0);
            b.pop();
        }
    }
    // The form that is about to be yours, a stamp and its pad.
    b.with(Mat::hex(0xf8f4e8, layer::NONE, 0.9)).cube(v(0.05, 1.128, 0.16), v(0.115, 0.003, 0.160), 0.0);
    b.with(trim(0x6a6f80));
    for i in 0..7 {
        b.cube(v(0.05 - 0.01 * (i % 2) as f32, 1.1325, 0.05 + 0.032 * i as f32), v(0.085, 0.0006, 0.0035), 0.0);
    }
    b.with(trim(0x9c2f36)).cube(v(0.34, 1.14, 0.08), v(0.06, 0.014, 0.045), 0.006);
    // What it says on the front.
    b.at(v(0.0, 0.0, 0.0), Quat::IDENTITY);
    b.pop();
    b.finish()
}

/// The board that hangs over it from nowhere in particular.
fn board() -> Mesh {
    let mut b = Builder::new();
    b.with(trim(0x1a1d2c)).cube(Vec3::ZERO, v(2.05, 0.62, 0.09), 0.03);
    b.with(brass());
    for (y, h) in [(0.62f32, 0.03f32), (-0.62, 0.03)] {
        b.cube(v(0.0, y, 0.0), v(2.09, h, 0.12), 0.01);
    }
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(s * 1.6, 0.62, 0.0), v(s * 1.6, 9.0, 0.0), 0.014, 0.014, 5, false);
    }
    b.with(Mat::glow(0xffe3bd, 1.25));
    b.at(v(0.0, 0.33, 0.115), Quat::IDENTITY);
    b.tubes("REINCARNATIONS", 0.27, false, 0.020, false);
    b.pop();
    b.with(Mat::glow(0xffb27a, 0.80));
    b.at(v(0.0, -0.02, 0.115), Quat::IDENTITY);
    b.tubes("NOW SERVING", 0.15, false, 0.011, false);
    b.pop();
    b.with(Mat::glow(CORAL, 2.0));
    b.at(v(0.0, -0.34, 0.115), Quat::IDENTITY);
    b.tubes("4,021,998", 0.30, false, 0.022, false);
    b.pop();
    b.finish()
}

/// Where the skills are kept. There is a lot of room in it.
fn shelf() -> Mesh {
    let mut b = Builder::new();
    let (w, h) = (2.6f32, 2.9f32);
    b.with(plank_mat(0x4d2f22)).cube(v(0.0, h * 0.5, -0.20), v(w, h * 0.5, 0.03), 0.0);
    b.with(wood());
    for x in [-w, -w / 3.0, w / 3.0, w] {
        b.cube(v(x, h * 0.5, 0.0), v(0.045, h * 0.5, 0.22), 0.01);
    }
    for y in [0.10f32, 1.02, 1.94, h] {
        b.cube(v(0.0, y, 0.0), v(w + 0.05, 0.035, 0.24), 0.01);
    }
    // Labels under empty places.
    let mut r = Rng::new(31);
    for y in [1.02f32, 1.94] {
        for i in 0..9 {
            let x = -2.3 + 0.575 * i as f32;
            b.with(Mat::hex(0xf1ead8, layer::NONE, 0.9)).cube(v(x, y - 0.005, 0.245), v(0.10, 0.026, 0.004), 0.0);
            b.with(trim(0x50525e)).cube(v(x, y - 0.002, 0.2505), v(0.06 + 0.02 * r.f(), 0.004, 0.001), 0.0);
        }
    }
    // Rings in the dust, where something stood until this morning.
    b.with(plank_mat(0x9a6a4a));
    for _ in 0..7 {
        let (x, y) = (r.range(-2.2, 2.2), [0.137f32, 1.057, 1.977][r.below(3)]);
        b.push(Mat4::from_translation(v(x, y, 0.02)));
        b.disc(0.0, 0.10, 16, true);
        b.pop();
    }
    b.finish()
}

/// A card on a string: gone, or as good as.
fn tag(b: &mut Builder, at: Vec3, text: &str, tilt: f32, c: u32) {
    b.at(at, Quat::from_rotation_z(tilt));
    let w = width(text) * 0.075;
    b.with(Mat::hex(0xf6f0de, layer::NONE, 0.9)).cube(Vec3::ZERO, v(w * 0.5 + 0.035, 0.072, 0.006), 0.004);
    b.with(trim(c));
    b.at(v(0.0, 0.0, 0.0075), Quat::IDENTITY);
    b.tubes(text, 0.075, false, 0.0072, true);
    b.pop();
    b.pop();
}

/// Infinite Mana, or rather its cushion.
fn mana_stand() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0x3a3f8c, layer::CLOTH, 0.9)).cube(v(0.0, 0.06, 0.0), v(0.19, 0.055, 0.15), 0.045);
    b.with(brass());
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.cylinder(v(x * 0.17, 0.0, z * 0.13), v(x * 0.17, 0.05, z * 0.13), 0.018, 0.022, 8, true);
    }
    // A dent, still glowing.
    b.push(Mat4::from_translation(v(0.0, 0.119, 0.0)));
    b.with(Mat::glow(0x58b8ff, 1.6)).disc(0.0, 0.070, 18, true);
    b.pop();
    tag(&mut b, v(0.02, 0.03, 0.17), "SOLD OUT", 0.08, 0xc02a2a);
    b.finish()
}

/// The Holy Sword, upright in what is clearly an umbrella stand.
fn holy_sword() -> Mesh {
    let mut b = Builder::new();
    b.with(iron());
    b.lathe(&[(0.0, 0.0), (0.12, 0.0), (0.12, 0.02), (0.10, 0.04), (0.115, 0.34), (0.125, 0.36), (0.105, 0.36), (0.09, 0.05), (0.0, 0.05)], 14, true);
    let steel = Mat::metal(0xf4e6bc, 0.25);
    b.with(steel);
    b.hewn(&[(v(1.0, 0.0, 0.55).normalize(), 0.030), (v(-1.0, 0.0, 0.55).normalize(), 0.030), (v(1.0, 0.0, -0.55).normalize(), 0.030), (v(-1.0, 0.0, -0.55).normalize(), 0.030), (Vec3::Y, 0.70), (Vec3::NEG_Y, -0.06)], &|_, _| Mat::metal(0xf4e6bc, 0.25).emissive(0.10));
    b.with(brass());
    b.cube(v(0.0, 0.72, 0.0), v(0.15, 0.020, 0.028), 0.012);
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.13, 0.72, 0.0), v(s * 0.20, 0.75, 0.0), v(s * 0.21, 0.81, 0.0)], &[0.020, 0.016, 0.006], 7, 1.0, Vec3::Z, true);
    }
    b.with(Mat::hex(0x2a3f7a, layer::LEATHER, 0.7)).cylinder(v(0.0, 0.74, 0.0), v(0.0, 0.92, 0.0), 0.017, 0.016, 10, true);
    b.with(brass()).lathe(&[(0.0, 0.915), (0.028, 0.925), (0.032, 0.945), (0.020, 0.965), (0.0, 0.97)], 12, false);
    b.with(Mat::glow(0xffe9a0, 1.8)).cube(v(0.0, 0.72, 0.030), v(0.020, 0.020, 0.006), 0.006);
    tag(&mut b, v(0.10, 0.60, 0.05), "RESERVED", -0.16, 0x2a3f9c);
    b.finish()
}

/// The jar at the end. What is in it, the game draws itself.
fn jar() -> Mesh {
    let mut b = Builder::new();
    b.with(plank_mat(0x9a6a44)).cylinder(Vec3::ZERO, v(0.0, 0.03, 0.0), 0.125, 0.125, 20, true);
    b.with(Mat::metal(0xaebbd0, 0.2));
    // Glass is drawn as its edges: rings and four lines of light.
    for (y, r) in [(0.032f32, 0.112f32), (0.29, 0.112), (0.33, 0.075)] {
        let pts: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v(a.cos() * r, y, a.sin() * r) }).collect();
        b.tube(&pts, &[0.0042; 25], 5, 1.0, Vec3::Y, false);
    }
    b.with(Mat::glow(0xdff2ff, 0.9));
    for a in [0.6f32, 0.85, 2.7] {
        b.tube(&[v(a.cos() * 0.112, 0.06, a.sin() * 0.112), v(a.cos() * 0.112, 0.27, a.sin() * 0.112)], &[0.0022; 2], 4, 1.0, Vec3::Y, false);
    }
    b.with(plank_mat(0xb58458)).cylinder(v(0.0, 0.325, 0.0), v(0.0, 0.375, 0.0), 0.070, 0.078, 16, true);
    tag(&mut b, v(0.0, 0.015, 0.145), "SOMEONE TO ASK", 0.0, 0xc0482e);
    b.finish()
}

/// Gift cards. Every shop has them, and nobody knows why.
fn gift_cards() -> Mesh {
    let mut b = Builder::new();
    b.with(iron());
    b.cylinder(Vec3::ZERO, v(0.0, 0.02, 0.0), 0.10, 0.10, 16, true);
    b.cylinder(v(0.0, 0.02, 0.0), v(0.0, 0.52, 0.0), 0.012, 0.012, 8, true);
    let mut r = Rng::new(8);
    for level in 0..3 {
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU + level as f32 * 0.4;
            b.at(v(a.sin() * 0.085, 0.12 + 0.16 * level as f32, a.cos() * 0.085), Quat::from_rotation_y(a) * Quat::from_rotation_z(r.s() * 0.08));
            let c = [0xf2b84a, 0x58b7a8, 0xd86a8a, 0x6a8fe0, 0xf0ead8][r.below(5)];
            b.with(trim(c)).cube(Vec3::ZERO, v(0.043, 0.058, 0.003), 0.003);
            b.with(trim(0xfaf6ec)).cube(v(0.0, 0.012, 0.0035), v(0.026, 0.012, 0.001), 0.0);
            b.pop();
        }
    }
    b.finish()
}

/// Drawers up into the dark. Somebody has to keep all this.
fn cabinets(seed: u64, floors: i32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let c = [0x59607c, 0x4d5470, 0x646b88][r.below(3)];
    let high = 1.42;
    for f in 0..floors {
        let y = f as f32 * high;
        let turn = r.s() * 0.06;
        b.at(v(r.s() * 0.05, y, r.s() * 0.05), Quat::from_rotation_y(turn));
        b.with(trim(c)).cube(v(0.0, high * 0.5 - 0.01, 0.0), v(1.05, high * 0.5 - 0.02, 0.42), 0.015);
        for i in 0..2 {
            for k in 0..4 {
                let at = v(-0.52 + 1.04 * i as f32, 0.20 + 0.335 * k as f32, 0.0);
                let open = if r.chance(0.10) { r.range(0.12, 0.34) } else { 0.0 };
                b.with(trim(c).tint(1.18)).cube(at + v(0.0, 0.0, 0.42 + open * 0.5), v(0.49, 0.152, 0.012 + open * 0.5), 0.008);
                b.with(trim(0xaeb6c6)).cube(at + v(0.0, -0.05, 0.445 + open), v(0.09, 0.012, 0.012), 0.0);
                b.with(Mat::hex(0xf1ead8, layer::NONE, 0.9)).cube(at + v(0.0, 0.055, 0.435 + open), v(0.085, 0.028, 0.004), 0.0);
                if open > 0.0 {
                    for q in 0..5 {
                        b.with(Mat::hex([0xf1ead8, 0xe6dcc2, 0xd9e2e8][q % 3], layer::NONE, 0.9));
                        b.cube(at + v(r.s() * 0.05, 0.17, 0.44 + open * (q as f32 + 0.5) / 5.0), v(0.36, 0.05 + 0.02 * r.f(), 0.003), 0.0);
                    }
                }
            }
        }
        b.pop();
    }
    b.finish()
}

/// Brass posts and a rope, for a queue of one.
fn queue() -> Mesh {
    let mut b = Builder::new();
    let posts = [v(-1.0, 0.0, 0.0), v(-1.0, 0.0, 1.9), v(-1.0, 0.0, 3.8), v(1.0, 0.0, 0.0), v(1.0, 0.0, 1.9), v(1.0, 0.0, 3.8)];
    for p in posts {
        b.at(p, Quat::IDENTITY);
        b.with(brass());
        b.lathe(&[(0.0, 0.0), (0.17, 0.0), (0.165, 0.025), (0.05, 0.05), (0.026, 0.09), (0.024, 0.86), (0.045, 0.88), (0.050, 0.92), (0.030, 0.96), (0.0, 0.975)], 14, false);
        b.pop();
    }
    b.with(Mat::hex(0x9c2f3f, layer::CLOTH, 0.9));
    for (i, k) in [(0, 1), (1, 2), (3, 4), (4, 5)] {
        let (a, c) = (posts[i] + v(0.0, 0.88, 0.0), posts[k] + v(0.0, 0.88, 0.0));
        let pts: Vec<Vec3> = (0..=12).map(|q| { let t = q as f32 / 12.0; a.lerp(c, t) - Vec3::Y * 0.26 * 4.0 * t * (1.0 - t) }).collect();
        b.tube(&pts, &[0.026; 13], 8, 1.0, Vec3::X, true);
    }
    b.finish()
}

/// Two halves of a door in the floor. Nobody mentions it beforehand.
fn trapdoor(open: bool) -> Mesh {
    let mut b = Builder::new();
    b.with(brass());
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.72, 0.006, 0.0), v(0.022, 0.007, 0.74), 0.0);
        b.cube(v(0.0, 0.006, s * 0.72), v(0.74, 0.007, 0.022), 0.0);
    }
    let wood = plank_mat(0x5c3726);
    for s in [-1.0f32, 1.0] {
        // Each half has its hinges on its own side, and now it hangs on them.
        b.at(v(s * HOLE, 0.0, 0.0), Quat::from_rotation_z(if open { s * 1.50 } else { 0.0 }));
        for i in 0..4 {
            let x = -s * (HOLE * (i as f32 + 0.5) / 4.0);
            b.with(wood.tint([1.0, 0.88, 1.06, 0.94][i])).cube(v(x, -0.021, 0.0), v(HOLE / 8.0 - 0.004, 0.027, HOLE - 0.004), 0.0);
        }
        b.with(trim(0x120c10)).cube(v(-s * HOLE * 0.5, -0.030, 0.0), v(HOLE * 0.5 - 0.002, 0.020, HOLE - 0.002), 0.0);
        if open {
            b.with(Mat::metal(0x4a4652, 0.5));
            for z in [-0.44f32, 0.44] {
                b.cube(v(-s * 0.31, 0.009, z), v(0.30, 0.004, 0.034), 0.0);
            }
        }
        b.pop();
    }
    if open {
        // The floor is a hand thick.
        b.with(trim(0x2a1a16));
        for s in [-1.0f32, 1.0] {
            b.cube(v(0.0, -0.05, s * (HOLE + 0.02)), v(HOLE + 0.04, 0.049, 0.02), 0.0);
            b.cube(v(s * (HOLE + 0.02), -0.05, 0.0), v(0.02, 0.049, HOLE + 0.04), 0.0);
        }
        // Land, a long way down. The haze has left it hardly any colours, and no edges at all.
        const N: usize = 36;
        const HALF: f32 = 15.0;
        let start = b.mesh.verts.len() as u32;
        for i in 0..=N {
            for k in 0..=N {
                let (x, z) = ((i as f32 / N as f32 - 0.5) * 2.0 * HALF, (k as f32 / N as f32 - 0.5) * 2.0 * HALF);
                let hills = fbm2(x * 0.16 + 3.1, z * 0.16 - 1.7, 4, 0.5, 5);
                let wood = smoothstep(0.02, 0.16, fbm2(x * 0.30 - 8.3, z * 0.30 + 2.9, 3, 0.5, 11));
                let lake = smoothstep(2.5, 1.9, v(x + 3.9, 0.0, (z + 4.6) * 1.35).length() + hills * 2.0);
                let river = smoothstep(0.42, 0.20, (x + 1.6 + (z * 0.55).sin() * 1.2 + hills * 1.4).abs()) * smoothstep(-4.5, -3.5, z);
                let land = hex(0x8fd08a).lerp(hex(0xd9d48c), smoothstep(-0.05, 0.25, hills)).lerp(hex(0x4f9f72), wood * 0.85);
                let c = land.lerp(hex(0x45b8e0), lake.max(river)).lerp(hex(0xbfe4ff), 0.16);
                b.with(Mat { color: c, ..Mat::glow(0xffffff, 0.80) });
                b.vert(v(x, -19.0, z), Vec3::Y, Vec2::ZERO);
            }
        }
        let at = |i: usize, k: usize| start + (i * (N + 1) + k) as u32;
        for i in 0..N {
            for k in 0..N {
                b.quad_idx(at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k));
            }
        }
    }
    b.finish()
}

/// A cloud from above: white where the sky sees it, blue underneath, and two metres wide.
fn cloud() -> Mesh {
    let mut f = Field::of(vec![]);
    for (x, y, z, r) in [
        (0.0f32, 0.0f32, 0.0f32, 0.62f32),
        (0.55, -0.08, 0.16, 0.46),
        (-0.58, -0.06, -0.10, 0.48),
        (0.12, -0.10, -0.52, 0.42),
        (-0.22, -0.12, 0.50, 0.44),
        (0.95, -0.18, -0.12, 0.30),
        (-0.98, -0.18, 0.18, 0.32),
        (0.42, 0.22, -0.20, 0.34),
        (-0.24, 0.26, 0.12, 0.36),
        (0.62, -0.20, 0.62, 0.26),
    ] {
        f.ball(0, v(x, y, z), v(r, r * 0.80, r), 0.10);
    }
    let (pos, tris) = polygonize(&f, 0.075);
    let mut b = Builder::new();
    for p in &pos {
        let n = f.normal(*p, 0.02);
        // Three tones, as somebody would paint it.
        let k = smoothstep(0.30, 0.42, n.y) * 0.55 + smoothstep(0.72, 0.80, n.y) * 0.45;
        b.with(Mat { color: hex(0x86b6ea).lerp(hex(0xffffff), k), ..Mat::glow(0xffffff, lerp(0.74, 1.25, k)) });
        b.vert(*p, n, Vec2::ZERO);
    }
    for t in tris.chunks_exact(3) {
        b.tri(t[0], t[1], t[2]);
    }
    b.finish()
}

/// A box that has been to another world and back. Its lid is taped, and it does not keep still.
pub fn parcel(open: bool) -> Mesh {
    let mut b = Builder::new();
    let card = Mat::hex(0xc79a63, layer::NONE, 0.9);
    let (w, h, d) = (0.34f32, 0.25f32, 0.27f32);
    if open {
        b.with(card.tint(0.55));
        b.quad(v(-w, 0.02, d), v(w, 0.02, d), v(w, 0.02, -d), v(-w, 0.02, -d));
        for (n, half, len) in [(0.0f32, w, d), (PI, w, d), (PI * 0.5, d, w), (-PI * 0.5, d, w)] {
            b.at(Vec3::ZERO, Quat::from_rotation_y(n));
            b.with(card.tint(if n.abs() < 0.1 { 1.0 } else { 0.85 }));
            b.cube(v(0.0, h, len - 0.008), v(half, h, 0.008), 0.0);
            // Flaps, thrown wide.
            b.at(v(0.0, h * 2.0, len), Quat::from_rotation_x(0.75 + 0.2 * n.sin()));
            b.with(card.tint(1.08)).cube(v(0.0, 0.0, 0.12), v(half - 0.01, 0.006, 0.12), 0.0);
            b.pop();
            b.pop();
        }
        return b.finish();
    }
    b.with(card).cube(v(0.0, h, 0.0), v(w, h, d), 0.008);
    b.with(Mat::hex(0xe8d7a8, layer::NONE, 0.5)).cube(v(0.0, h, 0.0), v(w + 0.003, h + 0.003, 0.045), 0.0);
    // Light in the seam.
    b.with(Mat::glow(0x58c8ff, 2.6)).cube(v(0.0, h * 2.0 + 0.0005, 0.0), v(w, 0.0035, 0.006), 0.0);
    // Labels: where it was sent, and what became of that.
    b.at(v(0.10, h * 1.05, d + 0.002), Quat::IDENTITY);
    b.with(Mat::hex(0xf6f2e6, layer::NONE, 0.9)).cube(Vec3::ZERO, v(0.17, 0.11, 0.003), 0.0);
    b.with(trim(0x50525e));
    for i in 0..4 {
        b.cube(v(-0.03, 0.065 - 0.032 * i as f32, 0.004), v(0.10 - 0.015 * (i % 3) as f32, 0.005, 0.001), 0.0);
    }
    b.with(trim(0xc02a2a));
    b.at(v(0.0, -0.01, 0.006), Quat::from_rotation_z(0.20));
    b.tubes("RETURN", 0.095, false, 0.0085, true);
    b.pop();
    b.pop();
    for (s, t) in [(1.0f32, 0.0f32), (-1.0, PI)] {
        b.at(v(s * (w + 0.004), h, 0.0), Quat::from_rotation_y(s * PI * 0.5 + t * 0.0));
        b.with(trim(0x7a4a2a)).tubes("UP", 0.13, false, 0.010, true);
        for (from, to) in [((0.16, -0.062), (0.16, 0.058)), ((0.108, 0.010), (0.164, 0.066)), ((0.212, 0.010), (0.156, 0.066))] {
            b.beam(v(from.0, from.1, 0.0), v(to.0, to.1, 0.0), 0.02, 0.008, Vec3::Z, 0.0);
        }
        b.pop();
    }
    b.finish()
}

/// It held noodles once. Now it holds a cat, and a towel somebody could spare.
fn cat_box() -> Mesh {
    let mut b = Builder::new();
    let card = Mat::hex(0xb98a58, layer::NONE, 0.9);
    let (w, h, d) = (0.21f32, 0.125f32, 0.19f32);
    b.with(card.tint(0.5)).quad(v(-w, 0.015, d), v(w, 0.015, d), v(w, 0.015, -d), v(-w, 0.015, -d));
    for (a, half, len, tilt) in [(0.0f32, w, d, 1.15f32), (PI, w, d, 0.7), (PI * 0.5, d, w, 0.95), (-PI * 0.5, d, w, 1.3)] {
        b.at(Vec3::ZERO, Quat::from_rotation_y(a));
        b.with(card.tint(if a == 0.0 { 1.0 } else { 0.86 })).cube(v(0.0, h, len - 0.006), v(half, h, 0.006), 0.0);
        b.at(v(0.0, h * 2.0, len), Quat::from_rotation_x(tilt));
        b.with(card.tint(1.06)).cube(v(0.0, 0.0, 0.065), v(half - 0.008, 0.005, 0.065), 0.0);
        b.pop();
        b.pop();
    }
    b.at(v(0.0, 0.10, d + 0.002), Quat::from_rotation_z(-0.03));
    b.with(trim(0x3a2a20)).tubes("TAKE ONE", 0.062, false, 0.0050, true);
    b.pop();
    // The towel.
    b.with(Mat::hex(0x8fb4c9, layer::NONE, 0.95));
    b.cube(v(0.02, 0.085, 0.0), v(w - 0.02, 0.055, d - 0.02), 0.03);
    b.at(v(0.15, 0.245, 0.09), Quat::from_rotation_z(-0.25));
    b.cube(Vec3::ZERO, v(0.075, 0.012, 0.055), 0.010);
    b.pop();
    b.finish()
}
fn egg(b: &mut Builder, c: Vec3, r: Vec3) {
    b.blob(3, |d| c + d * r);
}
const CREAM: u32 = 0xf3e6d2;
const GINGER: u32 = 0xd98a45;
/// Everything below the chin. The rim of the box is at 0.12.
fn cat_body() -> Mesh {
    let mut b = Builder::new();
    let fur = |c: u32| Mat::hex(c, layer::NONE, 0.95);
    b.with(fur(GINGER));
    egg(&mut b, v(0.0, 0.09, -0.035), v(0.098, 0.150, 0.105));
    b.with(fur(CREAM));
    egg(&mut b, v(0.0, 0.125, 0.030), v(0.066, 0.115, 0.066));
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.045, 0.10, 0.06), v(s * 0.052, 0.135, 0.125), v(s * 0.054, 0.128, 0.178)], &[0.026, 0.024, 0.022], 10, 1.0, Vec3::Y, true);
        egg(&mut b, v(s * 0.054, 0.120, 0.196), v(0.026, 0.021, 0.030));
        b.with(fur(0x9c8f80));
        for t in [-0.009f32, 0.009] {
            b.cube(v(s * 0.054 + t, 0.122, 0.2245), v(0.0012, 0.009, 0.0015), 0.0);
        }
        b.with(fur(CREAM));
    }
    // A tail, hung over the back of the box, with a kink at the tip.
    b.with(fur(GINGER));
    let tail: Vec<Vec3> = [(-0.04f32, 0.08f32, -0.12f32), (-0.10, 0.155, -0.175), (-0.15, 0.150, -0.205), (-0.185, 0.085, -0.225), (-0.20, 0.03, -0.240), (-0.235, 0.012, -0.250)].iter().map(|p| v(p.0, p.1, p.2)).collect();
    b.tube(&tail, &[0.024, 0.023, 0.021, 0.019, 0.017, 0.012], 10, 1.0, Vec3::Y, true);
    // A red ribbon with a bell: somebody has cared.
    b.with(Mat::hex(0xc23a3a, layer::NONE, 0.7));
    let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; v(a.sin() * 0.060, 0.232 - 0.010 * a.cos(), 0.018 + a.cos() * 0.060) }).collect();
    b.tube(&ring, &[0.0085; 21], 7, 1.0, Vec3::Y, false);
    b.with(Mat::metal(0xe8b94a, 0.3));
    egg(&mut b, v(0.0, 0.208, 0.083), Vec3::splat(0.0125));
    b.finish()
}
/// The head by itself, so that it can look at people. The neck is at the origin of the body.
fn cat_head(shut: bool) -> Mesh {
    let mut b = Builder::new();
    let fur = |c: u32| Mat::hex(c, layer::NONE, 0.95);
    let c = v(0.0, 0.312, 0.030);
    // Wide at the cheeks, flat on top.
    let skull = |d: Vec3, k: f32| {
        let cheek = 1.0 + 0.13 * smoothstep(0.25, -0.35, d.y);
        c + v(d.x * 0.104 * cheek, d.y * if d.y > 0.0 { 0.078 } else { 0.080 }, d.z * 0.088) * k
    };
    b.with(fur(CREAM)).blob(4, |d| skull(d, 1.0));
    // Patches: ginger over one ear and eye, dark over the other.
    let patch = |b: &mut Builder, color: u32, at: Vec3, wide: f32| {
        let at = at.normalize();
        b.with(fur(color)).blob(4, |d| {
            let k = smoothstep(wide, wide + 0.10, d.dot(at));
            skull(d, lerp(0.985, 1.012, k))
        });
    };
    patch(&mut b, GINGER, v(0.75, 0.75, 0.10), 0.52);
    patch(&mut b, 0x4a4048, v(-0.78, 0.80, -0.05), 0.66);
    b.with(fur(0xfffaf2));
    for s in [-1.0f32, 1.0] {
        egg(&mut b, v(s * 0.0165, 0.286, 0.112), v(0.0230, 0.0170, 0.0170));
    }
    egg(&mut b, v(0.0, 0.271, 0.104), v(0.018, 0.012, 0.014));
    b.with(Mat::hex(0xe07a78, layer::NONE, 0.6));
    egg(&mut b, v(0.0, 0.2985, 0.1265), v(0.0085, 0.0058, 0.0050));
    for s in [-1.0f32, 1.0] {
        // Ears.
        b.at(v(s * 0.060, 0.362, 0.018), Quat::from_rotation_y(s * 0.30) * Quat::from_rotation_z(-s * 0.24));
        let ear = |k: f32| [Vec2::new(-0.037 * k, 0.0), Vec2::new(0.037 * k, 0.0), Vec2::new(s * 0.008, 0.078 * k)];
        b.with(fur(if s > 0.0 { GINGER } else { 0x4a4048 })).prism(&ear(1.0), -0.012, 0.008);
        b.with(fur(0xe9a69a)).prism(&ear(0.66), 0.008, 0.0095);
        b.pop();
        // Eyes: a whole street in each of them, or two short lines.
        let e = v(s * 0.0465, 0.3185, 0.1000);
        let out = Quat::from_rotation_y(s * 0.42);
        b.at(e, out);
        if shut {
            b.with(Mat::hex(0x2a1c1a, layer::NONE, 0.9));
            let arc: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0 * 2.0 - 1.0; v(t * 0.0205, -0.006 * (1.0 - t * t) - 0.002, 0.008 - 0.006 * t * t) }).collect();
            b.tube(&arc, &[0.0022; 9], 5, 1.0, Vec3::Z, true);
        } else {
            b.with(Mat::hex(0x241814, layer::NONE, 0.8));
            egg(&mut b, v(0.0, 0.0, -0.001), v(0.0255, 0.0245, 0.0085));
            b.with(Mat::glow(0x9ad86a, 0.75));
            egg(&mut b, v(0.0, -0.0005, 0.0010), v(0.0228, 0.0216, 0.0090));
            b.with(Mat::hex(0x0d0a10, layer::NONE, 0.4));
            egg(&mut b, v(0.0, 0.0, 0.0050), v(0.0110, 0.0185, 0.0060));
            b.with(Mat::glow(0xffffff, 1.6));
            egg(&mut b, v(-0.0062, 0.0072, 0.0098), Vec3::splat(0.0040));
        }
        b.pop();
        b.with(fur(0xffffff));
        for k in 0..3 {
            let y = 0.288 - 0.006 * k as f32;
            b.tube(&[v(s * 0.034, y, 0.112), v(s * 0.085, y + 0.004 - 0.007 * k as f32, 0.112), v(s * 0.128, y - 0.004 - 0.014 * k as f32, 0.098)], &[0.0011, 0.0009, 0.0005], 4, 1.0, Vec3::Y, false);
        }
    }
    b.finish()
}

/// Models for the scenes, by number.
#[derive(Clone, Copy, Default)]
pub struct Sets {
    pub truck: u16,
    pub train: u16,
    /// The light for people on foot: wait, walk.
    pub signal: [u16; 2],
    /// The door in the floor: shut, open. And what is below it.
    pub trap: [u16; 2],
    pub cloud: u16,
    pub umbrella: u16,
    pub sheet: u16,
    pub pane: u16,
    /// A parcel: shut, open.
    pub parcel: [u16; 2],
    /// Somebody's box, and who sits in it: the body, and a head with open and with shut eyes.
    pub crate_: u16,
    pub cat: [u16; 3],
    pub jar: u16,
    /// Where one may bring things back, in Lanternrest.
    pub returns: u16,
}

/// One model somewhere, with the lights that belong to it.
pub struct Piece {
    pub name: &'static str,
    pub mesh: Mesh,
    /// Place in the world and yaw of each copy.
    pub at: Vec<(Vec3, f32)>,
    pub lights: Vec<Glow>,
    /// Lets the light from outside through.
    pub shell: bool,
}

/// Boxes nobody walks through: middle, half size, height. In the coordinates of the world.
pub fn solid() -> Vec<(Vec2, Vec2, f32)> {
    let at = |o: Vec3, x: f32, z: f32| Vec2::new(o.x + x, o.z + z);
    let mut all = vec![];
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            // The corners between the two streets are all houses.
            all.push((at(CITY, sx * (FRONT + 40.0), sz * (9.9 + 40.0)), Vec2::splat(40.0), 20.0));
        }
        for (z, half) in [(16.6f32, 4.5f32), (28.0, 4.5), (18.2, 4.5), (30.0, 4.5), (-17.0, 4.5)] {
            let right = matches!(z as i32, 16 | 28 | -17);
            let left = matches!(z as i32, 18 | 30 | -17);
            if sx > 0.0 && right || sx < 0.0 && left {
                all.push((at(CITY, sx * 4.78, z), Vec2::new(0.05, half), 0.95));
            }
        }
    }
    all.push((at(CITY, FRONT - 0.5, 32.2), Vec2::new(0.36, 0.50), 1.9));
    all.push((at(CITY, 0.5 - FRONT, 24.45), Vec2::new(0.36, 1.05), 1.9));
    // Somebody lives there.
    all.push((at(CITY, 7.42, 34.15), Vec2::new(0.24, 0.24), 0.45));
    all.push((at(DESK, 0.0, 0.0), Vec2::new(2.0, 0.42), 1.2));
    all.push((at(DESK, 0.0, -2.6), Vec2::new(2.7, 0.30), 3.0));
    all
}

/// Where the lights for people on foot hang: place and yaw, two for every corner.
pub const SIGNALS: [(Vec3, f32); 4] = [
    (Vec3::new(4.95, KERB + 2.85, 9.3), PI),
    (Vec3::new(-4.95, KERB + 2.85, 9.3), PI),
    (Vec3::new(4.95, KERB + 2.85, -9.3), 0.0),
    (Vec3::new(-4.95, KERB + 2.85, -9.3), 0.0),
];

/// The street and its houses.
pub fn street() -> Vec<Piece> {
    let mut all: Vec<Piece> = vec![];
    let mut add = |name: &'static str, (mesh, lights): (Mesh, Vec<Glow>), at: Vec<(Vec3, f32)>| all.push(Piece { name, mesh, at, lights, shell: false });
    let bare = |m: Mesh| (m, vec![]);
    add("street", bare(ground()), vec![(city(0.0, 0.0, 0.0), 0.0)]);
    add("skyline", bare(skyline()), vec![(city(0.0, 0.0, 0.0), 0.0)]);
    add("viaduct", bare(viaduct()), vec![(city(0.0, 0.0, -52.0), 0.0)]);
    // Fronts on the right look to the left (−X), and the other way round.
    let (right, left) = (-PI * 0.5, PI * 0.5);
    let side = |s: f32, z: f32| (city(s * FRONT, KERB, z), if s > 0.0 { right } else { left });
    add("mart", mart(), vec![side(1.0, 39.0)]);
    add("noodles", noodles(), vec![side(1.0, 27.6)]);
    add("tall house", house(6.6, 9.0, 7, Style::Narrow, 0x4a4f78, 11, &[("KARAOKE", 0, PINK), ("24H", AMBER, 0x2a1606)]), vec![side(1.0, 19.6), side(-1.0, -40.0)]);
    add("corner house", house(6.4, 9.0, 6, Style::Office, 0x5c6688, 12, &[("COFFEE", 0, TEAL)]), vec![side(1.0, 12.9)]);
    add("flats", house(13.6, 9.0, 5, Style::Flats, 0x6a6480, 13, &[]), vec![side(-1.0, 40.2), side(1.0, -31.0)]);
    add("narrow house", house(6.2, 9.0, 6, Style::Narrow, 0x39406a, 14, &[("BOOKS", 0, AMBER), ("HOTEL", PINK, 0xfff0f6)]), vec![side(-1.0, 29.9), side(1.0, -13.0)]);
    add("office", house(12.0, 9.0, 8, Style::Office, 0x4c587c, 15, &[("CLINIC", 0, ICE)]), vec![side(-1.0, 20.4), side(-1.0, -28.0)]);
    add("arcade", house(6.0, 9.0, 4, Style::Narrow, 0x443a66, 16, &[("ARCADE", 0, VIOLET), ("OPEN", CORAL, 0x2a0a06)]), vec![side(-1.0, 12.7), side(1.0, -20.0)]);
    add("grey house", house(9.4, 9.0, 6, Style::Flats, 0x565d78, 17, &[("MANGA", 0, CORAL)]), vec![side(-1.0, -15.4), side(1.0, 50.8), side(-1.0, 52.4)]);
    // Along the road that crosses.
    let front = |z: f32, x: f32| (city(x, KERB, z * 9.9), if z > 0.0 { PI } else { 0.0 });
    add("long house", house(15.0, 9.0, 6, Style::Office, 0x515a80, 18, &[("PHARMACY", 0, TEAL)]), vec![front(1.0, 26.0), front(-1.0, -27.0), front(1.0, -26.0), front(-1.0, 26.0)]);
    add("side house", house(9.0, 9.0, 5, Style::Narrow, 0x4a4468, 19, &[("BAR", 0, PINK), ("SUSHI", 0, TEAL)]), vec![front(-1.0, 13.3), front(1.0, -39.0), front(-1.0, -39.4), front(1.0, 39.0)]);
    add("vending", bare(vending(0xd43a36)), vec![side(-1.0, 25.0), side(1.0, 32.2)].into_iter().map(|(p, y)| (p + v(-(p.x - CITY.x).signum() * 0.5, 0.0, 0.0), y)).collect());
    add("vending too", bare(vending(0x2f62b8)), vec![side(-1.0, 23.9)].into_iter().map(|(p, y)| (p + v(0.5, 0.0, 0.0), y)).collect());
    add("pole", bare(pole()), (0..6).map(|i| (city(-5.05, KERB, 14.0 + 17.0 * i as f32 - if i > 3 { 17.0 * 6.0 + 12.0 } else { 0.0 }), 0.0)).collect());
    add("wires", bare(wires(17.0, 7)), vec![(city(-5.05, KERB, 65.0), 0.0)]);
    let lamps: Vec<(Vec3, f32)> = [(1.0f32, 34.0f32), (1.0, 16.4), (-1.0, 44.0), (-1.0, -18.0), (1.0, -28.0)].into_iter().map(|(s, z)| (city(s * 4.85, KERB, z), if s > 0.0 { right } else { left })).collect();
    add("street lamp", (street_lamp(), vec![(v(0.0, 6.2, 1.95), 15.0, Vec3::new(0.78, 0.90, 1.10) * 34.0)]), lamps);
    add("rails", bare(rails(9.0)), [(1.0f32, 16.6f32), (1.0, 28.0), (-1.0, 18.2), (-1.0, 30.0), (1.0, -17.0), (-1.0, -17.0)].into_iter().map(|(s, z)| (city(s * 4.78, KERB, z), 0.0)).collect());
    add("signal post", bare(signal_post()), SIGNALS.iter().map(|(p, y)| (CITY + v(p.x, KERB, p.z), *y)).collect());
    add("car signal", bare(car_signal()), vec![(city(9.4, KERB, -6.6), 0.0), (city(-9.4, KERB, 6.6), PI)]);
    all
}

/// The office and what stands in it.
pub fn office() -> Vec<Piece> {
    let mut all: Vec<Piece> = vec![];
    let mut add = |name: &'static str, mesh: Mesh, at: Vec<(Vec3, f32)>, lights: Vec<Glow>| all.push(Piece { name, mesh, at, lights, shell: false });
    let one = |x: f32, y: f32, z: f32, yaw: f32| vec![(desk(x, y, z), yaw)];
    // The floor is black and still. The renderer turns it into a mirror.
    let mut b = Builder::new();
    b.with(Mat::hex(0x10111c, layer::NONE, 0.5));
    // The innermost edge is a square: that is where the door goes.
    let edge = |r: usize, i: usize| {
        let (s, c) = (i as f32 / 24.0 * TAU).sin_cos();
        if r == 0 { TRAP + v(s, 0.0, c) * (HOLE / s.abs().max(c.abs())) } else { v(s, 0.0, c) * (r as f32 * 16.0) }
    };
    for r in 0..6 {
        for i in 0..24 {
            b.quad(edge(r, i), edge(r + 1, i), edge(r + 1, i + 1), edge(r, i + 1));
        }
    }
    add("black floor", b.finish(), one(0.0, 0.0, 0.0, 0.0), vec![]);
    let warm = Vec3::new(1.0, 0.60, 0.34);
    add("counter", counter(), one(0.0, 0.0, 0.0, 0.0), vec![(v(-1.45, 1.75, 0.25), 7.0, warm * 9.0)]);
    add("board", board(), one(0.0, 3.15, -0.9, 0.0), vec![(v(0.0, -0.2, 0.8), 6.0, warm * 5.0)]);
    add("skill shelf", shelf(), one(0.0, 0.0, -2.6, 0.0), vec![]);
    add("mana stand", mana_stand(), one(-1.75, 1.057, -2.58, 0.0), vec![(v(0.0, 0.3, 0.2), 2.6, Vec3::new(0.35, 0.72, 1.0) * 1.6)]);
    add("holy sword", holy_sword(), one(-0.15, 1.057, -2.56, 0.0), vec![(v(0.0, 0.5, 0.3), 2.6, Vec3::new(1.0, 0.86, 0.50) * 1.4)]);
    add("gift cards", gift_cards(), one(1.45, 1.057, -2.58, 0.3), vec![]);
    add("queue", queue(), one(0.0, 0.0, 1.5, 0.0), vec![]);
    // Towers of drawers in two half rings, higher and darker the further away they are.
    let mut r = Rng::new(404);
    for k in 0..4u64 {
        let mut at = vec![];
        for i in 0..11 {
            let ring = (i + k as usize) % 3;
            let a = lerp(-2.45, 2.45, (i as f32 + 0.25 * k as f32) / 11.0) + r.s() * 0.03;
            let d = [9.5f32, 15.0, 24.0][ring] + r.s() * 1.2;
            // Behind the counter they stand all round; before it they leave a way open.
            at.push((desk(a.sin() * d, 0.0, -a.cos() * d), -a));
        }
        add("cabinets", cabinets(50 + k, 5 + 3 * k as i32), at, vec![]);
    }
    all
}

/// Everything the scenes move around: name, model.
/// Returns: put together out of what there was, by somebody who has waited at counters for a long
/// time and knows what they should be like. Whoever serves stands behind it, at −Z.
fn returns() -> Mesh {
    let mut b = Builder::new();
    let (w, violet, cream) = (1.25f32, 0x6b4db0, 0xfff4dc);
    b.with(beam_mat(0x8a5f3c));
    for s in [-1.0f32, 1.0] {
        b.timber(v(s * w, -0.3, -0.62), v(s * w, 3.12, -0.62), 0.11);
        // Nothing stands between whoever serves and whoever is served.
        b.timber(v(s * w, 2.62, -0.78), v(s * w, 1.98, 0.92), 0.07);
        b.timber(v(s * w, 1.62, -0.60), v(s * w, 2.20, 0.34), 0.07);
    }
    b.timber(v(-w - 0.12, 2.14, 0.50), v(w + 0.12, 2.14, 0.50), 0.07);
    b.awning(w * 2.0 + 0.5, 2.80, 2.06, -0.72, 1.85, violet, cream);
    // The board over it, and what is on it.
    b.with(plank_mat(0x4a3040)).cube(v(0.0, 3.10, -0.60), v(1.18, 0.23, 0.045), 0.02);
    b.with(brass());
    for y in [2.875f32, 3.325] {
        b.cube(v(0.0, y, -0.59), v(1.20, 0.016, 0.055), 0.006);
    }
    b.with(Mat::glow(0xffd98a, 0.75));
    b.push(Mat4::from_translation(v(0.0, 3.10, 0.0)));
    b.letters("RETURNS", 0.27, -0.545);
    b.pop();
    // Planks, a cloth, and a front that has been polished more often than was necessary.
    b.with(plank_mat(0x9c6c42)).cube(v(0.0, 0.98, 0.20), v(w + 0.06, 0.035, 0.36), 0.012);
    b.with(plank_mat(0x7c5232)).cube(v(0.0, 0.47, 0.50), v(w - 0.05, 0.47, 0.025), 0.0);
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * (w - 0.05), 0.47, 0.20), v(0.025, 0.47, 0.30), 0.0);
    }
    for i in 0..3 {
        b.with(plank_mat(0x8d5b3c)).cube(v(-0.78 + 0.78 * i as f32, 0.50, 0.528), v(0.33, 0.33, 0.010), 0.008);
    }
    let n = 7;
    for i in 0..n {
        let (a, c) = (lerp(-w - 0.07, w + 0.07, i as f32 / n as f32), lerp(-w - 0.07, w + 0.07, (i + 1) as f32 / n as f32));
        b.with(Mat::hex(if i % 2 == 0 { violet } else { cream }, layer::CLOTH, 0.9));
        b.prism(&[Vec2::new(a, 1.02), Vec2::new((a + c) * 0.5, 0.80), Vec2::new(c, 1.02)], 0.566, 0.580);
    }
    // Everybody is number one.
    b.at(v(0.0, 0.42, 0.545), Quat::IDENTITY);
    b.with(trim(0x1f2030)).cube(Vec3::ZERO, v(0.27, 0.20, 0.012), 0.008);
    b.with(Mat::glow(0xffe3bd, 1.0));
    b.at(v(0.0, 0.115, 0.016), Quat::IDENTITY);
    b.tubes("NOW SERVING", 0.055, false, 0.0045, true);
    b.pop();
    b.with(Mat::glow(CORAL, 1.8));
    b.at(v(0.0, -0.05, 0.016), Quat::IDENTITY);
    b.tubes("1", 0.18, false, 0.013, true);
    b.pop();
    b.pop();
    let top = 1.015;
    // The bell.
    b.at(v(0.36, top, 0.36), Quat::IDENTITY);
    b.with(iron()).cylinder(Vec3::ZERO, v(0.0, 0.015, 0.0), 0.070, 0.070, 16, true);
    b.with(brass());
    b.spun(&[(0.066, 0.018), (0.062, 0.043), (0.038, 0.068), (0.010, 0.078), (0.010, 0.090), (0.0, 0.092)], 16);
    b.pop();
    // A stamp, its pad, and a form with one line on it.
    b.with(trim(0x9c2f36)).cube(v(-0.16, top + 0.014, 0.30), v(0.06, 0.014, 0.045), 0.006);
    b.with(Mat::hex(0xf8f4e8, layer::NONE, 0.9)).cube(v(0.08, top + 0.003, 0.28), v(0.105, 0.003, 0.145), 0.0);
    b.with(trim(0x6a6f80)).cube(v(0.08, top + 0.0065, 0.22), v(0.075, 0.0006, 0.004), 0.0);
    // What has come back so far.
    let mut boxed = |at: Vec3, h: Vec3, yaw: f32, c: u32| {
        b.at(at + Vec3::Y * h.y, Quat::from_rotation_y(yaw));
        b.with(Mat::hex(c, layer::NONE, 0.9)).cube(Vec3::ZERO, h, 0.008);
        b.with(trim(0x7a3fc8)).cube(Vec3::ZERO, v(h.x * 0.10, h.y + 0.004, h.z + 0.004), 0.0);
        b.cube(Vec3::ZERO, v(h.x + 0.004, h.y + 0.004, h.z * 0.12), 0.0);
        b.pop();
    };
    boxed(v(-0.86, top, 0.14), v(0.19, 0.12, 0.15), 0.12, 0xc99a66);
    boxed(v(-0.83, top + 0.24, 0.13), v(0.13, 0.085, 0.11), -0.30, 0xd8ab78);
    boxed(v(-0.50, top, 0.10), v(0.10, 0.07, 0.10), 0.45, 0xbf8f5c);
    boxed(v(1.62, 0.0, 0.10), v(0.28, 0.21, 0.24), -0.25, 0xc99a66);
    boxed(v(1.60, 0.42, 0.08), v(0.20, 0.14, 0.18), 0.35, 0xd8ab78);
    // Somebody has sent a chair.
    b.at(v(0.78, 0.0, -1.05), Quat::from_rotation_y(-0.5));
    b.with(beam_mat(0x9c6c42));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.timber(v(x * 0.19, 0.0, z * 0.18), v(x * 0.19, if z < 0.0 { 0.95 } else { 0.45 }, z * 0.18 - if z < 0.0 { 0.04 } else { 0.0 }), 0.040);
    }
    b.with(Mat::hex(violet, layer::CLOTH, 0.9)).cube(v(0.0, 0.47, 0.0), v(0.22, 0.030, 0.21), 0.020);
    b.with(plank_mat(0x9c6c42));
    for y in [0.68f32, 0.86] {
        b.cube(v(0.0, y, -0.21), v(0.19, 0.050, 0.014), 0.008);
    }
    b.pop();
    // Light for the evening.
    b.at(v(-0.86, 2.08, 0.55), Quat::IDENTITY);
    b.paper_lantern(0.26, 0xc79bff, 4.0);
    b.pop();
    b.finish()
}

pub fn moved() -> Vec<(&'static str, Mesh)> {
    let mut sheet = Builder::new();
    sheet.with(Mat::hex(0xf4eede, layer::NONE, 0.9));
    // A sheet of paper that has been in the air for a while.
    for i in 0..4 {
        let f = |k: i32| { let t = k as f32 / 4.0 - 0.5; v(t * 0.30, 0.05 * (t * 5.0).sin(), 0.0) };
        let (p, q) = (f(i), f(i + 1));
        sheet.quad(p + Vec3::Z * 0.105, q + Vec3::Z * 0.105, q - Vec3::Z * 0.105, p - Vec3::Z * 0.105);
        sheet.quad(p - Vec3::Z * 0.105, q - Vec3::Z * 0.105, q + Vec3::Z * 0.105, p + Vec3::Z * 0.105);
    }
    // A window of the System, seen from outside: a frame of light and nothing in it.
    let mut pane = Builder::new();
    pane.with(Mat::glow(0x58c8ff, 2.2));
    for s in [-1.0f32, 1.0] {
        pane.cube(v(s * 0.80, 0.0, 0.0), v(0.008, 0.50, 0.008), 0.0);
        pane.cube(v(0.0, s * 0.50, 0.0), v(0.80, 0.008, 0.008), 0.0);
        for q in [-1.0f32, 1.0] {
            pane.cube(v(s * 0.80, q * 0.50, 0.0), v(0.035, 0.035, 0.012), 0.0);
        }
    }
    pane.with(Mat::glow(0x9fe0ff, 1.2));
    for i in 0..4 {
        let w = [0.42f32, 0.60, 0.55, 0.30][i];
        for z in [-0.004f32, 0.004] {
            pane.cube(v(-0.66 + w, 0.26 - 0.15 * i as f32, z), v(w, 0.012, 0.002), 0.0);
        }
    }
    vec![
        ("truck", truck()),
        ("train", train()),
        ("signal wait", signal(false)),
        ("signal walk", signal(true)),
        ("trapdoor", trapdoor(false)),
        ("open trapdoor", trapdoor(true)),
        ("cloud", cloud()),
        ("umbrella", umbrella()),
        ("sheet", sheet.finish()),
        ("system pane", pane.finish()),
        ("parcel", parcel(false)),
        ("open parcel", parcel(true)),
        ("cardboard box", cat_box()),
        ("returns", returns()),
        ("cat", cat_body()),
        ("cat head", cat_head(false)),
        ("sleepy cat head", cat_head(true)),
        ("jar", jar()),
    ]
}

/// The one spot of colour in the street. The grip is at the origin, the canopy above.
pub fn umbrella() -> Mesh {
    let mut b = Builder::new();
    umbrella_in(&mut b);
    b.finish()
}
pub fn umbrella_in(b: &mut Builder) {
    // The handle: a hook of wood.
    b.with(plank_mat(0x8a5a38));
    let hook: Vec<Vec3> = (0..=8).map(|i| { let a = PI + i as f32 / 8.0 * PI; v(0.0, -0.10 + a.sin() * 0.045, 0.045 + a.cos() * 0.045) }).collect();
    b.tube(&hook, &[0.013; 9], 7, 1.0, Vec3::X, true);
    b.cylinder(v(0.0, -0.10, 0.0), v(0.0, 0.10, 0.0), 0.013, 0.013, 8, true);
    b.with(Mat::metal(0xc8d0dc, 0.3)).cylinder(v(0.0, 0.08, 0.0), v(0.0, 0.93, 0.0), 0.0065, 0.0065, 7, true);
    // Eight panels between eight ribs, hollow at the rim.
    const N: usize = 8;
    let (top, r) = (0.90f32, 0.60f32);
    let arch = |t: f32| (r * (t * PI * 0.5).sin(), top - 0.235 * (1.0 - (t * PI * 0.5).cos()));
    let point = |i: usize, t: f32, mid: bool| {
        let a = (i as f32 + if mid { 0.5 } else { 0.0 }) / N as f32 * TAU;
        let (q, y) = arch(t);
        // Between the ribs the cloth is pulled in and up a little.
        let k = if mid { 0.925 + 0.035 * (1.0 - t) } else { 1.0 };
        v(a.sin() * q * k, y + if mid { 0.012 * t } else { 0.0 }, a.cos() * q * k)
    };
    for i in 0..N {
        let c = Mat::hex(if i % 2 == 0 { 0xff6a4d } else { 0xf4583c }, layer::NONE, 0.55);
        for k in 0..5 {
            let (t0, t1) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            for (a, m) in [(false, true), (true, false)] {
                let (i0, i1) = if a { (i, i + 1) } else { (i, i) };
                let p = |j: usize, t: f32, mid: bool| point(j, t, mid);
                let (l0, l1) = if a { (p(i0, t0, true), p(i0, t1, true)) } else { (p(i0, t0, false), p(i0, t1, false)) };
                let (r0, r1) = if m { (p(i1, t0, true), p(i1, t1, true)) } else { (p(i1, t0, false), p(i1, t1, false)) };
                // Outside, and inside a shade darker.
                b.with(c);
                b.quad(l1, r1, r0, l0);
                b.with(c.tint(0.72));
                let d = Vec3::Y * 0.003;
                b.quad(l0 - d, r0 - d, r1 - d, l1 - d);
            }
        }
        b.with(Mat::metal(0x9aa4b4, 0.35));
        let pts: Vec<Vec3> = (0..=5).map(|k| point(i, k as f32 / 5.0, false) - Vec3::Y * 0.007).collect();
        b.tube(&pts, &[0.0032; 6], 4, 1.0, Vec3::Y, true);
        let (q, y) = arch(0.5);
        let a = i as f32 / N as f32 * TAU;
        b.tube(&[v(0.0, 0.62, 0.0), v(a.sin() * q, y - 0.008, a.cos() * q)], &[0.0026; 2], 4, 1.0, Vec3::Y, true);
        b.with(trim(0xdfe5ee)).cube(point(i, 1.0, false), Vec3::splat(0.0065), 0.0);
    }
    b.with(Mat::metal(0xc8d0dc, 0.3)).cylinder(v(0.0, top - 0.005, 0.0), v(0.0, top + 0.065, 0.0), 0.010, 0.004, 7, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_made_of_numbers() {
        let mut tris = 0;
        for p in street().iter().chain(&office()) {
            assert!(!p.at.is_empty(), "{} stands nowhere", p.name);
            assert!(p.mesh.verts.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{}", p.name);
            tris += p.mesh.tris();
        }
        for (name, m) in moved() {
            assert!(m.verts.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{name}");
            tris += m.tris();
        }
        println!("{tris} triangles");
        assert!(tris < 400_000);
    }

    #[test]
    fn every_word_on_a_sign_can_be_written() {
        for w in ["MIDNIGHT MART", "RAMEN", "KARAOKE", "24H", "COFFEE", "BOOKS", "HOTEL", "CLINIC", "ARCADE", "OPEN", "MANGA", "PHARMACY", "BAR", "SUSHI", "FATE EXPRESS", "STRAIGHT TO YOU", "REINCARNATIONS", "NOW SERVING", "4,021,998", "SOLD OUT", "RESERVED", "SOMEONE TO ASK", "RETURN", "UP"] {
            for c in w.chars().filter(|c| *c != ' ') {
                assert!(!glyph(c).is_empty(), "no letter {c} for {w}");
            }
        }
    }
}
