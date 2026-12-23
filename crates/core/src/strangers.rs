//! People who are not from this world, dressed for the one they came from.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

/// A hood that lies on the shoulders: thin at the throat, a sack behind the neck.
fn hood(b: &Body, size: f32) -> Field {
    let mut f = Field::default();
    let c = b.j(NECK) + v3(0.0, -0.004, 0.0);
    let at = |i: usize| {
        let a = lerp(-2.42, 2.42, i as f32 / 18.0);
        let back = smoothstep(-0.7, 0.9, a.cos());
        (c + v3(a.sin() * lerp(0.076, 0.100, back), lerp(-0.040, 0.014, back), a.cos() * lerp(0.094, 0.104, back) + 0.012), lerp(0.018, 0.032, back) * size)
    };
    for i in 0..18 {
        let ((p, r), (q, s)) = (at(i), at(i + 1));
        f.limb(CHEST, p, q, r, s, 0.016);
    }
    // The sack hangs off the back, and stands away from it at the lower end.
    f.ball(CHEST, c + v3(0.0, -0.030, 0.140), v3(0.100, 0.060, 0.036) * size, 0.045);
    f.push(Solid::Ball { c: c + v3(0.0, -0.092, 0.166), r: v3(0.078, 0.082, 0.026) * size, rot: Quat::from_rotation_x(-0.10) }, CHEST, 0.045, false);
    f
}

/// Lines where a hood falls into folds.
fn hood_folds(b: &mut Body, f: &Field, m: Mat) {
    let c = b.j(NECK);
    let ink = m.tint(0.42);
    for (x, y0, y1, w) in [(-0.050f32, 0.010f32, -0.095f32, 0.0026f32), (0.050, 0.006, -0.090, 0.0024), (0.004, -0.030, -0.105, 0.0022)] {
        let line: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; c + v3(x * lerp(1.0, 0.35, t), lerp(y0, y1, t), 0.30) }).collect();
        b.crease(f, &line, w, ink);
    }
}

/// Shoes that end at the ankle, with laces, a tongue and a thick sole.
pub(crate) fn trainers(b: &mut Body, upper: Mat, sole: Mat, accent: Mat) {
    let g = 0.011;
    let k = b.build.bulk.sqrt();
    let mut f = Field::default();
    b.feet(&mut f, g, 0.0);
    let mut soles = Field::default();
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        // Cut off round the ankle.
        f.carve_block(v3(a.x, 0.112 + 0.20, a.z), v3(0.2, 0.20, 0.3), Quat::from_rotation_x(0.10), 0.008);
        // The heel tab, and the tongue.
        f.ball(FOOT[s], v3(a.x, 0.098, a.z + 0.036), v3(0.024, 0.026, 0.012), 0.012);
        f.push(Solid::Ball { c: v3(a.x, 0.108, a.z - 0.048), r: v3(0.026, 0.030, 0.011), rot: Quat::from_rotation_x(0.55) }, FOOT[s], 0.010, false);
        soles.limb(FOOT[s], v3(a.x, 0.012, a.z + 0.038), v3(t.x, 0.012, t.z), 0.040 * k + g * 0.6, 0.046 * k + g * 0.5, 0.03);
        soles.ball(TOE[s], v3(t.x, 0.012, t.z - 0.032), v3(0.046, 0.028, 0.069) * k + g * 0.4, 0.03);
        soles.carve_block(v3(a.x, 0.030 + 0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::from_rotation_x(0.03), 0.004);
        soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
    }
    b.occlude(&f);
    b.wear(&f, 0.0080, 0.02, &move |_, _| upper);
    b.wear(&soles, 0.0090, 0.02, &move |_, _| sole);
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        for i in 0..4 {
            let z = lerp(a.z - 0.038, t.z + 0.026, i as f32 / 3.0);
            let row: Vec<Vec3> = (0..=6).map(|j| { let x = j as f32 / 3.0 - 1.0; v3(a.x + x * 0.024, 0.20, z + 0.006 * x * x) }).collect();
            b.band(&f, &row, 0.0080, 0.0030, 0.0006, accent);
        }
        // A stripe on the outer side.
        let x = SIDE[s];
        let side: Vec<Vec3> = (0..=8).map(|j| { let u = j as f32 / 8.0; v3(a.x + x * 0.2, lerp(0.046, 0.088, (u * PI * 0.5).sin()), lerp(t.z + 0.010, a.z + 0.024, u)) }).collect();
        b.band(&f, &side, 0.0105, 0.0016, 0.0006, accent);
    }
}

/// Trouser legs turned up over the shoes.
pub(crate) fn turnups(b: &mut Body, pants: &Field, m: Mat, t: f32) {
    for s in 0..2 {
        let q = b.j(FOOT[s]).lerp(b.j(SHIN[s]), t);
        b.band(pants, &ring(q, q.y, Vec2::splat(0.080), 0.0, 1.0, 22), 0.034, 0.0060, 0.0016, m);
    }
}

/// The hero, one evening earlier: a hoodie, a parka against the rain, jeans.
pub fn before() -> Body {
    let mut b = Body::new(HERO);
    let parka = cloth(0x2f3850);
    let grey = cloth(0xc3c8d2);
    let denim = cloth(0x3b5a8c);
    let zip = steel(0xb4bccb, 0.35);
    let hoodie = top(&b, &Top { g: 0.013, female: 0.0, sleeve: 0.97, cuff: 0.003, bare: false });
    let mut coat = top(&b, &Top { g: 0.031, female: 0.0, sleeve: 0.86, cuff: 0.014, bare: false });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    // It hangs from the chest, and nothing of a waist is left under it.
    for x in [-1.0f32, 1.0] {
        coat.limb(SPINE, v3(x * 0.040, h.y - 0.03, 0.004), v3(x * 0.044, n.y - 0.210, 0.002), 0.110, 0.108, 0.05);
    }
    let open = Solid::Limb { a: v3(0.0, h.y - 0.05, -0.160), b: v3(0.0, n.y + 0.040, -0.074), ra: 0.052, rb: 0.092 };
    coat.push(open, CHEST, 0.010, true);
    let pants = legs(&b, 0.016);
    let hd = hood(&b, 1.0);
    for f in [&hoodie, &pants, &coat, &hd] {
        b.occlude(f);
    }
    b.face(&hero_face());
    b.hair(&hero_hair(), &hero_locks());
    let folds = b.creases(0.0062);
    b.wear_folded(&pants, 0.0130, 0.04, Some(&folds), &|_, _| denim);
    b.trousers(&pants, denim);
    b.wear_folded(&hoodie, 0.0120, 0.04, Some(&folds), &|_, _| grey);
    b.wear_folded(&coat, 0.0112, 0.045, Some(&folds), &|_, _| parka);
    b.seams(&coat, parka, true, &[0.74]);
    b.elbows(&coat, parka);
    b.wear_folded(&hd, 0.0085, 0.03, Some(&|p| 0.0035 * ((p.x * 62.0).sin() * (p.y * 21.0 + 1.0).cos())), &|_, _| grey);
    hood_folds(&mut b, &hd, grey);
    // The strings of the hood, one longer than the other, as always.
    for (x, l) in [(-1.0f32, 0.150f32), (1.0, 0.118)] {
        let line: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(x * lerp(0.038, 0.033, t), n.y - 0.062 - l * t, -0.4) }).collect();
        b.band(&hoodie, &line, 0.0080, 0.0050, 0.0010, cloth(0xf1f1ee));
        b.stud(&hoodie, v3(x * 0.033, n.y - 0.066 - l, -0.4), |m| {
            m.with(zip);
            m.cylinder(v3(0.0, -0.010, 0.005), v3(0.0, 0.010, 0.005), 0.0050, 0.0050, 8, true);
        });
    }
    // The pocket in front, where hands go when it is cold.
    let bag: Vec<Vec3> = [(-0.082f32, 0.018f32), (-0.082, 0.062), (-0.050, 0.108), (0.050, 0.108), (0.082, 0.062), (0.082, 0.018)].windows(2).flat_map(|q| (0..5).map(move |i| { let t = i as f32 / 4.0; v3(lerp(q[0].0, q[1].0, t), h.y + lerp(q[0].1, q[1].1, t), -0.4) })).collect();
    b.band(&hoodie, &bag, 0.0050, 0.0010, 0.0003, grey.tint(0.42));
    // Both halves of the zip.
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.052, 0.090, t) + 0.006), lerp(h.y - 0.018, n.y - 0.018, t), -0.25) }).collect();
        b.band(&coat, &edge, 0.0100, 0.0030, 0.0006, zip);
        // A slanting pocket, and the flap over it.
        let slit: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; v3(x * lerp(0.108, 0.136, t), h.y + lerp(0.100, 0.028, t), -0.25) }).collect();
        b.band(&coat, &slit, 0.0140, 0.0040, 0.0006, parka.tint(0.70));
    }
    b.darts(&coat, parka, (n.y - 0.120, h.y + 0.050), (0.122, 0.112));
    // It hangs over the hips, stiff with water.
    skirt_with(&mut b, 0.565, 1.435, 0.725, -0.008, 0.016, parka, Some((parka.tint(0.6), 0.0042)), [vec![Cord::level(parka.tint(0.45), 0.0024, 0.86)], Cord::folds(parka.tint(0.42), 0.0026, 6)].concat());
    b.wear(&{ let mut f = Field::default(); for s in 0..2 { let (e, w) = (b.j(FORE[s]), b.j(HAND[s])); f.limb(FORE[s], e.lerp(w, 0.84), w.lerp(e, -0.02), 0.036, 0.031, 0.01); } f }, 0.0070, 0.01, &|_, _| grey);
    hands_from(&mut b, hero_face().skin, 0.62, 0.92);
    turnups(&mut b, &pants, cloth(0x6d8cbb), 0.20);
    trainers(&mut b, leather(0xeceef2), Mat::hex(0xf7f7f4, layer::NONE, 0.6), cloth(0xd97757));
    b
}

/// Who drives the parcel service and, when the counter is short of staff, sits at the counter.
/// Four hundred years on a contract for one.
pub fn temp() -> Body {
    let mut b = Body::new(Build { leg: 1.05, torso: 0.91, arm: 0.97, shoulders: 0.74, hips: 0.86, head: 1.31, low: 0.010, bulk: 0.73, scale: 0.90 });
    b.coarse *= 1.20;
    let teal = cloth(0x1f737c);
    let cream = cloth(0xe9e2d0);
    let dark = cloth(0x3a3f52);
    let shine = Mat { emissive: 0.34, ..Mat::hex(0xdfe8f4, layer::NONE, 0.35) };
    let shirt = top(&b, &Top { g: 0.010, female: 0.25, sleeve: 0.30, cuff: 0.006, bare: false });
    let coat = top(&b, &Top { g: 0.026, female: 0.25, sleeve: 0.94, cuff: 0.016, bare: false });
    let mut whole = Field::default();
    b.torso(&mut whole, 0.026, 0.25);
    whole.carve_block(v3(0.0, b.j(HIPS).y - 0.200, 0.0), v3(0.17, 0.17, 0.4), Quat::IDENTITY, 0.004);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.205, -0.170), b: v3(0.0, n.y + 0.030, -0.062), ra: 0.020, rb: 0.080 };
    let seam_y = n.y - 0.150;
    let mut arms_ = Field::default();
    b.sleeves(&mut arms_, 0.024, 0.016, 0.94);
    let mut yoke = whole.clone();
    yoke.push(throat, CHEST, 0.006, true);
    let mut chest = yoke.clone();
    yoke.carve_block(v3(0.0, seam_y - 0.5, 0.0), v3(0.5, 0.5, 0.5), Quat::IDENTITY, 0.002);
    chest.carve_block(v3(0.0, seam_y + 0.5, 0.0), v3(0.5, 0.5, 0.5), Quat::IDENTITY, 0.002);
    let pants = legs(&b, 0.020);
    for f in [&shirt, &pants, &coat] {
        b.occlude(f);
    }
    // Tired since the invention of the wheel.
    let looks = Face { iris: [0x43346e, 0xb49df0], line: 0x4a4358, skin: 0xf3dfd6, jaw: 0.92, chin: 0.88, nose: 0.62, tip: -47.0, grace: 0.45, eye: [35.0, -12.5, 21.0, 13.6], tilt: 0.02, soft: 0.55, lash: 0.34, flick: 0.16, brow: [22.5, 17.5, 2.4, -0.10, 0.10], mouth: [-65.5, 11.5, -0.04, 0.15], lips: 0xc98a86, blush: 0.06, age: 0.45, ..Face::default() };
    b.face(&looks);
    let hair = Hair { root: 0x807a9c, tip: 0xddd8ee, full: 9.0, body: 5.0, ..Hair::default() };
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    // What the cap leaves of it: cut at the jaw some time ago, and never since.
    let mut locks = pointed(back(9, [92.0, 268.0], 12.0, -76.0, 100.0, 16.0, 9.0).into_iter().map(|k| k.split(2, 18.0).flip(8.0)).collect());
    locks.extend(pointed(back(7, [104.0, 256.0], 6.0, -52.0, 108.0, 17.0, 12.0).into_iter().map(|k| k.split(2, 22.0).flip(14.0)).collect()));
    locks.extend([
        l([62.0, 24.0], [76.0, -72.0, 34.0], 11.0, 11.0, -4.0).split(2, 11.0),
        l([76.0, 22.0], [88.0, -84.0, 10.0], 14.0, 12.0, 5.0).split(2, 16.0).flip(9.0),
        l([90.0, 20.0], [98.0, -66.0, -14.0], 15.0, 13.0, 5.0).split(2, 18.0).flip(12.0),
        l([-62.0, 24.0], [-77.0, -64.0, 33.0], 11.0, 11.0, 4.0).split(2, 11.0),
        l([-76.0, 22.0], [-89.0, -90.0, 8.0], 14.0, 12.0, -5.0).split(2, 16.0).flip(9.0),
        l([-90.0, 20.0], [-99.0, -60.0, -16.0], 15.0, 13.0, -5.0).split(2, 18.0).flip(12.0),
    ]);
    for (az, x, y, z, w, bend) in [(-56.0f32, -66.0f32, -24.0f32, 56.0f32, 10.0f32, 5.0f32), (-40.0, -50.0, -6.0, 82.0, 12.0, 6.0), (-24.0, -30.0, 6.0, 95.0, 12.0, 5.0), (-9.0, -9.0, -8.0, 103.0, 11.0, 4.0), (4.0, 9.0, 8.0, 101.0, 10.0, -3.0), (20.0, 27.0, -12.0, 98.0, 12.0, -5.0), (37.0, 46.0, 2.0, 84.0, 12.0, -6.0), (54.0, 64.0, -20.0, 58.0, 10.0, -5.0)] {
        locks.push(l([az, 20.0], [x, y, z], w, 8.0, bend));
    }
    b.hair(&hair, &locks);
    let folds = b.creases(0.0062);
    b.wear_folded(&pants, 0.0140, 0.04, Some(&folds), &|_, _| dark);
    b.trousers(&pants, dark);
    b.wear_folded(&shirt, 0.0130, 0.04, Some(&folds), &|_, _| cream);
    b.wear_folded(&arms_, 0.0118, 0.045, Some(&folds), &|_, _| teal);
    b.wear_folded(&chest, 0.0112, 0.045, Some(&folds), &|_, _| teal);
    b.wear_folded(&yoke, 0.0112, 0.045, Some(&folds), &|_, _| cream);
    b.elbows(&coat, teal);
    b.neckline(&whole, throat, 0.0075, teal.tint(0.55));
    b.placket(&whole, teal, (h.y + 0.190, h.y + 0.030), 3, steel(0xd8dde6, 0.3));
    b.flaps(&shirt, Vec2::new(0.050, 0.050), 0.036, 0.030, 0.046, 0.18, cream);
    // Two stripes that shine in headlights: whoever steps in front of cars for a living wears them.
    b.cuffs(&coat, &[(0.42, 0.0150), (0.92, 0.0090)], shine);
    let c = b.j(CHEST);
    b.band(&whole, &ring(c, seam_y - 0.052, Vec2::new(0.16, 0.15), 0.0, 1.0, 44), 0.0170, 0.0016, 0.0010, shine);
    b.band(&whole, &ring(c, seam_y, Vec2::new(0.16, 0.15), 0.0, 1.0, 44), 0.0090, 0.0022, 0.0010, cloth(CORAL));
    // The tag. It says all there is to say.
    b.stud(&whole, v3(0.074, n.y - 0.112, -0.3), |m| {
        m.with(Mat::hex(0xfdfcf6, layer::NONE, 0.5));
        m.cube(v3(0.0, 0.0, 0.004), v3(0.034, 0.0165, 0.0022), 0.001);
        m.with(cloth(CORAL));
        m.cube(v3(0.0, 0.0125, 0.0066), v3(0.034, 0.0042, 0.0006), 0.0);
        m.with(Mat::hex(0x1c2233, layer::NONE, 0.8));
        m.at(v3(0.0, -0.0038, 0.0066), Quat::IDENTITY);
        m.tubes("TEMP", 0.0165, false, 0.0016, true);
        m.pop();
    });
    // A pocket with two pens and a pencil that has been chewed.
    for (x, col, l) in [(-0.066f32, 0xd97757u32, 0.018f32), (-0.077, 0x2f5fb0, 0.021), (-0.088, 0xe2b03c, 0.015)] {
        b.stud(&whole, v3(x, n.y - 0.104, -0.3), |m| {
            m.with(Mat::hex(col, layer::NONE, 0.4));
            m.cylinder(v3(0.0, -0.010, 0.005), v3(0.0, l, 0.006), 0.0034, 0.0030, 7, true);
        });
    }
    b.stud(&whole, v3(-0.077, n.y - 0.126, -0.3), |m| {
        m.with(teal.tint(0.82));
        m.cube(v3(0.0, 0.0, 0.004), v3(0.026, 0.018, 0.0045), 0.002);
    });
    // Work gloves without fingers.
    let mut gloves = Field::default();
    let mut fingers = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.55, 0.0020, 0);
        b.hand(&mut fingers, s, 0.55, 0.0, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.90), w, 0.033, 0.029, 0.01);
    }
    b.wear(&gloves, 0.0070, 0.012, &|_, _| cloth(0xb9b4a6));
    b.wear(&fingers, 0.0055, 0.006, &|_, _| skin(looks.skin));
    skirt_with(&mut b, 0.0, 1.0, 0.735, 0.012, 0.006, teal, Some((shine, 0.0036)), Cord::folds(teal.tint(0.42), 0.0026, 8));
    belt(&mut b, &whole, 0.030, 0.034, leather(0x2b2622), Some(steel(0xb9bcc4, 0.3)));
    b.pouch(&whole, h + v3(0.150, 0.000, -0.070), v3(0.036, 0.040, 0.020), leather(0x4a4238), steel(0xb9bcc4, 0.35));
    b.pouch(&whole, h + v3(-0.160, 0.004, -0.040), v3(0.028, 0.034, 0.018), leather(0x4a4238), steel(0xb9bcc4, 0.35));
    turnups(&mut b, &pants, dark.tint(1.25), 0.18);
    trainers(&mut b, leather(0x4b5166), Mat::hex(0xe9e4d6, layer::NONE, 0.7), cream);
    // The cap: teal, with a pale front and a peak, and an arrow that points down.
    let hs = b.build.head;
    b.skullcap(17.0, 0.6, teal, (teal.tint(0.55), 2.2), &|a| lerp(10.0, 29.0, smoothstep(120.0, 20.0, a.abs())));
    let c = b.head();
    let mut m = Builder::new();
    let at = |az: f32, el: f32, off: f32| c + over(az, el, off) * hs;
    m.with(cream);
    let front: Vec<Vec<Vec3>> = (0..=8).map(|j| (0..=14).map(|i| { let v = j as f32 / 8.0; at(lerp(-40.0, 40.0, i as f32 / 14.0) * lerp(0.62, 1.0, v), lerp(76.0, 28.5, v), 18.4) }).collect()).collect();
    grid(&mut m, &front, &|p| p - c);
    // The peak bends down at both sides.
    for (lift, mat, up) in [(0.0f32, teal, 1.0f32), (-0.0035, teal.tint(0.5), -1.0)] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=6)
            .map(|j| {
                (0..=20)
                    .map(|i| {
                        let (u, v) = (i as f32 / 10.0 - 1.0, j as f32 / 6.0);
                        let p = over(u * 62.0, lerp(24.0, 28.5, 1.0 - u * u), 17.5);
                        let out = 0.056 * (1.0 - u.abs().powf(2.6)) * v;
                        c + (p + v3(u * 0.004 * v, -0.018 * v * v - 0.016 * u * u * v + lift, -out)) * hs
                    })
                    .collect()
            })
            .collect();
        grid(&mut m, &net, &|_| Vec3::Y * up);
    }
    m.with(cloth(CORAL));
    m.at(at(0.0, 50.0, 19.6), Quat::from_rotation_x(0.80));
    m.cube(v3(0.0, 0.010, 0.0) * hs, v3(0.0055, 0.014, 0.0018) * hs, 0.0);
    for x in [-1.0f32, 1.0] {
        m.at(v3(x * 0.0075, -0.0065, 0.0) * hs, Quat::from_rotation_z(-x * 0.80));
        m.cube(Vec3::ZERO, v3(0.0050, 0.0140, 0.0018) * hs, 0.0);
        m.pop();
    }
    m.pop();
    m.with(teal.tint(0.8));
    m.at(at(0.0, 90.0, 18.0), Quat::IDENTITY);
    m.lathe(&[(0.0, 0.006), (0.006, 0.004), (0.008, 0.0)], 12, false);
    m.pop();
    b.attach(HEAD, m);
    // The halo. It came with the job, and it has been repaired with parcel tape.
    let mut m = Builder::new();
    m.at(c + v3(0.012, 0.172, 0.018) * hs, Quat::from_rotation_z(-0.24) * Quat::from_rotation_x(0.13));
    let ring_: Vec<Vec3> = (0..=40).map(|i| { let a = i as f32 / 40.0 * TAU; v3(a.sin() * 0.074, 0.0, a.cos() * 0.074) * hs }).collect();
    m.with(Mat::glow(0xffe6a0, 2.6));
    m.tube(&ring_, &[0.0056 * hs; 41], 8, 1.0, Vec3::Y, false);
    m.with(Mat::hex(0xc9a878, layer::NONE, 0.6));
    let tape: Vec<Vec3> = (0..=5).map(|i| { let a = 0.62 + i as f32 * 0.07; v3(a.sin() * 0.074, 0.0, a.cos() * -0.074) * hs }).collect();
    m.tube(&tape, &[0.0088 * hs; 6], 8, 1.0, Vec3::Y, true);
    m.pop();
    b.attach(HEAD, m);
    b
}

/// A telephone, a clipboard: held like a sword, with the side one reads towards the reader (−X).
pub fn phone(b: &mut Builder) {
    b.with(Mat::hex(0x20242e, layer::NONE, 0.35));
    b.cube(v3(0.0, 0.040, 0.0), v3(0.0050, 0.078, 0.038), 0.005);
    b.with(Mat::glow(0xdfe8f6, 0.85));
    b.cube(v3(-0.0056, 0.040, 0.0), v3(0.0006, 0.071, 0.034), 0.0);
    // A conversation: one is coral, the other is grey.
    for (y, z, w, c) in [(0.088f32, -0.008f32, 0.022f32, CORAL), (0.064, 0.010, 0.019, 0x8796ad), (0.040, -0.006, 0.024, CORAL), (0.016, -0.012, 0.017, CORAL)] {
        b.with(Mat::glow(c, 0.95));
        b.cube(v3(-0.0066, y, z), v3(0.0004, 0.0085, w), 0.0);
    }
    b.with(Mat::hex(0x3a4152, layer::NONE, 0.3));
    b.cube(v3(0.0056, 0.098, 0.020), v3(0.0012, 0.012, 0.010), 0.001);
}

pub fn clipboard(b: &mut Builder) {
    b.with(Mat::hex(0x9a6a42, layer::NONE, 0.7));
    b.cube(v3(0.0, 0.110, 0.0), v3(0.0040, 0.155, 0.110), 0.003);
    b.with(Mat::hex(0xf6f3e8, layer::NONE, 0.8));
    b.cube(v3(-0.0052, 0.098, 0.0), v3(0.0012, 0.134, 0.098), 0.0);
    b.with(Mat::hex(0x5b6377, layer::NONE, 0.8));
    for i in 0..7 {
        b.cube(v3(-0.0068, 0.190 - 0.026 * i as f32, 0.012 * (i % 3) as f32 - 0.010), v3(0.0004, 0.0026, 0.074 - 0.013 * ((i * 2) % 3) as f32), 0.0);
    }
    b.with(Mat::hex(CORAL, layer::NONE, 0.8));
    b.cube(v3(-0.0068, 0.004, 0.040), v3(0.0004, 0.0018, 0.046), 0.0);
    b.with(steel(0xc8d0dc, 0.3));
    b.cube(v3(-0.0070, 0.252, 0.0), v3(0.0060, 0.013, 0.036), 0.003);
    b.cylinder(v3(-0.012, 0.262, -0.030), v3(-0.012, 0.262, 0.030), 0.0050, 0.0050, 8, true);
}
