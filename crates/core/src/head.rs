//! Heads the way an animator draws them: one clean shape, a face made of a few lines, and
//! hair in bold pointed locks. Eyes, brows and mouth are drawn by the shader (`face.wgsl`).

use crate::body::{skin, v3, Body};
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::grid;
use glam::{Quat, Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub skin: u32,
    /// Colour of the eyes, above and below.
    pub iris: [u32; 2],
    /// Brows and lashes.
    pub line: u32,
    pub lips: u32,
    /// Width of the jaw, length of the face below the eyes, size of the nose; 1 is a grown man.
    pub jaw: f32,
    pub chin: f32,
    pub nose: f32,
    /// Where the nose ends, in millimetres over the middle of the head.
    pub tip: f32,
    /// How the lines are drawn: 0 a man's, straight and hard, 1 a lady's, with lashes; what
    /// lies between is young.
    pub grace: f32,
    /// 0 round, 1 an elf's, more for goblins.
    pub ear: f32,
    pub ears: bool,
    /// Distance from the middle, height, half width and half height in millimetres.
    pub eye: [f32; 4],
    /// Outer corners up, in eye heights.
    pub tilt: f32,
    /// 0 a sharp almond, 1 round and gentle.
    pub soft: f32,
    /// Size of the iris in eye heights.
    pub pupil: f32,
    /// 0 a round pupil, 1 a slit, 2 none.
    pub slit: f32,
    pub lash: f32,
    /// How far the lashes run out past the corner, in half widths.
    pub flick: f32,
    /// Height above the eye, half length and thickness in millimetres, then slope and arch.
    pub brow: [f32; 5],
    /// Height, half width in millimetres, curve, colour of the lips.
    pub mouth: [f32; 4],
    pub blush: f32,
    pub age: f32,
    /// Light in the eyes.
    pub glow: f32,
    /// Colour inside long ears, if it is not that of blood.
    pub inner: Option<u32>,
}

impl Default for Face {
    fn default() -> Self {
        Face {
            skin: 0xf9d9c4,
            iris: [0x1f4f7c, 0x6cc0ee],
            line: 0x1a1618,
            lips: 0xd98a7c,
            jaw: 1.0,
            chin: 0.96,
            nose: 1.0,
            tip: -52.0,
            grace: 0.0,
            ear: 0.0,
            ears: true,
            eye: [34.2, -11.5, 21.5, 12.3],
            tilt: 0.14,
            soft: 0.15,
            pupil: 1.12,
            slit: 0.0,
            lash: 0.40,
            flick: 0.24,
            brow: [17.6, 21.5, 4.0, 0.10, 0.09],
            mouth: [-73.5, 15.0, 0.03, 0.12],
            blush: 0.0,
            age: 0.0,
            glow: 0.0,
            inner: None,
        }
    }
}

impl Face {
    /// Woman's face: larger eyes, softer lines.
    pub fn lady() -> Face {
        Face {
            jaw: 0.90,
            chin: 0.87,
            nose: 0.62,
            tip: -46.0,
            grace: 1.0,
            eye: [35.5, -12.5, 21.5, 15.3],
            tilt: 0.10,
            soft: 0.50,
            pupil: 1.04,
            lash: 0.32,
            flick: 0.22,
            brow: [22.4, 19.0, 2.2, 0.04, 0.15],
            mouth: [-64.8, 13.0, 0.08, 0.45],
            lips: 0xe0776e,
            blush: 0.42,
            ..Face::default()
        }
    }
    /// Young faces are short below the eyes.
    fn down(&self, y: f32) -> f32 {
        if y < -0.012 { -0.012 + (y + 0.012) * self.chin } else { y }
    }
    /// `seat` is the middle of the head in the body, `size` its size.
    fn features(&self, seat: Vec3, size: f32) -> Features {
        let mm = |x: f32| x * 0.001;
        let c = |h: u32, w: f32| hex(h).extend(w).to_array();
        let (e, b, m) = (self.eye, self.brow, self.mouth);
        [
            c(self.iris[0], self.slit),
            c(self.iris[1], self.lash),
            c(self.line, mm(b[2])),
            [mm(e[0]), mm(e[1]), mm(e[2]), mm(e[3])],
            [self.tilt, self.soft, self.pupil, self.glow],
            [mm(b[0]), b[3], b[4], mm(b[1])],
            [mm(m[0]), mm(m[1]), m[2], m[3]],
            [self.blush, self.grace, self.age, mm(self.tip)],
            c(self.lips, self.flick),
            seat.extend(size).to_array(),
        ]
    }
}

/// The head from crown to throat, a ring a row, in millimetres: height and depth of its front,
/// height, half width and z of its side, height and depth of its back.
const RINGS: [[f32; 7]; 18] = [
    [106.0, -16.0, 106.0, 0.0, 16.0, 106.0, 16.0],
    [102.5, 10.0, 102.5, 21.0, 16.0, 102.5, 42.0],
    [91.5, 35.0, 91.5, 41.0, 16.0, 91.5, 67.0],
    [73.0, 56.0, 73.0, 57.5, 16.0, 73.0, 87.0],
    [50.0, 69.5, 49.5, 69.0, 16.0, 49.5, 101.0],
    [27.0, 76.5, 25.0, 74.0, 16.0, 25.0, 107.0],
    [8.0, 78.0, 7.0, 74.0, 14.0, 4.0, 105.5],
    [-12.0, 75.0, -9.0, 72.5, 12.0, -12.0, 100.0],
    [-30.0, 76.5, -24.0, 71.6, 10.0, -26.0, 92.0],
    [-46.0, 78.0, -38.0, 69.4, 8.0, -38.0, 84.0],
    [-62.0, 78.0, -51.0, 65.8, 6.0, -47.0, 77.0],
    [-78.0, 76.5, -63.5, 60.6, 4.0, -51.0, 72.0],
    [-93.0, 74.5, -74.0, 53.4, 3.0, -53.0, 68.0],
    [-104.0, 70.0, -81.5, 45.4, 4.0, -54.5, 64.0],
    [-109.5, 60.0, -85.5, 38.4, 7.0, -55.5, 61.0],
    [-107.0, 44.0, -86.5, 34.0, 10.0, -56.0, 58.0],
    [-100.0, 20.0, -85.5, 32.0, 14.0, -56.5, 54.0],
    [-92.0, -4.0, -83.0, 24.0, 20.0, -57.0, 50.0],
];

fn ring(t: f32) -> [f32; 7] {
    let n = RINGS.len() as i32;
    let row = |i: i32| {
        if i < 0 {
            // Over the crown, the front becomes the back.
            let r = RINGS[(-i) as usize];
            return [r[5], -r[6], r[2], -r[3], r[4], r[0], -r[1]];
        }
        RINGS[i.min(n - 1) as usize]
    };
    let i = t.floor() as i32;
    let x = t - i as f32;
    let (a, b, c, d) = (row(i - 1), row(i), row(i + 1), row(i + 2));
    std::array::from_fn(|k| {
        let (p, q, r, s) = (a[k], b[k], c[k], d[k]);
        0.001 * (q + 0.5 * x * (r - p + x * (2.0 * p - 5.0 * q + 4.0 * r - s + x * (3.0 * (q - r) + s - p))))
    })
}

/// A point on the head, `t` rings down from the crown and `a` radians round from the front.
fn surface(k: &Face, t: f32, a: f32) -> Vec3 {
    let [yf, f, ys, w, zs, yb, b] = ring(t);
    let w = w * lerp(1.0, k.jaw, smoothstep(-0.018, -0.060, ys));
    let (yf, ys) = (k.down(yf), k.down(ys));
    let n = lerp(lerp(2.0, 2.95, smoothstep(4.4, 6.5, t)), 1.68 + 0.52 * (k.jaw - 1.0).max(0.0) * 4.0, smoothstep(8.0, 13.0, t));
    let (sn, cs) = a.sin_cos();
    let e = 2.0 / if cs > 0.0 { n } else { 2.0 };
    let (sx, cz) = (sn.abs().powf(e) * sn.signum(), cs.abs().powf(e));
    let mut p = if cs > 0.0 { v3(w * sx, lerp(ys, yf, cz.powf(1.15)), lerp(zs, -f, cz)) } else { v3(w * sx, lerp(ys, yb, cz.powf(1.0 + 0.9 * smoothstep(8.0, 13.0, t))), lerp(zs, b, cz)) };
    if cs > 0.0 && t > 5.0 {
        let near = |x: f32, y: f32, rx: f32, ry: f32| (-((p.x.abs() - x) / rx).powi(2) - ((p.y - y) / ry).powi(2)).exp();
        // Hollow of the eyes under the edge of the brow, fullness of the cheeks.
        let dent = 0.0062 * near(0.044, -0.008, 0.023, 0.012) - 0.0016 * near(0.036, 0.015, 0.026, 0.008) - 0.0030 * near(0.048, -0.034, 0.020, 0.015);
        // The nose: a ridge that rises towards the tip and ends at once.
        let end = k.tip * 0.001;
        let up = saturate((p.y - 0.004) / (end - 0.004));
        let y = p.y;
        let rise = if y > end { up.powf(1.45) } else { smoothstep(end - 0.0085, end, y) };
        let wide = lerp(0.0045, 0.0080, up);
        p.z += dent - 0.0145 * k.nose * rise * (-(p.x / wide).powi(2)).exp();
        // Two lips, the fold under them and the chin.
        let m = k.mouth[0] * 0.001;
        p.z -= 0.0024 * near(0.0, m + 0.0036, 0.013, 0.0036) + 0.0020 * near(0.0, m - 0.0044, 0.011, 0.0036) - 0.0016 * near(0.0, m - 0.0125, 0.014, 0.0048) + 0.0026 * near(0.0, m - 0.0235, 0.015, 0.0080);
    }
    p
}

/// The skin of a face at a place `x` to the side and `y` up, on a head of size one, and
/// which way it looks there.
pub fn skin_at(k: &Face, x: f32, y: f32) -> (Vec3, Vec3) {
    let at = |x: f32, y: f32| {
        let row = |t: f32| {
            let (mut lo, mut hi) = (0.0, PI * 0.5);
            for _ in 0..14 {
                let m = (lo + hi) * 0.5;
                if surface(k, t, m).x < x.abs() { lo = m } else { hi = m }
            }
            surface(k, t, lo)
        };
        let (mut lo, mut hi) = (4.0, 14.0);
        for _ in 0..14 {
            let m = (lo + hi) * 0.5;
            if row(m).y > y { lo = m } else { hi = m }
        }
        let p = row(lo);
        v3(p.x * x.signum(), p.y, p.z)
    };
    let e = 0.004;
    let n = (at(x + e, y) - at(x - e, y)).cross(at(x, y + e) - at(x, y - e)).normalize_or(Vec3::NEG_Z);
    (at(x, y), if n.z > 0.0 { -n } else { n })
}

/// How far forward the face reaches at a place, millimetres in and out.
pub(crate) fn front(x: f32, y: f32) -> f32 {
    let t = (0..60).map(|i| 1.0 + i as f32 * 0.2).min_by(|a, b| (ring(*a)[0] * 1000.0 - y).abs().total_cmp(&(ring(*b)[0] * 1000.0 - y).abs())).unwrap();
    let r = ring(t);
    let q = saturate(1.0 - (x.abs() / (r[3] * 1000.0 + 6.0)).powf(2.9)).powf(1.0 / 2.9);
    lerp(-r[4], r[1], q) * 1000.0
}

const SKULL: Vec3 = Vec3::new(0.0, 0.016, 0.016);
const SKULL_R: Vec3 = Vec3::new(0.0745, 0.0900, 0.0940);

/// Direction from the middle of the skull: degrees round from the front, right being
/// positive, and degrees up from the horizon.
fn toward(az: f32, el: f32) -> Vec3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v3(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos())
}

/// A point `off` millimetres over the skull, on a head of size one.
pub fn over(az: f32, el: f32, off: f32) -> Vec3 {
    SKULL + toward(az, el) * (SKULL_R + off * 0.001)
}

// ---------------------------------------------------------------- Hair

/// One pointed lock, or a tuft of them that hold together and part at the ends.
#[derive(Clone, Copy, Debug)]
pub struct Lock {
    /// Where it grows, see [`toward`].
    pub root: [f32; 2],
    /// Where it ends: right, up and forward of the middle of the head, in millimetres.
    pub tip: Vec3,
    /// Half width and how far it stands off the skull, in millimetres.
    pub w: f32,
    pub puff: f32,
    /// Bulges sideways, in millimetres.
    pub bend: f32,
    /// How many points it has, and how far they stand apart, in millimetres.
    pub split: u8,
    pub fan: f32,
    /// The points turn away from the head, in millimetres.
    pub flip: f32,
    /// How far along it keeps its full width; 0 is as usual.
    pub hold: f32,
    /// Brightness; what lies underneath is darker.
    pub tone: f32,
    /// Dyed in the colour of [`Hair::streak`].
    pub dyed: bool,
    /// See [`Cut::fine`].
    pub fine: f32,
    /// Rises out of the rest: round rather than flat, and broad where it leaves it.
    pub spike: bool,
}

pub fn lock(root: [f32; 2], tip: [f32; 3], w: f32, puff: f32) -> Lock {
    Lock { root, tip: tip.into(), w, puff, bend: 0.0, split: 1, fan: 0.0, flip: 0.0, hold: 0.0, tone: 1.0, dyed: false, fine: 0.0, spike: false }
}
impl Lock {
    /// Ends in `n` points, `fan` millimetres from the first to the last.
    pub fn split(self, n: u8, fan: f32) -> Lock {
        Lock { split: n, fan, ..self }
    }
    pub fn bend(self, bend: f32) -> Lock {
        Lock { bend, ..self }
    }
    pub fn flip(self, flip: f32) -> Lock {
        Lock { flip, ..self }
    }
    /// A spike: it narrows almost from the root on.
    pub fn sharp(self) -> Lock {
        Lock { hold: 0.22, ..self }
    }
    pub fn tone(self, tone: f32) -> Lock {
        Lock { tone, ..self }
    }
    pub fn dyed(self) -> Lock {
        Lock { dyed: true, ..self }
    }
    /// Runs out into a long point.
    pub fn fine(self) -> Lock {
        Lock { fine: 1.0, ..self }
    }
    pub fn spike(self) -> Lock {
        Lock { fine: 1.0, spike: true, hold: 0.38, ..self }
    }
}
/// Fringe: every strand is where its tip hangs over the face, and its half width.
pub fn fringe(tips: &[[f32; 3]], part: f32, puff: f32) -> Vec<Lock> {
    swept(tips, part, puff, 0.85, 0.05)
}
/// The same, but all of it comes from the parting: the smaller `gather`, the more, and the
/// more it bends on its way.
pub fn swept(tips: &[[f32; 3]], part: f32, puff: f32, gather: f32, bend: f32) -> Vec<Lock> {
    tips.iter()
        .map(|&[x, y, w]| {
            let az = part + (x * 0.62 - part) * gather;
            // The long ones lie on top.
            let long = smoothstep(8.0, -24.0, y);
            Lock { bend: (x - part) * bend, ..lock([az, 66.0], [x, y, front(x, y) + 7.0 + 3.0 * long], w, puff + 1.5 * long) }
        })
        .collect()
}
/// A fringe that comes all the way from the whorl at the back of the crown, over the top of the
/// head. Every lock is where its tip hangs over the face, its half width and its bend.
pub fn fall(whorl: [f32; 2], tips: &[[f32; 4]], puff: f32) -> Vec<Lock> {
    tips.iter()
        .map(|&[x, y, w, bend]| {
            let long = smoothstep(8.0, -24.0, y);
            Lock { bend, hold: 0.52, ..lock([whorl[0] - x * 0.5, whorl[1]], [x, y, front(x, y) + 4.5 + 2.5 * long], w, puff + 1.5 * long) }.fine()
        })
        .collect()
}
/// Hair drawn back: every lock runs from where it grows to the one place where all of it is tied.
pub fn drawn(roots: &[[f32; 2]], knot: [f32; 3], w: f32, puff: f32) -> Vec<Lock> {
    roots
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let j = [0.0, 1.0, -0.8, 0.6, -0.4][i % 5];
            let side = if r[0].abs() < 179.0 { r[0].signum() } else { 0.0 };
            Lock { hold: 0.58, ..lock(r, [knot[0] + side * 5.0, knot[1] + 3.0 * j, knot[2]], w * (1.0 + 0.12 * j), puff + 0.9 * j) }.fine()
        })
        .collect()
}
/// Long hair behind, smooth from the parting to the shoulders and `long` longer than that, in
/// millimetres.
pub fn curtain(long: f32) -> Vec<Lock> {
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, [tip[0], tip[1] - long, tip[2]], w, puff).bend(bend).fine();
    both(&[
        l([150.0, 82.0], [92.0, -86.0, -34.0], 16.0, 14.0, 3.0),
        l([160.0, 80.0], [84.0, -118.0, -62.0], 17.0, 14.0, 3.0),
        l([166.0, 78.0], [68.0, -132.0, -88.0], 17.0, 14.0, 2.0),
        l([170.0, 76.0], [48.0, -142.0, -106.0], 17.0, 14.0, 2.0),
        l([174.0, 75.0], [28.0, -150.0, -116.0], 17.0, 15.0, 1.0),
        l([178.0, 74.0], [8.0, -138.0, -121.0], 16.0, 14.0, 0.0),
    ])
}
/// All of them run out into long points.
pub fn pointed(l: Vec<Lock>) -> Vec<Lock> {
    l.into_iter().map(Lock::fine).collect()
}
/// The back of the head: `n` tufts between two angles, ending at a height and a distance from the middle.
pub fn back(n: usize, az: [f32; 2], el: f32, y: f32, r: f32, w: f32, puff: f32) -> Vec<Lock> {
    (0..n)
        .map(|i| {
            let a = lerp(az[0], az[1], (i as f32 + 0.5) / n as f32);
            let d = toward(a, 0.0);
            // Alternate long and short, so that the edge is never a line.
            let (dy, dr) = ([0.0, 11.0, -7.0, 5.0][i % 4], [0.0, -4.0, 4.0, 2.0][i % 4]);
            Lock { bend: [4.0, -3.0, 1.0][i % 3], ..lock([lerp(a, 180.0, 0.35), el], [d.x * (r + dr) * 0.86, y + dy, -d.z * (r + dr) - 14.0], w, puff) }
        })
        .collect()
}
/// Wild hair: `n` tufts that sweep over the skull and then stand off it, no two alike.
pub fn wild(n: usize, az: [f32; 2], el: f32, y: f32, r: f32, w: f32, puff: f32) -> Vec<Lock> {
    (0..n)
        .map(|i| {
            let j = |k: usize| ((i * 7 + k * 5 + n) % 11) as f32 / 5.0 - 1.0;
            let a = lerp(az[0], az[1], (i as f32 + 0.5 + 0.22 * j(0)) / n as f32);
            let d = toward(a, 0.0);
            let r = r + 9.0 * j(1);
            Lock { bend: 6.0 * j(4), ..lock([a, el], [d.x * r * 0.88, y + 11.0 * j(2), -d.z * r - 12.0], w * (1.0 + 0.14 * j(3)), puff) }
        })
        .collect()
}
/// All of them in `n` points.
pub fn tufts(l: Vec<Lock>, n: u8, fan: f32) -> Vec<Lock> {
    l.into_iter().map(|k| k.split(n, fan)).collect()
}
/// The same on the other side.
pub fn both(l: &[Lock]) -> Vec<Lock> {
    l.iter().flat_map(|k| [*k, Lock { root: [-k.root[0], k.root[1]], tip: v3(-k.tip.x, k.tip.y, k.tip.z), bend: -k.bend, ..*k }]).collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Hair {
    pub root: u32,
    pub tip: u32,
    /// Raises the hairline, degrees.
    pub recede: f32,
    /// Thickness of the lowest layer, millimetres.
    pub body: f32,
    /// How far the hair as a whole stands off the crown, millimetres. The locks grow out of it.
    pub full: f32,
    /// Where the parting runs, degrees from the front.
    pub part: f32,
    /// No sideburns, nothing below a hat.
    pub cap: bool,
    /// Light at the tips.
    pub glow: f32,
    /// Colour of the strands that are dyed.
    pub streak: u32,
}

impl Default for Hair {
    fn default() -> Self {
        Hair { root: 0x17161b, tip: 0x34323c, recede: 0.0, body: 7.0, full: 0.0, part: 0.0, cap: true, glow: 0.0, streak: 0xd97757 }
    }
}

impl Hair {
    pub fn mat(&self, t: f32) -> Mat {
        Mat::new(hex(self.root).lerp(hex(self.tip), saturate(t)), layer::NONE, 0.6).model(model::LOCK).emissive(self.glow * saturate(t))
    }
}

fn wrap_deg(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}

/// How high the hair begins, degrees over the horizon.
fn hairline(az: f32, recede: f32) -> f32 {
    const LINE: [[f32; 2]; 10] = [[0.0, 43.0], [26.0, 41.0], [44.0, 32.0], [57.0, 10.0], [68.0, -10.0], [90.0, -15.0], [104.0, -7.0], [125.0, -24.0], [150.0, -42.0], [180.0, -48.0]];
    let a = az.abs().min(180.0);
    let i = (0..9).rev().find(|&i| LINE[i][0] <= a).unwrap_or(0);
    // One smooth line through all of them, without steps and without waves.
    let rise = |i: usize| (LINE[i + 1][1] - LINE[i][1]) / (LINE[i + 1][0] - LINE[i][0]);
    let slope = |i: usize| {
        if i == 0 || i == 9 {
            return 0.0;
        }
        let (u, v) = (rise(i - 1), rise(i));
        if u * v <= 0.0 { 0.0 } else { 2.0 * u * v / (u + v) }
    };
    let (p, q) = (LINE[i], LINE[i + 1]);
    let (d, t) = (q[0] - p[0], (a - p[0]) / (q[0] - p[0]));
    let (t2, t3) = (t * t, t * t * t);
    let y = (2.0 * t3 - 3.0 * t2 + 1.0) * p[1] + (t3 - 2.0 * t2 + t) * d * slope(i) + (3.0 * t2 - 2.0 * t3) * q[1] + (t3 - t2) * d * slope(i + 1);
    y + recede * smoothstep(110.0, 60.0, a)
}

/// How a blade of hair is cut.
#[derive(Clone, Copy)]
struct Cut {
    /// Half width and thickness, in metres.
    w: f32,
    thick: f32,
    /// How broad it is at the root, and how long it keeps its full width.
    root: f32,
    hold: f32,
    /// How much of its own shape it shows instead of that of the head.
    own: f32,
    /// 0 it ends round like a leaf, 1 it runs out into a long point.
    fine: f32,
    /// How much closer together its points lie towards the end.
    dense: f32,
}
impl Cut {
    /// How far along its `n` pieces begin and end.
    fn even(&self, n: usize) -> Vec<f32> {
        (0..=n).map(|i| 1.0 - (1.0 - i as f32 / n as f32).powf(self.dense)).collect()
    }
    /// How broad it is there, 1 being its full width.
    fn broad(&self, t: f32) -> f32 {
        let x = ((t - self.hold) / (1.0 - self.hold)).max(0.0);
        lerp(self.root, 1.0, smoothstep(0.0, 0.36, t)) * lerp(1.0 - x.powf(1.55), (1.0 - x).max(0.0).powf(1.10) * (1.0 + 0.62 * x), self.fine).max(0.0)
    }
    /// The same for a strand that bends: its pieces are the shorter, the more it turns there or
    /// the faster it narrows, so that its outline shows no corners.
    fn along(&self, n: usize, path: &dyn Fn(f32) -> Vec3) -> Vec<f32> {
        const M: usize = 44;
        let p: Vec<Vec3> = (0..=M).map(|i| path(i as f32 / M as f32)).collect();
        let d: Vec<Vec3> = p.windows(2).map(|q| q[1] - q[0]).collect();
        let len = d.iter().map(|d| d.length()).sum::<f32>().max(1e-6);
        let slope: Vec<f32> = d.iter().enumerate().map(|(i, d)| (self.broad((i + 1) as f32 / M as f32) - self.broad(i as f32 / M as f32)) * self.w / d.length().max(len * 0.002)).collect();
        let turn = |i: usize| if i == 0 || i == M { 0.0 } else { d[i - 1].normalize_or(Vec3::Y).dot(d[i].normalize_or(Vec3::Y)).clamp(-1.0, 1.0).acos() + 0.8 * (slope[i] - slope[i - 1]).abs().min(1.0) };
        let mut sum = [0.0f32; M + 1];
        for i in 0..M {
            sum[i + 1] = sum[i] + d[i].length() / len + 0.62 * (turn(i) + turn(i + 1));
        }
        let mut j = 0;
        (0..=n)
            .map(|i| {
                let want = sum[M] * i as f32 / n as f32;
                while j + 1 < M && sum[j + 1] < want {
                    j += 1;
                }
                ((j as f32 + saturate((want - sum[j]) / (sum[j + 1] - sum[j]).max(1e-6))) / M as f32).min(1.0)
            })
            .collect()
    }
}

/// Blade of hair along `pts`, which lie at `ts` of its length, `out` pointing away from the head.
/// Shaded partly like one big ball, so that light falls on the hair as a whole.
#[allow(clippy::too_many_arguments)]
fn blade(b: &mut Builder, ts: &[f32], pts: &[Vec3], out: &[Vec3], cut: Cut, id: usize, ball: &dyn Fn(Vec3) -> Vec3, high: &dyn Fn(Vec3) -> f32, mat: &dyn Fn(f32) -> Mat) {
    const SEC: [(f32, f32); 8] = [(-1.0, 0.0), (-0.58, 0.66), (0.0, 1.0), (0.58, 0.66), (1.0, 0.0), (1.0, 0.0), (0.0, -0.42), (-1.0, 0.0)];
    let n = pts.len() - 1;
    let base = b.mesh.verts.len() as u32;
    for i in 0..=n {
        let t = ts[i];
        let d = (pts[(i + 1).min(n)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
        let o = (out[i] - d * out[i].dot(d)).normalize_or(Vec3::Z);
        let side = d.cross(o);
        let k = cut.broad(t);
        b.with(mat(t));
        for (j, &(s, h)) in SEC.iter().enumerate() {
            let p = pts[i] + side * s * cut.w * k + o * h * cut.thick * k.sqrt() * (0.35 + 0.65 * k);
            let own = if j > 4 { -o } else { (side * s * 0.95 + o * (0.35 + 0.65 * h)).normalize() };
            let g = if j > 4 { own } else { ball(p).lerp(own, cut.own).normalize_or(own) };
            b.ao = if j > 4 { 0.3 } else { 1.0 };
            b.vert(p, g, Vec2::new(id as f32 * 4.0 + s, high(p)));
        }
    }
    b.ao = 1.0;
    for i in 0..n as u32 {
        for j in [0, 1, 2, 3, 5, 6] {
            let a = base + i * 8 + j;
            b.quad_idx(a, a + 1, a + 9, a + 8);
        }
    }
}

impl Body {
    /// Neck, head and ears. What comes back is a rough solid of the same shape, for whatever
    /// has to lie on it.
    pub fn face(&mut self, k: &Face) -> Field {
        let hs = self.build.head;
        let h = self.head();
        let at = |p: Vec3| h + p * hs;
        let bulk = self.build.bulk.sqrt();
        let flesh = skin(k.skin);

        let mut neck = Field::default();
        let slim = bulk * lerp(0.86, 1.0, saturate((k.jaw - 0.90) / 0.10));
        // It rises out of the shoulders, leans forward a little and ends well inside the skull.
        neck.limb(NECK, self.j(NECK) + v3(0.0, -0.05, 0.014), at(v3(0.0, -0.036, 0.036)), 0.056 * slim, 0.047 * slim, 0.02);
        // Behind, it runs up into the back of the head.
        neck.limb(NECK, self.j(NECK) + v3(0.0, 0.0, 0.010), at(v3(0.0, -0.030, 0.058)), 0.036 * slim, (0.040 * slim).max(0.031 * hs), 0.03);
        self.occlude(&neck);
        let from = self.mesh.verts.len();
        // Fine enough for the edge of the shadow on it.
        self.wear(&neck, if k.ear > 1.0 { 0.0075 } else { 0.0050 }, 0.012, &|_, _| flesh);
        // The head throws a shadow on it, deepest under the chin.
        let chin = h.y + k.down(-0.1095) * hs;
        for v in &mut self.mesh.verts[from..] {
            let [x, y, z] = v.v.pos;
            let edge = chin - 0.030 * hs + x.abs() * 0.55 + (z - h.z).max(0.0) * 0.6;
            let near = edge + (0.030 - 0.10 * x.abs()).max(0.006) * hs;
            // Behind, under the hair, it is ordinary shade: all but black it would look like an
            // open mouth.
            let nape = smoothstep(h.z + 0.012, h.z + 0.040, z);
            let ao = v.v.color[3] as f32 / 255.0 * lerp(1.0, lerp(0.30, 0.62, nape), smoothstep(edge - 0.007, edge + 0.007, y)) * lerp(1.0, lerp(0.0, 0.80, nape), smoothstep(near - 0.007, near + 0.007, y));
            v.v.color[3] = (ao * 255.0) as u8;
        }

        // ---- The head
        let fine = 1.0 / self.coarse;
        let cols = (34.0 * fine) as usize * 2;
        let mut ts = vec![];
        for (from, to, n) in [(0.0, 5.0, 14.0), (5.0, 8.0, 9.0), (8.0, 10.0, 13.0), (10.0, 15.0, 15.0), (15.0, 17.0, 3.0)] {
            let n = (n * fine).ceil();
            (0..n as usize).for_each(|i| ts.push(from + (to - from) * i as f32 / n));
        }
        ts.push(17.0);
        let mut b = Builder::new();
        let e = 0.01;
        for (j, &t) in ts.iter().enumerate() {
            for i in 0..=cols {
                // Closer together round the nose.
                let s = i as f32 / cols as f32 * 2.0 - 1.0;
                let a = s.signum() * s.abs().powf(1.45) * PI;
                let p = surface(k, t, a);
                let tt = t.max(0.02);
                let g = (surface(k, tt, a + e) - surface(k, tt, a - e)).cross(surface(k, tt + e, a) - surface(k, tt - e, a)).normalize_or(Vec3::Y);
                let g = if g.dot(p - v3(0.0, -0.01, 0.01)) < 0.0 { -g } else { g };
                // Light should fall on it as on an egg; only below the jaw is it what it is.
                let egg = ((p - v3(0.0, 0.002, 0.012)) / v3(0.080, 0.125, 0.092).powf(2.0)).normalize();
                let under = smoothstep(13.6, 14.8, t);
                let th = p.x.atan2(-(p.z - 0.012));
                // A face is in the light or it is not. What border there is runs down past the
                // eye, leaves a piece of the cheek in the light and comes back at the jaw.
                let y = p.y / lerp(1.0, k.chin, smoothstep(0.0, -0.04, p.y));
                let wave = 0.13 * (-((y + 0.006) / 0.018).powi(2)).exp() - 0.12 * (-((y + 0.044) / 0.020).powi(2)).exp() + 0.12 * (-((y + 0.092) / 0.024).powi(2)).exp();
                let q = th.abs();
                let turn = th.signum() * (0.50 * q + 0.50 * (q - 1.0).max(0.0) * 2.0 + wave * smoothstep(0.05, 0.45, q) * smoothstep(1.5, 1.0, q));
                let mask = v3(turn.sin(), 0.26, -turn.cos()).normalize();
                let faced = smoothstep(1.75, 1.20, q) * smoothstep(3.0, 5.0, t);
                let n = egg.lerp(g, 0.12).normalize_or(g).lerp(mask, faced).lerp(g, under).normalize_or(g);
                let uv = Vec2::new(0.45 * p.x + 0.55 * 0.080 * th, p.y);
                let drawn = a.abs() < 1.75 && (1.0..14.0).contains(&t);
                b.with(if drawn { flesh.model(model::FACE) } else { flesh });
                b.ao = lerp(1.0, 0.35, under);
                b.vert(at(p), n, uv);
                if i < cols && j + 1 < ts.len() {
                    let q = (j * (cols + 1) + i) as u32;
                    let r = q + cols as u32 + 1;
                    b.quad_idx(q, q + 1, r + 1, r);
                }
            }
        }
        b.ao = 1.0;
        let from = self.mesh.verts.len();
        self.attach(HEAD, b);
        self.mesh.pen(from, 0.85);
        self.mesh.face = Some(k.features(h, hs));

        // ---- Ears
        if k.ears {
            let mut b = Builder::new();
            let inside = k.inner.map_or(Mat { color: flesh.color * v3(0.80, 0.56, 0.51), ..flesh }, skin);
            // The longer, the broader.
            let broad = 0.0165 * (1.0 + 0.55 * (k.ear - 1.0).max(0.0));
            for x in [-1.0f32, 1.0] {
                if k.ear > 0.0 {
                    let q = |a: f32, b: f32, c: f32| at(v3(x * a, b, c));
                    let l = k.ear;
                    let pts = [q(0.070, -0.016, 0.006), q(0.080, -0.010, 0.014), q(0.080 + 0.022 * l, 0.002 * l, 0.014 + 0.012 * l), q(0.080 + 0.050 * l, 0.018 * l, 0.014 + 0.026 * l), q(0.080 + 0.082 * l, 0.042 * l, 0.014 + 0.040 * l)];
                    let line: Vec<Vec3> = (0..=14).map(|i| curve(&pts, i as f32 / 14.0)).collect();
                    let r = |t: f32| (broad * smoothstep(-0.25, 0.22, t) * (1.0 - t.powf(1.8))).max(0.0003) * hs;
                    let radii: Vec<f32> = (0..=14).map(|i| r(i as f32 / 14.0)).collect();
                    let face = v3(x * 0.55, 0.0, -0.83);
                    b.with(flesh);
                    b.tube(&line, &radii, 12, 0.30, face, true);
                    b.with(inside);
                    let line: Vec<Vec3> = line.iter().skip(2).take(10).map(|p| *p + face * 0.0036 * hs).collect();
                    let radii: Vec<f32> = (0..10).map(|i| r((i + 2) as f32 / 14.0) * 0.56 * smoothstep(-1.0, 3.0, i as f32) * smoothstep(10.0, 6.0, i as f32) + 0.0002).collect();
                    b.tube(&line, &radii, 10, 0.22, face, true);
                } else {
                    // An ear stands off the head: a leaf with a rim, the hollow under the rim, and
                    // the bowl before it.
                    let s = 0.001 * hs * lerp(0.84, 1.0, saturate((k.jaw - 0.90) / 0.10));
                    b.at(at(v3(x * 0.0715, -0.024, 0.017)), Quat::from_rotation_y(x * 0.56) * Quat::from_rotation_z(-x * 0.12) * Quat::from_rotation_x(0.14));
                    const LEAF: [[f32; 2]; 13] = [[-10.0, 8.0], [-9.0, 19.0], [-2.0, 27.5], [8.0, 30.0], [16.0, 25.0], [19.0, 14.0], [17.0, 2.0], [11.5, -8.0], [6.5, -17.0], [1.0, -25.5], [-6.0, -27.5], [-10.5, -20.0], [-11.0, -6.0]];
                    let leaf = |t: f32| {
                        let n = LEAF.len();
                        let f = t.rem_euclid(1.0) * n as f32;
                        let i = f as usize % n;
                        let p = |j: usize| v3(0.0, LEAF[(i + j) % n][1], LEAF[(i + j) % n][0]);
                        crate::math::catmull(p(n - 1), p(0), p(1), p(2), f - i as f32)
                    };
                    b.with(flesh);
                    let round = 34u32;
                    // How far in, and how far off the head there.
                    // It begins behind, where it is nothing but skin.
                    // The hollow lies deep enough for the rim to hide it from there.
                    let rows = [(0.0f32, -4.0f32), (0.80, -4.4), (0.98, -2.4), (1.02, 0.6), (0.96, 3.6), (0.86, 4.2), (0.74, 0.2), (0.0, -0.8)];
                    let start = b.mesh.verts.len() as u32;
                    for (j, (r, up)) in rows.iter().enumerate() {
                        for i in 0..=round {
                            let p = leaf(i as f32 / round as f32) * *r;
                            let o = p.normalize_or(Vec3::Y);
                            let n = match j {
                                0 => v3(-x, 0.0, 0.0),
                                1 | 2 => v3(-x * 0.8, o.y * 0.5, o.z * 0.5),
                                _ => v3(x * 0.8, o.y * 0.5, o.z * 0.5),
                            }
                            .normalize();
                            b.vert(v3(x * *up, p.y, p.z) * s, n, Vec2::ZERO);
                        }
                    }
                    for j in 0..rows.len() as u32 - 1 {
                        for i in 0..round {
                            let q = start + j * (round + 1) + i;
                            // The other ear is its mirror image, and so are its faces.
                            let (r, s) = if x > 0.0 { (q + 1, q + round + 1) } else { (q + round + 1, q + 1) };
                            b.quad_idx(q, r, q + round + 2, s);
                        }
                    }
                    b.with(inside);
                    let mut stroke = |pts: &[[f32; 3]], w: &[f32]| {
                        let c: Vec<Vec3> = pts.iter().map(|p| v3(x * p[0], p[1], p[2]) * s).collect();
                        let line: Vec<Vec3> = (0..=14).map(|i| curve(&c, i as f32 / 14.0)).collect();
                        let r: Vec<f32> = (0..=14).map(|i| { let f = i as f32 / 14.0 * (w.len() - 1) as f32; let j = (f as usize).min(w.len() - 2); lerp(w[j], w[j + 1], f - j as f32) * s }).collect();
                        b.tube(&line, &r, 8, 0.22, v3(x, 0.0, 0.0), true);
                    };
                    stroke(&[[0.8, 12.0, -6.5], [1.0, 21.0, -1.0], [1.0, 23.0, 7.0], [1.0, 15.0, 13.0], [1.0, 3.0, 11.0], [0.8, -8.0, 5.0]], &[0.3, 1.9, 2.6, 2.7, 1.8, 0.3]);
                    stroke(&[[0.6, 9.0, 1.5], [0.8, 2.0, 2.0], [0.8, -6.0, 0.0], [0.6, -13.0, -4.0]], &[0.6, 4.2, 4.6, 0.8]);
                    b.pop();
                }
            }
            let from = self.mesh.verts.len();
            self.attach(HEAD, b);
            self.mesh.pen(from, 0.7);
        }

        let mut f = Field::default();
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * hs;
        f.ball(HEAD, at(SKULL), SKULL_R * hs, 0.03 * hs);
        f.ball(HEAD, at(v3(0.0, -0.034, -0.018)), r(0.066 * k.jaw, 0.062, 0.060), 0.03 * hs);
        f.ball(HEAD, at(v3(0.0, -0.086, -0.050)), r(0.024 * k.jaw, 0.023, 0.025), 0.04 * hs);
        self.occlude(&f);
        f
    }

    /// The layer of hair next to the skin, the mass of it, and the locks that grow out of that.
    pub fn hair(&mut self, k: &Hair, locks: &[Lock]) {
        let hs = self.build.head;
        let h = self.head();
        let at = |p: Vec3| h + p * hs;
        let high = |p: Vec3| 0.5 + (p.y - h.y) / hs / 0.2;
        let ball = |p: Vec3| ((p - at(SKULL)) / (SKULL_R * v3(1.0, 1.25, 1.0)).powf(2.0)).normalize_or(Vec3::Y);
        let fine = 1.0 / self.coarse;
        let mut b = Builder::new();
        if k.cap {
            let (cols, rows) = ((112.0 * fine) as u32, if k.full > 0.0 { 18u32 } else { 9 });
            // The mass is thickest over the crown and dives under the locks at the temples.
            let off = |az: f32, v: f32, el: f32| {
                let thin = k.body * (1.0 - v.powf(5.0)) + 1.2;
                let rim = lerp(8.0, 30.0, smoothstep(70.0, 20.0, az.abs()));
                let comb = (az * 0.105 + 1.0).sin() * 0.5 + (az * 0.236 + 0.4).sin() * 0.35;
                let part = -5.5 * (-((wrap_deg(az - k.part)) / 9.0).powi(2)).exp() * smoothstep(20.0, 45.0, el) * smoothstep(92.0, 74.0, el);
                thin.max((k.full + 1.6 * comb * smoothstep(84.0, 56.0, el) + if k.part != 0.0 { part } else { 0.0 }) * smoothstep(rim - 6.0, rim + 26.0, el))
            };
            let at_v = |az: f32, v: f32| {
                let el = lerp(90.0, hairline(az, k.recede), v);
                SKULL + toward(az, el) * (SKULL_R + off(az, v, el) * 0.001)
            };
            for j in 0..=rows {
                for i in 0..=cols {
                    let az = i as f32 / cols as f32 * 360.0 - 180.0;
                    let v = j as f32 / rows as f32;
                    b.with(k.mat(if k.full > 0.0 { 0.45 } else { 0.15 }));
                    b.ao = lerp(1.0, 0.75, smoothstep(0.6, 1.0, v));
                    let q = at_v(az, v);
                    let d = toward(az, lerp(90.0, hairline(az, k.recede), v));
                    let round = (d / SKULL_R).normalize();
                    let n = if k.full > 0.0 && v > 0.02 {
                        let g = (at_v(az + 1.0, v) - at_v(az - 1.0, v)).cross(at_v(az, v + 0.01) - at_v(az, v - 0.01)).normalize_or(round);
                        round.lerp(if g.dot(round) < 0.0 { -g } else { g }, 0.55).normalize_or(round)
                    } else {
                        round
                    };
                    let p = at(q);
                    b.vert(p, n, Vec2::new(az / 180.0 * 1.9, high(p)));
                    if i < cols && j < rows {
                        let q = j * (cols + 1) + i;
                        b.quad_idx(q, q + 1, q + cols + 2, q + cols + 1);
                    }
                }
            }
            b.ao = 1.0;
        }
        let mut id = 0;
        for (which, l) in locks.iter().enumerate() {
            let root = toward(l.root[0], l.root[1]);
            let tip = v3(l.tip.x, l.tip.y, -l.tip.z) * 0.001;
            let to = ((tip - SKULL) / SKULL_R).normalize();
            let rr = (root / SKULL_R).normalize();
            // Over the skull first, then freely to the tip; whatever ends where it began
            // stands on end instead.
            let far = ((tip - SKULL) / SKULL_R).length();
            let hug = smoothstep(0.35, 0.95, rr.dot(to).clamp(-1.0, 1.0).acos());
            let across = rr.cross(to).normalize_or(Vec3::X);
            let side = across * l.bend * 0.001;
            let free = (far - 1.10).max(0.0);
            let mid = |t: f32, up: f32| {
                let d = rr.lerp(to, t).normalize();
                SKULL + d * lerp(lerp(1.0, far, t), 1.0 + up / 88.0, hug) * SKULL_R
            };
            let ctrl = [SKULL + rr * (1.0 + k.body * 0.5 / 88.0) * SKULL_R, mid(0.36, l.puff) + side * 0.7, mid(0.72, l.puff * 1.05 + free * 22.0) + side, tip];
            let end = (tip - ctrl[2]).normalize_or(Vec3::NEG_Y);
            let away = (tip - SKULL).normalize_or(Vec3::Y);
            let m = l.split.max(1) as usize;
            for j in 0..m {
                id += 1;
                let r = |q: u32| hash01(which as i32, j as i32, q + 77) * 2.0 - 1.0;
                let mut c = ctrl;
                let (mut w, mut hold, mut puff) = (l.w, if l.hold > 0.0 { l.hold } else { 0.40 }, 0.0);
                if m > 1 {
                    // Strands of one tuft share its root and most of its way; none is as
                    // long or as broad as its neighbour.
                    let u = (j as f32 + 0.5) / m as f32 * 2.0 - 1.0;
                    let lat = across * (u + 0.10 * r(0)) * 0.001;
                    w = l.w * (1.42 / m as f32) * (1.0 + 0.34 * r(1));
                    hold = if l.hold > 0.0 { l.hold } else { 0.56 } + 0.05 * r(2);
                    puff = 0.0008 * r(3) + if j % 2 == 0 { 0.0009 } else { -0.0009 };
                    let long = (0.5 + 0.5 * r(4)) * l.fan.max(l.w) * 0.55 * 0.001;
                    c[0] += lat * l.w * 0.45;
                    c[1] += lat * l.w * 0.80;
                    c[2] += lat * lerp(l.w, l.fan * 0.5, 0.35);
                    c[3] += lat * l.fan * 0.5 - end * long;
                }
                c[3] += away * l.flip * 0.001;
                let n = if l.fine > 0.0 { if self.coarse > 1.2 { 12 } else { 15 } } else if self.coarse > 1.2 { 9 } else { 12 };
                // Hair combed back begins in points along the forehead.
                let start = if l.spike { 1.0 } else if l.dyed || l.hold > 0.0 || (l.tip.z < -40.0 && l.root[0].abs() < 75.0 && l.root[1] < 60.0) { 0.06 } else { 0.55 };
                let cut = Cut { w: w * 0.001 * hs, thick: w * if l.spike { 0.62 } else if k.full > 0.0 { 0.30 } else { 0.42 } * 0.001 * hs, root: start, hold, own: if k.full > 0.0 { 0.38 } else { 0.42 }, fine: l.fine, dense: lerp(1.0, 1.35, l.fine) };
                let path = |t: f32| { let p = curve(&c, t); at(p + (p - SKULL).normalize_or(Vec3::Y) * puff) };
                let ts = cut.along(n, &path);
                let pts: Vec<Vec3> = ts.iter().map(|&t| path(t)).collect();
                let outs: Vec<Vec3> = pts.iter().map(|p| ball(*p)).collect();
                let paint = |t: f32| {
                    let mut m = k.mat(if k.full > 0.0 { 0.35 + t * 0.65 } else { 0.15 + t * 0.85 });
                    if l.dyed {
                        // It begins as the rest of it does.
                        let x = smoothstep(0.16, 0.50, t);
                        m = Mat { color: m.color.lerp(hex(k.streak) * lerp(0.80, 1.05, t), x), emissive: 0.10 * x, ..m };
                    }
                    // How far along we are, for the lines the shader draws on it.
                    m.rough = 0.5 + 0.5 * t;
                    m.tint(l.tone)
                };
                blade(&mut b, &ts, &pts, &outs, cut, id, &ball, &high, &paint);
            }
        }
        let from = self.mesh.verts.len();
        self.attach(HEAD, b);
        self.mesh.pen(from, 0.85);
    }

    /// The one lock that will not lie down: it rises `h` over the crown and bows to `x`.
    pub fn cowlick(&mut self, k: &Hair, x: f32, h: f32, w: f32) {
        let hs = self.build.head;
        let c = self.head();
        let p = |a: f32, b: f32, z: f32| c + v3(a * x, 0.094 + k.full * 0.0007 + b * h, z) * hs;
        let line = [p(-0.10, 0.0, 0.010), p(-0.16, 0.62, 0.004), p(0.40, 1.06, -0.008), p(1.0, 0.58, -0.020)];
        let mut b = Builder::new();
        let cut = Cut { w: w * hs, thick: w * 0.45 * hs, root: 0.8, hold: 0.30, own: 0.42, fine: 1.0, dense: 1.0 };
        let ts = cut.along(20, &|t| curve(&line, t));
        let pts: Vec<Vec3> = ts.iter().map(|&t| curve(&line, t)).collect();
        blade(&mut b, &ts, &pts, &[Vec3::NEG_Z; 21], cut, 0, &|_| v3(0.0, 0.45, -0.89), &|_| 0.0, &|t| k.mat(0.35 + t * 0.65));
        let from = self.mesh.verts.len();
        self.attach(HEAD, b);
        self.mesh.pen(from, 0.9);
    }

    /// Cloth or leather drawn tight over the skull, `off` millimetres thick, down to `line`:
    /// degrees over the horizon for every angle from the front.
    ///
    /// The cloth is gathered at the back, `folds` millimetres deep.
    pub fn skullcap(&mut self, off: f32, folds: f32, mat: Mat, hem: (Mat, f32), line: &dyn Fn(f32) -> f32) {
        let hs = self.build.head;
        let h = self.head();
        let (cols, rows) = (96, 18);
        let az = |i: usize| i as f32 / cols as f32 * 360.0 - 180.0;
        let at = |i: usize, v: f32| {
            let (a, el) = (az(i), lerp(90.0, line(az(i)), v));
            // Every crease runs from the brow to the knot behind; how high it lies there is
            // measured round the axis from one to the other.
            let d = toward(a, el);
            let round = d.y.atan2(d.x.abs()) * 6.5 + d.x.signum() * 0.7;
            let deep = folds * smoothstep(-0.55, 0.75, d.z) * (1.0 - smoothstep(0.93, 1.0, v));
            h + over(a, el, off + deep * (round.sin() * 0.6 + (round * 1.9 + 1.0).sin() * 0.4)) * hs
        };
        let mut b = Builder::new();
        b.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=rows).map(|j| (0..=cols).map(|i| at(i, j as f32 / rows as f32)).collect()).collect();
        grid(&mut b, &net, &|p| p - h);
        b.with(hem.0);
        let edge: Vec<Vec3> = (0..=cols).map(|i| at(i, 1.0)).collect();
        b.tube(&edge, &vec![hem.1 * 0.001 * hs; cols + 1], 8, 1.0, Vec3::Y, false);
        let from = self.mesh.verts.len();
        self.attach(HEAD, b);
        self.mesh.pen(from, 0.9);
    }

    /// Hair that hangs and swings: `n` locks side by side on one chain, `w` wide in all.
    ///
    /// If it is `tied`, it starts from one point and arches that far away from the head.
    #[allow(clippy::too_many_arguments)]
    pub fn mane(&mut self, k: &Hair, from: Vec3, dir: Vec3, out: Vec3, len: f32, w: f32, n: usize, stiff: f32, tied: f32) {
        let links = 5;
        let base = self.hair_chain(from, dir, len, links, stiff);
        let hs = self.build.head;
        let h = self.head();
        let side = dir.cross(out).normalize();
        let high = |p: Vec3| 0.5 + (p.y - h.y) / hs / 0.2;
        let mut b = Builder::new();
        for layer in 0..2 {
            let m = if layer == 0 { n } else { n - 1 };
            for i in 0..m {
                let x = if m > 1 { (i as f32 + 0.5) / m as f32 * 2.0 - 1.0 } else { 0.0 };
                let l = len * [1.0, 0.88, 0.96, 0.82, 0.92][(i * 2 + layer * 2) % 5] * (1.0 - 0.10 * x * x) * if layer == 0 { 1.0 } else { 0.90 };
                let at = |t: f32| {
                    let swell = 0.62 + 0.50 * (t * 2.6).sin().max(0.0) - 0.22 * smoothstep(0.55, 1.0, t);
                    let swell = if tied > 0.0 { lerp(0.16, swell, smoothstep(0.0, 0.30, t)) } else { swell };
                    let arch = tied * (smoothstep(0.0, 0.16, t) - 0.35 * smoothstep(0.25, 0.8, t));
                    from + dir * l * t + side * x * w * swell + out * (arch + (0.012 + layer as f32 * 0.010 + 0.016 * (t * 5.0 + x).sin() * t - 0.030 * x * x * (1.0 - 0.5 * t)) * w * 6.0)
                };
                let pts: Vec<Vec3> = (0..=14).map(|j| at(1.0 - (1.0 - j as f32 / 14.0).powf(1.2))).collect();
                let outs = vec![(out + side * x * 0.5).normalize(); 15];
                let ww = w * 1.65 / m as f32;
                // It comes out from under the rest in points; a plume does not.
                let cut = Cut { w: ww, thick: ww * 0.42, root: if k.full > 0.0 { 0.10 } else { 0.7 }, hold: 0.52, own: 0.42, fine: 1.0, dense: 1.2 };
                blade(&mut b, &cut.even(14), &pts, &outs, cut, 400 + i + layer * n, &|_| (out + side * x * 0.6).normalize(), &high, &|t| k.mat(0.2 + t * 0.8));
            }
        }
        self.hang(b, base, from, dir, len, links, 0.9);
    }

    /// A braid: two rows of plump strands and a brush at the end, tied with `tie`.
    pub fn braid(&mut self, k: &Hair, from: Vec3, dir: Vec3, out: Vec3, len: f32, w: f32, tie: Mat) {
        let links = 5;
        let base = self.hair_chain(from, dir, len, links, 2.2);
        let side = dir.cross(out).normalize();
        let mut b = Builder::new();
        let n = (len * 0.80 / (w * 0.92)) as usize;
        for i in 0..n * 2 {
            let t = i as f32 / (n * 2) as f32 * 0.82;
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let r = w * lerp(1.0, 0.66, t);
            let long = (dir * 0.80 - side * s * 0.62).normalize();
            let nn = (out + side * s * 0.35).normalize();
            let c = from + dir * len * t + side * s * r * 0.34 + out * r * 0.10;
            let pts: Vec<Vec3> = (0..=6).map(|j| { let x = j as f32 / 6.0 * 2.0 - 1.0; c + long * x * r * 1.02 + nn * r * 0.30 * (1.0 - x * x) }).collect();
            let radii: Vec<f32> = (0..=6).map(|j| { let x = j as f32 / 6.0 * 2.0 - 1.0; r * 0.56 * (1.0 - x * x * 0.92).sqrt() }).collect();
            b.with(k.mat(0.25 + t * 0.5));
            b.tube(&pts, &radii, 8, 0.85, nn, true);
        }
        let e = from + dir * len * 0.82;
        b.with(tie);
        b.tube(&[e - dir * w * 0.25, e + dir * w * 0.25], &[w * 0.50, w * 0.50], 10, 0.9, out, true);
        for (i, x) in [-0.5f32, 0.5, 0.0].into_iter().enumerate() {
            let pts: Vec<Vec3> = (0..=7).map(|j| { let t = j as f32 / 7.0; e + dir * len * 0.22 * t * (1.0 - 0.15 * x.abs()) + side * x * w * (0.35 + 1.1 * (t * 2.4).sin()) }).collect();
            let cut = Cut { w: w * 0.52, thick: w * 0.36, root: 0.6, hold: 0.36, own: 0.42, fine: 0.0, dense: 1.0 };
            blade(&mut b, &cut.even(7), &pts, &[(out + side * x).normalize(); 8], cut, 430 + i, &|_| out, &|_| 0.0, &|t| k.mat(0.6 + 0.4 * t));
        }
        self.hang(b, base, from, dir, len, links, 0.8);
    }

    fn hair_chain(&mut self, from: Vec3, dir: Vec3, len: f32, links: usize, stiff: f32) -> u8 {
        let pts: Vec<Vec3> = (0..=links).map(|i| from + dir * len * i as f32 / links as f32).collect();
        self.rig.chains.push(Chain { parent: HEAD, pts, stiff, drag: 2.2, gravity: 0.9, wind: 0.35, keep: Keep::Back(0.012), swing: 0.9, next: None });
        self.rig.chain_base(self.rig.chains.len() - 1)
    }

    /// Binds whatever was modelled along a chain to its links.
    #[allow(clippy::too_many_arguments)]
    fn hang(&mut self, b: Builder, base: u8, from: Vec3, dir: Vec3, len: f32, links: usize, pen: f32) {
        let mut out = b.finish().rigid(HEAD);
        for v in &mut out.verts {
            let x = (Vec3::from(v.v.pos) - from).dot(dir) / len * links as f32;
            let t = (x - 0.5).clamp(0.0, links as f32 - 1.0);
            let k = (t as usize).min(links - 1);
            let y = smoothstep(0.0, 1.0, t - k as f32);
            let held = 1.0 - smoothstep(-0.1, 0.9, x);
            let q = (k + 1).min(links - 1);
            let mut w = vec![(HEAD, held), (base + k as u8, (1.0 - held) * (1.0 - y))];
            if q != k && y > 0.0 {
                w.push((base + q as u8, (1.0 - held) * y));
            }
            w.retain(|e| e.1 > 0.004);
            w.sort_by(|a, b| b.1.total_cmp(&a.1));
            (v.joints, v.weights) = pack_weights(&w);
        }
        let start = self.mesh.verts.len();
        self.mesh.append(out);
        self.mesh.pen(start, pen);
    }

    /// A full beard: one mass from ear to ear, as thin as the skin where it begins, `len`
    /// millimetres longer than the chin, with single strands only along its lower edge.
    pub fn beard(&mut self, k: &Hair, face: &Face, len: f32) {
        let hs = self.build.head;
        let h = self.head();
        // Where it begins, in millimetres over the middle of the head, for every angle from the
        // front: under the lip, round the corner of the mouth and up to the ear.
        let m = face.mouth[0];
        let line = [(0.0, m - 7.5), (0.20, m - 6.5), (0.36, m - 0.5), (0.60, m + 14.0), (0.95, m * 0.62), (1.28, m * 0.36), (1.60, -2.0)];
        const WIDE: f32 = 1.60;
        // One that is trimmed every morning lies close, and no strand sticks out of it.
        let trimmed = len < 12.0;
        let full = if trimmed { 0.0050 } else { 0.0125 };
        const EDGE: f32 = 13.4;
        let top = |a: f32| {
            let i = (0..line.len() - 1).rev().find(|&i| line[i].0 <= a).unwrap_or(0);
            let (p, q) = (line[i], line[i + 1]);
            let y = 0.001 * lerp(p.1, q.1, smoothstep(p.0, q.0, a) * 0.5 + saturate((a - p.0) / (q.0 - p.0)) * 0.5);
            let (mut lo, mut hi) = (4.0, EDGE - 0.4);
            for _ in 0..10 {
                let t = (lo + hi) * 0.5;
                if surface(face, t, a).y > y { lo = t } else { hi = t }
            }
            // It grows in points, and most of all on the cheeks.
            lo + 0.26 * ((a * 6.2 + 0.4).fract() - 0.5).abs() * smoothstep(0.40, 0.75, a) * (1.0 - smoothstep(1.30, 1.55, a))
        };
        let teeth = 11.0;
        let long = |a: f32| {
            let x = a.abs() / WIDE;
            let t = (a / WIDE * 0.5 + 0.5) * teeth;
            let point = 1.0 - ((t - t.floor()) * 2.0 - 1.0).abs();
            let own = [1.0, 0.86, 1.08, 0.92, 1.02][t.floor().max(0.0) as usize % 5];
            len * 0.001 * lerp(1.0, 0.07, smoothstep(0.05, 0.95, x)) * own + (0.004 + len * 0.00016) * (point - 0.5) * (1.0 - 0.7 * x)
        };
        // `v` runs down over the jaw first, then freely; `off` from the inner side to the outer.
        let at = |a: f32, v: f32, off: f32| {
            let q = (v / 0.42).min(1.0);
            let s = ((v - 0.42) / 0.58).max(0.0);
            let skin = surface(face, lerp(top(a.abs()), EDGE, q), a);
            let o = v3(a.sin(), -0.30 * smoothstep(0.3, 1.0, q) * (1.0 - s), -a.cos()).normalize();
            let mut p = skin + v3(0.0, -long(a) * s, 0.0);
            p.x *= 1.0 - 0.42 * s * s;
            p.z -= 0.010 * s * (a.cos().max(0.0)) * len * 0.01;
            let thick = full * smoothstep(0.0, 0.55, q) * (1.0 - s.powf(1.6)) * lerp(1.0, 0.55, saturate(a.abs() / WIDE));
            p + o * (0.0012 + thick * off + 0.0045 * smoothstep(0.0, 0.5, q) * (1.0 - 0.5 * s))
        };
        let mut b = Builder::new();
        let (cols, rows) = (120, 13);
        for inner in [false, true] {
            let net: Vec<Vec<Vec3>> = (0..=rows).map(|j| (0..=cols).map(|i| h + at((i as f32 / cols as f32 * 2.0 - 1.0) * WIDE, j as f32 / rows as f32, if inner { -0.25 } else { 1.0 }) * hs).collect()).collect();
            b.with(k.mat(if inner { 0.0 } else { 0.35 }));
            grid(&mut b, &net, &|p| { let d = v3(p.x - h.x, 0.0, p.z - h.z - 0.02); if inner { -d } else { d } });
        }
        // Colour from the roots to the ends, and no ring of light on it.
        let n = b.mesh.verts.len();
        for (i, v) in b.mesh.verts.iter_mut().enumerate() {
            let row = (i % (n / 2)) / (cols + 1);
            v.uv = [0.0, 0.0];
            v.color = k.mat(0.10 + 0.75 * row as f32 / rows as f32).pack_color(if i < n / 2 { 1.0 } else { 0.5 });
        }
        // Strands that lie on it, pointed at both ends.
        for (i, (a, from, w)) in [(-1.02f32, 0.30f32, 9.0f32), (-0.62, 0.42, 12.0), (-0.24, 0.46, 13.0), (0.10, 0.36, 12.0), (0.44, 0.48, 13.0), (0.84, 0.34, 10.0)].into_iter().enumerate().filter(|_| !trimmed) {
            let more = [1.06, 1.14, 1.08, 1.18, 1.10, 1.05][i];
            let pts: Vec<Vec3> = (0..=10).map(|j| { let t = j as f32 / 10.0; let v = lerp(from, 1.0, t); h + (at(a * (1.0 - 0.10 * t), v, 1.0) + v3(0.0, -long(a) * (more - 1.0) * t * t, 0.0) + v3(a.sin(), 0.0, -a.cos()) * 0.0030 * (t * PI).sin()) * hs }).collect();
            let o = v3(a.sin(), 0.12, -a.cos()).normalize();
            let cut = Cut { w: w * 0.001 * hs, thick: w * 0.00030 * hs, root: 0.04, hold: 0.36, own: 0.42, fine: 0.0, dense: 1.0 };
            blade(&mut b, &cut.even(10), &pts, &[o; 11], cut, 0, &|_| o, &|_| 0.0, &|t| k.mat(0.35 + t * 0.65));
        }
        let from = self.mesh.verts.len();
        self.attach(HEAD, b);
        self.mesh.pen(from, 0.9);
    }

    /// Two pointed halves over the mouth.
    pub fn moustache(&mut self, k: &Hair, looks: &Face, face: &Field, len: f32, w: f32, droop: f32) {
        let hs = self.build.head;
        let h = self.head();
        let mut b = Builder::new();
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let pts: Vec<Vec3> = (0..=16)
                .map(|j| {
                    let t = j as f32 / 16.0;
                    let y = lerp(looks.tip, looks.mouth[0], 0.56) * 0.001 - droop * 0.001 * t.powf(1.6) + 0.013 * smoothstep(0.55, 1.0, t) * (1.0 - droop * 0.06).max(0.0);
                    let (p, n) = crate::tailor::project(face, h + v3(x * (0.001 + len * 0.001 * t), y, -0.105) * hs);
                    p + n * (0.0012 + w * (0.00040 + 0.00036 * (t * PI).sin())) * hs
                })
                .collect();
            let n = v3(x * 0.25, 0.1, -1.0).normalize();
            let cut = Cut { w: w * 0.001 * hs, thick: w * 0.00065 * hs, root: 0.62, hold: 0.44, own: 0.42, fine: 0.0, dense: 1.0 };
            blade(&mut b, &cut.even(16), &pts, &[n; 17], cut, 440 + i, &|_| n, &|_| 0.0, &|t| k.mat(0.3 + t * 0.5));
        }
        let from = self.mesh.verts.len();
        self.attach(HEAD, b);
        self.mesh.pen(from, 0.8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_head_is_smooth_and_closed_at_the_crown() {
        let k = Face::default();
        let top = surface(&k, 0.0, 0.0);
        for i in 0..12 {
            assert!(surface(&k, 0.0, i as f32 * 0.5).distance(top) < 1e-5);
        }
        // Neighbouring points stay neighbours.
        for j in 1..160 {
            for i in 0..90 {
                let (t, a) = (j as f32 * 0.1, i as f32 / 90.0 * TAU - PI);
                assert!(surface(&k, t, a).distance(surface(&k, t + 0.05, a)) < 0.012, "{t} {a}");
                assert!(surface(&k, t, a).distance(surface(&k, t, a + 0.035)) < 0.012, "{t} {a}");
            }
        }
        // The nose sticks out, the chin is the lowest point.
        assert!(front(0.0, -12.0) > 70.0);
        assert!(surface(&k, 8.5, 0.0).z < -0.085);
        // Nothing of it shows through the hair.
        for i in 0..90 {
            let p = surface(&k, 3.2, i as f32 / 90.0 * TAU);
            assert!(((p - SKULL) / SKULL_R).length() < 1.03);
        }
    }
}
