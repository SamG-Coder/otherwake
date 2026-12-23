//! Everyone who would rather fight: goblins, the sleepless guard and their king.

use crate::body::*;
use crate::cast::{apron, arms, belt, gold, legs, palms, skirt, sole, top, Top};
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

// ---------------------------------------------------------------- Goblins

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    /// Kitchen. Brought the pot.
    Cutter,
    /// Lookout. Brought a feather.
    Prodder,
    /// Runs the pit, and has the helmet to prove it.
    Foreman,
}

fn ivory() -> Mat {
    Mat::hex(0xefe2bc, layer::NONE, 0.5)
}

/// A mouth full of teeth that do not quite fit, `n` in the upper row.
fn grin(b: &mut Body, k: &Face, y: f32, w: f32, h: f32, n: usize, line: u32) {
    let (hs, c) = (b.build.head, b.head());
    let at = |x: f32, y: f32, off: f32| {
        let (p, nn) = skin_at(k, x, y);
        c + (p + nn * off) * hs
    };
    let lip = |u: f32| y + 0.36 * w * u * u;
    let gape = |u: f32| h * (1.0 - u * u).max(0.0).powf(0.6);
    let mut m = Builder::new();
    m.with(Mat::hex(0x5a121c, layer::NONE, 0.9));
    let cols = n * 2;
    let rows: Vec<Vec<Vec3>> = (0..=3).map(|j| (0..=cols).map(|i| { let u = i as f32 / cols as f32 * 2.0 - 1.0; at(u * w, lip(u) - gape(u) * j as f32 / 3.0, 0.0018) }).collect()).collect();
    grid(&mut m, &rows, &|_| Vec3::NEG_Z);
    m.with(ivory());
    let mut tooth = |a: Vec3, b: Vec3, tip: Vec3| if (b - a).cross(tip - a).z < 0.0 { m.tri3(a, b, tip) } else { m.tri3(b, a, tip) };
    let edge = |i: usize| i as f32 / n as f32 * 2.0 - 1.0;
    for i in 0..n {
        let (u0, u1) = (edge(i), edge(i + 1));
        let um = (u0 + u1) * 0.5;
        tooth(at(u0 * w, lip(u0), 0.0050), at(u1 * w, lip(u1), 0.0050), at(um * w, lip(um) - gape(um) * [0.70, 0.56, 0.64][i % 3], 0.0060));
        if i + 1 < n {
            let u2 = (edge(i + 1) + edge(i + 2)) * 0.5;
            tooth(at(um * w, lip(um) - gape(um), 0.0034), at(u2 * w, lip(u2) - gape(u2), 0.0034), at(u1 * w, lip(u1) - gape(u1) * [0.40, 0.52][i % 2], 0.0044));
        }
    }
    m.with(Mat::hex(line, layer::NONE, 0.9));
    let mut rim: Vec<Vec3> = (0..=cols).map(|i| { let u = i as f32 / cols as f32 * 2.0 - 1.0; at(u * w * 1.06, lip(u), 0.0030) }).collect();
    rim.extend((1..cols).rev().map(|i| { let u = i as f32 / cols as f32 * 2.0 - 1.0; at(u * w, lip(u) - gape(u), 0.0030) }));
    rim.push(rim[0]);
    m.tube(&rim, &vec![0.0021 * hs; rim.len()], 5, 1.0, Vec3::NEG_Z, false);
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);
}

/// Stripes of paint or old scars: from, to, half width; metres on a head of size one.
fn paint(b: &mut Body, k: &Face, lines: &[(Vec2, Vec2, f32)], c: u32) {
    let (hs, h) = (b.build.head, b.head());
    let mut m = Builder::new();
    m.with(skin(c));
    for &(p, q, w) in lines {
        let side = (q - p).perp().normalize() * w;
        let rows: Vec<Vec<Vec3>> = [-1.0f32, 0.0, 1.0]
            .iter()
            .map(|s| (0..=6).map(|i| { let t = i as f32 / 6.0; let e = (t * PI).sin().max(0.0).powf(0.5) * 0.85 + 0.15; let x = p.lerp(q, t) + side * *s * e; let (a, n) = skin_at(k, x.x, x.y); h + (a + n * 0.0012) * hs }).collect())
            .collect();
        grid(&mut m, &rows, &|_| Vec3::NEG_Z);
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);
}

/// A cooking pot, worn upside down. It has been hit before.
fn pot(b: &mut Body) {
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_x(0.16) * Quat::from_rotation_z(0.10), c + v3(0.0, 0.036, 0.010) * hs));
    let shape = [(0.1035f32, 0.0f32), (0.1010, 0.008), (0.1000, 0.030), (0.0995, 0.054), (0.0980, 0.076), (0.0935, 0.093), (0.0820, 0.104), (0.0600, 0.1085), (0.0300, 0.1100), (0.0, 0.1105)];
    // Angle, height, reach and depth of every knock.
    let dents = [(2.55f32, 0.056f32, 0.030f32, 0.017f32), (3.75, 0.066, 0.024, 0.012), (0.9, 0.040, 0.030, 0.014), (5.2, 0.060, 0.022, 0.010)];
    let at = |a: f32, r: f32, y: f32| {
        let hit: f32 = dents.iter().map(|&(da, dy, w, d)| { let q = (a - da) * 0.1; d * (-(q * q + (y - dy) * (y - dy)) / (w * w)).exp() }).sum();
        v3(a.sin() * (r - hit) * 0.96, y, a.cos() * (r - hit) * 1.05)
    };
    let net = |g: f32| -> Vec<Vec<Vec3>> { shape.iter().map(|&(r, y)| (0..=44).map(|i| at(i as f32 / 44.0 * TAU, (r - g).max(0.0), y - g * 0.5)).collect()).collect() };
    let iron = steel(0x7d8088, 0.46);
    m.with(iron);
    grid(&mut m, &net(0.0), &|p| p - v3(0.0, 0.03, 0.0));
    m.with(iron.tint(0.3));
    grid(&mut m, &net(0.004), &|p| v3(0.0, 0.03, 0.0) - p);
    m.with(steel(0xa9adb6, 0.38));
    let rim: Vec<Vec3> = (0..=44).map(|i| at(i as f32 / 44.0 * TAU, 0.1040, 0.0)).collect();
    m.tube(&rim, &[0.0052; 45], 7, 1.0, Vec3::Y, false);
    // The handle, over the left ear, and the two rivets it hangs by.
    m.beam(v3(-0.066, 0.016, 0.074), v3(-0.170, 0.052, 0.190), 0.024, 0.0075, Vec3::Y, 0.002);
    let ring: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; v3(-0.178, 0.055, 0.199) + (v3(-0.67, 0.23, 0.74) * a.cos() + v3(0.74, 0.0, 0.67) * a.sin()) * 0.014 }).collect();
    m.tube(&ring, &[0.0038; 15], 6, 1.0, Vec3::Y, false);
    for y in [0.010f32, 0.026] {
        m.at(at(TAU * 0.885, 0.1015, y), Quat::IDENTITY);
        m.blob(1, |d| d * 0.0058);
        m.pop();
    }
    m.pop();
    b.attach(HEAD, m);
}

/// Yellow helmet with a brim, a ridge and a lamp.
fn hard_hat(b: &mut Body) {
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_x(0.10), c + v3(0.0, 0.040, 0.012) * hs));
    let shell = Mat::hex(0xe8a81e, layer::NONE, 0.55);
    let r = v3(0.098, 0.086, 0.116);
    let dome = |g: f32| -> Vec<Vec<Vec3>> {
        (0..=10)
            .map(|j| {
                let e = j as f32 / 10.0 * PI * 0.5;
                (0..=48)
                    .map(|i| {
                        let a = i as f32 / 48.0 * TAU;
                        let p = v3(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos());
                        // Three ribs run over the top.
                        let rib = [0.0f32, 0.042, -0.042].iter().map(|x| (-((p.x * r.x - x) / 0.0075).powi(2)).exp()).fold(0.0, f32::max) * smoothstep(0.10, 0.45, e);
                        p * (r + 0.0075 * rib - g)
                    })
                    .collect()
            })
            .collect()
    };
    m.with(shell);
    grid(&mut m, &dome(0.0), &|p| p);
    m.with(shell.tint(0.25));
    grid(&mut m, &dome(0.005), &|p| -p);
    let brim = |t: f32, dy: f32| -> Vec<Vec3> {
        (0..=48)
            .map(|i| {
                let a = i as f32 / 48.0 * TAU;
                let out = lerp(0.016, 0.062, smoothstep(0.35, 1.0, a.cos())) * t;
                v3(a.sin() * (r.x + out), dy - 0.20 * out * smoothstep(0.0, 1.0, a.cos()), -a.cos() * (r.z + out))
            })
            .collect()
    };
    m.with(shell);
    grid(&mut m, &[brim(-0.05, 0.004), brim(0.5, 0.004), brim(1.0, 0.002)], &|_| Vec3::Y);
    m.with(shell.tint(0.4));
    grid(&mut m, &[brim(-0.05, -0.003), brim(0.5, -0.003), brim(1.0, -0.002)], &|_| Vec3::NEG_Y);
    m.with(shell.tint(0.82));
    m.tube(&brim(1.0, 0.0), &[0.0042; 49], 6, 1.0, Vec3::Y, false);
    // The strap that holds the lamp, and the lamp.
    m.with(leather(0x4a3222));
    let strap: Vec<Vec3> = (0..=48).map(|i| { let a = i as f32 / 48.0 * TAU; v3(a.sin() * 0.0965, 0.026, -a.cos() * 0.1145) }).collect();
    m.tube(&strap, &[0.0110; 49], 6, 0.4, Vec3::Y, false);
    m.at(v3(0.0, 0.034, -0.112), Quat::from_rotation_x(-PI * 0.5 + 0.12));
    m.with(steel(0xc08a3a, 0.35));
    m.lathe(&[(0.016, -0.010), (0.024, 0.000), (0.026, 0.020), (0.029, 0.027), (0.028, 0.031), (0.022, 0.029)], 18, true);
    m.with(Mat::glow(0xffd884, 2.6));
    m.disc(0.0285, 0.0225, 18, true);
    m.pop();
    m.pop();
    b.attach(HEAD, m);
}

/// Fur or feathers laid round the neck: rows of clumps, the lowest first. Each row is how many,
/// how far out, how high, how long and how broad they are, and how much they hang.
pub fn mantle(b: &mut Body, on: &Field, k: f32, rows: &[(usize, f32, f32, f32, f32, f32)], colors: &[u32]) {
    let n = b.j(NECK);
    let mut fur = Builder::new();
    let mut g = Rng::new(17);
    for (row, &(count, rr, dy, len, w, hang)) in rows.iter().enumerate() {
        for i in 0..count {
            let a = lerp(-2.50, 2.50, (i as f32 + 0.5 * (row % 2) as f32 + 0.25) / count as f32) + g.s() * 0.03;
            let wide = a.sin().abs();
            // Over the shoulder plates it lies high, on the chest it runs down.
            let p = n + v3(a.sin() * rr * 1.16, dy + 0.058 * wide * wide, a.cos() * rr * 0.92 + 0.012) * k;
            let (s, nn) = project(on, p - v3(0.0, 0.02, 0.0));
            let base = if wide < 0.62 && s.distance(p) < 0.09 { s + nn * 0.006 } else { p };
            let out = v3(a.sin(), 0.0, a.cos());
            let d = out * 0.72 - Vec3::Y * hang + v3(g.s(), g.s(), g.s()) * 0.14;
            let up = (Vec3::Y * 0.8 + out * 0.6).normalize();
            fur.with(cloth(colors[(row + (g.f() * 1.4) as usize).min(colors.len() - 1)]));
            fur.tuft(base - d.normalize() * 0.02, d, up, len * k * g.range(0.85, 1.15), w * k, -0.16);
        }
    }
    b.attach(CHEST, fur);
}

pub fn goblin(job: Job) -> Body {
    let boss = job == Job::Foreman;
    let mut b = Body::new(match job {
        Job::Cutter => Build { leg: 0.62, torso: 0.74, arm: 1.16, shoulders: 0.80, hips: 0.88, head: 1.78, low: 0.030, bulk: 0.80, scale: 0.80 },
        Job::Prodder => Build { leg: 0.76, torso: 0.78, arm: 1.18, shoulders: 0.70, hips: 0.76, head: 1.62, low: 0.040, bulk: 0.64, scale: 0.82 },
        Job::Foreman => Build { leg: 0.66, torso: 0.98, arm: 1.22, shoulders: 1.12, hips: 1.10, head: 1.36, low: 0.012, bulk: 1.24, scale: 0.80 },
    });
    b.coarse *= 1.2;
    let green = [0x86b03c, 0xa3b548, 0x5d9440][job as usize];
    let k = b.build.bulk;
    let (n, h) = (b.j(NECK), b.j(HIPS));

    // ---- Skin, and what is worn next to it
    let mut chest = top(&b, &Top { g: 0.004, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    if boss {
        // Paid in stew.
        chest.ball(SPINE, b.j(SPINE) + v3(0.0, 0.010, -0.040) * k, v3(0.128, 0.120, 0.104) * k, 0.06);
    }
    let shins = legs(&b, 0.0);
    let bare = arms(&b, 0.0);
    let mut feet = Field::default();
    b.feet(&mut feet, 0.006, 0.0);
    let fk = k.sqrt();
    for s in 0..2 {
        let t = b.j(TOE[s]);
        for i in -1..=1 {
            let x = i as f32 * 0.027 * fk;
            feet.limb(TOE[s], v3(t.x + x * 0.8, 0.026, t.z - 0.045), v3(t.x + x * 1.25, 0.019, t.z - (0.108 - 0.010 * (i * i) as f32) * fk), 0.019 * fk, 0.016 * fk, 0.008);
        }
    }
    let knee = b.j(SHIN[0]).y;
    let mut shorts = legs(&b, 0.012);
    shorts.carve_block(v3(0.0, knee + 0.035 - 0.5, 0.0), v3(1.0, 0.5, 1.0), Quat::IDENTITY, 0.004);
    let mut vest = top(&b, &Top { g: if boss { 0.026 } else { 0.018 }, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    if boss {
        vest.ball(SPINE, b.j(SPINE) + v3(0.0, 0.010, -0.040) * k, v3(0.128, 0.120, 0.104) * k + 0.024, 0.06);
        vest.carve_block(v3(0.0, (h.y + n.y) * 0.5, -0.30), v3(0.082, 0.6, 0.25), Quat::IDENTITY, 0.010);
    }
    for f in [&chest, &shins, &shorts] {
        b.occlude(f);
    }

    // ---- A face only a mother could love, and she had eleven others
    let face = Face {
        iris: if boss { [0xd83a10, 0xffb040] } else { [0xd89000, 0xfff060] },
        line: 0x1e2a0c,
        skin: green,
        lips: 0x4f6a24,
        jaw: if boss { 1.24 } else { 1.20 },
        chin: if boss { 1.0 } else { 0.92 },
        nose: 0.0,
        ear: [2.05, 2.25, 1.75][job as usize],
        inner: Some(0xd07a4a),
        slit: 1.0,
        soft: 0.45,
        tilt: 0.36,
        lash: 0.30,
        flick: 0.06,
        eye: if boss { [36.0, -7.0, 20.0, 12.5] } else { [37.0, -9.0, 23.0, 17.0] },
        pupil: 0.74,
        brow: if boss { [13.0, 26.0, 11.0, 0.50, 0.03] } else { [18.0, 24.0, 8.0, 0.44, 0.05] },
        mouth: [-64.0, 1.0, 0.0, 0.0],
        glow: 0.35,
        ..Face::default()
    };
    b.face(&face);
    let (w, gape) = if boss { (0.047, 0.026) } else { (0.049, 0.025) };
    grin(&mut b, &face, -0.0600 * face.chin, w, gape, if boss { 6 } else { 8 }, 0x26340e);
    let hs = b.build.head;
    let c = b.head();
    let q = |x: f32, y: f32, z: f32| c + v3(x, y, z) * hs;
    // A nose to be proud of.
    let mut m = Builder::new();
    m.with(skin(hex_mix(green, 0xd08a50, 0.10)));
    let long = [1.0f32, 1.18, 0.86][job as usize];
    let line = [q(0.0, 0.004, -0.068), q(0.0, -0.012, -0.072 - 0.024 * long), q(0.0, -0.030, -0.072 - 0.050 * long), q(0.0, -0.050, -0.072 - 0.056 * long), q(0.0, -0.060, -0.072 - 0.044 * long)];
    let nose: Vec<Vec3> = (0..=14).map(|i| curve(&line, i as f32 / 14.0)).collect();
    let radii: Vec<f32> = (0..=14).map(|i| { let t = i as f32 / 14.0; lerp(0.0075, 0.0165, smoothstep(0.0, 0.62, t)) * (1.0 - smoothstep(0.66, 1.06, t)).max(0.02).sqrt() * hs * if boss { 1.2 } else { 1.0 } }).collect();
    m.tube(&nose, &radii, 12, 1.0, Vec3::X, true);
    for x in [-1.0f32, 1.0] {
        m.at(q(x * 0.0135, -0.038, -0.086), Quat::IDENTITY);
        m.blob(2, |d| d * v3(0.0105, 0.0095, 0.0125) * hs);
        m.pop();
    }
    // Tusks, from below.
    m.with(ivory());
    let t = if boss { 1.5 } else { 1.0 };
    for x in [-1.0f32, 1.0] {
        m.tube(&[q(x * 0.034, -0.076, -0.070), q(x * 0.040, -0.066, -0.084), q(x * 0.043, -0.066 + 0.024 * t, -0.084)], &[0.0085 * hs, 0.0068 * hs * t.sqrt(), 0.0005], 8, 1.0, Vec3::X, true);
    }
    // Brass in the ears.
    m.with(gold());
    for x in if boss { vec![-1.0f32, 1.0] } else { vec![1.0] } {
        let e = q(x * 0.112, -0.004, 0.036);
        let hoop: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; e + v3(0.0, a.cos() * 0.019 - 0.017, a.sin() * 0.019) * hs }).collect();
        m.tube(&hoop, &[0.0036 * hs; 15], 6, 1.0, Vec3::X, false);
    }
    b.attach(HEAD, m);
    let hair = Hair { root: 0x1c1712, tip: 0x4a3524, cap: false, ..Hair::default() };

    // ---- Dressed for work
    let g = |_: Vec3, _: Vec3| skin(green);
    let folds = b.creases(0.0060);
    b.wear(&shins, 0.0150, 0.03, &g);
    b.wear(&bare, 0.0130, 0.03, &g);
    match job {
        Job::Cutter => {
            pot(&mut b);
            b.hair(&hair, &pointed(tufts(back(6, [106.0, 254.0], 14.0, -62.0, 92.0, 15.0, 6.0), 2, 18.0)));
            b.wear_folded(&vest, 0.0135, 0.045, Some(&folds), &|_, _| leather(0x6b3f24));
            b.wear_folded(&shorts, 0.0140, 0.04, Some(&folds), &|_, _| cloth(0x4a4238));
            let mut under = vest.clone();
            under.prims.extend(shorts.prims.iter().filter(|p| p.bone == HIPS));
            let bib = b.j(CHEST).y + 0.075 - h.y;
            apron(&mut b, &under, bib, 0.215, (0.62, 1.15), cloth(0xe2d2a6), cloth(0xa87a48), (48, 56), |u, v| {
                // A pocket, and what the soup did.
                let (x, y) = ((u - 0.5).abs(), v - 0.60);
                let stitch = x < 0.21 && y.abs() < 0.085 && (x > 0.185 || y > 0.065 || y.abs() > 0.062 && y < 0.0);
                let soup = |cu: f32, cv: f32, r: f32| { let (a, b) = ((u - cu) * 0.9, (v - cv) * 1.25); let t = b.atan2(a); (a * a + b * b).sqrt() < r * (1.0 + 0.22 * (t * 5.0 + cu * 9.0).sin()) };
                if stitch { 0.42 } else if soup(0.27, 0.30, 0.070) || soup(0.70, 0.86, 0.085) || soup(0.36, 0.36, 0.026) || soup(0.60, 0.79, 0.022) { 0.66 } else { 1.0 }
            }, &[]);
            // Neck straps, a pocket with a spoon in it, a patch.
            let mut m = Builder::new();
            m.with(cloth(0xa87a48));
            for x in [-1.0f32, 1.0] {
                let line: Vec<Vec3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        let (p, nn) = project(&vest, v3(x * lerp(0.092, 0.052, t) * k.sqrt(), lerp(h.y + bib - 0.006, n.y + 0.006, t), -0.25));
                        p + nn * 0.010
                    })
                    .collect();
                m.tube(&line, &[0.0110; 9], 6, 0.35, Vec3::NEG_Z, false);
            }
            b.lay(&vest, m);
            belt(&mut b, &under, 0.040, 0.034, cloth(0x9c3226), None);
        }
        Job::Prodder => {
            // Hair straight up, and a feather that cost somebody a bird.
            let brush = Hair { root: 0x7a2412, tip: 0xf0702c, ..hair };
            b.hair(&brush, &pointed(tufts(back(5, [118.0, 242.0], 18.0, -66.0, 92.0, 14.0, 7.0), 2, 18.0)));
            let mut m = Builder::new();
            for (i, (el, len, lean)) in [(48.0f32, 0.070f32, 0.55f32), (62.0, 0.098, 0.42), (77.0, 0.118, 0.40), (93.0, 0.124, 0.44), (109.0, 0.118, 0.50), (126.0, 0.100, 0.62), (143.0, 0.076, 0.75)].into_iter().enumerate() {
                let root = over(0.0, el, -4.0);
                let up = v3(0.0, el.to_radians().sin(), -el.to_radians().cos());
                let back = v3(0.0, el.to_radians().cos(), el.to_radians().sin());
                let sway = v3([0.10f32, -0.08, 0.05, -0.10, 0.08, -0.05, 0.0][i], 0.0, 0.0);
                for (side, tone) in [(-1.0f32, 0.55f32), (1.0, 0.85)] {
                    m.with(brush.mat(tone));
                    m.tuft(c + root * hs, up + back * lean + sway + Vec3::X * side * 0.16, v3(side, 0.12, 0.0), len * hs, 0.021 * hs, 0.0);
                }
            }
            let red = cloth(0xb8322a);
            m.with(red);
            let band: Vec<Vec3> = (0..=40).map(|i| { let a = i as f32 / 40.0 * 360.0 - 180.0; c + over(a, lerp(2.0, 26.0, smoothstep(150.0, 30.0, a.abs())), 4.0) * hs }).collect();
            m.tube(&band, &[0.0125 * hs; 41], 7, 0.42, Vec3::Y, false);
            let (root, dir, out) = (q(-0.066, 0.052, 0.052), v3(-0.34, 1.0, 0.30).normalize(), v3(-0.15, 0.1, 1.0).normalize());
            m.with(cloth(0xf2ead6));
            m.tuft(root, dir, out, 0.33, 0.034, 0.34);
            m.with(cloth(0xd8402c));
            m.tuft(root + dir * 0.155 + out * 0.024, dir + out * 0.34, out - dir * 0.34, 0.190, 0.034, 0.10);
            m.with(cloth(0x2f6f8a));
            m.tuft(q(-0.074, 0.046, 0.040), v3(-0.62, 0.90, 0.36), out, 0.18, 0.022, 0.30);
            b.attach(HEAD, m);
            for x in [-1.0f32, 1.0] {
                b.ribbon(HEAD, q(x * 0.014, 0.004, 0.104), v3(x * 0.42, -0.72, 0.55).normalize(), v3(0.8, x * 0.3, -0.3).normalize(), 0.24, (0.026, 0.040), 3, red, 1.6);
            }
            let s = |x: f32, y: f32| Vec2::new(x, y);
            paint(&mut b, &face, &[(s(0.040, -0.034), s(0.069, -0.028), 0.0040), (s(0.040, -0.045), s(0.065, -0.041), 0.0036), (s(-0.040, -0.034), s(-0.069, -0.028), 0.0040), (s(-0.040, -0.045), s(-0.065, -0.041), 0.0036)], 0xe2542c);
            b.wear(&chest, 0.0135, 0.045, &g);
            // Strap, and a string of other people's teeth.
            let strap = |z: f32| -> Vec<Vec3> { (0..=18).map(|i| { let t = i as f32 / 18.0; v3(lerp(-0.080, 0.105, t) * k.sqrt(), lerp(n.y - 0.02, h.y + 0.05, t), z) }).collect() };
            b.band(&chest, &strap(-0.16), 0.030, 0.005, 0.001, leather(0x6b3f24));
            b.band(&chest, &strap(0.16), 0.030, 0.005, 0.001, leather(0x6b3f24));
            let mut m = Builder::new();
            let string: Vec<(Vec3, Vec3)> = (0..=24).map(|i| { let a = (i as f32 / 24.0 - 0.5) * 3.9; project(&chest, n + v3(a.sin() * 0.085, -0.050 - 0.040 * a.cos(), -a.cos() * 0.110) * k.sqrt()) }).collect();
            m.with(leather(0x3a2a1c));
            m.tube(&string.iter().map(|p| p.0 + p.1 * 0.006).collect::<Vec<_>>(), &[0.0032; 25], 5, 1.0, Vec3::Y, false);
            m.with(ivory());
            for i in (6..=18).step_by(2) {
                let (p, nn) = string[i];
                m.tuft(p + nn * 0.008, v3(0.0, -1.0, 0.0) + nn * 0.2, nn, 0.036 + 0.010 * ((i / 2) % 2) as f32, 0.0085, 0.0);
            }
            b.lay(&chest, m);
            b.skirt(&Skirt { from: 0.0, to: 1.0, top: 0.026, hem: 0.31, r0: Vec2::new(0.128, 0.108), r1: Vec2::new(0.190, 0.176), folds: 1.2, cols: 40, strings: 12, links: 4, wrap: true, clear: 0.0, stiff: 4.5, wind: 0.5, outside: leather(0x7a4a2a), inside: leather(0x3a2416), trim: None, rag: 0.095, cords: vec![] });
            belt(&mut b, &chest, 0.040, 0.042, leather(0x33241a), Some(ivory()));
            for s in 0..2 {
                wraps(&mut b, &bare, s, cloth(0xc9b088));
            }
        }
        Job::Foreman => {
            hard_hat(&mut b);
            b.hair(&hair, &pointed(tufts(back(6, [108.0, 252.0], 10.0, -72.0, 94.0, 16.0, 7.0), 2, 20.0)));
            let s = |x: f32, y: f32| Vec2::new(x, y);
            paint(&mut b, &face, &[(s(0.020, 0.030), s(0.060, -0.044), 0.0030), (s(0.030, 0.004), s(0.050, 0.012), 0.0022), (s(0.040, -0.016), s(0.060, -0.010), 0.0022)], 0x8fbf72);
            b.wear(&chest, 0.0145, 0.045, &g);
            b.wear_folded(&vest, 0.0145, 0.045, Some(&folds), &|_, _| leather(0x5a3420));
            b.wear_folded(&shins, 0.0150, 0.04, Some(&folds), &|_, _| cloth(0x4a4640));
            mantle(&mut b, &vest, 1.12, &[(23, 0.186, -0.028, 0.150, 0.040, 0.62), (19, 0.146, 0.006, 0.135, 0.038, 0.40), (15, 0.108, 0.034, 0.115, 0.034, 0.05)], &[0x4a2f1e, 0x6e4a2e, 0x9a6e44]);
            b.spaulder(R, 0.98, steel(0x5e626c, 0.44), steel(0xc08a3a, 0.36));
            // The whistle. He likes the whistle.
            let mut m = Builder::new();
            m.with(leather(0x2a1d14));
            let cord: Vec<Vec3> = (0..=20).map(|i| { let a = (i as f32 / 20.0 - 0.5) * 2.0; let (p, nn) = project(&chest, v3(a * 0.066, n.y - 0.050 - 0.150 * (1.0 - a.abs().powf(1.7)), -0.4)); p + nn * 0.010 }).collect();
            m.tube(&cord, &[0.0042; 21], 5, 1.0, Vec3::NEG_Z, false);
            m.with(gold());
            let at = cord[10] + v3(0.0, -0.026, -0.014);
            m.at(at, Quat::from_rotation_z(PI * 0.5));
            m.cylinder(v3(0.0, -0.014, 0.0), v3(0.0, 0.014, 0.0), 0.021, 0.021, 14, true);
            m.pop();
            m.cube(at + v3(0.0, 0.016, -0.020), v3(0.011, 0.006, 0.026), 0.002);
            b.lay(&chest, m);
            b.skirt(&Skirt { from: 0.0, to: 1.0, top: 0.026, hem: 0.29, r0: Vec2::new(0.205, 0.178), r1: Vec2::new(0.262, 0.240), folds: 1.2, cols: 40, strings: 12, links: 4, wrap: true, clear: 0.0, stiff: 4.5, wind: 0.4, outside: leather(0x6e4426), inside: leather(0x33200f), trim: None, rag: 0.080, cords: vec![] });
            belt(&mut b, &chest, 0.040, 0.070, leather(0x2a1d14), Some(gold()));
            for s in 0..2 {
                wraps(&mut b, &bare, s, leather(0x4a3020));
            }
        }
    }
    // Hands and feet a size too large.
    b.build.bulk = k * if boss { 1.35 } else { 1.60 };
    palms(&mut b, green, 0.85, 0.35, 0.0066);
    b.build.bulk = k;
    if boss {
        b.boots(0.016, 0.70, leather(0x3a2a20), sole(), Some(leather(0x6a4a30)));
    } else {
        b.wear(&feet, 0.0105, 0.02, &g);
        for s in 0..2 {
            let t = b.j(TOE[s]);
            let mut m = Builder::new();
            m.with(ivory());
            for i in -1..=1 {
                let x = i as f32 * 0.027 * fk * 1.25;
                let p = v3(t.x + x, 0.024, t.z - (0.116 - 0.010 * (i * i) as f32) * fk);
                m.tube(&[p, p + v3(0.0, -0.002, -0.014), p + v3(0.0, -0.014, -0.030)], &[0.0100 * fk, 0.0080 * fk, 0.0006], 7, 1.0, Vec3::Y, true);
            }
            b.attach(TOE[s], m);
        }
    }
    b
}

/// Two colours mixed, `t` of the second.
fn hex_mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| lerp(((a >> s) & 255) as f32, ((b >> s) & 255) as f32, t).round() as u32;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

/// Strips wound round a forearm.
fn wraps(b: &mut Body, on: &Field, s: usize, m: Mat) {
    let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
    let d = (w - e).normalize();
    let x = d.cross(Vec3::Z).normalize();
    let r = 0.075 * b.build.bulk;
    for (i, t) in [0.42f32, 0.56, 0.70, 0.84].into_iter().enumerate() {
        let q = e.lerp(w, t);
        let tilt = if i % 2 == 0 { 0.016 } else { -0.016 };
        let path: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; q + (x * a.cos() + Vec3::Z * a.sin()) * r + d * tilt * a.cos() }).collect();
        b.band(on, &path, 0.030 * b.build.bulk.sqrt(), 0.007, 0.0005, m.tint([1.0, 0.86][i % 2]));
    }
}

// ---------------------------------------------------------------- The sleepless

pub struct Plate {
    pub steel: Mat,
    pub edge: Mat,
    pub under: Mat,
    /// How far the points reach.
    pub reach: f32,
    /// Room for robes under the plates at the hips; what is under the robes stays plain.
    pub robe: f32,
}

/// Full harness, all planes and points.
fn harness(b: &mut Body, k: &Plate) -> Field {
    let cloth_f = {
        let mut f = Field::default();
        b.torso(&mut f, 0.006, 0.0);
        b.sleeves(&mut f, 0.004, 0.0, 1.0);
        b.legs(&mut f, 0.004);
        f
    };
    let mut cuirass = Field::default();
    b.torso(&mut cuirass, 0.028, 0.0);
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let u = b.build.bulk;
    cuirass.limb(CHEST, c + v3(0.0, 0.13, -0.100 * u), h + v3(0.0, 0.08, -0.100 * u), 0.030, 0.020, 0.05);
    for s in 0..2 {
        cuirass.carve(b.j(ARM[s]) + v3(SIDE[s] * 0.060, -0.035, 0.0), v3(0.080, 0.120, 0.2), Quat::IDENTITY, 0.008);
    }
    cuirass.carve(n + v3(0.0, 0.055, -0.02), v3(0.080, 0.090, 0.095), Quat::IDENTITY, 0.01);
    cuirass.carve_block(v3(0.0, h.y - 0.200, 0.0), v3(0.24, 0.20, 0.4), Quat::IDENTITY, 0.004);
    let mut sides = [Field::default(), Field::default()];
    let mut fists = Field::default();
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        let limbs = &mut sides[s];
        limbs.limb(ARM[s], a.lerp(e, 0.30), a.lerp(e, 0.84), 0.060 * u, 0.053 * u, 0.004);
        limbs.limb(FORE[s], e.lerp(w, 0.18), e.lerp(w, 0.92), 0.055 * u, 0.043 * u, 0.004);
        let (t, q, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        limbs.limb(THIGH[s], t.lerp(q, 0.16), t.lerp(q, 0.86), 0.098 * u, 0.071 * u, 0.004);
        limbs.limb(SHIN[s], q.lerp(f, 0.14), q.lerp(f, 0.94), 0.066 * u, 0.053 * u, 0.004);
        limbs.ball(SHIN[s], q.lerp(f, 0.36) + v3(0.0, 0.0, 0.018), v3(0.054, 0.105, 0.054) * u, 0.03);
        b.hand(&mut fists, s, 0.80, 0.0055, 0);
        b.hand(&mut fists, s, 0.80, 0.0, 1);
    }
    let limbs = Field::of(sides.iter().flat_map(|f| f.prims.iter().copied()).collect());
    for f in [&cloth_f, &cuirass, &limbs, &fists] {
        b.occlude(f);
    }
    b.wear(&cloth_f, 0.0170, 0.04, &|_, _| k.under);
    b.wear(&cuirass, 0.0125, 0.035, &|_, _| k.steel);
    b.wear(&limbs, 0.0125, 0.010, &|_, _| k.steel);
    b.wear(&fists, 0.0085, 0.008, &|_, _| k.steel);
    let mut feet = Field::default();
    b.feet(&mut feet, 0.010, 0.0);
    b.wear_folded(&feet, 0.0120, 0.02, None, &|_, _| k.steel);

    // Breastplate: a keel down the middle, four planes, a point over the belly.
    let rows = [(0.130f32, 0.084f32, 0.006f32), (0.200, 0.140, 0.020), (0.330, 0.152, 0.036), (0.470, 0.138, 0.034), (0.610, 0.112, 0.026), (0.740, 0.066, 0.016), (0.840, 0.0, 0.010)];
    let wide = b.build.shoulders * u.sqrt();
    let at = |i: usize, x: f32| {
        let (t, w, keel) = rows[i];
        // Straight back from the front until something is in the way.
        let mut p = v3(x * w * wide, lerp(n.y, h.y, t) - 0.012 * x.abs(), -0.40);
        for _ in 0..40 {
            p.z += cuirass.eval(p) * 0.8;
        }
        p.z = p.z.min(-0.02);
        p + cuirass.normal(p, 0.004) * 0.009 - Vec3::Z * keel * (1.0 - x.abs())
    };
    let mut m = Builder::new();
    m.with(k.steel);
    const X: [f32; 5] = [-1.0, -0.52, 0.0, 0.52, 1.0];
    for i in 0..rows.len() - 1 {
        for j in 0..4 {
            let q = [at(i, X[j]), at(i + 1, X[j]), at(i + 1, X[j + 1]), at(i, X[j + 1])];
            if i + 2 == rows.len() { m.tri3(q[0], q[1], q[3]) } else { m.quad(q[0], q[1], q[2], q[3]) }
        }
    }
    m.with(k.edge);
    let mut rim: Vec<Vec3> = (0..rows.len()).map(|i| at(i, -1.0)).collect();
    rim.extend((0..rows.len() - 1).rev().map(|i| at(i, 1.0)));
    rim.extend(X.iter().rev().skip(1).map(|x| at(0, *x)));
    m.tube(&rim, &vec![0.0050 * u; rim.len()], 6, 1.0, Vec3::NEG_Z, false);
    m.tube(&(0..rows.len()).map(|i| at(i, 0.0)).collect::<Vec<_>>(), &[0.0032 * u; 7], 5, 1.0, Vec3::NEG_Z, false);
    b.lay(&cuirass, m);

    let lip = 0.0044 * u;
    let z = Vec3::Z;
    for s in 0..2 {
        let x = SIDE[s];
        b.spaulder(s, k.reach, k.steel, k.edge);
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        let d = (w - a).normalize();
        let o = (Vec3::X * x - d * d.x * x).normalize();
        // A fin behind the elbow, a long point on the cuff.
        b.leaf(FORE[s], e + (d * 0.060 + z * 0.036) * u, z * 0.42 - d * 0.90, z, Leaf { len: 0.165 * u * k.reach, w: 0.056 * u, drop: 0.046 * u, curl: 0.06 }, lip, k.steel, k.edge);
        b.leaf(FORE[s], w + (o * 0.034 - d * 0.020) * u, o * 0.24 - d * 0.97, o, Leaf { len: 0.190 * u * k.reach, w: 0.056 * u, drop: 0.050 * u, curl: 0.10 }, lip, k.steel, k.edge);
        let (t, q, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        if k.robe < 0.04 {
            b.leaf(SHIN[s], q + v3(0.0, -0.085, -0.050) * u, v3(0.0, 0.965, -0.26), -z, Leaf { len: 0.185 * u, w: 0.066 * u, drop: 0.054 * u, curl: 0.02 }, lip, k.steel, k.edge);
        }
        // Plate edges.
        for (p, r, bone_dir) in [(e.lerp(w, 0.92), 0.050, d), (a.lerp(e, 0.82), 0.062, d)] {
            let sx = bone_dir.cross(z).normalize();
            let path: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; p + (sx * a.cos() + z * a.sin()) * r * 1.3 * u }).collect();
            b.band(&sides[s], &path, 0.012, 0.0045, 0.0032, k.edge);
        }
        for (p, r) in [(q.lerp(f, 0.90), 0.060), (t.lerp(q, 0.84), 0.078)] {
            b.band(&sides[s], &ring(p, p.y, Vec2::splat(r * 1.3 * u), 0.0, 1.0, 16), 0.014, 0.0045, 0.0032, k.edge);
        }
        // Tassets: one in front, one at the side.
        b.leaf(THIGH[s], t + v3(x * (0.088 + k.robe), 0.075, 0.010) * u, v3(x * 0.36, -0.93, 0.03), v3(x, 0.25, 0.0), Leaf { len: 0.285 * u, w: 0.090 * u, drop: 0.050 * u, curl: 0.06 }, lip, k.steel, k.edge);
        b.leaf(THIGH[s], t + v3(x * (0.026 + k.robe * 0.5), 0.075, -0.078 - k.robe) * u, v3(x * 0.20, -0.95, -0.22), v3(x * 0.40, 0.15, -0.90), Leaf { len: 0.265 * u, w: 0.084 * u, drop: 0.046 * u, curl: 0.06 }, lip, k.steel, k.edge);
        // Pointed shoes.
        let toe = b.j(TOE[s]);
        let root = f + v3(0.0, 0.030, -0.020) * u;
        let to = v3(toe.x, 0.026, toe.z - 0.112 * u.sqrt()) - root;
        b.leaf(FOOT[s], root, to, Vec3::Y, Leaf { len: to.length(), w: 0.056 * u, drop: 0.046 * u, curl: 0.0 }, lip * 0.8, k.steel, k.edge);
    }
    let edge: Vec<Vec3> = ring(h, h.y + 0.018, Vec2::new(0.19, 0.16) * u, 0.0, 1.0, 36);
    b.band(&cuirass, &edge, 0.022, 0.006, 0.0, k.edge);
    cuirass
}

/// Eyes behind a visor.
const FLAME: u32 = 0x58b8ff;

/// A helmet struck from flat plates: a beak in front, a comb on top, fins at the sides.
fn helm(b: &mut Body, k: &Plate, captain: bool) {
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::IDENTITY, c));
    let cut = |x: f32, y: f32, z: f32, d: f32| (v3(x, y, z).normalize(), d);
    let mut cuts = vec![cut(0.0, 0.72, -0.69, 0.150), cut(0.0, 0.64, 0.77, 0.150), cut(0.0, 0.0, 1.0, 0.126), cut(0.0, -1.0, 0.0, 0.130)];
    for x in [-1.0f32, 1.0] {
        cuts.extend([cut(x * 0.78, 0.10, -0.62, 0.100), cut(x, 0.05, 0.0, 0.098), cut(x * 0.60, 0.80, -0.04, 0.122), cut(x * 0.72, 0.0, 0.69, 0.130), cut(x * 0.60, -0.64, -0.48, 0.120)]);
    }
    m.hewn_worn(&cuts, 0.004, &|_, _, worn| if worn { k.edge } else { k.steel });
    // The comb.
    m.push(Mat4::from_rotation_y(-PI * 0.5));
    m.with(k.edge);
    // Seen from the side: x runs forward here.
    let comb = [Vec2::new(-0.128, 0.060), Vec2::new(0.150, 0.056), Vec2::new(0.156, 0.066), Vec2::new(0.070, 0.158), Vec2::new(-0.030, 0.182), Vec2::new(-0.120, 0.166), Vec2::new(-0.156, 0.120)];
    m.prism(&comb, -0.0055, 0.0055);
    m.pop();
    // Two slits that rise outwards, and what looks out of them.
    for x in [-1.0f32, 1.0] {
        let n = v3(x * 0.78, 0.10, -0.62).normalize();
        let on = |px: f32, py: f32, off: f32| v3(x * px, py, (0.100 + off - n.x * x * px - n.y * py) / n.z);
        let mut slit = |s: f32, off: f32, mat: Mat| {
            let mid = Vec2::new(0.044, 0.014);
            let shape = [(0.010f32, 0.000f32), (0.040, 0.002), (0.082, 0.034), (0.042, 0.024), (0.010, 0.015)].map(|(a, b)| { let p = mid + (Vec2::new(a, b) - mid) * s + Vec2::new(0.0, (s - 1.0) * 0.012 * if b > 0.013 { 1.0 } else { -1.0 }); on(p.x.max(0.003), p.y, off) });
            m.with(mat);
            let face: Vec<Vec3> = if x > 0.0 { shape.iter().rev().copied().collect() } else { shape.to_vec() };
            m.facet(&face, n);
        };
        slit(1.16, 0.0008, Mat::hex(0x06070b, layer::NONE, 0.95));
        slit(1.0, 0.0016, Mat::glow(0xa8e0ff, 5.0));
        // Breaths.
        let nn = v3(x * 0.60, -0.64, -0.48).normalize();
        let low = |px: f32, py: f32| v3(x * px, py, (0.1210 - nn.x * x * px - nn.y * py) / nn.z);
        m.with(Mat::hex(0x06070b, layer::NONE, 0.95));
        for i in 0..3 {
            let px = 0.026 + 0.017 * i as f32;
            let q = [low(px, -0.086), low(px + 0.006, -0.085), low(px + 0.006, -0.108 + 0.006 * i as f32), low(px, -0.108 + 0.006 * i as f32)];
            let face: Vec<Vec3> = if x > 0.0 { q.to_vec() } else { q.iter().rev().copied().collect() };
            m.facet(&face, nn);
        }
    }
    m.pop();
    b.attach(HEAD, m);
    // Fins swept back from the temples.
    for x in [-1.0f32, 1.0] {
        let fins: &[(f32, f32, f32, f32)] = if captain { &[(0.050, 0.30, 0.95, 0.050), (0.012, 0.23, 0.42, 0.042), (-0.026, 0.16, 0.02, 0.034)] } else { &[(0.040, 0.21, 0.70, 0.046), (-0.002, 0.15, 0.18, 0.036)] };
        for &(y, len, up, w) in fins {
            b.leaf(HEAD, c + v3(x * 0.096, y, -0.026) * hs, v3(x * 0.30, up, 0.90), v3(x, 0.0, -0.33), Leaf { len: len * hs, w: w * 0.5 * hs, drop: 0.012 * hs, curl: -0.10 }, 0.0032, k.steel, k.edge);
        }
    }
}

pub fn knight(captain: bool) -> Body {
    let mut b = Body::new(Build { leg: 1.16, torso: 0.94, arm: 1.02, shoulders: 1.04, hips: 0.88, head: 0.94, low: 0.0, bulk: 0.88, scale: 1.05 });
    b.coarse *= 1.2;
    let k = if captain {
        Plate { steel: steel(0x2b3046, 0.34), edge: steel(0xd4dcf0, 0.28), under: cloth(0x15161f), reach: 1.18, robe: 0.030 }
    } else {
        Plate { steel: steel(0x3b4460, 0.40), edge: steel(0x8fa3d9, 0.34), under: cloth(0x171922), reach: 1.0, robe: 0.030 }
    };
    harness(&mut b, &k);
    b.collar(0.095, Vec2::new(0.100, 0.100), 0.10, 0.010, k.steel, k.steel.tint(0.4), Some((k.edge, 0.0038)));
    helm(&mut b, &k, captain);
    // The plume: what is left of the fire they were lit with.
    let (hs, c) = (b.build.head, b.head());
    let plume = if captain { Hair { root: 0x7a1020, tip: 0xff5a48, glow: 0.25, ..Hair::default() } } else { Hair { root: 0x1c4fc0, tip: 0x8fdcff, glow: 0.55, ..Hair::default() } };
    let (len, w) = if captain { (0.86, 0.074) } else { (0.62, 0.058) };
    b.mane(&plume, c + v3(0.0, 0.160, 0.105) * hs, v3(0.0, -0.50, 0.866).normalize(), v3(0.0, 0.866, 0.50).normalize(), len, w, 5, 0.34, 0.0);
    let cloak = if captain { (cloth(0x8c1c2c), cloth(0x3c0f1c)) } else { (cloth(0x2c3a66), cloth(0x141829)) };
    // Tails to both sides; the back belongs to the cape.
    for (from, to) in [(0.62, 0.86), (1.14, 1.38)] {
        b.skirt(&Skirt { from, to, top: 0.030, hem: 0.30, r0: Vec2::new(0.162, 0.136), r1: Vec2::new(0.235, 0.225), folds: 1.0, cols: 12, strings: 4, links: 4, wrap: false, clear: 0.0, stiff: 3.2, wind: 0.5, outside: cloak.0.tint(0.72), inside: cloak.1, trim: None, rag: 0.12, cords: vec![] });
    }
    b.cape(&Cape {
        top: -0.045,
        hem: if captain { 0.10 } else { 0.22 },
        wide: 0.88,
        hem_w: if captain { 0.46 } else { 0.38 },
        back: 0.150,
        folds: 10.0,
        cols: 32,
        strings: 5,
        links: 6,
        stiff: 1.3,
        wind: 0.9,
        outside: cloak.0,
        inside: cloak.1,
        trim: None,
        shade: |_, _| 1.0,
        rag: 0.26,
        roll: 0.019,
        cords: Cord::drape(cloak.0, 0.024, 4),
    });
    b
}

pub fn king() -> Body {
    let mut b = Body::new(Build { leg: 1.12, torso: 1.00, arm: 1.04, shoulders: 1.10, hips: 0.96, head: 1.10, low: 0.0, bulk: 0.98, scale: 1.66 });
    let k = Plate { steel: steel(0x2c303c, 0.36), edge: steel(0xc89c48, 0.30), under: cloth(0x12131a), reach: 1.12, robe: 0.046 };
    let cuirass = harness(&mut b, &k);
    b.collar(0.070, Vec2::new(0.103, 0.103), 0.16, 0.02, k.steel, k.steel.tint(0.4), Some((k.edge, 0.0038)));
    b.face(&Face { iris: [0x2a98ff, 0xc8f4ff], line: 0x2c3444, skin: 0xb8c2d4, lips: 0x7a849c, jaw: 1.02, chin: 1.14, nose: 1.15, tip: -60.0, slit: 2.0, soft: 0.0, tilt: 0.24, eye: [34.5, -10.0, 20.5, 8.8], brow: [13.5, 22.5, 4.4, 0.26, 0.04], mouth: [-86.0, 18.0, -0.10, 0.0], age: 0.6, glow: 5.0, ..Face::default() });
    let hair = Hair { root: 0x8c98ac, tip: 0xeef4fc, body: 5.0, full: 10.0, part: 0.01, ..Hair::default() };
    let hs = b.build.head;
    let mut locks = curtain(16.0);
    locks.extend(pointed(both(&[
        lock([13.0, 70.0], [30.0, 6.0, 88.0], 8.0, 14.0).bend(6.0),
        lock([22.0, 70.0], [50.0, -16.0, 74.0], 9.0, 15.0).bend(10.0),
        lock([32.0, 68.0], [70.0, -58.0, 56.0], 11.0, 16.0).split(2, 9.0).bend(12.0),
        lock([50.0, 64.0], [88.0, -190.0, 40.0], 14.0, 16.0).split(2, 14.0).bend(7.0),
        lock([72.0, 58.0], [100.0, -170.0, 8.0], 16.0, 14.0).split(3, 22.0).bend(4.0),
    ])));
    b.hair(&hair, &locks);
    for x in [-1.0f32, 0.0, 1.0] {
        b.mane(&hair, b.head() + v3(x * 0.058, -0.020, 0.098) * hs, v3(x * 0.12, -0.97, 0.20).normalize(), v3(x * 0.35, 0.18, 0.92).normalize(), 0.50, 0.060, 5, 2.0, 0.0);
    }
    // Crown: a band and eleven spires, the middle one tallest.
    let c = b.head();
    let mut m = Builder::new();
    m.at(c + v3(0.0, 0.066, 0.012) * hs, Quat::from_rotation_x(0.10));
    let r = Vec2::new(0.097, 0.114) * hs;
    let at = |a: f32, y: f32, g: f32| v3(a.sin() * (r.x + g), y, -a.cos() * (r.y + g));
    m.with(steel(0xd0a552, 0.26));
    for (y, w) in [(0.0f32, 0.0052f32), (0.022, 0.0040)] {
        let pts: Vec<Vec3> = (0..=40).map(|i| at(i as f32 / 40.0 * TAU, y, 0.0)).collect();
        m.tube(&pts, &[w; 41], 7, 1.0, Vec3::Y, false);
    }
    for i in 0..40 {
        let (a0, a1) = (i as f32 / 40.0 * TAU, (i + 1) as f32 / 40.0 * TAU);
        m.quad(at(a0, 0.0, 0.001), at(a1, 0.0, 0.001), at(a1, 0.022, 0.001), at(a0, 0.022, 0.001));
        m.quad(at(a1, 0.0, -0.002), at(a0, 0.0, -0.002), at(a0, 0.022, -0.002), at(a1, 0.022, -0.002));
    }
    for i in 0..11 {
        let a = i as f32 / 11.0 * TAU;
        let tall = lerp(0.050, 0.120, ((a.cos() + 1.0) * 0.5).powf(1.6)) * hs;
        let p = at(a, 0.020, 0.0);
        let lean = v3(a.sin(), 0.0, -a.cos()) * 0.012;
        m.with(steel(0xd0a552, 0.26));
        m.tube(&[p, p + v3(0.0, tall * 0.55, 0.0) + lean * 0.4, p + v3(0.0, tall, 0.0) + lean], &[0.0085, 0.0050, 0.0004], 6, 0.6, v3(a.sin(), 0.0, -a.cos()), true);
        if i % 2 == 0 {
            m.with(Mat::glow(FLAME, 5.0));
            m.at(at(a, 0.011, 0.005), Quat::IDENTITY);
            m.blob(1, |d| d * v3(0.006, 0.008, 0.006));
            m.pop();
        }
    }
    m.pop();
    b.attach(HEAD, m);
    // Fur, three rows of it, from collarbone to collarbone round the back.
    mantle(&mut b, &cuirass, 1.0, &[(25, 0.186, -0.028, 0.185, 0.038, 0.62), (21, 0.146, 0.006, 0.160, 0.036, 0.40), (17, 0.108, 0.034, 0.130, 0.031, 0.05)], &[0x8f97a8, 0xb4bccb, 0xd9dfea]);
    for from in [0.55, 1.19] {
        skirt(&mut b, from, from + 0.26, 0.24, 0.075, 0.012, cloth(0x1b2238), Some((k.edge, 0.0034)));
    }
    b.cape(&Cape {
        top: -0.060,
        hem: 0.045,
        wide: 0.96,
        hem_w: 0.60,
        back: 0.165,
        folds: 13.0,
        cols: 48,
        strings: 6,
        links: 7,
        stiff: 1.1,
        wind: 0.8,
        outside: cloth(0x232d52),
        inside: cloth(0x4a1c26),
        trim: Some((k.edge, 0.0040)),
        shade: |_, _| 1.0,
        rag: 0.0,
        roll: 0.0,
        cords: Cord::drape(cloth(0x232d52), 0.026, 4),
    });
    b
}
