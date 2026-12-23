//! The others who came over the counter: what they wore when they left, and what this world has
//! done to it since. And the two who come from the Desk's side.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::strangers::{trainers, turnups};
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// The turned-back front of a suit, from beside the throat down to the button at height `foot`.
fn lapels(b: &mut Body, on: &Field, foot: f32, wide: f32, m: Mat) {
    let n = b.j(NECK);
    let k = b.build.shoulders.max(0.8);
    let mut mesh = Builder::new();
    let place = |s: f32, t: f32, u: f32, lift: f32| {
        // The outer edge runs out to a point just under the collar, and home to the button.
        let w = wide * smoothstep(-0.03, 0.13, t) * (1.0 - t).max(0.0).powf(0.62);
        let x = lerp(0.058, 0.004, t.powf(0.85)) * k + w * u;
        let (q, nn) = project(on, v3(s * x, lerp(n.y - 0.040, foot, t) + 0.034 * u * (1.0 - t).powf(3.0), -0.3));
        q + nn * lift
    };
    for s in [-1.0f32, 1.0] {
        mesh.with(m);
        let rows: Vec<Vec<Vec3>> = (0..=20).map(|j| (0..=5).map(|i| { let u = i as f32 / 5.0; place(s, j as f32 / 20.0, u, lerp(0.0085, 0.0045, u)) }).collect()).collect();
        grid(&mut mesh, &rows, &|_| Vec3::NEG_Z);
        mesh.with(m.tint(0.36));
        let edge: Vec<Vec3> = (0..=20).map(|j| place(s, j as f32 / 20.0, 1.0, 0.0050)).collect();
        mesh.tube(&edge, &[0.0014; 21], 5, 1.0, Vec3::NEG_Z, true);
    }
    b.lay(on, mesh);
}

/// Groups of five the way prisoners count: four strokes and one across, at a place on a coat.
fn tally(mat: Mat, u: f32, v: f32, n: usize) -> Vec<Cord> {
    let bar = |a: Vec2, b: Vec2| Cord { mat, r: 0.0030, path: (0..=4).map(|i| a.lerp(b, i as f32 / 4.0)).collect(), taper: false };
    let mut all: Vec<Cord> = (0..n.min(4)).map(|i| { let x = u + 0.0105 * i as f32; let j = 0.005 * ((i * 7 + (v * 90.0) as usize) % 3) as f32; bar(Vec2::new(x, v + j), Vec2::new(x + 0.0016, v + 0.052 + j)) }).collect();
    if n > 4 {
        all.push(bar(Vec2::new(u - 0.009, v + 0.045), Vec2::new(u + 0.041, v + 0.010)));
    }
    all
}

/// A pointed hat somebody else had left behind: far too big, and it has been on fire.
fn wizard_hat(b: &mut Body, felt: Mat, band: Mat) {
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_z(-0.09) * Quat::from_rotation_x(0.17), c + v3(0.0, 0.055, 0.010) * hs));
    let brim = |u: f32, v: f32| {
        let a = u * TAU;
        let r = lerp(0.103, 0.226 + 0.010 * (a * 3.0 + 1.0).sin(), v);
        v3(a.sin() * r, 0.004 + v * v * (-0.026 + 0.024 * (a * 2.0 + 0.6).sin()) + 0.007 * v * (a * 5.0 + 0.4).sin(), a.cos() * r)
    };
    for (lift, mat, up) in [(0.0020f32, felt, 1.0f32), (-0.0020, felt.tint(0.46), -1.0)] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=7).map(|j| (0..=60).map(|i| brim(i as f32 / 60.0, j as f32 / 7.0) + Vec3::Y * lift).collect()).collect();
        grid(&mut m, &net, &|_| Vec3::Y * up);
    }
    m.with(felt.tint(0.30));
    m.disc(0.0, 0.106, 40, false);
    m.with(band);
    let edge: Vec<Vec3> = (0..=60).map(|i| brim(i as f32 / 60.0, 1.0)).collect();
    m.tube(&edge, &[0.0036; 61], 6, 1.0, Vec3::Y, false);
    // It stands up as far as it can, and then lies down.
    let way = [v3(0.0, 0.006, 0.0), v3(0.0, 0.055, 0.002), v3(0.004, 0.112, 0.012), v3(0.016, 0.160, 0.042), v3(0.040, 0.182, 0.090), v3(0.074, 0.160, 0.136), v3(0.096, 0.116, 0.150)];
    let wide = [0.1080f32, 0.0960, 0.0770, 0.0560, 0.0370, 0.0200, 0.0024];
    let at = |t: f32| {
        let f = t * 6.0;
        let i = (f as usize).min(5);
        (curve(&way, t), lerp(wide[i], wide[i + 1], f - i as f32))
    };
    m.with(felt);
    let line: Vec<Vec3> = (0..=42).map(|i| at(i as f32 / 42.0).0).collect();
    // Creases, deepest where it has been sat on.
    let thick: Vec<f32> = (0..=42).map(|i| { let t = i as f32 / 42.0; at(t).1 * (1.0 + 0.060 * (t * 47.0).sin() * smoothstep(0.12, 0.42, t) * smoothstep(1.0, 0.75, t)) }).collect();
    m.tube(&line, &thick, 26, 1.0, Vec3::Z, true);
    m.with(band);
    m.lathe(&[(0.1100, 0.006), (0.1115, 0.012), (0.1065, 0.034), (0.1030, 0.038)], 36, false);
    // Stars that were cut out with school scissors.
    for (t, a, r) in [(0.27f32, 2.75f32, 0.0125f32), (0.37, 3.75, 0.0095), (0.44, 2.10, 0.0085), (0.33, 0.6, 0.0110), (0.50, 5.0, 0.0090), (0.24, 4.7, 0.0100)] {
        let (p, w) = at(t);
        let d = v3(a.sin(), 0.30, a.cos()).normalize();
        m.at(p + v3(a.sin(), 0.0, a.cos()) * w * 1.012, Quat::from_rotation_arc(Vec3::Z, d) * Quat::from_rotation_z(a));
        m.with(band.emissive(0.25));
        for k in 0..5 {
            m.at(Vec3::ZERO, Quat::from_rotation_z(k as f32 * TAU / 5.0));
            m.tri3(v3(-r * 0.34, 0.0, 0.0012), v3(r * 0.34, 0.0, 0.0012), v3(0.0, r, 0.0004));
            m.pop();
        }
        m.pop();
    }
    m.pop();
    b.attach(HEAD, m);
}

/// Sixteen, from Osaka. He signed for Infinite Mana before the sentence was over, and has not
/// had a quiet minute since.
pub fn souta() -> Body {
    let mut b = Body::new(Build { leg: 1.05, torso: 0.89, arm: 0.96, shoulders: 0.73, hips: 0.84, head: 1.34, low: 0.014, bulk: 0.71, scale: 0.87 });
    b.coarse *= 1.20;
    let navy = cloth(0x2a3150);
    let white = cloth(0xf2f0e6);
    let brass = steel(0xe6b844, 0.26);
    let soot = hex(0x17110f);
    let shirt = top(&b, &Top { g: 0.011, female: 0.0, sleeve: 0.97, cuff: 0.005, bare: false });
    let mut coat = top(&b, &Top { g: 0.027, female: 0.0, sleeve: 0.86, cuff: 0.016, bare: false });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    coat.push(Solid::Limb { a: v3(0.0, h.y - 0.06, -0.160), b: v3(0.0, n.y + 0.040, -0.074), ra: 0.040, rb: 0.074 }, CHEST, 0.008, true);
    let pants = legs(&b, 0.017);
    for f in [&shirt, &pants, &coat] {
        b.occlude(f);
    }
    let looks = Face {
        iris: [0x5a2cb4, 0xcfa8ff], line: 0x4a2c1e, skin: 0xf9dac4, jaw: 0.93, chin: 0.88, nose: 0.66, tip: -47.5, grace: 0.24, eye: [35.5, -13.5, 21.5, 15.2], tilt: 0.06, soft: 0.42, pupil: 1.10, lash: 0.36, flick: 0.18,
        brow: [22.5, 18.5, 3.4, -0.06, 0.16], mouth: [-66.5, 14.0, 0.08, 0.10], blush: 0.26, glow: 0.30, ..Face::default()
    };
    let face = b.face(&looks);
    // It has stood on end for three weeks, and the hat only holds down the top.
    let hair = Hair { root: 0x5c341e, tip: 0xc48c56, full: 4.0, body: 6.0, ..Hair::default() };
    let mut locks = pointed(tufts(wild(12, [80.0, 280.0], 24.0, -50.0, 124.0, 15.0, 15.0), 2, 26.0)).into_iter().map(|l| l.flip(14.0)).collect::<Vec<_>>();
    locks.extend(pointed(tufts(wild(9, [96.0, 264.0], 4.0, -86.0, 104.0, 14.0, 10.0), 2, 20.0)));
    locks.extend(both(&[
        lock([62.0, 24.0], [80.0, -66.0, 32.0], 10.5, 13.0).split(2, 13.0).flip(5.0).fine(),
        lock([72.0, 26.0], [98.0, -36.0, 18.0], 12.0, 17.0).split(2, 18.0).flip(13.0).fine(),
        // Over the temples, where the hat has pressed it down.
        lock([44.0, 48.0], [60.0, -20.0, 70.0], 10.5, 11.0).split(2, 9.0).bend(-4.0).fine(),
        lock([54.0, 42.0], [72.0, -44.0, 50.0], 10.5, 12.0).split(2, 10.0).bend(-4.0).fine(),
    ]));
    locks.extend(pointed(swept(
        &[[-69.0, -34.0, 9.0], [-57.0, -8.0, 10.5], [-44.0, 6.0, 11.0], [-30.0, -7.0, 11.0], [-15.0, 9.0, 11.0], [-2.0, -12.0, 10.0], [11.0, 8.0, 10.0], [25.0, -4.0, 11.0], [40.0, 10.0, 11.0], [54.0, -10.0, 10.5], [67.0, -36.0, 9.0]],
        8.0, 6.5, 0.55, 0.16,
    )));
    // Under them, so that no bare forehead shows between those that part.
    locks.extend(both(&[lock([36.0, 62.0], [57.0, 4.0, crate::head::front(57.0, 4.0) + 5.0], 14.0, 4.5).bend(-6.0).fine()]));
    b.hair(&hair, &locks);
    // A plaster over the nose.
    let across: Vec<Vec3> = (0..=8).map(|i| { let x = (i as f32 / 4.0 - 1.0) * 0.0190; b.head() + (v3(x, -0.0290 + 0.12 * x.abs(), -0.16)) * b.build.head }).collect();
    b.band(&face, &across, 0.0150, 0.0016, 0.0010, Mat { emissive: 0.30, ..cloth(0xf2c79c) });
    let folds = b.creases(0.0062);
    // What has been too near to his own hands.
    let singed = move |p: Vec3, from: f32, wide: f32| smoothstep(from + wide, from, p.y + 0.030 * noise2(p.x * 26.0, p.z * 26.0, 5));
    let wrist = b.j(HAND[L]).y;
    let burnt = move |m: Mat, k: f32| Mat { color: m.color.lerp(soot, 0.88 * k), ..m };
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|p, _| burnt(navy, singed(p, 0.16, 0.10) * (p.x > 0.0) as u8 as f32));
    b.trousers(&pants, navy);
    b.wear_folded(&shirt, 0.0125, 0.04, Some(&folds), &|_, _| white);
    b.wear_folded(&coat, 0.0115, 0.045, Some(&folds), &|p, _| burnt(navy, if p.x < -0.16 { singed(p, wrist + 0.02, 0.09) } else { 0.0 }));
    b.seams(&coat, navy, true, &[]);
    b.elbows(&coat, navy);
    b.placket(&shirt, white, (n.y - 0.060, h.y + 0.040), 5, Mat::hex(0xd8d4c6, layer::NONE, 0.5));
    // A school jacket: a stiff collar, and a row of brass that nobody has time to do up.
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.040, 0.073, t) + 0.005), lerp(h.y - 0.018, n.y - 0.020, t), -0.25) }).collect();
        b.band(&coat, &edge, 0.0090, 0.0020, 0.0005, navy.tint(0.6));
    }
    for i in 0..5 {
        let t = i as f32 / 4.0;
        for (x, r) in [(1.0f32, 0.0100f32), (-1.0, 0.0)] {
            if r > 0.0 {
                b.stud(&coat, v3(x * lerp(0.062, 0.088, t), lerp(h.y + 0.020, n.y - 0.070, t), -0.25), |m| {
                    m.with(brass);
                    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
                    m.lathe(&[(0.0, 0.0075), (r * 0.7, 0.0062), (r, 0.0)], 14, false);
                    m.pop();
                });
            }
        }
    }
    b.cuffs(&coat, &[(0.70, 0.0060), (0.76, 0.0060)], brass);
    b.collar(0.092, Vec2::new(0.072, 0.074), 0.10, 0.120, navy, navy.tint(0.6), Some((brass, 0.0022)));
    // The badge of a school that thinks he is ill.
    b.stud(&coat, v3(-0.094, n.y - 0.098, -0.3), |m| {
        m.with(brass);
        m.cube(v3(0.0, 0.0, 0.003), v3(0.0110, 0.0130, 0.0022), 0.002);
        m.with(cloth(0xb03038));
        m.cube(v3(0.0, 0.0, 0.0055), v3(0.0070, 0.0085, 0.0010), 0.0);
    });
    skirt_with(&mut b, 0.560, 1.440, 0.745, 0.004, 0.012, navy, Some((navy.tint(0.6), 0.0040)), Cord::folds(navy.tint(0.42), 0.0026, 6));
    hands_from(&mut b, looks.skin, 0.36, 0.90);
    // The satchel: on the hip, on a strap across the chest, with a small slime on the zip.
    let hide = leather(0x7d4d2c);
    let way = [v3(0.150, h.y + 0.030, -0.120), v3(0.020, lerp(h.y, n.y, 0.55), -0.180), v3(-0.104, n.y - 0.052, -0.140), v3(-0.132, n.y - 0.004, -0.050), v3(-0.132, n.y + 0.002, 0.020), v3(-0.110, n.y - 0.070, 0.150), v3(0.020, lerp(h.y, n.y, 0.50), 0.190), v3(0.150, h.y + 0.030, 0.110)];
    let strap: Vec<Vec3> = (0..=48).map(|i| curve(&way, i as f32 / 48.0)).collect();
    b.band(&whole, &strap, 0.026, 0.0045, 0.0030, hide);
    let mut m = Builder::new();
    m.at(h + v3(0.212, -0.085, 0.004), Quat::from_rotation_z(0.10));
    m.with(hide);
    m.cube(Vec3::ZERO, v3(0.034, 0.088, 0.128), 0.012);
    m.with(hide.tint(0.78));
    m.cube(v3(0.007, 0.030, 0.0), v3(0.034, 0.062, 0.131), 0.012);
    m.with(brass);
    for z in [-0.062f32, 0.062] {
        m.cube(v3(0.042, -0.030, z), v3(0.0030, 0.0120, 0.0095), 0.002);
    }
    m.with(Mat::hex(0x5ab4e8, layer::NONE, 0.25));
    m.at(v3(0.046, -0.052, -0.092), Quat::IDENTITY);
    m.blob(2, |d| d * v3(0.015, if d.y < 0.0 { 0.010 } else { 0.015 }, 0.015));
    m.with(Mat::hex(0x101827, layer::NONE, 0.5));
    for z in [-0.0052f32, 0.0052] {
        m.cube(v3(0.0138, 0.0028, z), v3(0.0012, 0.0024, 0.0016), 0.0);
    }
    m.pop();
    m.pop();
    b.attach(HIPS, m);
    turnups(&mut b, &pants, white, 0.17);
    trainers(&mut b, leather(0xf0f0ec), Mat::hex(0xf7f2e4, layer::NONE, 0.6), cloth(0xffc21f));
    wizard_hat(&mut b, cloth(0x5b45ae), cloth(0xffc94a));
    b
}

/// From accounting. She only wanted to dust it.
pub fn noriko() -> Body {
    let mut b = Body::new(Build { leg: 1.12, torso: 0.90, arm: 0.95, shoulders: 0.73, hips: 0.90, head: 1.26, low: 0.008, bulk: 0.70, scale: 0.92 });
    b.coarse *= 1.20;
    let female = 0.70;
    let grey = cloth(0x6c7590);
    let white = cloth(0xf3f1ea);
    let wine = cloth(0x9c2f48);
    let mut blouse = top(&b, &Top { g: 0.011, female, sleeve: 0.90, cuff: 0.008, bare: false });
    let mut coat = top(&b, &Top { g: 0.025, female, sleeve: 0.46, cuff: 0.018, bare: false });
    let (whole, front) = (coat.clone(), blouse.clone());
    let (n, h) = (b.j(NECK), b.j(HIPS));
    // The top button is undone: one has to breathe.
    let undone = Solid::Limb { a: v3(0.0, n.y - 0.062, -0.140), b: v3(0.0, n.y + 0.040, -0.050), ra: 0.004, rb: 0.066 };
    blouse.push(undone, CHEST, 0.004, true);
    let mut under = Field::default();
    under.limb(CHEST, n + v3(0.0, 0.020, -0.004), n + v3(0.0, -0.085, -0.030), 0.044, 0.058, 0.02);
    let button = h.y + 0.120;
    let throat = Solid::Limb { a: v3(0.0, button, -0.165), b: v3(0.0, n.y + 0.030, -0.058), ra: 0.010, rb: 0.076 };
    coat.push(throat, CHEST, 0.004, true);
    let pants = legs(&b, 0.014);
    for f in [&blouse, &pants, &coat] {
        b.occlude(f);
    }
    // She has slept eleven hours. This month.
    let looks = Face {
        iris: [0x4a2a1c, 0xb8794c], line: 0x2e2228, skin: 0xf6d8c6, jaw: 0.90, chin: 0.88, nose: 0.60, tip: -47.0, grace: 0.92, eye: [35.5, -12.5, 21.0, 13.8], tilt: 0.02, soft: 0.46, pupil: 1.02, lash: 0.32, flick: 0.20,
        brow: [22.0, 18.5, 2.3, -0.10, 0.10], mouth: [-65.5, 12.5, -0.05, 0.40], lips: 0xc96a68, blush: 0.10, age: 0.16, ..Face::default()
    };
    b.face(&looks);
    let hair = Hair { root: 0x2b2130, tip: 0x6d5468, full: 13.0, part: 22.0, ..Hair::default() };
    // Up, any way it would go, and held by what lay on the desk.
    const KNOT: [f32; 3] = [6.0, 74.0, -88.0];
    let mut locks = both(&[
        drawn(&[[18.0, 76.0], [44.0, 72.0], [70.0, 64.0], [92.0, 50.0], [104.0, 34.0]], KNOT, 17.0, 14.0),
        drawn(&[[58.0, 42.0], [64.0, 26.0], [70.0, 10.0], [78.0, -6.0]], KNOT, 14.0, 13.0),
        drawn(&[[114.0, 8.0], [122.0, -14.0], [138.0, -32.0], [156.0, -42.0], [174.0, -46.0]], KNOT, 14.0, 9.0),
    ].concat());
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    locks.extend([
        // What has come down again since this morning.
        l([58.0, 44.0], [78.0, -92.0, 26.0], 8.0, 15.0, -7.0).split(2, 9.0),
        l([-58.0, 44.0], [-79.0, -70.0, 28.0], 8.5, 16.0, 8.0).split(2, 11.0),
        l([128.0, -20.0], [58.0, -104.0, -44.0], 7.0, 9.0, 6.0),
        l([-134.0, -24.0], [-50.0, -98.0, -54.0], 7.0, 9.0, -6.0),
        l([-160.0, 50.0], [-46.0, 62.0, -126.0], 6.0, 16.0, 4.0).flip(8.0),
        // From the parting over to the ear.
        l([30.0, 62.0], [66.0, -6.0, 68.0], 13.0, 17.0, -9.0).split(2, 11.0),
        // Under all of it, so that no bare forehead shows between those that part here.
        l([34.0, 66.0], [57.0, 10.0, crate::head::front(57.0, 10.0) + 6.0], 13.0, 13.5, -7.0),
        l([-20.0, 66.0], [-37.0, 14.0, crate::head::front(37.0, 14.0) + 6.0], 13.0, 14.5, 7.0),
        l([-28.0, 66.0], [-46.0, 12.0, crate::head::front(46.0, 12.0) + 6.0], 13.0, 14.0, 7.0),
        l([-38.0, 66.0], [-60.0, 0.0, crate::head::front(60.0, 0.0) + 6.0], 14.0, 14.0, 6.0),
        l([36.0, 60.0], [78.0, -22.0, 36.0], 14.0, 17.0, -8.0).split(2, 12.0),
        l([-26.0, 64.0], [-62.0, 0.0, 74.0], 13.0, 17.0, 9.0).split(2, 11.0),
        l([-38.0, 60.0], [-72.0, -18.0, 54.0], 13.0, 17.0, 8.0).split(2, 11.0),
        l([-50.0, 54.0], [-77.0, -30.0, 32.0], 12.0, 16.0, 7.0).split(2, 11.0),
    ]);
    locks.extend(pointed(swept(&[[-68.0, -30.0, 9.0], [-55.0, -6.0, 11.0], [-41.0, 5.0, 12.0], [-26.0, 12.0, 12.0], [-10.0, 18.0, 11.0], [5.0, 22.0, 11.0], [17.0, 27.0, 9.0], [28.0, 24.0, 10.0], [42.0, 12.0, 11.0], [57.0, -8.0, 10.0], [70.0, -34.0, 9.0]], 22.0, 17.0, 0.24, 0.20)));
    b.hair(&hair, &locks);
    let hs = b.build.head;
    let c = b.head();
    let knot = c + v3(KNOT[0], KNOT[1], -KNOT[2]) * 0.001 * hs;
    let mut m = Builder::new();
    // The bun: strands wound round each other, with loose ends.
    let turn = Quat::from_rotation_x(0.70);
    m.with(hair.mat(0.28).model(model::STANDARD));
    m.at(knot + v3(0.0, 0.012, 0.012) * hs, turn);
    m.blob(3, |d| d * v3(0.046, 0.034, 0.044) * hs);
    for k in 0..6 {
        let a0 = k as f32 * 1.05;
        let line: Vec<Vec3> = (0..=18).map(|i| { let t = i as f32 / 18.0; let a = a0 + t * 3.6; v3(a.sin() * lerp(0.047, 0.020, t), lerp(-0.006, 0.034, t.powf(0.8)) + 0.006 * (k % 2) as f32, a.cos() * lerp(0.045, 0.019, t)) * hs }).collect();
        let thick: Vec<f32> = (0..=18).map(|i| 0.0125 * hs * (1.0 - 0.55 * i as f32 / 18.0)).collect();
        m.with(hair.mat(0.10 + 0.12 * (k % 4) as f32).model(model::STANDARD));
        m.tube(&line, &thick, 7, 0.75, Vec3::Y, true);
    }
    for (a, len) in [(0.5f32, 0.056f32), (2.2, 0.046), (3.9, 0.060), (5.3, 0.042)] {
        m.with(hair.mat(0.6).model(model::STANDARD));
        m.tuft(v3(a.sin() * 0.030, 0.020, a.cos() * 0.030) * hs, v3(a.sin(), 0.75, a.cos()).normalize(), v3(-a.cos(), 0.2, a.sin()).normalize(), len * hs, 0.0085 * hs, 0.25);
    }
    m.pop();
    // The pen.
    m.at(knot + v3(0.0, 0.020, 0.010) * hs, Quat::from_rotation_z(1.18) * Quat::from_rotation_x(0.30));
    m.with(Mat::hex(0x2f6fd0, layer::NONE, 0.35));
    m.cylinder(v3(0.0, -0.092, 0.0) * hs, v3(0.0, 0.050, 0.0) * hs, 0.0052 * hs, 0.0052 * hs, 10, true);
    m.with(Mat::hex(0xf0f0f0, layer::NONE, 0.35));
    m.cylinder(v3(0.0, 0.050, 0.0) * hs, v3(0.0, 0.088, 0.0) * hs, 0.0062 * hs, 0.0058 * hs, 10, true);
    m.cube(v3(0.0068, 0.066, 0.0) * hs, v3(0.0012, 0.020, 0.0020) * hs, 0.0);
    m.pop();
    // Half-rimmed glasses, a little lower than they should sit.
    m.with(Mat::hex(0x43262e, layer::NONE, 0.35));
    let lens = |s: f32, a: f32| {
        let (x, y) = (0.0355 + 0.0245 * a.cos(), -0.0185 + 0.0195 * a.sin());
        let z = skin_at(&looks, 0.030, -0.020).0.z - 0.0165 + 5.2 * (x - 0.012).max(0.0).powf(2.0);
        c + v3(s * x, y, z) * hs
    };
    for s in [-1.0f32, 1.0] {
        let rim: Vec<Vec3> = (0..=26).map(|i| lens(s, lerp(0.20, -PI - 0.20, i as f32 / 26.0))).collect();
        m.tube(&rim, &[0.0016 * hs; 27], 6, 1.0, Vec3::Z, true);
        let hinge = lens(s, 0.20);
        m.tube(&[hinge, hinge.lerp(c + v3(s * 0.0805, -0.006, 0.004) * hs, 0.5) + v3(s * 0.004, 0.0, 0.0), c + v3(s * 0.0805, -0.006, 0.010) * hs], &[0.0018 * hs; 3], 6, 1.0, Vec3::Y, true);
    }
    let (p, q) = (lens(-1.0, -PI - 0.05), lens(1.0, -PI - 0.05));
    m.tube(&[p, (p + q) * 0.5 + v3(0.0, 0.0045, -0.0040) * hs, q], &[0.0016 * hs; 3], 6, 1.0, Vec3::Y, true);
    b.attach(HEAD, m);
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| grey.tint(0.80));
    b.trousers(&pants, grey.tint(0.80));
    b.wear_folded(&blouse, 0.0122, 0.04, Some(&folds), &|_, _| white);
    b.elbows(&blouse, white);
    b.neckline(&front, undone, 0.0070, white.tint(0.92));
    b.wear_folded(&coat, 0.0112, 0.045, Some(&folds), &|_, _| grey);
    b.seams(&coat, grey, true, &[]);
    b.darts(&coat, grey, (n.y - 0.165, h.y + 0.050), (0.104, 0.074));
    b.turned(&coat, 0.44, 0.046, grey.tint(1.28));
    b.cuffs(&blouse, &[(0.86, 0.0200)], white.tint(0.92));
    b.wear(&under, 0.0090, 0.02, &|_, _| skin(looks.skin));
    b.flaps(&front, Vec2::new(0.052, 0.052), 0.034, 0.030, 0.044, 0.52, white);
    // A tie that has been loosened once a day since April.
    let line: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(0.005 - 0.014 * t, lerp(n.y - 0.074, button + 0.010, t), lerp(-0.115, -0.170, t)) }).collect();
    b.band(&front, &line, 0.0300, 0.0042, 0.0020, wine);
    for x in [-1.0f32, 1.0] {
        let loop_: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(lerp(0.005 + x * 0.006, x * 0.050, t), lerp(n.y - 0.068, n.y - 0.012, t.powf(0.8)), lerp(-0.112, -0.055, t)) }).collect();
        b.band(&front, &loop_, 0.0120, 0.0030, 0.0030, wine.tint(0.82));
    }
    b.stud(&front, v3(0.005, n.y - 0.068, -0.115), |m| {
        m.with(wine.tint(0.86));
        m.cube(v3(0.0, 0.0, 0.008), v3(0.0145, 0.0130, 0.0070), 0.005);
    });
    b.flaps(&coat, Vec2::new(0.064, 0.064), 0.026, 0.040, 0.046, 0.92, grey);
    lapels(&mut b, &whole, button, 0.062, grey.tint(1.10));
    b.stud(&whole, v3(0.0, button - 0.012, -0.4), |m| {
        m.with(Mat::hex(0x2a2e3c, layer::NONE, 0.4));
        m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        m.lathe(&[(0.0, 0.0058), (0.0085, 0.0050), (0.0105, 0.0)], 14, false);
        m.pop();
    });
    // The pass of a building that is in another world. She still keeps it clean.
    let blue = cloth(0x2f7fd8);
    for x in [-1.0f32, 1.0] {
        let cord: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(x * lerp(0.066, 0.004, t.powf(1.3)) + 0.024 * t, lerp(n.y - 0.014, n.y - 0.236, t), -0.3) }).collect();
        b.band(&whole, &cord, 0.0070, 0.0022, 0.0100, blue);
    }
    b.stud(&whole, v3(0.026, n.y - 0.272, -0.3), |m| {
        m.with(Mat::hex(0xfbfaf4, layer::NONE, 0.4));
        m.cube(v3(0.0, 0.0, 0.014), v3(0.0250, 0.0345, 0.0020), 0.002);
        m.with(blue);
        m.cube(v3(0.0, 0.0255, 0.0166), v3(0.0250, 0.0080, 0.0006), 0.0);
        m.with(Mat::hex(0xe8b498, layer::NONE, 0.6));
        m.cube(v3(-0.0090, 0.0030, 0.0166), v3(0.0095, 0.0110, 0.0006), 0.0);
        m.with(hair.mat(0.2).model(model::STANDARD));
        m.cube(v3(-0.0090, 0.0118, 0.0170), v3(0.0100, 0.0042, 0.0006), 0.0);
        m.with(Mat::hex(0x5b6377, layer::NONE, 0.7));
        for (y, w) in [(0.0090f32, 0.0085f32), (0.0020, 0.0065), (-0.0160, 0.0180), (-0.0235, 0.0140)] {
            m.cube(v3(if y > 0.0 { 0.0125 } else { 0.0 }, y, 0.0166), v3(w, 0.0014, 0.0006), 0.0);
        }
    });
    skirt_with(&mut b, 0.520, 1.480, 0.760, 0.014, 0.010, grey, Some((grey.tint(0.55), 0.0030)), Cord::folds(grey.tint(0.42), 0.0026, 6));
    // It does not let go, so she has wrapped the hand it holds.
    hands_from(&mut b, looks.skin, 0.42, 0.92);
    let (e, w) = (b.j(FORE[R]), b.j(HAND[R]));
    let mut gauze = Field::default();
    b.hand(&mut gauze, R, 0.42, 0.0030, 0);
    gauze.limb(FORE[R], e.lerp(w, 0.80), w, 0.036, 0.031, 0.01);
    b.wear(&gauze, 0.0064, 0.010, &|_, _| cloth(0xf4efe2));
    for t in [0.84f32, 0.90, 0.96, 1.03] {
        let q = e.lerp(w, t);
        let d = (w - e).normalize();
        let x = d.cross(Vec3::Z).normalize();
        let path: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; q + d * 0.004 * a.sin() + (x * a.cos() + Vec3::Z * a.sin()) * 0.055 }).collect();
        b.band(&gauze, &path, 0.0042, 0.0010, 0.0004, cloth(0xb8ae98));
    }
    turnups(&mut b, &pants, grey.tint(0.62), 0.12);
    trainers(&mut b, leather(0xd9dbe2), Mat::hex(0xf4f4f1, layer::NONE, 0.6), cloth(0xe86a86));
    b
}

/// Start Over. He has counted them on his coat, since nothing else comes along.
pub fn idris() -> Body {
    let mut b = Body::new(Build { leg: 1.12, torso: 0.95, arm: 0.99, shoulders: 0.90, hips: 0.88, head: 1.20, low: 0.0, bulk: 0.84, scale: 1.00 });
    b.coarse *= 1.20;
    let brown = cloth(0x77664a);
    let sand = cloth(0xcdb58a);
    let dark = cloth(0x3b3a3e);
    let thread = cloth(0xf0e6cc);
    let shirt = top(&b, &Top { g: 0.011, female: 0.0, sleeve: 0.96, cuff: 0.004, bare: false });
    let mut coat = top(&b, &Top { g: 0.028, female: 0.0, sleeve: 0.90, cuff: 0.020, bare: false });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    coat.push(Solid::Limb { a: v3(0.0, h.y - 0.06, -0.170), b: v3(0.0, n.y + 0.040, -0.074), ra: 0.030, rb: 0.076 }, CHEST, 0.008, true);
    let pants = legs(&b, 0.014);
    let mut wrap = Field::default();
    b.scarf(&mut wrap, 0.072, 0.027, 0.010);
    for f in [&shirt, &pants, &coat, &wrap] {
        b.occlude(f);
    }
    let looks = Face {
        iris: [0x5e3408, 0xf0b048], line: 0x120c0c, skin: 0x93603f, lips: 0x7a4334, jaw: 1.04, chin: 0.99, nose: 1.10, tip: -53.0, eye: [34.2, -11.0, 20.5, 11.6], tilt: 0.04, soft: 0.34, pupil: 1.08, lash: 0.34, flick: 0.16,
        brow: [18.4, 21.5, 5.0, -0.02, 0.13], mouth: [-74.5, 15.0, 0.08, 0.20], age: 0.34, ..Face::default()
    };
    let face = b.face(&looks);
    // Ropes of it, tied back, and one of them has gone white all at once.
    let hair = Hair { root: 0x171216, tip: 0x4a3c42, full: 11.0, body: 8.0, streak: 0xf4f2ee, ..Hair::default() };
    const KNOT: [f32; 3] = [0.0, 26.0, -116.0];
    let mut locks = both(&[
        drawn(&[[8.0, 80.0], [24.0, 77.0], [42.0, 72.0], [60.0, 66.0], [78.0, 58.0], [94.0, 46.0], [102.0, 32.0]], KNOT, 11.0, 15.0),
        drawn(&[[12.0, 50.0], [28.0, 47.0], [42.0, 40.0], [52.0, 30.0], [60.0, 16.0], [70.0, 0.0]], KNOT, 10.0, 13.0),
        drawn(&[[112.0, 10.0], [120.0, -10.0], [134.0, -28.0], [150.0, -40.0], [170.0, -45.0]], KNOT, 11.0, 9.0),
    ].concat());
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| Lock { hold: 0.72, ..lock(root, tip, w, puff).bend(bend) };
    locks.extend([
        l([-40.0, 46.0], [-60.0, -34.0, 70.0], 3.8, 20.0, 9.0).dyed(),
        l([-42.0, 45.0], [-65.0, -52.0, 62.0], 3.4, 18.0, 10.0).dyed(),
        l([-44.0, 44.0], [-69.0, -26.0, 58.0], 3.0, 17.0, 7.0).dyed(),
        l([-50.0, 40.0], [-74.0, -66.0, 44.0], 5.4, 16.0, 8.0),
        l([48.0, 40.0], [70.0, -54.0, 50.0], 6.0, 17.0, -8.0),
        l([58.0, 34.0], [80.0, -78.0, 26.0], 6.0, 15.0, -6.0),
    ]);
    b.hair(&hair, &locks);
    let hs = b.build.head;
    let knot = b.head() + v3(KNOT[0], KNOT[1], -KNOT[2]) * 0.001 * hs;
    b.mane(&hair, knot, v3(0.0, -0.90, 0.44).normalize(), v3(0.0, 0.44, 0.90).normalize(), 0.34, 0.050, 7, 2.6, 0.030);
    let mut m = Builder::new();
    m.with(leather(0x8a4a2a));
    let tie: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; knot + v3(a.sin() * 0.019, a.cos() * 0.019, 0.010) * hs }).collect();
    m.tube(&tie, &[0.0070 * hs; 17], 8, 1.0, Vec3::Z, false);
    b.attach(HEAD, m);
    b.beard(&hair, &looks, 3.0);
    b.moustache(&hair, &looks, &face, 34.0, 5.5, 12.0);
    let folds = b.creases(0.0066);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| dark);
    b.trousers(&pants, dark);
    b.wear_folded(&shirt, 0.0130, 0.04, Some(&folds), &|_, _| cloth(0x8f4a34));
    b.wear_folded(&coat, 0.0118, 0.045, Some(&folds), &|_, _| brown);
    b.seams(&coat, brown, true, &[0.88]);
    b.elbows(&coat, brown);
    b.darts(&coat, brown, (n.y - 0.140, h.y + 0.050), (0.124, 0.100));
    b.wound(0.072, 0.027, 0.010, sand);
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.030, 0.076, t) + 0.006), lerp(h.y - 0.018, n.y - 0.030, t), -0.25) }).collect();
        b.band(&coat, &edge, 0.0120, 0.0030, 0.0005, brown.tint(0.62));
        // Pockets, both full.
        b.stud(&coat, v3(x * 0.112, h.y + 0.082, -0.3), |m| {
            m.with(brown.tint(0.80));
            m.cube(v3(0.0, 0.0, 0.0080), v3(0.040, 0.040, 0.0080), 0.006);
            m.with(brown.tint(1.14));
            m.cube(v3(0.0, 0.034, 0.0120), v3(0.043, 0.015, 0.0090), 0.005);
        });
    }
    for (p, r, a, c) in [(v3(-0.120, n.y - 0.170, -0.3), 0.030f32, 0.24f32, 0x9c5a3cu32), (v3(0.090, n.y - 0.130, 0.3), 0.034, -0.18, 0x54606a), (v3(-0.070, h.y + 0.100, 0.3), 0.030, 0.30, 0x9c5a3c)] {
        b.patch(&coat, p, r, a, cloth(c));
    }
    // How often: five by five, once round the hem and up again. He has stopped at the elbow.
    let mut marks = vec![Cord::level(brown.tint(0.55), 0.0026, 0.950)];
    for (row, v) in [0.560f32, 0.660, 0.760, 0.860].into_iter().enumerate() {
        for i in 0..13 {
            let u = 0.055 + 0.070 * i as f32 + 0.012 * (row % 2) as f32;
            if !(row == 0 && (i < 3 || i == 7)) {
                marks.extend(tally(thread, u, v, if row == 0 && i == 12 { 3 } else { 5 }));
            }
        }
    }
    skirt_with(&mut b, 0.548, 1.452, 0.300, 0.105, 0.018, brown, Some((brown.tint(0.6), 0.0040)), marks);
    let (e, w) = (b.j(FORE[L]), b.j(HAND[L]));
    for (k, t) in [0.22f32, 0.42, 0.62].into_iter().enumerate() {
        for i in 0..5 {
            let q = e.lerp(w, t);
            let d = (w - e).normalize();
            let side = d.cross(Vec3::NEG_Z).normalize();
            let (a, z) = if i < 4 { ((i as f32 - 1.5) * 0.0100, 0.022) } else { (0.0, 0.0) };
            let bar: Vec<Vec3> = (0..=4).map(|j| { let u = j as f32 / 2.0 - 1.0; q + v3(0.0, 0.0, -0.12) + if i < 4 { side * a + d * z * u } else { side * 0.022 * u + d * 0.012 * u } }).collect();
            if k < 2 || i < 2 {
                b.band(&coat, &bar, 0.0042, 0.0016, 0.0004, thread);
            }
        }
    }
    hands_from(&mut b, looks.skin, 0.30, 0.90);
    // The watch hangs where he can see that it still says the same.
    let brass = steel(0xc89a48, 0.30);
    let links: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(lerp(0.030, 0.108, t), n.y - 0.190 - 0.034 * (t * PI).sin(), -0.3) }).collect();
    b.band(&whole, &links, 0.0052, 0.0034, 0.0020, brass);
    b.stud(&whole, v3(0.112, n.y - 0.222, -0.3), |m| {
        m.with(brass);
        m.at(v3(0.0, 0.0, 0.004), Quat::from_rotation_x(PI * 0.5));
        m.lathe(&[(0.0, 0.006), (0.021, 0.006), (0.026, 0.003), (0.026, -0.002), (0.0, -0.003)], 22, true);
        m.pop();
        m.with(Mat::glow(0xfff2d0, 0.35));
        m.cylinder(v3(0.0, 0.0, 0.0102), v3(0.0, 0.0, 0.0108), 0.0200, 0.0200, 20, true);
        m.with(Mat::hex(0x201812, layer::NONE, 0.5));
        for (a, len) in [(0.45f32, 0.0145f32), (-1.9, 0.0100)] {
            m.at(v3(0.0, 0.0, 0.0114), Quat::from_rotation_z(a));
            m.cube(v3(0.0, len * 0.5, 0.0), v3(0.0012, len * 0.5, 0.0004), 0.0);
            m.pop();
        }
        // The crack goes right through four o'clock.
        m.tube(&[v3(-0.017, 0.010, 0.0118), v3(-0.004, 0.003, 0.0118), v3(0.001, -0.006, 0.0118), v3(0.016, -0.011, 0.0118)], &[0.0008; 4], 4, 1.0, Vec3::Z, true);
        m.with(brass);
        m.cube(v3(0.0, 0.028, 0.0030), v3(0.0040, 0.0050, 0.0030), 0.002);
    });
    belt(&mut b, &whole, 0.040, 0.040, leather(0x4a3626), Some(brass));
    b.pouch(&whole, h + v3(-0.190, 0.010, 0.020), v3(0.034, 0.042, 0.020), leather(0x6a4a30), brass);
    b.boots(0.014, 0.66, leather(0x4e3a2a), sole(), Some(leather(0x6d5038)));
    b
}

/// Whoever is next in the queue. What hangs from the coat belonged to others.
pub fn collector() -> Body {
    let mut b = Body::new(Build { leg: 1.24, torso: 0.96, arm: 1.09, shoulders: 0.82, hips: 0.80, head: 1.10, low: 0.0, bulk: 0.68, scale: 1.09 });
    b.coarse *= 1.12;
    let black = cloth(0x1b1826);
    let satin = cloth(0x4a2f86);
    let ash = cloth(0x8d8aa0);
    let shirt = top(&b, &Top { g: 0.010, female: 0.0, sleeve: 0.96, cuff: 0.003, bare: false });
    let mut coat = top(&b, &Top { g: 0.025, female: 0.0, sleeve: 0.92, cuff: 0.024, bare: false });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.100, -0.160), b: v3(0.0, n.y + 0.040, -0.066), ra: 0.010, rb: 0.080 };
    coat.push(throat, CHEST, 0.006, true);
    let pants = legs(&b, 0.006);
    let mut gloves = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.40, 0.0020, 0);
        b.hand(&mut gloves, s, 0.40, 0.0010, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.80), w, 0.035, 0.028, 0.01);
    }
    for f in [&shirt, &pants, &coat, &gloves] {
        b.occlude(f);
    }
    // Under the mask somebody quite young, who has waited for a very long time.
    let looks = Face {
        iris: [0x4c5674, 0xb6c6e6], line: 0x1c1824, skin: 0xe6d8d6, lips: 0xb08488, jaw: 0.93, chin: 1.02, nose: 0.92, tip: -53.0, grace: 0.16, eye: [34.0, -11.0, 20.0, 11.0], tilt: 0.10, soft: 0.22, pupil: 0.96, lash: 0.42, flick: 0.24,
        brow: [18.6, 20.0, 3.0, -0.14, 0.06], mouth: [-73.5, 12.5, -0.10, 0.18], age: 0.12, ..Face::default()
    };
    b.face(&looks);
    let hair = Hair { root: 0x14121c, tip: 0x4a4262, full: 10.0, body: 6.0, part: -16.0, ..Hair::default() };
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    let mut locks = curtain(26.0);
    locks.extend(both(&[
        l([58.0, 62.0], [82.0, -122.0, 20.0], 12.0, 15.0, -5.0).split(2, 12.0),
        l([74.0, 60.0], [92.0, -108.0, -6.0], 15.0, 15.0, -3.0).split(2, 14.0),
        l([92.0, 64.0], [96.0, -124.0, -34.0], 16.0, 14.0, 2.0).split(2, 15.0),
        l([112.0, 66.0], [92.0, -100.0, -58.0], 16.0, 13.0, 3.0),
    ]));
    locks.extend([
        // From the parting down beside the cheek.
        l([20.0, 64.0], [60.0, -34.0, 78.0], 12.0, 16.0, -9.0).split(2, 10.0),
        // And under it, so that no bare forehead shows.
        l([24.0, 66.0], [48.0, 6.0, 82.0], 13.0, 9.0, -7.0),
        l([-34.0, 66.0], [-55.0, 4.0, 78.0], 13.0, 9.0, 7.0),
        l([32.0, 62.0], [70.0, -70.0, 60.0], 13.0, 16.0, -8.0).split(2, 11.0),
        l([44.0, 60.0], [78.0, -96.0, 40.0], 13.0, 16.0, -8.0).split(2, 11.0),
        l([-46.0, 58.0], [-74.0, -78.0, 48.0], 12.0, 15.0, 7.0).split(2, 11.0),
    ]);
    locks.extend(pointed(swept(&[[-66.0, -52.0, 10.0], [-54.0, -26.0, 11.0], [-41.0, -4.0, 11.0], [-27.0, 8.0, 11.0], [-6.0, 17.0, 10.0], [10.0, 14.0, 11.0], [27.0, 2.0, 11.0], [41.0, -14.0, 11.0], [54.0, -34.0, 11.0], [66.0, -60.0, 10.0]], -16.0, 14.0, 0.30, 0.20)));
    b.hair(&hair, &locks);
    let folds = b.creases(0.0064);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| black);
    b.trousers(&pants, black);
    b.wear_folded(&shirt, 0.0130, 0.04, Some(&folds), &|_, _| ash);
    b.wear_folded(&coat, 0.0112, 0.045, Some(&folds), &|_, _| black);
    b.seams(&coat, black, true, &[]);
    b.elbows(&coat, black);
    b.darts(&coat, black, (n.y - 0.130, h.y + 0.050), (0.112, 0.082));
    b.wear(&gloves, 0.0064, 0.010, &|_, _| leather(0x2c2838));
    lapels(&mut b, &whole, h.y + 0.090, 0.070, satin);
    b.collar(0.165, Vec2::new(0.108, 0.104), 0.34, 0.170, black, satin, Some((steel(0x9a93b8, 0.3), 0.0024)));
    skirt_with(&mut b, 0.530, 1.470, 0.150, 0.120, 0.014, black, Some((satin, 0.0040)), Cord::folds(black.tint(0.42), 0.0030, 9));
    // Skills, with the string and the price still on: along the edge, at the belt, on the sleeves.
    let tag = |b: &mut Body, on: &Field, p: Vec3, c: u32, turn: f32, k: f32, off: f32| {
        b.stud(on, p, |m| {
            m.at(Vec3::Z * off, Quat::IDENTITY);
            m.with(cloth(0xe8dcc0));
            m.tube(&[v3(0.0, 0.0, 0.002), v3(0.003 * turn, -0.012, 0.007), v3(0.0, -0.022, 0.008)], &[0.0012; 3], 4, 1.0, Vec3::Z, true);
            m.at(v3(0.0, -0.022, 0.008), Quat::from_rotation_z(turn * 0.22));
            m.with(Mat::glow(c, 1.15));
            m.cube(v3(0.0, -0.026 * k, 0.0), v3(0.0135 * k, 0.0215 * k, 0.0014), 0.0008);
            m.with(Mat::hex(0x171420, layer::NONE, 0.8));
            for (y, w) in [(-0.018f32, 0.0085f32), (-0.026, 0.0060), (-0.034, 0.0080)] {
                m.cube(v3(0.0, y * k, 0.0018), v3(w * k, 0.0014 * k, 0.0004), 0.0);
            }
            m.pop();
            m.pop();
        });
    };
    let hue = [0x5fd0ff, 0xffb340, 0x8cf08a, 0xff7a6a, 0xc79bff, 0xfff0a0];
    for i in 0..6 {
        let t = i as f32 / 5.0;
        tag(&mut b, &whole, v3(-0.128 + 0.034 * t, lerp(n.y - 0.076, h.y + 0.106, t), lerp(-0.125, -0.150, t)), hue[i], [0.6, -0.5, 0.3, -0.7, 0.5, -0.2][i], [1.0, 0.86, 1.06, 0.9, 1.0, 0.84][i], 0.0);
    }
    for (i, x) in [0.150f32, 0.176, 0.196].into_iter().enumerate() {
        tag(&mut b, &whole, h + v3(x, 0.034, -0.120 + 0.070 * i as f32), hue[(i * 2 + 1) % 6], [0.7, -0.4, 0.5][i], 1.30, 0.034);
    }
    // And one slip of paper that is his own.
    b.stud(&whole, v3(0.104, n.y - 0.112, -0.14), |m| {
        m.at(v3(0.0, 0.0, 0.006), Quat::from_rotation_z(-0.08));
        m.with(Mat::hex(0xfaf6e8, layer::NONE, 0.7).emissive(0.12));
        m.cube(Vec3::ZERO, v3(0.0330, 0.0200, 0.0012), 0.0);
        m.with(Mat::hex(0xc0392b, layer::NONE, 0.7));
        m.cube(v3(0.0, 0.0135, 0.0015), v3(0.0330, 0.0030, 0.0004), 0.0);
        m.with(Mat::hex(0x191a26, layer::NONE, 0.8));
        m.at(v3(0.0, -0.0032, 0.0017), Quat::IDENTITY);
        m.tubes("4022000", 0.0105, false, 0.0011, true);
        m.pop();
        m.pop();
    });
    belt(&mut b, &whole, 0.036, 0.034, leather(0x2b2536), Some(steel(0xb8b2d0, 0.3)));
    b.boots(0.006, 0.80, leather(0x201d2a), Mat::hex(0x0f0d14, layer::NONE, 0.9), None);
    b
}

/// He comes for what is owed, in person, and has never once been early.
pub fn bailiff() -> Body {
    let mut b = Body::new(Build { leg: 1.12, torso: 1.00, arm: 1.03, shoulders: 1.02, hips: 0.96, head: 1.06, low: 0.0, bulk: 1.00, scale: 1.00 });
    b.coarse *= 1.24;
    let black = cloth(0x222638);
    let red = cloth(0xc0242e);
    let white = cloth(0xf2f0ea);
    let silver = steel(0xc6ccd8, 0.28);
    let shirt = top(&b, &Top { g: 0.010, female: 0.0, sleeve: 0.97, cuff: 0.006, bare: false });
    let mut coat = top(&b, &Top { g: 0.027, female: 0.0, sleeve: 0.92, cuff: 0.018, bare: false });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let button = h.y + 0.205;
    coat.push(Solid::Limb { a: v3(0.0, button, -0.180), b: v3(0.0, n.y + 0.034, -0.062), ra: 0.012, rb: 0.074 }, CHEST, 0.004, true);
    let pants = legs(&b, 0.010);
    let mut gloves = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.50, 0.0025, 0);
        b.hand(&mut gloves, s, 0.50, 0.0015, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.84), w, 0.041, 0.034, 0.01);
    }
    for f in [&shirt, &pants, &coat, &gloves] {
        b.occlude(f);
    }
    let looks = Face {
        iris: [0x8a1a1a, 0xff6a50], line: 0x3c3a44, skin: 0xd9d0cc, lips: 0xa07a76, jaw: 1.10, chin: 1.03, nose: 1.24, tip: -55.0, eye: [33.8, -9.5, 18.5, 8.6], tilt: 0.12, soft: 0.10, pupil: 0.92, lash: 0.42, flick: 0.14,
        brow: [15.0, 21.0, 6.0, 0.22, 0.05], mouth: [-79.0, 14.0, -0.12, 0.05], age: 0.70, glow: 0.55, ..Face::default()
    };
    let face = b.face(&looks);
    let hair = Hair { root: 0x5d5f6c, tip: 0xb4b7c4, body: 4.0, ..Hair::default() };
    let mut locks = pointed(back(13, [98.0, 262.0], 10.0, -72.0, 86.0, 12.0, 4.0));
    locks.extend(pointed(both(&[lock([62.0, 20.0], [74.0, -52.0, 28.0], 11.0, 6.0), lock([76.0, 18.0], [80.0, -44.0, 9.0], 12.0, 6.0)])));
    b.hair(&hair, &locks);
    b.moustache(&hair, &looks, &face, 58.0, 9.0, -4.0);
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0150, 0.04, Some(&folds), &|_, _| black.tint(0.8));
    b.trousers(&pants, black.tint(0.8));
    b.wear_folded(&shirt, 0.0140, 0.04, Some(&folds), &|_, _| white);
    b.wear_folded(&coat, 0.0125, 0.045, Some(&folds), &|_, _| black);
    b.seams(&coat, black, true, &[]);
    b.elbows(&coat, black);
    b.wear(&gloves, 0.0072, 0.010, &|_, _| cloth(0xf4f3ee));
    b.cuffs(&coat, &[(0.80, 0.0075), (0.86, 0.0075)], red);
    b.flaps(&shirt, Vec2::new(0.056, 0.056), 0.040, 0.030, 0.050, 0.20, white);
    let tie: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(0.0, lerp(n.y - 0.046, button - 0.010, t), lerp(-0.115, -0.165, t)) }).collect();
    b.band(&shirt, &tie, 0.0360, 0.0050, 0.0050, red);
    b.stud(&shirt, v3(0.0, n.y - 0.038, -0.115), |m| {
        m.with(red.tint(0.8));
        m.cube(v3(0.0, 0.0, 0.014), v3(0.0165, 0.0145, 0.0080), 0.005);
    });
    b.flaps(&coat, Vec2::new(0.070, 0.070), 0.030, 0.046, 0.052, 0.86, black);
    lapels(&mut b, &whole, button, 0.082, black.tint(1.6));
    for x in [-0.052f32, 0.052] {
        for i in 0..4 {
            b.stud(&whole, v3(x, button - 0.018 - 0.056 * i as f32, -0.4), |m| {
                m.with(silver);
                m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
                m.lathe(&[(0.0, 0.0080), (0.0095, 0.0066), (0.0130, 0.0)], 14, false);
                m.pop();
            });
        }
    }
    // A chain of office, down to the watch he is never early by.
    let chain: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(lerp(0.060, 0.142, t), h.y + 0.126 - 0.034 * (t * PI).sin(), -0.17) }).collect();
    b.band(&whole, &chain, 0.0062, 0.0040, 0.0020, silver);
    // FINAL, stamped on the breast pocket.
    b.stud(&whole, v3(-0.112, n.y - 0.124, -0.16), |m| {
        m.at(v3(0.0, 0.0, 0.004), Quat::from_rotation_z(0.10));
        m.with(Mat::hex(0xf8f4e6, layer::NONE, 0.7));
        m.cube(Vec3::ZERO, v3(0.0380, 0.0230, 0.0014), 0.0);
        m.with(Mat::glow(0xe5202a, 0.35));
        m.at(v3(0.0, 0.0, 0.0018), Quat::IDENTITY);
        m.tubes("FINAL", 0.0170, false, 0.0017, true);
        m.pop();
        m.pop();
    });
    skirt_with(&mut b, 0.512, 1.488, 0.260, 0.070, 0.014, black, Some((red, 0.0040)), Cord::folds(black.tint(0.42), 0.0032, 9));
    belt(&mut b, &whole, 0.040, 0.044, leather(0x15161f), Some(silver));
    b.boots(0.008, 0.40, leather(0x14151c), Mat::hex(0x0c0c10, layer::NONE, 0.9), None);
    // The bowler sits exactly level.
    let (c, hs) = (b.head(), b.build.head);
    let felt = cloth(0x1d2030);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_x(0.05), c + v3(0.0, 0.048, 0.008) * hs));
    m.with(felt);
    m.lathe(&rounded(&[(0.142, 0.014), (0.139, 0.006), (0.124, -0.002), (0.106, 0.002), (0.1045, 0.034), (0.098, 0.070), (0.080, 0.096), (0.046, 0.110), (0.0, 0.113)], 24), 48, false);
    m.with(felt.tint(0.5));
    m.lathe(&[(0.0, 0.080), (0.080, 0.060), (0.098, 0.000), (0.120, -0.008), (0.140, 0.002), (0.142, 0.014)], 34, false);
    m.with(red);
    m.lathe(&[(0.1062, 0.004), (0.1056, 0.030)], 40, true);
    // The form goes in the band. It is always the same form.
    m.at(v3(0.070, 0.040, -0.084), Quat::from_rotation_y(-0.70) * Quat::from_rotation_z(-0.16));
    m.with(Mat::hex(0xf8f4e6, layer::NONE, 0.7));
    m.cube(Vec3::ZERO, v3(0.020, 0.032, 0.0012), 0.0);
    m.with(Mat::hex(0x5b6377, layer::NONE, 0.8));
    for (y, w) in [(0.020f32, 0.012f32), (0.012, 0.014), (0.004, 0.010)] {
        m.cube(v3(0.0, y, -0.0016), v3(w, 0.0014, 0.0004), 0.0);
    }
    m.pop();
    m.pop();
    // A monocle for small print.
    let eye = skin_at(&looks, 0.0338, -0.0095).0;
    m.with(silver);
    let rim: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; c + (v3(0.0338 + 0.0215 * a.cos(), -0.0095 + 0.0195 * a.sin(), eye.z - 0.0125 + 0.0040 * a.cos().max(0.0))) * hs }).collect();
    m.tube(&rim, &[0.0019 * hs; 25], 6, 1.0, Vec3::Z, false);
    m.tube(&[rim[2], c + v3(0.066, -0.040, -0.050) * hs, c + v3(0.070, -0.078, -0.030) * hs], &[0.0009 * hs; 3], 4, 1.0, Vec3::Z, true);
    b.attach(HEAD, m);
    b
}

/// The Holy Sword. It is twice as long as it has to be, it shines whether one is asleep or not,
/// and nobody has taken the ticket off.
pub fn holy(b: &mut Builder) {
    let y0 = 0.090;
    let (gold, pale) = (steel(0xe9b949, 0.22), steel(0xf7f2e2, 0.18));
    let light = Mat::glow(0xffe08a, 1.45);
    let s = [(0.0, 0.040, 0.040), (0.035, 0.058, 0.058), (0.10, 0.046, 0.046), (0.50, 0.050, 0.050), (0.80, 0.062, 0.062), (0.86, 0.054, 0.054), (1.0, 0.0, 0.0)];
    blade(b, y0, 1.24, 0.022, 0.62, &s, pale, gold);
    // What is written on it changes. It is always true.
    b.with(light);
    for z in [-1.0f32, 1.0] {
        b.tuft(v3(0.0, y0 + 0.11, z * 0.0060), Vec3::Y, Vec3::Z * z, 0.98, 0.0100, 0.0);
        for i in 0..9 {
            let y = y0 + 0.20 + 0.090 * i as f32;
            b.at(v3(0.0, y, z * 0.0112), Quat::from_rotation_z([0.0, 0.7, -0.7][i % 3]));
            b.cube(Vec3::ZERO, v3(0.0150, 0.0030, 0.0012), 0.0);
            b.cube(v3(0.0, 0.010, 0.0), v3(0.0030, 0.0110, 0.0012), 0.0);
            b.pop();
        }
    }
    // Wings for a guard, four feathers each, one above the other.
    for x in [-1.0f32, 1.0] {
        for (i, (len, a)) in [(0.215f32, 0.20f32), (0.190, 0.50), (0.155, 0.82), (0.115, 1.14)].into_iter().enumerate() {
            for z in [-1.0f32, 1.0] {
                b.with(if i % 2 == 0 { gold } else { pale });
                b.tuft(v3(x * 0.016, y0 - 0.012 + 0.012 * i as f32, z * (0.004 - 0.0007 * i as f32)), v3(x * a.cos(), a.sin(), 0.0), Vec3::Z * z, len, 0.0190, 0.10);
            }
        }
        b.with(gold);
        b.tube(&[v3(0.0, y0 - 0.012, 0.0), v3(x * 0.052, y0 - 0.024, 0.0), v3(x * 0.090, y0 - 0.052, 0.0), v3(x * 0.080, y0 - 0.082, 0.0)], &[0.0170, 0.0125, 0.0085, 0.0010], 7, 0.8, Vec3::Z, true);
    }
    // The eye. It does not blink, and it has seen you.
    for z in [-1.0f32, 1.0] {
        b.with(gold);
        b.at(v3(0.0, y0 + 0.004, z * 0.010), Quat::from_rotation_x(z * PI * 0.5));
        b.lathe(&[(0.0320, -0.004), (0.0320, 0.003), (0.0265, 0.0075), (0.0235, 0.005)], 24, true);
        b.with(Mat::glow(0x58c8ff, 1.7));
        b.lathe(&[(0.0235, 0.004), (0.0150, 0.0100), (0.0, 0.0125)], 22, false);
        b.pop();
        b.with(Mat::hex(0x0c1a34, layer::NONE, 0.3));
        b.cube(v3(0.0, y0 + 0.004, z * 0.0225), v3(0.0032, 0.0150, 0.0012), 0.001);
    }
    hilt(b, 0.0, gold, leather(0x37569c));
    b.with(gold);
    b.at(v3(0.0, -0.106, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.0, -0.026), (0.017, -0.010), (0.026, 0.004), (0.014, 0.018), (0.0, 0.020)], 8, true);
    b.pop();
    // SOLD. It mostly stands on its point, so the ticket hangs from the pommel and reads that way up.
    b.with(cloth(0xe8dcc0));
    b.tube(&[v3(0.012, -0.112, 0.006), v3(0.045, -0.096, 0.011), v3(0.061, y0 - 0.144, 0.012)], &[0.0013; 3], 4, 1.0, Vec3::Z, true);
    b.at(v3(0.062, y0 - 0.126, 0.012), Quat::from_rotation_z(PI + 0.20));
    b.with(Mat::hex(0xfaf6e8, layer::NONE, 0.7));
    b.cube(Vec3::ZERO, v3(0.0340, 0.0190, 0.0012), 0.0);
    b.with(Mat::hex(0xc0242e, layer::NONE, 0.7));
    for z in [-1.0f32, 1.0] {
        b.at(v3(0.0, 0.0, z * 0.0014), if z > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) });
        b.tubes("SOLD", 0.0190, false, 0.0017, true);
        b.pop();
    }
    b.pop();
}

/// A letter opener for letters of all sizes.
pub fn opener(b: &mut Builder) {
    let y0 = 0.075;
    let (brass, bright) = (steel(0xc9a050, 0.28), steel(0xdfe4f0, 0.16));
    let s = [(0.0, 0.010, 0.010), (0.03, 0.026, 0.026), (0.10, 0.024, 0.024), (0.60, 0.021, 0.021), (0.86, 0.016, 0.016), (1.0, 0.0, 0.0)];
    blade(b, y0, 1.34, 0.014, 0.46, &s, steel(0x8f96b0, 0.22), bright);
    b.with(Mat::glow(0xb49bff, 1.1));
    for z in [-1.0f32, 1.0] {
        b.tuft(v3(0.0, y0 + 0.08, z * 0.0040), Vec3::Y, Vec3::Z * z, 1.02, 0.0042, 0.0);
    }
    // A grip like a quill, twisted, and the seal of an office at its end.
    b.with(brass);
    let pts: Vec<Vec3> = (0..=30).map(|i| v3(0.0, lerp(-0.170, y0 + 0.006, i as f32 / 30.0), 0.0)).collect();
    let radii: Vec<f32> = (0..=30).map(|i| { let t = i as f32 / 30.0; 0.0125 + 0.0022 * (t * 44.0).sin() + 0.0050 * (t * PI).sin() }).collect();
    b.tube(&pts, &radii, 9, 0.9, Vec3::Z, true);
    for x in [-1.0f32, 1.0] {
        b.tube(&[v3(0.0, y0 - 0.002, 0.0), v3(x * 0.034, y0 + 0.006, 0.0), v3(x * 0.058, y0 - 0.012, 0.0), v3(x * 0.050, y0 - 0.034, 0.0), v3(x * 0.034, y0 - 0.026, 0.0)], &[0.0110, 0.0090, 0.0070, 0.0058, 0.0030], 7, 0.9, Vec3::Z, true);
    }
    b.at(v3(0.0, -0.200, 0.0), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.0, -0.009), (0.034, -0.009), (0.040, -0.004), (0.040, 0.004), (0.034, 0.009), (0.0, 0.009)], 26, true);
    b.pop();
    b.with(Mat::hex(0x8c2436, layer::NONE, 0.4));
    for z in [-1.0f32, 1.0] {
        b.at(v3(0.0, -0.200, z * 0.009), Quat::from_rotation_x(z * PI * 0.5));
        b.lathe(&[(0.029, 0.0), (0.026, 0.0034), (0.0, 0.0040)], 18, false);
        b.pop();
        b.with(Mat::hex(0xc8485a, layer::NONE, 0.4));
        b.cube(v3(0.0, -0.200, z * 0.0134), v3(0.0040, 0.0150, 0.0010), 0.0);
        b.cube(v3(0.0, -0.200, z * 0.0134), v3(0.0150, 0.0040, 0.0010), 0.0);
        b.with(Mat::hex(0x8c2436, layer::NONE, 0.4));
    }
}

/// A face for whoever has none that anybody would remember: white, smooth, and marked for the
/// till. Modelled round the middle of a head of size one.
pub fn mask(b: &mut Builder) {
    let looks = Face::default();
    let china = Mat { emissive: 0.20, ..Mat::hex(0xf4f1ec, layer::NONE, 0.22) };
    // An egg round the face, a finger off the skin, with nothing on it that could be a nose.
    let half = |v: f32| 0.0675 * (1.0 - v.abs().powf(2.5)).max(0.0).powf(0.46) * if v < 0.0 { 1.0 - 0.17 * v * v } else { 1.0 - 0.05 * v * v };
    let at = |u: f32, v: f32, lift: f32| {
        let (x, y) = (u * half(v), lerp(-0.0960, 0.0600, v * 0.5 + 0.5));
        let deep = skin_at(&looks, x, y.clamp(-0.085, 0.050)).0.z;
        let round = -0.1020 + 9.6 * x * x + 4.6 * (y + 0.022).powi(2);
        // It is tied on over the hair.
        v3(x, y, deep.min(round) - lerp(0.0075, 0.0230, smoothstep(-0.045, 0.030, y)) - lift)
    };
    let (n, m) = (30, 34);
    for (mat, lift, out) in [(china, 0.0f32, -1.0f32), (Mat::hex(0x2b2836, layer::NONE, 0.8), -0.0030, 1.0)] {
        b.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=m).map(|j| (0..=n).map(|i| at(i as f32 / n as f32 * 2.0 - 1.0, (j as f32 / m as f32 * 2.0 - 1.0).clamp(-0.999, 0.999), lift)).collect()).collect();
        grid(b, &net, &|_| Vec3::Z * out);
    }
    b.with(china.tint(0.80));
    let rim: Vec<Vec3> = (0..=80).map(|i| { let a = i as f32 / 80.0 * 4.0; let (u, v) = match a as u32 { 0 => (a * 2.0 - 1.0, -0.999), 1 => (1.0, (a - 1.0) * 1.998 - 0.999), 2 => (1.0 - (a - 2.0) * 2.0, 0.999), _ => (-1.0, 0.999 - (a - 3.0).min(1.0) * 1.998) }; at(u, v, -0.0012) }).collect();
    b.tube(&rim, &[0.0026; 81], 6, 1.0, Vec3::Z, false);
    // Where eyes would be: a bar code.
    b.with(Mat::hex(0x0f0d16, layer::NONE, 0.55));
    let mut x = -0.0520f32;
    for (i, w) in [2.6f32, 1.0, 1.0, 3.4, 1.6, 1.0, 2.6, 1.0, 1.6, 1.0, 3.4, 1.0, 1.0, 2.6, 1.6, 1.0, 2.6, 1.0].into_iter().enumerate() {
        let (w, gap) = (w * 0.0011, [1.8f32, 2.6, 1.4, 2.2][i % 4] * 0.0011);
        let (y0, y1) = (-0.0290, if i == 0 || i == 17 || i == 9 { 0.0150 } else { 0.0110 });
        let bar: Vec<Vec<Vec3>> = (0..=6).map(|j| (0..=1).map(|k| { let y = lerp(y0, y1, j as f32 / 6.0); let q = x + w * 2.0 * k as f32; let v = (y + 0.0960) / 0.1560 * 2.0 - 1.0; at(q / half(v), v, 0.0011) }).collect()).collect();
        grid(b, &bar, &|_| Vec3::NEG_Z);
        x += w * 2.0 + gap;
    }
    // A sticker, crooked: reduced.
    let p = at(0.62, -0.34, 0.0022);
    b.at(p, Quat::from_rotation_y(-0.52) * Quat::from_rotation_z(-0.20));
    b.with(Mat::glow(0xff3b30, 0.75));
    b.cylinder(v3(0.0, 0.0, 0.0010), v3(0.0, 0.0, -0.0010), 0.0128, 0.0128, 20, true);
    b.with(Mat::hex(0xfff6e4, layer::NONE, 0.6));
    b.cube(v3(0.0, 0.0, -0.0014), v3(0.0075, 0.0016, 0.0004), 0.0);
    b.pop();
}
