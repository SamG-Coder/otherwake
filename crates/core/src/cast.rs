//! Everyone in the story, dressed.

use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use crate::villains::*;
use glam::{Mat4, Quat, Vec2, Vec3};

pub const CORAL: u32 = 0xd97757;
/// Where the grip of a sword on somebody's back is, seen from the chest.
pub const BACK: Vec3 = Vec3::new(0.128, 0.225, 0.134);

pub(crate) const HERO: Build = Build { leg: 1.10, torso: 0.93, arm: 0.98, shoulders: 0.86, hips: 0.88, head: 1.27, low: 0.0, bulk: 0.80, scale: 0.95 };

pub(crate) fn hero_face() -> Face {
    Face { iris: [0x123f86, 0x4fb8f6], skin: 0xf8d9c4, tilt: 0.19, soft: 0.08, lash: 0.44, brow: [17.2, 21.8, 5.0, 0.12, 0.09], ..Face::default() }
}
pub(crate) fn hero_hair() -> Hair {
    Hair { root: 0x191d2a, tip: 0x384056, full: 17.0, ..Hair::default() }
}

/// All of the hero's hair but the one strand that is not theirs.
pub(crate) fn hero_locks() -> Vec<Lock> {
    // All of it grows out of one whorl at the back of the crown.
    const WHORL: [f32; 2] = [172.0, 70.0];
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    let mut locks = vec![];
    // The nape: three clumps, none as long as the other, and what fills the gaps between them.
    locks.extend([
        l([150.0, 0.0], [38.0, -78.0, -62.0], 16.0, 4.0, 3.0).tone(0.86),
        l([200.0, 0.0], [-30.0, -80.0, -66.0], 16.0, 4.0, -3.0).tone(0.86),
        l([126.0, 6.0], [70.0, -80.0, -30.0], 17.0, 6.0, 4.0).split(2, 16.0).flip(5.0),
        l([142.0, 2.0], [54.0, -92.0, -60.0], 20.0, 7.0, 5.0).split(2, 20.0).flip(9.0),
        l([176.0, 2.0], [10.0, -118.0, -82.0], 25.0, 8.0, -4.0).split(3, 26.0).flip(12.0),
        l([214.0, 2.0], [-48.0, -100.0, -66.0], 21.0, 7.0, -5.0).split(2, 22.0).flip(9.0),
        l([234.0, 6.0], [-71.0, -78.0, -30.0], 17.0, 6.0, -4.0).split(2, 16.0).flip(5.0),
    ]);
    // Over it the back, in layers that stand off it more and more.
    locks.extend([
        l([128.0, 34.0], [84.0, -52.0, -78.0], 19.0, 11.0, 6.0).split(2, 22.0).flip(13.0),
        l([156.0, 38.0], [40.0, -76.0, -112.0], 22.0, 12.0, 5.0).split(2, 24.0).flip(14.0),
        l([188.0, 38.0], [-14.0, -50.0, -124.0], 21.0, 12.0, -4.0).split(2, 24.0).flip(13.0),
        l([218.0, 36.0], [-62.0, -72.0, -98.0], 21.0, 12.0, -6.0).split(2, 24.0).flip(14.0),
        l([242.0, 34.0], [-90.0, -40.0, -56.0], 18.0, 11.0, -6.0).split(2, 20.0).flip(12.0),
        l([118.0, 54.0], [104.0, -4.0, -64.0], 21.0, 15.0, 7.0).split(2, 24.0).flip(14.0),
        l([146.0, 60.0], [72.0, -30.0, -118.0], 23.0, 16.0, 6.0).split(2, 28.0).flip(15.0),
        l([178.0, 62.0], [6.0, -4.0, -146.0], 24.0, 16.0, -4.0).split(3, 36.0).flip(15.0),
        l([210.0, 60.0], [-66.0, -24.0, -122.0], 23.0, 16.0, -7.0).split(2, 28.0).flip(15.0),
        l([240.0, 54.0], [-104.0, -10.0, -66.0], 21.0, 15.0, -7.0).split(2, 24.0).flip(14.0),
        l([150.0, 74.0], [84.0, 46.0, -88.0], 19.0, 21.0, 9.0).split(2, 20.0).flip(8.0),
        l([170.0, 76.0], [34.0, 50.0, -130.0], 20.0, 22.0, 7.0).split(2, 22.0).flip(9.0),
        l([190.0, 76.0], [-32.0, 58.0, -132.0], 20.0, 22.0, -7.0).split(2, 22.0).flip(9.0),
        l([212.0, 74.0], [-86.0, 56.0, -82.0], 19.0, 21.0, -9.0).split(2, 20.0).flip(8.0),
    ]);
    // Round the ears: before them, over them and behind; no side is like the other.
    locks.extend([
        l([64.0, 36.0], [75.0, -50.0, 30.0], 9.0, 9.0, -3.0),
        l([78.0, 52.0], [92.0, -16.0, 12.0], 17.0, 15.0, 5.0).split(2, 20.0).flip(6.0),
        l([104.0, 50.0], [99.0, -28.0, -24.0], 18.0, 15.0, 5.0).split(2, 22.0).flip(8.0),
        l([110.0, 72.0], [102.0, 24.0, -14.0], 19.0, 19.0, 8.0).split(2, 20.0).flip(7.0),
        l([-66.0, 36.0], [-75.0, -42.0, 29.0], 9.0, 9.0, 3.0),
        l([-80.0, 52.0], [-91.0, -20.0, 10.0], 17.0, 15.0, -5.0).split(2, 20.0).flip(6.0),
        l([-106.0, 50.0], [-99.0, -22.0, -28.0], 18.0, 15.0, -5.0).split(2, 22.0).flip(8.0),
        l([-112.0, 72.0], [-104.0, 32.0, -18.0], 19.0, 19.0, -8.0).split(2, 20.0).flip(7.0),
    ]);
    // A few on the crown will not lie down.
    locks.extend([
        l([172.0, 60.0], [30.0, 140.0, -14.0], 13.0, 15.0, 10.0).spike(),
        l([190.0, 58.0], [-40.0, 146.0, -24.0], 13.0, 15.0, -10.0).spike(),
        l([158.0, 58.0], [66.0, 122.0, -8.0], 13.0, 15.0, 9.0).spike(),
        l([202.0, 58.0], [-74.0, 118.0, -14.0], 13.0, 15.0, -9.0).spike(),
        l([146.0, 56.0], [96.0, 94.0, -14.0], 13.0, 15.0, 9.0).spike(),
        l([214.0, 56.0], [-99.0, 86.0, -18.0], 13.0, 15.0, -9.0).spike(),
        l([24.0, 72.0], [20.0, 126.0, -100.0], 15.0, 17.0, 9.0).spike(),
        l([-30.0, 72.0], [-54.0, 112.0, -106.0], 15.0, 17.0, -9.0).spike(),
        l([60.0, 66.0], [66.0, 110.0, -86.0], 14.0, 26.0, 8.0).spike(),
        l([-60.0, 66.0], [-74.0, 106.0, -84.0], 14.0, 26.0, -8.0).spike(),
    ]);
    // Over the top and down over the brow.
    locks.extend(fall(
        WHORL,
        &[[66.0, -24.0, 11.0, 5.0], [54.0, 0.0, 13.0, 6.0], [40.0, 14.0, 13.0, 6.0], [27.0, 2.0, 12.0, 5.0], [14.0, 12.0, 12.0, 5.0], [2.0, -30.0, 12.5, 8.0], [-13.0, 6.0, 11.0, -4.0], [-28.0, 24.0, 12.0, -6.0], [-43.0, 8.0, 13.0, -7.0], [-56.0, -4.0, 12.0, -7.0], [-68.0, -20.0, 10.0, -6.0]],
        15.0,
    ));
    locks
}

pub fn hero() -> Body {
    let mut b = Body::new(HERO);
    let black = cloth(0x3a404f);
    let steel_dark = steel(0x5b606b, 0.42);
    let line = Mat { emissive: 0.30, ..Mat::hex(0xa8d8ff, layer::NONE, 0.35) };

    let mut shirt = Field::default();
    b.torso(&mut shirt, 0.004, 0.0);
    shirt.limb(NECK, b.j(NECK) + v3(0.0, -0.05, 0.006), b.j(NECK) + v3(0.0, 0.035, 0.010), 0.066, 0.056, 0.02);
    // Only what shows in the opening of the coat: the rest would come through under the arms.
    for x in [-1.0f32, 1.0] {
        shirt.carve_block(b.j(CHEST) + v3(x * 0.302, 0.0, 0.0), v3(0.2, 0.6, 0.4), Quat::IDENTITY, 0.004);
    }
    let mut legs = Field::default();
    b.legs(&mut legs, 0.010);
    let mut coat = Field::default();
    b.torso(&mut coat, 0.020, 0.0);
    b.sleeves(&mut coat, 0.013, 0.008, 0.90);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let open = Solid::Limb { a: v3(0.0, h.y + 0.10, -0.168), b: v3(0.0, n.y + 0.03, -0.095), ra: 0.030, rb: 0.074 };
    coat.push(open, CHEST, 0.012, true);
    coat.carve_block(v3(0.0, h.y - 0.150, 0.0), v3(0.14, 0.17, 0.4), Quat::IDENTITY, 0.004);
    coat.carve_block(v3(0.0, h.y - 0.150, 0.0), v3(0.19, 0.17, 0.15), Quat::IDENTITY, 0.004);
    let mut gloves = Field::default();
    let mut fingers = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.72, 0.0018, 0);
        b.hand(&mut fingers, s, 0.72, 0.0, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.86), w, 0.037, 0.031, 0.01);
    }
    let mut wrap = Field::default();
    b.scarf(&mut wrap, 0.074, 0.030, 0.006);
    for f in [&shirt, &legs, &coat, &gloves, &wrap] {
        b.occlude(f);
    }

    b.face(&hero_face());
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    let mut locks = hero_locks();
    // One strand came out of the light another colour, and stayed so.
    locks.push(Lock { hold: 0.48, ..l([200.0, 66.0], [-50.0, -13.0, 78.0], 7.6, 28.0, -9.0) }.split(3, 17.0).dyed());
    b.hair(&hero_hair(), &locks);
    b.wear(&shirt, 0.014, 0.04, &|_, _| cloth(0x5a6070));
    let creases = b.creases(0.0060);
    b.wear_folded(&legs, 0.0125, 0.04, Some(&creases), &|_, _| cloth(0x3a3c48));
    b.trousers(&legs, cloth(0x3a3c48));
    b.wear_folded(&coat, 0.0110, 0.045, Some(&creases), &|_, _| black);
    b.seams(&coat, black, true, &[]);
    b.elbows(&coat, black);
    let ink = black.tint(0.36);
    for z in [-0.4f32, 0.4] {
        // The yoke, and the seams that run from it to the waist.
        let yoke: Vec<Vec3> = (0..=24).map(|i| { let x = lerp(-0.135, 0.135, i as f32 / 24.0); v3(x, n.y - 0.085 - 0.30 * x.abs() + if z > 0.0 { -0.020 } else { 0.0 }, z) }).collect();
        if z > 0.0 {
            b.band(&coat, &yoke, 0.0046, 0.0010, 0.0003, ink);
        }
        for x in [-1.0f32, 1.0] {
            let dart: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(x * lerp(0.112, 0.082, t), lerp(n.y - 0.135, h.y + 0.060, t), z) }).collect();
            b.band(&coat, &dart, 0.0046, 0.0010, 0.0003, ink);
        }
    }
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                v3(x * (lerp(0.030, 0.074, t) + 0.005), lerp(h.y + 0.085, n.y - 0.01, t), -0.22)
            })
            .collect();
        b.band(&coat, &edge, 0.0065, 0.0022, 0.0006, line);
    }
    b.wear(&gloves, 0.0066, 0.012, &|_, _| leather(0x2a2523));
    b.wear(&fingers, 0.0052, 0.006, &|_, _| skin(0xe3b08e));
    b.boots(0.014, 0.74, leather(0x5a4638), Mat::hex(0x1e1914, layer::NONE, 0.9), Some(leather(0x755a42)));

    b.skirt(&Skirt {
        from: 0.545,
        to: 1.455,
        top: 0.026,
        hem: 0.36,
        r0: Vec2::new(0.151, 0.118),
        r1: Vec2::new(0.265, 0.250),
        folds: 1.0,
        cols: 34,
        strings: 11,
        links: 4,
        wrap: false,
        clear: 0.0,
        stiff: 3.2,
        wind: 0.55,
        outside: black,
        inside: cloth(0x5a2a26),
        trim: Some((line, 0.0028)),
        rag: 0.0,
        cords: vec![Cord::level(line, 0.0016, 0.90), Cord { mat: black.tint(0.36), r: 0.0024, path: (0..=20).map(|i| Vec2::new(0.5, lerp(0.10, 0.99, i as f32 / 20.0))).collect(), taper: false }],
    });
    b.collar(0.098, Vec2::new(0.122, 0.116), 0.11, 0.185, black, cloth(0x5a2a26), Some((line, 0.0021)));

    // Belt, harness and the things hanging off them.
    let belt = leather(0x5a4231);
    let c = b.j(HIPS);
    let mut under = coat.clone();
    under.prims.extend(legs.prims.iter().filter(|p| p.bone == HIPS));
    b.band(&under, &ring(c, c.y + 0.040, Vec2::new(0.17, 0.14), 0.0, 1.0, 44), 0.044, 0.006, 0.001, belt);
    b.buckle(&under, c + v3(0.0, 0.040, -0.16), 0.024, 0.027, 0.009, steel(0xb9bcc4, 0.3));
    // One strap from the belt over the right shoulder and back to the belt.
    let way = [v3(-0.135, c.y + 0.06, -0.145), v3(0.0, lerp(c.y + 0.06, n.y, 0.52), -0.165), v3(0.118, n.y - 0.050, -0.130), v3(0.142, n.y - 0.004, -0.055), v3(0.144, n.y + 0.004, 0.010), v3(0.140, n.y - 0.006, 0.075), v3(0.118, n.y - 0.050, 0.130), v3(0.0, lerp(c.y + 0.06, n.y, 0.52), 0.16), v3(-0.135, c.y + 0.06, 0.15)];
    let strap: Vec<Vec3> = (0..=56).map(|i| curve(&way, i as f32 / 56.0)).collect();
    b.band(&coat, &strap, 0.032, 0.005, 0.001, belt);
    b.buckle(&coat, v3(0.03, lerp(n.y, c.y, 0.33), -0.17), 0.016, 0.019, 0.007, steel(0xb9bcc4, 0.3));
    b.pouch(&under, c + v3(-0.19, 0.012, -0.02), v3(0.034, 0.042, 0.018), leather(0x6b4c36), steel(0xa88a4a, 0.35));
    b.pouch(&under, c + v3(0.13, 0.012, 0.14), v3(0.030, 0.036, 0.017), leather(0x6b4c36), steel(0xa88a4a, 0.35));
    b.spaulder(L, 0.86, steel_dark, steel(0xaeb6c6, 0.3));
    for s in 0..2 {
        // Forearm guards.
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        let d = (w - e).normalize();
        for (t, width, m) in [(0.30f32, 0.024, belt), (0.50, 0.024, belt), (0.80, 0.0065, line)] {
            let q = e.lerp(w, t);
            let x = d.cross(Vec3::Z).normalize();
            let path: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; q + (x * a.cos() + Vec3::Z * a.sin()) * 0.075 }).collect();
            b.band(&coat, &path, width, if width > 0.01 { 0.005 } else { 0.0022 }, 0.0015, m);
        }
    }

    // Two loops on the strap that hold a blade across the back.
    let mut m = Builder::new();
    m.with(leather(0x4a3020));
    let (x, y) = (v3(0.83, -0.558, 0.0), v3(0.558, 0.83, 0.0));
    for t in [0.21f32, 0.50] {
        let c = b.j(CHEST) + BACK - y * t;
        let loop_: Vec<Vec3> = (0..=20).map(|i| { let (s, c2) = (i as f32 / 20.0 * TAU).sin_cos(); c + x * c2 * 0.041 + Vec3::Z * s * 0.0155 }).collect();
        for d in [-0.007f32, 0.0, 0.007] {
            m.tube(&loop_.iter().map(|p| *p + y * d).collect::<Vec<_>>(), &[0.0046; 21], 6, 0.8, Vec3::Z, false);
        }
    }
    b.attach(CHEST, m);

    let coral = cloth(CORAL);
    b.wound(0.074, 0.030, 0.006, coral);
    // Its ends come over the collar and hang down the back.
    b.tail(0.030, 0.0, 0.76, 0.118, 10, coral, 1.35);
    b.tail(0.068, 0.007, 0.62, 0.104, 10, coral, 1.35);
    b
}

/// Things carried in the hand or on the back, modelled point up around the grip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Gear {
    Rusty,
    Guild,
    Starfall,
    Wooden,
    Spear,
    Club,
    Cleaver,
    Knight,
    King,
    Hammer,
    Staff,
    Umbrella,
    Phone,
    Clipboard,
    /// What the Bailiff settles things with.
    Stamp,
    /// The Holy Sword, the real one.
    Holy,
    /// What the Collector opens things with that are not addressed to him.
    Opener,
    /// And what he wears instead of a face. It goes on a head, not into a hand.
    Mask,
}

pub const GEAR: [Gear; 18] = [Gear::Rusty, Gear::Guild, Gear::Starfall, Gear::Wooden, Gear::Spear, Gear::Club, Gear::Cleaver, Gear::Knight, Gear::King, Gear::Hammer, Gear::Staff, Gear::Umbrella, Gear::Phone, Gear::Clipboard, Gear::Stamp, Gear::Holy, Gear::Opener, Gear::Mask];

/// What the villagers have with them.
pub fn carries(who: Who) -> Option<Gear> {
    Some(match who {
        Who::Dagna => Gear::Hammer,
        Who::Sylwen => Gear::Staff,
        Who::Tobb => Gear::Spear,
        Who::Pip => Gear::Wooden,
        Who::Noriko => Gear::Holy,
        _ => return None,
    })
}

/// Blade length from the grip, for trails and hit tests.
pub fn reach(g: Gear) -> f32 {
    match g {
        Gear::Rusty => 0.80,
        Gear::Guild => 0.86,
        Gear::Starfall => 0.92,
        Gear::Wooden => 0.55,
        Gear::Spear => 1.25,
        Gear::Club => 0.62,
        Gear::Cleaver => 0.50,
        Gear::Knight => 0.98,
        Gear::King => 1.45,
        Gear::Hammer => 0.45,
        Gear::Staff => 0.9,
        Gear::Umbrella | Gear::Phone | Gear::Clipboard | Gear::Mask => 0.3,
        Gear::Stamp => 1.10,
        Gear::Holy => 1.32,
        Gear::Opener => 1.40,
    }
}

/// Weapons are modelled point up, with the grip at the origin.
pub fn gear(g: Gear) -> SkinMesh {
    let wood = cloth(0x8a5a34);
    let glow = |c: u32, e: f32| Mat { emissive: e, ..Mat::hex(c, layer::NONE, 0.4) };
    let y0 = 0.075;
    let mut b = Builder::new();
    // A cut stone: two pyramids, base to base.
    let gem = |b: &mut Builder, c: Vec3, r: Vec3, m: Mat| {
        b.with(m);
        b.at(c, Quat::IDENTITY);
        b.lathe(&[(0.0, -r.y), (r.x, 0.0), (0.0, r.y)], 6, true);
        b.pop();
    };
    match g {
        Gear::Umbrella => crate::city::umbrella_in(&mut b),
        Gear::Phone => crate::strangers::phone(&mut b),
        Gear::Clipboard => crate::strangers::clipboard(&mut b),
        Gear::Holy => crate::reborn::holy(&mut b),
        Gear::Opener => crate::reborn::opener(&mut b),
        Gear::Mask => crate::reborn::mask(&mut b),
        Gear::Stamp => {
            // An office stamp, for somebody whose office is a valley.
            b.with(cloth(0x7a3b2e));
            b.lathe(&[(0.0, -0.400), (0.034, -0.385), (0.046, -0.345), (0.040, -0.300), (0.022, -0.270), (0.019, -0.10), (0.021, 0.40), (0.026, 0.80), (0.052, 0.86), (0.0, 0.862)], 10, true);
            b.with(steel(0xd0a04a, 0.30));
            for y in [-0.262f32, 0.46, 0.815] {
                b.lathe(&[(0.024, y - 0.014), (0.033, y), (0.024, y + 0.014)], 10, true);
            }
            b.with(steel(0x3c4152, 0.36));
            b.cube(v3(0.0, 0.960, 0.0), v3(0.205, 0.108, 0.108), 0.016);
            b.with(steel(0xd0a04a, 0.30));
            for x in [-0.120f32, 0.120] {
                b.cube(v3(x, 0.960, 0.0), v3(0.017, 0.114, 0.114), 0.005);
            }
            for x in [-1.0f32, 1.0] {
                b.with(cloth(0x4a1218)).cube(v3(x * 0.222, 0.960, 0.0), v3(0.020, 0.122, 0.122), 0.006);
                // The ink never dries.
                b.with(Mat { emissive: 0.55, ..cloth(0xe5202a) });
                b.cube(v3(x * 0.2425, 0.960, 0.0), v3(0.0025, 0.108, 0.108), 0.0);
                b.with(cloth(0x5a0f16));
                for (y, half) in [(0.052f32, 0.074f32), (0.018, 0.088), (-0.018, 0.058), (-0.052, 0.080)] {
                    b.cube(v3(x * 0.2455, 0.960 + y, 0.004), v3(0.0025, 0.0105, half), 0.0);
                }
            }
        }
        Gear::Rusty => {
            // It has been out in the rain for longer than anyone remembers.
            let s = [
                (0.0, 0.026, 0.026), (0.05, 0.028, 0.028), (0.29, 0.027, 0.027), (0.31, 0.027, 0.018), (0.345, 0.027, 0.026), (0.56, 0.025, 0.025), (0.575, 0.017, 0.025),
                (0.60, 0.019, 0.025), (0.625, 0.025, 0.025), (0.74, 0.024, 0.024), (0.752, 0.024, 0.014), (0.79, 0.023, 0.023), (0.93, 0.019, 0.019), (0.955, 0.004, 0.016), (1.0, -0.004, 0.006),
            ];
            blade(&mut b, y0, 0.72, 0.012, 0.58, &s, steel(0x8a7f74, 0.52), steel(0xb7aca0, 0.42));
            hilt(&mut b, 0.080, steel(0x7a5a40, 0.55), leather(0x5a4030));
            // A strip of the wrapping has come loose.
            b.with(cloth(0xb9a68a));
            b.tube(&[v3(0.012, -0.070, 0.0), v3(0.028, -0.100, 0.004), v3(0.024, -0.140, 0.0), v3(0.036, -0.176, -0.006)], &[0.0030, 0.0085, 0.0080, 0.0010], 4, 0.18, Vec3::Z, true);
        }
        Gear::Guild => {
            let s = [(0.0, 0.024, 0.024), (0.03, 0.033, 0.033), (0.10, 0.030, 0.030), (0.78, 0.028, 0.028), (0.88, 0.026, 0.026), (1.0, 0.0, 0.0)];
            blade(&mut b, y0, 0.80, 0.014, 0.50, &s, steel(0xa9b2c4, 0.30), steel(0xe6ebf4, 0.22));
            hilt(&mut b, 0.0, steel(0xd0a04a, 0.30), leather(0x2f4a86));
            // Brass quillons that sweep forward, and the guild's blue stone.
            b.with(steel(0xd0a04a, 0.30));
            for s in [-1.0f32, 1.0] {
                b.tube(&[v3(0.0, y0 - 0.002, 0.0), v3(s * 0.045, y0 + 0.002, 0.0), v3(s * 0.085, y0 + 0.018, 0.0), v3(s * 0.112, y0 + 0.052, 0.0)], &[0.0165, 0.0125, 0.0100, 0.0010], 6, 0.8, Vec3::Z, true);
            }
            for z in [-1.0f32, 1.0] {
                gem(&mut b, v3(0.0, y0 - 0.001, z * 0.0100), v3(0.0105, 0.0140, 0.0), Mat { emissive: 0.35, ..Mat::hex(0x3f8fff, layer::NONE, 0.25) });
            }
        }
        Gear::Starfall => {
            // Night-blue steel that widens towards the point, forked around a splinter of star.
            let s = [(0.10, 0.043, 0.043), (0.16, 0.036, 0.036), (0.26, 0.031, 0.031), (0.56, 0.038, 0.038), (0.72, 0.040, 0.040), (0.86, 0.031, 0.031), (1.0, 0.0, 0.0)];
            let (night, light) = (steel(0x2d3a63, 0.26), glow(0x7fdcff, 1.25));
            blade(&mut b, y0, 0.90, 0.016, 0.62, &s, night, light);
            for x in [-1.0f32, 1.0] {
                // The two horns of the fork, and barbs outside them.
                b.with(night);
                b.tube(&[v3(x * 0.017, y0 - 0.004, 0.0), v3(x * 0.034, y0 + 0.030, 0.0), v3(x * 0.036, y0 + 0.066, 0.0), v3(x * 0.026, y0 + 0.108, 0.0)], &[0.0090, 0.0120, 0.0110, 0.0080], 6, 0.62, Vec3::Z, true);
                b.with(light);
                b.tuft(v3(x * 0.040, y0 + 0.066, 0.0), v3(x * 0.55, 1.0, 0.0), Vec3::Z, 0.058, 0.0085, 0.0);
                b.with(steel(0xe0b65c, 0.26));
                for (y, l, a) in [(0.010f32, 0.128f32, 0.36f32), (0.000, 0.098, 0.12), (-0.009, 0.066, -0.12)] {
                    for z in [-1.0f32, 1.0] {
                        b.tuft(v3(x * 0.008, y0 + y, 0.0), v3(x, a, 0.0), Vec3::Z * z, l, 0.0115, 0.0);
                    }
                }
            }
            gem(&mut b, v3(0.0, y0 + 0.054, 0.0), v3(0.0145, 0.036, 0.0), glow(0xc8f4ff, 2.6));
            hilt(&mut b, 0.0, steel(0xe0b65c, 0.26), leather(0x2a3358));
            for z in [-1.0f32, 1.0] {
                gem(&mut b, v3(0.0, y0 + 0.001, z * 0.0100), v3(0.0100, 0.0120, 0.0), glow(0x5fd0ff, 1.6));
            }
            // Runes, small and even, up the middle.
            b.with(light);
            for i in 0..6 {
                let y = y0 + 0.26 + 0.090 * i as f32;
                for z in [-1.0f32, 1.0] {
                    b.at(v3(0.0, y, z * 0.0056), Quat::from_rotation_z([0.0, 0.6, -0.6][i % 3]));
                    b.cube(Vec3::ZERO, v3(0.0022, 0.019, 0.0014), 0.0004);
                    b.cube(v3([0.006, -0.006, 0.0][i % 3], 0.004, 0.0), v3(0.0075, 0.0018, 0.0014), 0.0004);
                    b.pop();
                }
            }
        }
        Gear::Wooden => {
            // Two boards and a piece of string.
            let s = [(0.0, 0.024, 0.024), (0.86, 0.024, 0.024), (1.0, 0.0, 0.0)];
            blade(&mut b, y0, 0.46, 0.020, 0.70, &s, cloth(0xc08a52), cloth(0xd9a86c));
            b.with(cloth(0xa87242));
            b.cube(v3(0.0, y0 + 0.004, 0.0), v3(0.076, 0.0145, 0.0135), 0.003);
            b.cylinder(v3(0.0, -0.085, 0.0), v3(0.0, y0, 0.0), 0.0130, 0.0125, 8, true);
            b.with(cloth(0xd8c39a));
            for a in [-0.8f32, 0.8] {
                b.at(v3(0.0, y0 + 0.004, 0.0), Quat::from_rotation_z(a));
                b.cube(Vec3::ZERO, v3(0.0045, 0.026, 0.0160), 0.001);
                b.pop();
            }
        }
        Gear::Knight => {
            // A broken tooth at the root of the blade, and what is left of a flame in the groove.
            let s = [(0.0, 0.034, 0.034), (0.03, 0.055, 0.055), (0.075, 0.036, 0.036), (0.10, 0.045, 0.045), (0.55, 0.041, 0.041), (0.565, 0.041, 0.028), (0.61, 0.040, 0.040), (0.84, 0.038, 0.038), (1.0, 0.0, 0.0)];
            blade(&mut b, y0, 0.92, 0.020, 0.52, &s, steel(0x4b5468, 0.36), steel(0x97a5c0, 0.28));
            hilt(&mut b, 0.125, steel(0x39404f, 0.40), leather(0x22232e));
            b.with(glow(0x5fb4ff, 1.5));
            for z in [-1.0f32, 1.0] {
                b.tuft(v3(0.0, y0 + 0.10, z * 0.0040), Vec3::Y, Vec3::Z * z, 0.54, 0.0062, 0.0);
            }
        }
        Gear::King => {
            // Wide as a door, with teeth where it leaves the guard.
            let s = [
                (0.0, 0.050, 0.050), (0.025, 0.100, 0.100), (0.055, 0.060, 0.060), (0.080, 0.092, 0.092), (0.110, 0.060, 0.060), (0.135, 0.082, 0.082), (0.170, 0.062, 0.062), (0.60, 0.066, 0.066),
                (0.80, 0.072, 0.072), (0.92, 0.044, 0.044), (1.0, 0.0, 0.0),
            ];
            let gold = steel(0xd9a441, 0.28);
            blade(&mut b, y0, 1.42, 0.030, 0.66, &s, steel(0x232a44, 0.32), glow(0x63b0ff, 1.1));
            hilt(&mut b, 0.0, gold, leather(0x1b1d2a));
            b.with(gold);
            for x in [-1.0f32, 1.0] {
                // A guard like half a crown.
                b.tube(&[v3(0.0, y0 - 0.006, 0.0), v3(x * 0.080, y0 - 0.002, 0.0), v3(x * 0.150, y0 + 0.022, 0.0), v3(x * 0.200, y0 + 0.086, 0.0)], &[0.0270, 0.0210, 0.0165, 0.0015], 6, 0.85, Vec3::Z, true);
                for (t, l) in [(0.060f32, 0.050f32), (0.105, 0.062)] {
                    b.tube(&[v3(x * t, y0 + 0.004, 0.0), v3(x * (t + 0.012), y0 - l, 0.0)], &[0.0125, 0.0008], 6, 0.8, Vec3::Z, true);
                }
            }
            for z in [-1.0f32, 1.0] {
                gem(&mut b, v3(0.0, y0 - 0.004, z * 0.0185), v3(0.0185, 0.0250, 0.0), glow(0x4fa6ff, 1.8));
            }
            b.with(glow(0x9fd4ff, 1.8));
            for i in 0..7 {
                let y = y0 + 0.30 + 0.135 * i as f32;
                for z in [-1.0f32, 1.0] {
                    b.at(v3(0.0, y, z * 0.0115), Quat::from_rotation_z([0.0, 0.5, -0.5, 0.8][i % 4]));
                    b.cube(Vec3::ZERO, v3(0.0036, 0.036, 0.0022), 0.0006);
                    b.cube(v3([0.010, -0.010, 0.0, 0.008][i % 4], 0.010, 0.0), v3(0.0140, 0.0032, 0.0022), 0.0006);
                    b.cube(v3([-0.008, 0.008, 0.007, 0.0][i % 4], -0.016, 0.0), v3(0.0100, 0.0032, 0.0022), 0.0006);
                    b.pop();
                }
            }
        }
        Gear::Spear => {
            b.with(wood);
            b.cylinder(v3(0.0, -0.95, 0.0), v3(0.0, 1.05, 0.0), 0.0150, 0.0140, 8, true);
            b.with(steel(0xb9862f, 0.40));
            b.lathe(&[(0.019, 0.97), (0.023, 1.00), (0.018, 1.03), (0.018, 1.07), (0.010, 1.10)], 8, true);
            b.lathe(&[(0.0, -0.99), (0.018, -0.94), (0.019, -0.90)], 8, true);
            let s = [(0.0, 0.010, 0.010), (0.10, 0.030, 0.030), (0.30, 0.040, 0.040), (0.42, 0.034, 0.034), (1.0, 0.0, 0.0)];
            blade(&mut b, 1.07, 0.32, 0.018, 0.46, &s, steel(0xa7b0c0, 0.30), steel(0xe4e9f2, 0.24));
            // A red tassel, so that blood does not run down to the hands. Mostly it looks good.
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU;
                b.with(cloth([0xc0392f, 0xa32c2a][i % 2]));
                let o = v3(a.sin(), 0.0, a.cos());
                b.tuft(v3(0.0, 0.985, 0.0) + o * 0.010, o * 0.34 - Vec3::Y, o, 0.115 + 0.02 * (i % 3) as f32, 0.0125, 0.0);
            }
        }
        Gear::Club => {
            b.with(cloth(0x7a5136));
            let pts: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(0.014 * (t * 7.0).sin(), lerp(-0.10, 0.54, t), 0.012 * (t * 5.0).cos()) }).collect();
            b.tube(&pts, &[0.020, 0.017, 0.018, 0.023, 0.032, 0.046, 0.060, 0.066, 0.046], 7, 1.0, Vec3::Z, true);
            b.with(cloth(0xb49a72));
            for i in 0..3 {
                let y = -0.045 + 0.030 * i as f32;
                b.lathe(&[(0.0195, y - 0.012), (0.0235, y), (0.0195, y + 0.012)], 8, true);
            }
            b.with(cloth(0xe9e0c8));
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let d = v3(a.sin(), 0.25, a.cos()).normalize();
                let p = v3(0.0, 0.32 + 0.019 * i as f32, 0.0) + d * 0.046;
                b.cylinder(p, p + d * 0.052, 0.0110, 0.0005, 5, false);
            }
        }
        Gear::Cleaver => {
            // One edge, much chipped; the back is straight. Somebody bit it, too.
            let s = [
                (0.0, 0.014, 0.016), (0.06, 0.018, 0.034), (0.22, 0.020, 0.050), (0.36, 0.020, 0.058), (0.385, 0.020, 0.042), (0.44, 0.020, 0.060), (0.62, 0.020, 0.066), (0.645, 0.020, 0.048), (0.71, 0.020, 0.068),
                (0.82, 0.018, 0.064), (0.92, -0.006, 0.050), (1.0, -0.028, 0.030),
            ];
            blade(&mut b, y0, 0.42, 0.012, 0.56, &s, steel(0x8c8678, 0.48), steel(0xc9c3b4, 0.36));
            b.with(cloth(0x7a5136));
            b.tube(&[v3(0.0, -0.085, 0.0), v3(0.0, 0.085, 0.0)], &[0.0165, 0.0150], 8, 0.9, Vec3::Z, true);
            b.with(cloth(0xb49a72));
            for i in 0..4 {
                let y = -0.052 + 0.034 * i as f32;
                b.lathe(&[(0.0165, y - 0.013), (0.0195, y), (0.0165, y + 0.013)], 8, true);
            }
        }
        Gear::Hammer => {
            b.with(wood);
            b.cylinder(v3(0.0, -0.14, 0.0), v3(0.0, 0.33, 0.0), 0.0150, 0.0140, 8, true);
            b.with(steel(0x6d778c, 0.36));
            b.cube(v3(0.0, 0.34, 0.0), v3(0.060, 0.036, 0.036), 0.008);
            for x in [-1.0f32, 1.0] {
                b.cube(v3(x * 0.082, 0.34, 0.0), v3(0.020, 0.045, 0.045), 0.009);
            }
            b.with(steel(0xd0a04a, 0.30));
            b.cube(v3(0.0, 0.34, 0.0), v3(0.014, 0.0405, 0.0405), 0.004);
        }
        Gear::Staff => {
            // Grown rather than carved: the head curls round a light.
            b.with(cloth(0x9a7350));
            let pts: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; v3(0.016 * (t * 6.0).sin(), lerp(-0.95, 0.72, t), 0.0) }).collect();
            b.tube(&pts, &[0.0130, 0.0150, 0.0145, 0.0150, 0.0145, 0.0150, 0.0145, 0.0150, 0.0160, 0.0175, 0.0190], 8, 1.0, Vec3::Z, true);
            let c = v3(0.010, 0.905, 0.0);
            let curl: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; let a = -PI * 0.5 - t * 5.1; c + v3(a.cos(), a.sin(), 0.10 * (t * PI).sin()) * lerp(0.185, 0.088, t.sqrt()) }).collect();
            let r: Vec<f32> = (0..=16).map(|i| lerp(0.0190, 0.0050, (i as f32 / 16.0).powf(1.2))).collect();
            b.tube(&curl, &r, 8, 1.0, Vec3::Z, true);
            gem(&mut b, c, v3(0.030, 0.054, 0.0), glow(0x7ff0c0, 1.9));
            for (y, a) in [(0.70f32, 0.9f32), (0.64, -1.0), (0.75, 2.4)] {
                b.with(cloth(0x7fb85a));
                b.tuft(v3(0.0, y, 0.0), v3(a.sin(), 0.55, a.cos() * 0.6), Vec3::Y, 0.078, 0.0165, 0.12);
            }
        }
    }
    let mut m = b.finish().rigid(0);
    m.ink();
    m
}

// ---------------------------------------------------------------- Common garments

pub(crate) struct Top {
    pub g: f32,
    pub female: f32,
    /// How far down the forearm the sleeve goes; 0 stops at the elbow.
    pub sleeve: f32,
    pub cuff: f32,
    /// No sleeves at all.
    pub bare: bool,
}

/// Torso and sleeves, ending under the belt.
pub(crate) fn top(b: &Body, k: &Top) -> Field {
    let mut f = Field::default();
    b.torso(&mut f, k.g, k.female);
    if !k.bare {
        b.sleeves(&mut f, k.g * 0.7, k.cuff, k.sleeve);
    } else {
        for s in 0..2 {
            f.carve(b.j(ARM[s]) + v3(SIDE[s] * 0.052, -0.020, 0.0), v3(0.080, 0.112, 0.2), Quat::from_rotation_z(SIDE[s] * 0.12), 0.010);
        }
    }
    let h = b.j(HIPS);
    f.carve_block(v3(0.0, h.y - 0.200, 0.0), v3(0.17 * b.build.hips.max(b.build.bulk), 0.17, 0.4), Quat::IDENTITY, 0.004);
    f
}
/// The lower end of a long shirt on somebody who sits down: a shell round both thighs, `upto`
/// a part of the way to the knee.
fn lap(b: &Body, g: f32, upto: f32) -> Field {
    let mut f = Field::default();
    let k = b.build.bulk;
    f.ball(HIPS, b.j(HIPS) + v3(0.0, -0.030, 0.006), v3(0.130 * b.build.hips.max(k * 0.92) + g, 0.092 + g, 0.104 * k + g), 0.05);
    let mut end = 0.0;
    for s in 0..2 {
        let (t, n) = (b.j(THIGH[s]), b.j(SHIN[s]));
        let e = t.lerp(n, upto + 0.1);
        end = t.lerp(n, upto).y;
        f.limb(THIGH[s], t + v3(0.0, -0.01, 0.0), e, 0.084 * k + g, 0.066 * k + g + 0.010, 0.07);
        f.ball(THIGH[s], t + v3(0.0, -0.02, 0.040), v3(0.074, 0.082, 0.070) * k + g, 0.05);
    }
    for s in 0..2 {
        let e = b.j(THIGH[s]).lerp(b.j(SHIN[s]), upto);
        f.push(Solid::Limb { a: e + v3(0.0, 0.070, 0.0), b: e - v3(0.0, 0.200, 0.0), ra: 0.050 * k + g * 0.6, rb: 0.076 * k + g * 0.6 }, THIGH[s], 0.004, true);
    }
    f.carve_block(v3(0.0, end - 0.300, 0.0), v3(0.6, 0.300, 0.6), Quat::IDENTITY, 0.004);
    f
}
pub(crate) fn legs(b: &Body, g: f32) -> Field {
    let mut f = Field::default();
    b.legs(&mut f, g);
    f
}
pub(crate) fn arms(b: &Body, from: f32) -> Field {
    let mut f = Field::default();
    let k = b.build.bulk;
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        if from < 1.0 {
            f.ball(CLAV[s], a + v3(-SIDE[s] * 0.022, 0.0, 0.0), v3(0.050, 0.052, 0.050) * k, 0.03);
            f.ball(ARM[s], a.lerp(e, 0.12), v3(0.054, 0.062, 0.055) * k, 0.03);
            f.limb(ARM[s], a.lerp(e, from), e, 0.048 * k, 0.041 * k, 0.03);
            f.ball(ARM[s], a.lerp(e, 0.55) + v3(0.0, 0.0, -0.012), v3(0.044, 0.070, 0.046) * k, 0.03);
        }
        // Under a sleeve there is nothing to see, and nothing that could show through it.
        let hidden = (from - 1.0).max(0.0);
        f.limb(FORE[s], e.lerp(w, hidden), w, lerp(0.040, 0.030, hidden) * k, 0.029 * k, 0.03);
        if hidden == 0.0 {
            f.ball(FORE[s], e.lerp(w, 0.28), v3(0.043, 0.062, 0.043) * k, 0.03);
        }
    }
    f
}
pub(crate) fn belt(b: &mut Body, f: &Field, dy: f32, w: f32, m: Mat, buckle: Option<Mat>) {
    let c = b.j(HIPS);
    let k = b.build.hips.max(b.build.bulk);
    b.band(f, &ring(c, c.y + dy, Vec2::new(0.17, 0.14) * k, 0.0, 1.0, 36), w, 0.006, 0.0015, m);
    if let Some(m) = buckle {
        b.buckle(f, c + v3(0.0, dy, -0.18 * k), w * 0.52, w * 0.60, 0.010, m);
    }
}
pub(crate) fn skirt(b: &mut Body, from: f32, to: f32, hem: f32, flare: f32, over: f32, m: Mat, trim: Option<(Mat, f32)>) {
    skirt_with(b, from, to, hem, flare, over, m, trim, Cord::folds(m.tint(0.42), 0.0030, (9.0 * (to - from)).ceil() as usize));
}
/// The same with something stitched on it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn skirt_with(b: &mut Body, from: f32, to: f32, hem: f32, flare: f32, over: f32, m: Mat, trim: Option<(Mat, f32)>, cords: Vec<Cord>) {
    let k = b.build.hips.max(b.build.bulk);
    let wrap = to - from > 0.99;
    let span = to - from;
    b.skirt(&Skirt {
        from,
        to,
        top: 0.026,
        hem,
        // Close to the waist, so that nobody looks down into it.
        r0: Vec2::new(0.136 * b.build.hips.max(b.build.bulk * 0.92) + 0.018, 0.104 * b.build.bulk + 0.026) + over,
        r1: Vec2::new(0.178 + flare, 0.160 + flare) * k.sqrt() + over * 1.6,
        folds: 1.2,
        cols: (32.0 * span) as usize + 4,
        strings: (12.0 * span).ceil() as usize + if wrap { 0 } else { 1 },
        links: 4,
        wrap,
        clear: over * 2.8,
        stiff: 4.5,
        wind: 0.35,
        outside: m,
        inside: m.tint(0.5),
        trim,
        rag: 0.0,
        cords,
    });
}
pub(crate) fn hands(b: &mut Body, c: u32, curl: f32) {
    hands_from(b, c, curl, 0.35);
}
/// Hands and as much of the forearm as comes out of the sleeve.
pub(crate) fn hands_from(b: &mut Body, c: u32, curl: f32, from: f32) {
    palms(b, c, curl, from, 0.0049);
}
/// The same, as fine as asked for: nobody holds a goblin's hand up to the camera.
pub(crate) fn palms(b: &mut Body, c: u32, curl: f32, from: f32, voxel: f32) {
    let mut f = Field::default();
    for s in 0..2 {
        b.hand(&mut f, s, curl, 0.0, 0);
        b.hand(&mut f, s, curl, 0.0, 1);
        let (e, w, k) = (b.j(FORE[s]), b.j(HAND[s]), b.build.bulk);
        f.limb(FORE[s], e.lerp(w, from), w, lerp(0.041, 0.029, from) * k, 0.029 * k, 0.02);
    }
    b.wear(&f, voxel, 0.008, &|_, _| skin(c));
}
/// Cloth or leather laid over the front, from the chest to the knees, with something drawn
/// on it: spots on the net, or cords.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apron(b: &mut Body, under: &Field, top: f32, hem: f32, w: (f32, f32), m: Mat, trim: Mat, net: (usize, usize), shade: fn(f32, f32) -> f32, cords: &[Cord]) {
    let h = b.j(HIPS);
    let y0 = h.y + top;
    b.sheet(
        &Sheet { parent: HIPS, cols: net.0, rows: net.1, strings: &[0.02, 0.26, 0.5, 0.74, 0.98], links: 4, hold: (top - 0.01) / (y0 - hem), stiff: 5.0, drag: 3.0, gravity: 0.8, wind: 0.3, keep: Keep::Legs(0.004), outside: m, inside: m.tint(0.6), trim: Some((trim, 0.003)), size: Vec2::new(0.5, 0.8), flip: true, shade, cords, ..Sheet::default() },
        &|u, v| {
            let y = lerp(y0, hem, v);
            // Bib above the belt, wide below it.
            let a = PI + (u - 0.5) * 2.0 * lerp(w.0, w.1, smoothstep(h.y + 0.10, h.y + 0.02, y));
            let q = y.max(h.y - 0.08);
            let (p, n) = project(under, v3(h.x + a.sin() * 0.36, q, h.z + a.cos() * 0.36));
            let p = p + n * 0.011;
            let low = q - y;
            v3(p.x * (1.0 + 0.30 * low), y, p.z - 0.05 * low)
        },
    );
}
const DARK_SOLE: u32 = 0x1c1712;
pub(crate) fn sole() -> Mat {
    Mat::hex(DARK_SOLE, layer::NONE, 0.9)
}
pub(crate) fn gold() -> Mat {
    steel(0xc79a45, 0.32)
}

// ---------------------------------------------------------------- Townsfolk

fn maren() -> Body {
    let mut b = Body::new(Build { leg: 1.12, torso: 0.91, arm: 0.95, shoulders: 0.72, hips: 0.92, head: 1.26, low: 0.006, bulk: 0.72, scale: 0.93 });
    b.coarse *= 1.32;
    let female = 0.75;
    let shirt = top(&b, &Top { g: 0.010, female, sleeve: 0.16, cuff: 0.010, bare: false });
    let pants = legs(&b, 0.010);
    let mut vest = top(&b, &Top { g: 0.022, female, sleeve: 0.0, cuff: 0.0, bare: true });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let whole = vest.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.19, -0.150), b: v3(0.0, n.y + 0.025, -0.048), ra: 0.016, rb: 0.074 };
    let rest = b.rig.rest;
    let arm = |s: usize| Solid::Ball { c: rest[ARM[s] as usize] + v3(SIDE[s] * 0.055, -0.02, 0.0), r: v3(0.080, 0.105, 0.2), rot: Quat::from_rotation_z(SIDE[s] * 0.1) };
    vest.push(throat, CHEST, 0.004, true).push(arm(0), CHEST, 0.004, true).push(arm(1), CHEST, 0.004, true);
    let fore = arms(&b, 1.0);
    for f in [&shirt, &pants, &vest] {
        b.occlude(f);
    }
    b.face(&Face { iris: [0x1a5a44, 0x7ad8a8], line: 0x3c363c, skin: 0xf5d0b8, eye: [35.5, -12.5, 21.5, 14.4], soft: 0.30, tilt: 0.16, flick: 0.26, lash: 0.34, lips: 0xc9605a, mouth: [-64.5, 13.5, 0.05, 0.7], brow: [20.4, 20.0, 2.4, 0.10, 0.14], chin: 0.87, tip: -46.0, blush: 0.12, ..Face::lady() });
    let hair = Hair { root: 0x9a98a4, tip: 0xe8e8ee, full: 14.0, part: -28.0, recede: -12.0, ..Hair::default() };
    // Drawn back to the braid: over the crown, from the temples over the ears, up from the nape.
    const BRAID: [f32; 3] = [0.0, -38.0, -108.0];
    let mut locks = both(&[
        drawn(&[[12.0, 80.0], [48.0, 76.0], [78.0, 66.0], [92.0, 52.0], [100.0, 36.0]], BRAID, 17.0, 16.0),
        drawn(&[[60.0, 34.0], [66.0, 20.0], [74.0, 6.0]], BRAID, 13.0, 14.0),
        drawn(&[[118.0, 14.0], [122.0, -8.0], [140.0, -30.0], [160.0, -44.0]], BRAID, 13.0, 9.0),
    ].concat());
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    // From the parting down to the temples; it tucks in behind the ears.
    locks.extend([
        l([-20.0, 72.0], [84.0, 4.0, -22.0], 17.0, 19.0, -14.0).split(2, 14.0),
        l([-10.0, 78.0], [80.0, -14.0, -40.0], 16.0, 18.0, -10.0),
        l([0.0, 74.0], [80.0, -18.0, 14.0], 14.0, 18.0, -13.0),
        l([-40.0, 70.0], [-84.0, 0.0, -22.0], 16.0, 18.0, 10.0).split(2, 14.0),
        l([-46.0, 76.0], [-80.0, -16.0, -40.0], 16.0, 17.0, 8.0),
        l([-42.0, 66.0], [-79.0, -20.0, 14.0], 13.0, 17.0, 9.0),
        // What has slipped out of it before the ears.
        l([24.0, 66.0], [77.0, -96.0, 30.0], 8.5, 19.0, -10.0).split(2, 9.0),
        l([56.0, 40.0], [79.0, -58.0, 14.0], 5.5, 13.0, -5.0),
        l([-52.0, 60.0], [-77.0, -88.0, 29.0], 8.0, 17.0, 9.0).split(2, 8.0),
        l([-60.0, 40.0], [-78.0, -48.0, 12.0], 5.0, 12.0, 5.0),
    ]);
    locks.extend(pointed(swept(
        &[[-14.0, 32.0, 10.0], [3.0, 20.0, 13.0], [19.0, 10.0, 13.0], [35.0, 3.0, 13.0], [50.0, -4.0, 12.0], [63.0, -22.0, 11.0], [-38.0, 20.0, 12.0], [-51.0, 4.0, 12.0], [-63.0, -14.0, 10.0]],
        -28.0,
        18.0,
        0.12,
        0.24,
    )));
    b.hair(&hair, &locks);
    let hs = b.build.head;
    b.braid(&hair, b.head() + v3(0.0, -0.036, 0.100) * hs, v3(0.0, -0.97, 0.16).normalize(), v3(0.0, 0.16, 0.97).normalize(), 0.46, 0.030, cloth(0x3d5a46));
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0145, 0.04, Some(&folds), &|_, _| cloth(0x5a4a3c));
    b.trousers(&pants, cloth(0x5a4a3c));
    b.wear_folded(&shirt, 0.0125, 0.04, Some(&folds), &|_, _| cloth(0xd8cdb8));
    b.wear_folded(&vest, 0.0125, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| cloth(0x3d5a46));
    b.wear(&fore, 0.012, 0.03, &|_, _| skin(0xf3cdb4));
    b.turned(&shirt, 0.115, 0.044, cloth(0xe6dcc8));
    b.placket(&whole, cloth(0x3d5a46), (h.y + 0.165, h.y + 0.062), 3, gold());
    b.darts(&vest, cloth(0x3d5a46), (n.y - 0.155, h.y + 0.062), (0.098, 0.070));
    b.neckline(&whole, throat, 0.0085, gold());
    b.armholes(&whole, &arm, 0.0075, gold());
    b.flaps(&shirt, Vec2::new(0.047, 0.049), 0.040, 0.030, 0.050, 0.16, cloth(0xe6dcc8));
    b.bow(&shirt, v3(0.0, n.y - 0.042, -0.2), 0.044, cloth(0xa03434));
    hands(&mut b, 0xf3cdb4, 0.25);
    b.boots(0.013, 0.80, leather(0x54402f), sole(), None);
    let mut twig = Cord::twig(gold(), 0.0016, 0.845, 0.050, 9);
    twig.extend([Cord::level(gold(), 0.0014, 0.745), Cord::level(gold(), 0.0014, 0.935)]);
    twig.extend(Cord::folds(cloth(0x3d5a46).tint(0.42), 0.0030, 7));
    skirt_with(&mut b, 0.58, 1.42, 0.52, 0.045, 0.0, cloth(0x3d5a46), Some((gold(), 0.0024)), twig);
    belt(&mut b, &vest, 0.040, 0.046, leather(0x5d412b), Some(gold()));
    b.pouch(&vest, h + v3(0.17, 0.010, -0.04), v3(0.036, 0.040, 0.018), leather(0x6b4c36), gold());
    // Lantern badge of the guild.
    b.stud(&vest, v3(-0.085, n.y - 0.115, -0.2), |m| {
        m.with(gold());
        m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        m.lathe(&[(0.0, 0.007), (0.017, 0.006), (0.020, 0.0)], 18, false);
        m.pop();
        m.with(Mat::glow(0xffb45a, 1.2));
        m.cube(v3(0.0, 0.0, 0.007), v3(0.005, 0.008, 0.002), 0.001);
    });
    b
}

fn dagna() -> Body {
    let mut b = Body::new(Build { leg: 0.74, torso: 0.86, arm: 0.88, shoulders: 0.84, hips: 1.02, head: 1.52, low: 0.024, bulk: 0.94, scale: 0.84 });
    b.coarse *= 1.32;
    let female = 0.85;
    let shirt = top(&b, &Top { g: 0.012, female, sleeve: 0.0, cuff: 0.0, bare: true });
    let pants = legs(&b, 0.014);
    let skin_c = 0xf4c4a4;
    let mut gloves = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.55, 0.004, 0);
        b.hand(&mut gloves, s, 0.55, 0.0, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.45), w, 0.058, 0.044, 0.01);
    }
    let bare = arms(&b, 0.10);
    for f in [&shirt, &pants, &gloves] {
        b.occlude(f);
    }
    b.face(&Face { iris: [0x7a3208, 0xf2a83a], line: 0x5a1c0c, skin: skin_c, jaw: 1.00, grace: 0.8, eye: [36.0, -13.0, 21.5, 14.6], brow: [21.0, 19.0, 3.8, 0.12, 0.12], mouth: [-66.0, 15.5, 0.14, 0.3], chin: 0.86, tip: -44.0, blush: 0.60, ..Face::lady() });
    let hair = Hair { root: 0xa02e10, tip: 0xf2702c, full: 13.0, part: 20.0, ..Hair::default() };
    // Parted behind from the crown to the nape, and each half drawn forward to its plait.
    const PLAIT: [f32; 3] = [78.0, -50.0, -2.0];
    let mut locks = both(&[
        drawn(&[[176.0, 82.0], [177.0, 62.0], [176.0, 42.0], [175.0, 22.0], [174.0, 2.0], [172.0, -18.0], [168.0, -38.0]], PLAIT, 16.0, 15.0),
        drawn(&[[20.0, 78.0], [66.0, 78.0], [118.0, 78.0], [58.0, 52.0], [62.0, 30.0]], PLAIT, 17.0, 17.0),
    ].concat());
    locks.extend(pointed(fringe(&[[-73.0, -50.0, 9.0], [-62.0, -20.0, 12.0], [-50.0, 0.0, 12.0], [-37.0, 12.0, 13.0], [-24.0, 0.0, 12.0], [-11.0, 14.0, 12.0], [1.0, -8.0, 11.0], [12.0, 18.0, 9.0], [33.0, 22.0, 11.0], [46.0, 6.0, 12.0], [59.0, -12.0, 12.0], [70.0, -44.0, 9.0]], 20.0, 18.0)));
    b.hair(&hair, &locks);
    b.cowlick(&hair, -0.034, 0.030, 0.0090);
    let hs = b.build.head;
    for x in [-1.0f32, 1.0] {
        b.braid(&hair, b.head() + v3(x * 0.074, -0.056, -0.018) * hs, v3(x * 0.05, -0.93, -0.36).normalize(), v3(x * 0.40, 0.20, -0.89).normalize(), 0.36, 0.036, cloth(0xe0b04a));
    }
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0150, 0.04, Some(&folds), &|_, _| cloth(0x4d4036));
    let hip = b.j(HIPS);
    let chest = b.j(CHEST);
    b.wear_folded(&shirt, 0.0125, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| cloth(0x8b3a2a));
    b.wear(&bare, 0.0125, 0.03, &|_, _| skin(skin_c));
    b.wear(&gloves, 0.0080, 0.012, &|_, _| leather(0x6b4a30));
    b.boots(0.018, 0.62, leather(0x3d2e23), sole(), Some(leather(0x6a4a30)));
    let mut under = shirt.clone();
    under.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS));
    let hide = leather(0x5b3d28);
    let brass = steel(0xc08a3a, 0.36);
    let edge = leather(0x9a6b3c);
    let box_at = |u: f32, v: f32, w: f32, h: f32| Cord { mat: edge, r: 0.0019, path: [[-1.0, -1.0], [-1.0, 0.6], [-0.7, 1.0], [0.7, 1.0], [1.0, 0.6], [1.0, -1.0], [-1.0, -1.0]].windows(2).flat_map(|q| (0..6).map(move |i| { let t = i as f32 / 5.0; Vec2::new(u + lerp(q[0][0], q[1][0], t) * w, v + lerp(q[0][1], q[1][1], t) * h) })).collect(), taper: false };
    let line = |x: f32| Cord { mat: edge, r: 0.0016, path: (0..=24).map(|i| Vec2::new(x, lerp(0.02, 0.97, i as f32 / 24.0))).collect(), taper: false };
    apron(&mut b, &under, chest.y + 0.165 - hip.y, 0.32, (0.60, 1.05), hide, leather(0x3a271a), (18, 16), |_, _| 1.0, &[box_at(0.5, 0.235, 0.24, 0.075), Cord { mat: edge, r: 0.0019, path: (0..=8).map(|i| Vec2::new(lerp(0.26, 0.74, i as f32 / 8.0), 0.185)).collect(), taper: false }, line(0.045), line(0.955), box_at(0.27, 0.72, 0.11, 0.080)]);
    // Two straps over the shoulders that cross behind, each riveted to the bib.
    let top_y = chest.y + 0.160;
    for x in [-1.0f32, 1.0] {
        let over: Vec<Vec3> = (0..=26).map(|i| { let a = lerp(-0.30, 0.78, i as f32 / 26.0) * PI; let y = top_y + 0.010 + 0.10 * a.sin().max(0.0) - 0.20 * (a - PI * 0.5).max(0.0) / PI * 1.4; v3(x * lerp(0.074, -0.030, smoothstep(0.55, 1.0, i as f32 / 26.0)), y, -0.16 * a.cos()) }).skip(6).collect();
        b.band(&shirt, &over, 0.026, 0.004, 0.0015, leather(0x4a3020));
        b.stud(&shirt, v3(x * 0.074, top_y - 0.006, -0.3), |m| {
            m.with(brass);
            m.at(v3(0.0, 0.0, 0.012), Quat::from_rotation_x(PI * 0.5));
            m.lathe(&[(0.0, 0.007), (0.008, 0.005), (0.011, 0.0)], 14, false);
            m.pop();
        });
    }
    belt(&mut b, &under, 0.040, 0.050, leather(0x33241a), None);
    b.pouch(&shirt, hip + v3(-0.24, 0.015, 0.0), v3(0.040, 0.045, 0.022), leather(0x4b3524), steel(0xa8a8a8, 0.35));
    // Goggles pushed up on the forehead.
    let c = b.head();
    let mut m = Builder::new();
    m.with(leather(0x33241a));
    let strap: Vec<Vec3> = (0..=40).map(|i| { let a = i as f32 / 40.0 * 360.0 - 180.0; c + over(a, lerp(-6.0, 34.0, smoothstep(150.0, 30.0, a.abs())), lerp(17.0, 22.0, smoothstep(78.0, 18.0, a.abs())) + 3.0 * smoothstep(110.0, 175.0, a.abs())) * hs }).collect();
    m.tube(&strap, &[0.0105; 41], 8, 0.45, Vec3::Y, false);
    for x in [-1.0f32, 1.0] {
        m.at(c + v3(x * 0.033, 0.064, -0.104) * hs, Quat::from_rotation_y(-x * 0.28) * Quat::from_rotation_x(-PI * 0.5 + 0.35));
        m.with(steel(0xb08a4a, 0.35));
        m.lathe(&[(0.028, -0.012), (0.030, 0.006), (0.026, 0.012), (0.023, 0.008)], 20, true);
        m.with(Mat { metal: 0.0, ..Mat::hex(0x1b2b2b, layer::NONE, 0.05) });
        m.disc(0.006, 0.024, 20, true);
        m.pop();
    }
    b.attach(HEAD, m);
    b
}

fn sylwen() -> Body {
    let mut b = Body::new(Build { leg: 1.15, torso: 0.91, arm: 0.98, shoulders: 0.68, hips: 0.86, head: 1.25, low: 0.004, bulk: 0.68, scale: 0.95 });
    b.coarse *= 1.32;
    let female = 0.7;
    let robe = top(&b, &Top { g: 0.012, female, sleeve: 0.92, cuff: 0.020, bare: false });
    let pants = legs(&b, -0.020);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    for f in [&robe, &pants] {
        b.occlude(f);
    }
    b.face(&Face { iris: [0x0c6646, 0x74f0ae], line: 0x6a5836, skin: 0xfde4d4, ear: 1.0, jaw: 0.86, tilt: 0.20, soft: 0.34, eye: [35.5, -12.0, 21.5, 14.4], lash: 0.32, brow: [21.8, 19.5, 1.9, 0.06, 0.13], mouth: [-64.5, 12.0, 0.04, 0.45], chin: 0.87, tip: -46.0, blush: 0.25, ..Face::lady() });
    let hair = Hair { root: 0xdccb8e, tip: 0xfdf4d0, body: 5.0, full: 11.0, part: 0.01, ..Hair::default() };
    let hs = b.build.head;
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    // Smooth from the parting to the shoulders, and longer still behind.
    let mut locks = curtain(0.0);
    // Parted in the middle, it falls to both sides.
    locks.extend(both(&[
        l([10.0, 74.0], [15.0, 22.0, 92.0], 9.0, 14.0, 5.0),
        l([14.0, 74.0], [33.0, 4.0, 88.0], 11.0, 16.0, 9.0),
        l([20.0, 74.0], [49.0, -10.0, 78.0], 12.0, 17.0, 10.0),
        l([32.0, 74.0], [64.0, -42.0, 62.0], 13.0, 17.0, 9.0),
        l([46.0, 74.0], [76.0, -196.0, 46.0], 13.0, 16.0, 6.0).split(2, 12.0),
        l([66.0, 72.0], [84.0, -150.0, 24.0], 12.0, 15.0, 4.0).split(2, 12.0),
        l([92.0, 74.0], [94.0, -40.0, -14.0], 15.0, 15.0, 4.0),
    ]));
    // One strand is always over the nose.
    locks.push(l([-6.0, 74.0], [5.0, -6.0, 100.0], 6.0, 15.0, -5.0));
    b.hair(&hair, &locks);
    for x in [-1.0f32, 0.0, 1.0] {
        b.mane(&hair, b.head() + v3(x * 0.052, -0.020, 0.092 - 0.012 * x.abs()) * hs, v3(x * 0.07, -0.985, 0.13).normalize(), v3(x * 0.30, 0.13, 0.95).normalize(), if x == 0.0 { 0.66 } else { 0.60 }, 0.046, 4, 2.2, 0.0);
    }
    let folds = b.creases(0.0060);
    let white = cloth(0xdedfcf);
    let green = cloth(0x54735a);
    b.wear_folded(&pants, 0.0160, 0.04, Some(&folds), &|_, _| cloth(0x46503f));
    b.wear_folded(&robe, 0.0120, 0.045, Some(&folds), &|_, _| white);
    b.elbows(&robe, white);
    let mut twig = Cord::twig(gold(), 0.0017, 0.845, 0.060, 12);
    twig.push(Cord::level(gold(), 0.0015, 0.72));
    b.capelet(0.185, green, green.tint(0.5), (gold(), 0.0026), &twig);
    hands_from(&mut b, 0xfde4d4, 0.15, 0.84);
    b.boots(0.008, 0.45, leather(0x6d5b41), sole(), None);
    skirt(&mut b, 0.0, 1.0, 0.115, 0.105, 0.0, white, Some((green, 0.0045)));
    let mut twig = Cord::twig(gold(), 0.0017, 0.87, 0.045, 8);
    twig.push(Cord::level(gold(), 0.0015, 0.79));
    skirt_with(&mut b, 0.60, 1.40, 0.42, 0.095, 0.015, green, Some((gold(), 0.0022)), twig);
    belt(&mut b, &robe, 0.045, 0.070, cloth(0x3f5a46), None);
    belt(&mut b, &robe, 0.022, 0.014, leather(0x7b6142), Some(gold()));
    b.seams(&robe, white, false, &[0.70]);
    b.pouch(&robe, h + v3(0.150, -0.010, -0.060), v3(0.026, 0.032, 0.015), leather(0x7b6142), gold());
    b.pouch(&robe, h + v3(-0.165, 0.0, -0.03), v3(0.034, 0.040, 0.018), leather(0x7b6142), gold());
    // A sprig in her hair, over the temple, and a leaf clasp.
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.with(Mat::hex(0x5f8f4a, layer::NONE, 0.7).model(model::FOLIAGE));
    let at = |t: f32, off: f32| c + over(lerp(-50.0, -96.0, t), lerp(30.0, 52.0, t), off) * hs;
    let stem: Vec<Vec3> = (0..=6).map(|i| at(i as f32 / 6.0, 19.0)).collect();
    m.tube(&stem, &[0.0018, 0.0020, 0.0020, 0.0020, 0.0018, 0.0014, 0.0008], 5, 0.3, Vec3::Y, true);
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let (p, q) = (at(t, 19.0), at(t + 0.16, 23.0));
        let along = (q - p).normalize();
        let up = along.cross((p - c).normalize()).normalize() * if i % 2 == 0 { 1.0 } else { -1.0 };
        let d = (along * 0.9 + up * if i == 6 { 0.0 } else { 0.8 }).normalize() * lerp(0.036, 0.026, t);
        m.tube(&[p, p + d * 0.45 + (p - c).normalize() * 0.004, p + d], &[0.0015, 0.0075, 0.0004], 6, 0.25, Vec3::X, true);
    }
    b.attach(HEAD, m);
    b.stud(&robe, n + v3(0.0, -0.055, -0.2), |m| {
        m.at(v3(0.0, 0.0, 0.020), Quat::IDENTITY);
        m.with(gold());
        m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        m.lathe(&[(0.0, 0.010), (0.012, 0.007), (0.016, 0.0)], 14, false);
        m.pop();
        m.pop();
    });
    b
}

fn tobb() -> Body {
    let mut b = Body::new(Build { leg: 1.06, torso: 0.94, shoulders: 0.92, head: 1.26, bulk: 0.90, scale: 0.96, ..Build::default() });
    b.coarse *= 1.32;
    let mail = top(&b, &Top { g: 0.014, female: 0.0, sleeve: 0.55, cuff: 0.012, bare: false });
    let pants = legs(&b, 0.012);
    let tabard = top(&b, &Top { g: 0.026, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    let mut tab = tabard.clone();
    for s in 0..2 {
        tab.carve_block(b.j(ARM[s]) + v3(SIDE[s] * 0.080, -0.15, 0.0), v3(0.105, 0.35, 0.3), Quat::IDENTITY, 0.008);
    }
    // It ends under the belt; what hangs below is cloth of its own.
    tab.carve_block(v3(0.0, b.j(HIPS).y - 0.180, 0.0), v3(0.4, 0.200, 0.4), Quat::IDENTITY, 0.004);
    let mut gloves = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.85, 0.003, 0);
        b.hand(&mut gloves, s, 0.85, 0.001, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.50), w, 0.052, 0.036, 0.01);
    }
    for f in [&mail, &pants, &tab, &gloves] {
        b.occlude(f);
    }
    let looks = Face { iris: [0x3a4c5c, 0x9cc0d4], line: 0x3c2614, skin: 0xefc2a2, jaw: 1.10, chin: 1.03, nose: 1.15, tip: -56.0, eye: [34.0, -10.5, 18.5, 11.0], soft: 0.6, tilt: 0.02, brow: [20.4, 19.0, 5.0, -0.06, 0.20], mouth: [-79.5, 15.0, 0.06, 0.0], ..Face::default() };
    let face = b.face(&looks);
    let hair = Hair { root: 0x4a2c16, tip: 0x8a5a30, body: 4.0, ..Hair::default() };
    let mut locks = pointed(back(11, [92.0, 268.0], 10.0, -74.0, 92.0, 14.0, 7.0));
    locks.extend(pointed(both(&[lock([66.0, 16.0], [74.0, -50.0, 28.0], 10.0, 6.0), lock([84.0, 14.0], [81.0, -34.0, 6.0], 11.0, 7.0)])));
    // Whatever the hat has left of a fringe, combed to one side.
    for (az, x, y, z, w) in [(-60.0f32, -72.0f32, -22.0f32, 44.0f32, 11.0f32), (-40.0, -57.0, 0.0, 76.0, 16.0), (-16.0, -35.0, 5.0, 91.0, 12.0), (-2.0, -17.0, -5.0, 98.0, 15.0), (14.0, 3.0, 9.0, 99.0, 9.0), (34.0, 25.0, -1.0, 95.0, 17.0), (52.0, 48.0, 5.0, 82.0, 10.0), (66.0, 66.0, -16.0, 56.0, 14.0)] {
        locks.push(Lock { bend: -3.0, ..lock([az, 18.0], [x, y, z], w, 7.0) }.fine());
    }
    b.hair(&hair, &locks);
    b.moustache(&hair, &looks, &face, 41.0, 8.5, 3.0);
    let folds = b.creases(0.0060);
    let chain = cloth(0x808892);
    b.wear_folded(&pants, 0.0150, 0.04, Some(&folds), &|_, _| cloth(0x4d4a40));
    b.trousers(&pants, cloth(0x4d4a40));
    b.elbows(&mail, cloth(0x808892));
    b.wear_folded(&mail, 0.0130, 0.04, Some(&folds), &|_, _| chain);
    let blue = cloth(0x31557a);
    b.wear_folded(&tab, 0.0125, 0.045, Some(&|p| folds(p) * 0.6 * smoothstep(0.012, 0.035, p.x.abs())), &|p, _| if p.x > 0.0 { blue } else { cloth(0xcfc3a4) });
    b.wear(&gloves, 0.0085, 0.012, &|_, _| leather(0x5a4230));
    b.boots(0.013, 0.70, leather(0x4a382a), sole(), None);
    let cream = cloth(0xcfc3a4);
    for (from, m, other) in [(0.365, cream, blue), (0.505, blue, cream), (0.865, blue, cream), (1.005, cream, blue)] {
        // Two colours, and a border of the other one along the hem.
        skirt_with(&mut b, from, from + 0.130, 0.40, 0.03, 0.022, m, Some((gold(), 0.0025)), vec![Cord::level(gold(), 0.0022, 0.86), Cord::zigzag(other, 0.0045, (0.885, 0.945), 4)]);
    }
    skirt(&mut b, 0.0, 1.0, 0.62, -0.010, -0.006, chain, None);
    // The two colours meet under a gold braid, with the lantern of the watch on it.
    let (n, h) = (b.j(NECK), b.j(HIPS));
    for z in [-0.3f32, 0.3] {
        let mut mid: Vec<Vec3> = (0..=16).map(|i| v3(0.0, lerp(h.y + 0.05, n.y - 0.070, i as f32 / 16.0), z)).collect();
        // Up to the very collar, where the chest slopes away.
        mid.extend((1..=9).map(|i| { let a = i as f32 / 9.0 * 1.25; v3(0.0, n.y - 0.070 + a.sin() * 0.3, z * a.cos()) }));
        b.band(&tab, &mid, 0.026, 0.004, 0.0065, gold());
    }
    b.stud(&tab, v3(0.0, n.y - 0.135, -0.3), |m| {
        m.with(gold());
        m.at(v3(0.0, 0.0, 0.004), Quat::from_rotation_z(PI * 0.25));
        m.cube(Vec3::ZERO, v3(0.030, 0.030, 0.005), 0.002);
        m.pop();
        m.with(Mat::glow(0xffb45a, 1.2));
        m.at(v3(0.0, 0.0, 0.009), Quat::from_rotation_z(PI * 0.25));
        m.cube(Vec3::ZERO, v3(0.014, 0.014, 0.004), 0.002);
        m.pop();
    });
    belt(&mut b, &tab, 0.040, 0.046, leather(0x3d2b1e), Some(steel(0xb9bcc4, 0.3)));
    for s in 0..2 {
        b.pauldron(s, 0.86, steel(0x8f949c, 0.35), steel(0xb9bcc4, 0.3));
    }
    // Kettle hat.
    let c = b.head();
    let mut m = Builder::new();
    let big = b.build.head * 0.94;
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(big), Quat::from_rotation_x(0.06), c + v3(0.0, 0.044, 0.006) * b.build.head));
    m.with(steel(0x9298a1, 0.34));
    m.spun(&[(0.156, -0.030), (0.140, -0.016), (0.122, -0.004), (0.113, 0.010), (0.110, 0.034), (0.099, 0.063), (0.075, 0.086), (0.040, 0.098), (0.0, 0.101)], 44);
    // A ridge from the brow to the neck, and the band it is riveted to.
    m.with(steel(0xb9bcc4, 0.3));
    let ridge: Vec<Vec3> = (0..=24).map(|i| { let a = lerp(-1.36, 1.36, i as f32 / 24.0); v3(0.0, 0.004 + 0.0990 * a.cos(), a.sin() * 0.1125) }).collect();
    m.tube(&ridge, &[0.0075; 25], 8, 0.45, Vec3::X, true);
    m.lathe(&[(0.1165, 0.002), (0.1155, 0.018)], 44, true);
    for i in 0..10 {
        let a = (i as f32 + 0.5) / 10.0 * TAU;
        m.at(v3(a.sin() * 0.1160, 0.010, a.cos() * 0.1160), Quat::from_rotation_y(a) * Quat::from_rotation_x(PI * 0.5));
        m.lathe(&[(0.0, 0.0030), (0.0036, 0.0020), (0.0050, 0.0)], 8, false);
        m.pop();
    }
    m.with(steel(0x5b5f66, 0.5));
    m.lathe(&rounded(&[(0.0, 0.090), (0.055, 0.082), (0.088, 0.058), (0.103, 0.030), (0.108, 0.004), (0.156, -0.032)], 16), 44, false);
    m.with(steel(0xb9bcc4, 0.3));
    let brim: Vec<Vec3> = (0..=44).map(|i| { let a = i as f32 / 44.0 * TAU; v3(a.sin() * 0.156, -0.030, a.cos() * 0.156) }).collect();
    m.tube(&brim, &[0.0038; 45], 6, 1.0, Vec3::Y, false);
    m.pop();
    // The strap under his chin.
    let hs = b.build.head;
    m.with(leather(0x4a3222));
    let strap: Vec<Vec3> = (0..=24)
        .map(|i| {
            let a = lerp(-1.0, 1.0, i as f32 / 24.0);
            let down = 1.0 - a.abs().powf(2.6);
            c + v3((a * PI * 0.5).sin() * lerp(0.0775, 0.070, down), lerp(0.030, -0.127, down), lerp(-0.002, -0.034, down)) * hs
        })
        .collect();
    m.tube(&strap, &[0.0068 * hs; 25], 8, 0.35, Vec3::Z, false);
    b.attach(HEAD, m);
    b
}

fn pip() -> Body {
    let mut b = Body::new(Build { leg: 0.84, torso: 0.80, arm: 0.84, shoulders: 0.64, hips: 0.80, head: 1.74, low: 0.030, bulk: 0.72, scale: 0.70 });
    b.coarse *= 1.32;
    let tunic = top(&b, &Top { g: 0.024, female: 0.0, sleeve: 0.35, cuff: 0.018, bare: false });
    let pants = legs(&b, 0.018);
    let fore = arms(&b, 1.25);
    for f in [&tunic, &pants] {
        b.occlude(f);
    }
    b.face(&Face { iris: [0x5e3008, 0xf0ac48], line: 0x3c200e, skin: 0xfad4b8, jaw: 1.02, chin: 0.76, nose: 0.50, tip: -40.0, grace: 0.5, eye: [36.5, -17.0, 21.5, 18.0], soft: 0.80, tilt: 0.02, pupil: 0.98, lash: 0.22, flick: 0.10, brow: [25.0, 15.0, 3.6, -0.04, 0.22], mouth: [-59.0, 12.5, 0.22, 0.0], blush: 0.75, ..Face::default() });
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| lock(root, tip, w, puff).bend(bend).fine();
    let mut locks = pointed(tufts(back(5, [118.0, 242.0], 2.0, -80.0, 84.0, 20.0, 6.0), 2, 20.0));
    // Soft and full, and nobody has cut it for a while.
    locks.extend([
        l([132.0, 40.0], [70.0, -52.0, -78.0], 20.0, 14.0, 5.0).split(2, 24.0).flip(9.0),
        l([164.0, 42.0], [26.0, -58.0, -112.0], 21.0, 14.0, 4.0).split(2, 26.0).flip(10.0),
        l([196.0, 42.0], [-28.0, -54.0, -114.0], 21.0, 14.0, -4.0).split(2, 26.0).flip(10.0),
        l([228.0, 40.0], [-72.0, -56.0, -76.0], 20.0, 14.0, -5.0).split(2, 24.0).flip(9.0),
        l([112.0, 58.0], [104.0, -8.0, -34.0], 21.0, 18.0, 7.0).split(2, 26.0).flip(11.0),
        l([140.0, 62.0], [74.0, -8.0, -104.0], 23.0, 19.0, 6.0).split(3, 34.0).flip(12.0),
        l([174.0, 64.0], [14.0, -4.0, -136.0], 24.0, 19.0, 5.0).split(3, 36.0).flip(12.0),
        l([208.0, 62.0], [-54.0, 0.0, -124.0], 23.0, 19.0, -6.0).split(3, 34.0).flip(12.0),
        l([246.0, 58.0], [-104.0, -10.0, -42.0], 21.0, 18.0, -7.0).split(2, 26.0).flip(11.0),
        l([148.0, 76.0], [92.0, 60.0, -84.0], 20.0, 22.0, 9.0).split(2, 24.0).flip(10.0),
        l([178.0, 78.0], [8.0, 66.0, -138.0], 21.0, 23.0, 7.0).split(2, 26.0).flip(10.0),
        l([212.0, 76.0], [-88.0, 66.0, -92.0], 20.0, 22.0, -9.0).split(2, 24.0).flip(10.0),
        // Round the ears.
        l([64.0, 40.0], [77.0, -52.0, 30.0], 9.0, 10.0, -3.0),
        l([78.0, 54.0], [96.0, -26.0, 10.0], 18.0, 17.0, 6.0).split(2, 24.0).flip(9.0),
        l([100.0, 72.0], [108.0, 30.0, -12.0], 19.0, 20.0, 8.0).split(2, 22.0).flip(9.0),
        l([-64.0, 40.0], [-77.0, -46.0, 30.0], 9.0, 10.0, 3.0),
        l([-80.0, 54.0], [-95.0, -32.0, 8.0], 18.0, 17.0, -6.0).split(2, 24.0).flip(9.0),
        l([-102.0, 72.0], [-109.0, 36.0, -16.0], 19.0, 20.0, -8.0).split(2, 22.0).flip(9.0),
        // And what stands up in spite of the comb.
        l([172.0, 60.0], [40.0, 130.0, -8.0], 9.5, 22.0, 12.0).spike(),
        l([188.0, 58.0], [-44.0, 132.0, -12.0], 9.5, 22.0, -12.0).spike(),
        l([156.0, 58.0], [80.0, 108.0, -10.0], 9.0, 21.0, 10.0).spike(),
        l([204.0, 56.0], [-84.0, 104.0, -12.0], 9.0, 21.0, -10.0).spike(),
        l([24.0, 74.0], [40.0, 112.0, -106.0], 10.0, 22.0, 10.0).spike(),
        l([-24.0, 74.0], [-50.0, 108.0, -106.0], 10.0, 22.0, -10.0).spike(),
        // Behind the ears, down to the collar.
        l([120.0, 8.0], [74.0, -66.0, -40.0], 10.0, 7.0, 3.0).split(2, 12.0).flip(4.0).tone(0.86),
        l([-120.0, 8.0], [-74.0, -62.0, -42.0], 10.0, 7.0, -3.0).split(2, 12.0).flip(4.0).tone(0.86),
    ]);
    locks.extend(fall([168.0, 72.0], &[[-67.0, -26.0, 10.0, -5.0], [-55.0, -2.0, 12.0, -6.0], [-42.0, 10.0, 12.0, -6.0], [-29.0, -4.0, 12.5, -5.0], [-15.0, 12.0, 12.0, -4.0], [-2.0, -14.0, 12.5, 6.0], [12.0, 10.0, 12.0, 4.0], [26.0, 0.0, 12.5, 5.0], [40.0, 13.0, 12.0, 6.0], [54.0, 0.0, 12.0, 6.0], [66.0, -22.0, 10.0, 5.0]], 23.0));
    let hair = Hair { root: 0x6a3a18, tip: 0xc88a48, full: 15.0, ..Hair::default() };
    b.hair(&hair, &locks);
    b.cowlick(&hair, 0.040, 0.042, 0.0105);
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0170, 0.04, Some(&folds), &|p, _| if p.y < 0.34 { skin(0xfad4b8) } else { cloth(0x6a5a44) });
    b.wear_folded(&tunic, 0.0150, 0.045, Some(&folds), &|_, _| cloth(0xc9a24e));
    b.seams(&tunic, cloth(0xc9a24e), true, &[0.28]);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    b.patch(&tunic, v3(0.066, lerp(h.y, n.y, 0.42), -0.3), 0.036, 0.16, cloth(0x9a6a3c));
    b.patch(&pants, b.j(SHIN[L]) + v3(0.0, 0.030, -0.3), 0.034, -0.12, cloth(0x4f7a6a));
    b.wear(&fore, 0.013, 0.03, &|_, _| skin(0xfad4b8));
    hands(&mut b, 0xfad4b8, 0.75);
    b.boots(0.016, 0.42, leather(0x6a4c32), sole(), None);
    skirt(&mut b, 0.0, 1.0, 0.60, 0.045, 0.0, cloth(0xc9a24e), None);
    belt(&mut b, &tunic, 0.040, 0.034, leather(0x4a3222), Some(gold()));
    // A blanket makes a fine cape.
    b.cape(&Cape {
        top: -0.050,
        hem: 0.34,
        wide: 0.62,
        hem_w: 0.27,
        back: 0.115,
        folds: 9.0,
        cols: 14,
        strings: 3,
        links: 5,
        stiff: 1.4,
        wind: 1.0,
        outside: cloth(0xb23a30),
        inside: cloth(0x7a2a24),
        trim: Some((cloth(0xe0c080), 0.004)),
        shade: |u, v| if ((u * 6.0).fract() < 0.10) || ((v * 6.0).fract() < 0.08) { 0.55 } else { 1.0 },
        rag: 0.0,
        roll: 0.0,
        cords: vec![],
    });
    b.wound(0.062, 0.022, 0.030, cloth(0xb23a30));
    b
}

fn mikka() -> Body {
    let mut b = Body::new(Build { leg: 1.10, torso: 0.89, arm: 0.94, shoulders: 0.69, hips: 0.90, bulk: 0.70, head: 1.34, low: 0.020, scale: 0.89 });
    b.coarse *= 1.32;
    let female = 0.8;
    let blouse = top(&b, &Top { g: 0.014, female, sleeve: 0.62, cuff: 0.030, bare: false });
    let pants = legs(&b, 0.004);
    let mut vest = top(&b, &Top { g: 0.024, female, sleeve: 0.0, cuff: 0.0, bare: true });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let whole = vest.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.07, -0.150), b: v3(0.0, n.y + 0.025, -0.048), ra: 0.026, rb: 0.076 };
    let rest = b.rig.rest;
    let arm = |s: usize| Solid::Ball { c: rest[ARM[s] as usize] + v3(SIDE[s] * 0.050, -0.02, 0.0), r: v3(0.082, 0.110, 0.2), rot: Quat::IDENTITY };
    vest.push(throat, CHEST, 0.004, true).push(arm(0), CHEST, 0.004, true).push(arm(1), CHEST, 0.004, true);
    let fore = arms(&b, 1.5);
    let mut wrap = Field::default();
    b.scarf(&mut wrap, 0.060, 0.021, 0.016);
    for f in [&blouse, &pants, &vest, &wrap] {
        b.occlude(f);
    }
    b.face(&Face { iris: [0xa05c04, 0xffd440], line: 0x64280c, skin: 0xfdd9c0, slit: 0.8, tilt: 0.22, jaw: 0.90, eye: [36.5, -14.0, 22.0, 15.6], brow: [23.0, 16.5, 2.4, 0.12, 0.22], mouth: [-65.0, 14.0, 0.26, 0.25], chin: 0.84, tip: -44.0, ears: false, blush: 0.60, ..Face::lady() });
    let hair = Hair { root: 0xc05a18, tip: 0xffb050, full: 16.0, part: 6.0, ..Hair::default() };
    // Fluffy, and it turns up at the ends.
    let mut locks = tufts(back(6, [104.0, 256.0], 14.0, -104.0, 100.0, 22.0, 12.0), 2, 24.0);
    locks.extend(back(7, [84.0, 276.0], 58.0, -84.0, 112.0, 27.0, 20.0).into_iter().map(|l| l.split(3, 34.0).flip(18.0)));
    locks.extend(tufts(back(5, [98.0, 262.0], 74.0, -8.0, 124.0, 27.0, 21.0), 3, 36.0).into_iter().map(|l| l.flip(9.0)));
    locks.extend(both(&[
        lock([72.0, 52.0], [76.0, -112.0, 32.0], 12.0, 17.0).split(2, 14.0).flip(9.0).bend(7.0),
        lock([88.0, 50.0], [92.0, -92.0, 4.0], 18.0, 19.0).split(3, 26.0).flip(18.0).bend(7.0),
        lock([84.0, 68.0], [106.0, -22.0, 0.0], 20.0, 20.0).split(2, 28.0).flip(14.0),
        lock([60.0, 62.0], [68.0, -50.0, 60.0], 9.0, 17.0),
    ]));
    let mut locks = pointed(locks);
    locks.extend(fall([160.0, 80.0], &[[-61.0, -24.0, 10.0, -6.0], [-49.0, 0.0, 12.5, -6.0], [-36.0, 11.0, 12.0, -5.0], [-23.0, -2.0, 12.5, -4.0], [-10.0, 13.0, 11.0, -3.0], [1.0, -14.0, 11.5, 5.0], [13.0, 11.0, 11.0, 4.0], [25.0, 0.0, 12.5, 5.0], [38.0, 12.0, 12.0, 6.0], [50.0, -2.0, 12.0, 6.0], [62.0, -26.0, 10.0, 6.0]], 21.0));
    b.hair(&hair, &locks);
    b.cowlick(&hair, -0.036, 0.034, 0.0085);
    // Cat ears.
    let c = b.head();
    let hs = b.build.head;
    let mut ears = Builder::new();
    for x in [-1.0f32, 1.0] {
        let q = Quat::from_rotation_z(-x * 0.42) * Quat::from_rotation_y(-x * 0.30);
        let base = c + v3(x * 0.050, 0.092, 0.008) * hs;
        for (m, w, l, fwd) in [(hair.mat(0.35).model(model::STANDARD), 0.036, 0.085, 0.0), (skin(0xffb9a6), 0.021, 0.062, -0.0065)] {
            ears.with(m);
            let pts: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; base + q * v3(x * 0.010 * t * t, l * t, fwd + 0.006 * t) * hs }).collect();
            let radii: Vec<f32> = (0..=10).map(|i| { let t = i as f32 / 10.0; (w * (1.0 - t.powf(1.25)) * lerp(0.86, 1.0, smoothstep(0.0, 0.3, t))).max(0.0004) * hs }).collect();
            ears.tube(&pts, &radii, 12, 0.24, q * Vec3::NEG_Z, true);
        }
    }
    b.attach(HEAD, ears);
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0150, 0.045, Some(&folds), &|_, _| cloth(0x4a3444));
    b.trousers(&pants, cloth(0x4a3444));
    b.wear_folded(&blouse, 0.0125, 0.04, Some(&folds), &|_, _| cloth(0xe2d6be));
    b.elbows(&blouse, cloth(0xe2d6be));
    b.wear_folded(&vest, 0.0120, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| cloth(0x9a2f3a));
    b.neckline(&whole, throat, 0.0100, cloth(0xe0b04a));
    b.armholes(&whole, &arm, 0.0090, cloth(0xe0b04a));
    b.darts(&vest, cloth(0x9a2f3a), (n.y - 0.165, h.y + 0.090), (0.108, 0.082));
    b.cuffs(&blouse, &[(0.44, 0.0085), (0.50, 0.0085)], cloth(0x9a2f3a));
    b.wound(0.060, 0.021, 0.016, cloth(0x2f8a86));
    b.wear(&fore, 0.012, 0.03, &|_, _| skin(0xfdd9c0));
    hands(&mut b, 0xfdd9c0, 0.30);
    b.boots(0.010, 0.58, leather(0x7a4b2c), sole(), None);
    let plum = cloth(0x5b3f74);
    let gilt = cloth(0xe0b04a);
    skirt_with(&mut b, 0.0, 1.0, 0.465, 0.120, 0.0, plum, Some((gilt, 0.0032)), [vec![Cord::level(gilt, 0.0026, 0.80), Cord::zigzag(gilt, 0.0026, (0.835, 0.925), 26)], Cord::folds(plum.tint(0.42), 0.0032, 12)].concat());
    let sash = cloth(0x2f8a86);
    let mut waist = vest.clone();
    waist.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS || p.bone == THIGH[0] || p.bone == THIGH[1]));
    belt(&mut b, &waist, 0.045, 0.070, sash, None);
    b.ribbon(HIPS, h + v3(-0.130, 0.040, -0.120), v3(-0.30, -1.0, -0.34).normalize(), v3(0.6, 0.0, -0.8), 0.30, (0.044, 0.066), 4, sash, 0.5);
    b.ribbon(HIPS, h + v3(-0.150, 0.040, -0.100), v3(-0.44, -1.0, -0.26).normalize(), v3(0.5, 0.0, -0.9), 0.22, (0.040, 0.060), 4, sash, 0.5);
    for (x, z) in [(0.17, -0.02), (0.15, 0.09), (-0.17, 0.03)] {
        b.pouch(&vest, h + v3(x, 0.0, z), v3(0.032, 0.036, 0.018), leather(0x7a5230), gold());
    }
    for (i, x) in [-0.020f32, 0.0, 0.020].into_iter().enumerate() {
        b.stud(&vest, h + v3(x * 2.6, 0.045, -0.2), |m| {
            m.with(gold());
            m.at(v3(0.0, -0.006 + 0.003 * (i % 2) as f32, 0.010), Quat::from_rotation_x(PI * 0.5));
            m.lathe(&[(0.0, 0.0045), (0.0095, 0.0035), (0.0120, 0.0)], 14, false);
            m.pop();
        });
    }
    b.pack();
    let t0 = h + v3(0.0, -0.045, 0.118);
    let pts = vec![t0, t0 + v3(0.0, -0.03, 0.11), t0 + v3(0.01, -0.05, 0.22), t0 + v3(0.02, -0.01, 0.32), t0 + v3(0.02, 0.07, 0.38), t0 + v3(0.0, 0.16, 0.39)];
    let chain = Chain { parent: HIPS, pts: vec![], stiff: 5.0, drag: 2.5, gravity: 0.25, wind: 0.15, keep: Keep::Nothing, swing: 0.9, next: None };
    b.rope(HIPS, pts, chain, 4, &|t| 0.021 * (1.0 - t.powf(9.0)).max(0.1) * (0.8 + 0.35 * t), &|t| Mat::hex(if (t * 7.0).fract() < 0.45 { 0xd0702a } else { 0xffc070 }, layer::NONE, 0.8));
    b
}

fn bram() -> Body {
    let mut b = Body::new(Build { leg: 0.96, torso: 0.98, shoulders: 0.98, hips: 1.16, bulk: 1.18, head: 1.32, scale: 0.95, ..Build::default() });
    b.coarse *= 1.32;
    let mut shirt = top(&b, &Top { g: 0.012, female: 0.0, sleeve: 0.12, cuff: 0.012, bare: false });
    let h = b.j(HIPS);
    shirt.ball(SPINE, h + v3(0.0, 0.13, -0.075), v3(0.150, 0.130, 0.120), 0.07);
    let pants = legs(&b, 0.010);
    let fore = arms(&b, 1.24);
    for f in [&shirt, &pants] {
        b.occlude(f);
    }
    let skin_c = 0xf2bd9c;
    let looks = Face { iris: [0x3c5a2a, 0xa8d070], line: 0x5a3416, skin: skin_c, jaw: 1.20, nose: 1.3, tip: -54.0, chin: 1.0, eye: [34.0, -10.0, 17.5, 9.8], soft: 0.8, tilt: 0.0, brow: [18.0, 20.0, 7.0, -0.02, 0.22], mouth: [-77.0, 15.0, 0.16, 0.0], blush: 0.5, ..Face::default() };
    let face = b.face(&looks);
    let hair = Hair { root: 0x6e3c18, tip: 0xb87a40, recede: 8.0, ..Hair::default() };
    let mut locks = pointed(back(13, [98.0, 262.0], 6.0, -76.0, 92.0, 13.0, 4.0));
    // Down before the ears, into the beard.
    locks.extend(pointed(both(&[lock([62.0, 22.0], [73.0, -44.0, 28.0], 11.0, 7.0), lock([76.0, 20.0], [80.0, -36.0, 10.0], 12.0, 8.0)])));
    // A tuft that has got out from under the kerchief.
    locks.extend(pointed(vec![Lock { bend: 6.0, ..lock([16.0, 34.0], [48.0, 9.0, 92.0], 12.0, 15.0) }, Lock { bend: 4.0, ..lock([8.0, 36.0], [26.0, 1.0, 105.0], 13.0, 17.0) }, Lock { bend: 3.0, ..lock([2.0, 35.0], [6.0, 12.0, 108.0], 11.0, 14.0) }, Lock { bend: -5.0, ..lock([-4.0, 34.0], [-15.0, 22.0, 105.0], 8.0, 12.0) }]));
    b.hair(&hair, &locks);
    // A cook's kerchief, knotted behind.
    let kerchief = cloth(0x2f5878);
    b.skullcap(14.0, 2.6, kerchief, (kerchief.tint(1.25), 3.4), &|a| lerp(-26.0, 27.0, smoothstep(165.0, 40.0, a.abs())));
    for x in [-1.0f32, 1.0] {
        let hs = b.build.head;
        let from = b.head() + v3(x * 0.010, -0.022, 0.126) * hs;
        b.ribbon(HEAD, from, v3(x * 0.45, -0.80, 0.42).normalize(), v3(0.8, x * 0.3, -0.3).normalize(), 0.17, (0.030, 0.052), 3, kerchief, 2.0);
    }
    b.beard(&hair, &looks, 46.0);
    b.moustache(&hair, &looks, &face, 45.0, 12.0, 17.0);
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0160, 0.04, Some(&folds), &|_, _| cloth(0x4a4438));
    b.trousers(&pants, cloth(0x4a4438));
    b.wear_folded(&shirt, 0.0135, 0.05, Some(&folds), &|_, _| cloth(0xa8b4a0));
    b.wear(&fore, 0.013, 0.03, &|_, _| skin(skin_c));
    hands(&mut b, skin_c, 0.35);
    b.boots(0.012, 0.40, leather(0x4a3626), sole(), None);
    // Apron, with a slime embroidered by someone who had only heard of slimes.
    let mut under = shirt.clone();
    under.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS));
    b.seams(&shirt, cloth(0xa8b4a0), true, &[]);
    b.turned(&shirt, 0.085, 0.040, cloth(0xb8c4b0));
    b.placket(&shirt, cloth(0xa8b4a0), (b.j(NECK).y - 0.045, h.y + 0.262), 2, cloth(0x5a4a38));
    let blue = cloth(0x3f8fc0);
    let slime = |f: &dyn Fn(f32) -> Vec2, r: f32| Cord { mat: blue, r, path: (0..=28).map(|i| f(i as f32 / 28.0)).collect(), taper: false };
    let c = Vec2::new(0.5, 0.20);
    let dome = slime(&|t| { let a = t * TAU; c + Vec2::new(a.sin() * 0.235 * (1.0 + 0.16 * (-a.cos()).max(0.0)), if a.cos() > 0.0 { -a.cos() * 0.070 } else { -a.cos() * 0.022 }) }, 0.0030);
    let smile = slime(&|t| c + Vec2::new(lerp(-0.055, 0.055, t), -0.006 + 0.010 * (t * PI).sin()), 0.0020);
    let eye = |x: f32| slime(&|t| { let a = t * TAU; c + Vec2::new(x + a.sin() * 0.012, -0.022 + a.cos() * 0.005) }, 0.0036);
    let hem = Cord::level(blue, 0.0022, 0.945);
    let wave = Cord::zigzag(blue, 0.0018, (0.895, 0.925), 14);
    apron(&mut b, &under, 0.27, 0.42, (0.42, 0.92), cloth(0xded6c4), cloth(0xb8ae98), (18, 16), |_, _| 1.0, &[dome, smile, eye(-0.095), eye(0.095), hem, wave]);
    belt(&mut b, &under, 0.040, 0.026, cloth(0xb8ae98), None);
    b
}

#[derive(Clone, Copy)]
struct Folk {
    female: bool,
    build: Build,
    skin: u32,
    hair: u32,
    tip: u32,
    top: u32,
    low: u32,
    accent: u32,
    hat: u8,
    beard: f32,
    iris: [u32; 2],
    line: u32,
}

/// Ambient villagers from one pattern.
fn folk(k: Folk) -> Body {
    let mut b = Body::new(k.build);
    b.coarse *= 1.32;
    let fem = if k.female { 0.8 } else { 0.0 };
    let shirt = top(&b, &Top { g: 0.014, female: fem, sleeve: if k.female { 0.80 } else { 0.45 }, cuff: 0.012, bare: false });
    let pants = legs(&b, if k.female { -0.022 } else { 0.012 });
    let mut vest = top(&b, &Top { g: 0.023, female: fem, sleeve: 0.0, cuff: 0.0, bare: true });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let whole = vest.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.11, -0.150), b: v3(0.0, n.y + 0.025, -0.048), ra: 0.016, rb: 0.078 };
    let rest = b.rig.rest;
    let arm = |s: usize| Solid::Ball { c: rest[ARM[s] as usize] + v3(SIDE[s] * 0.050, -0.02, 0.0), r: v3(0.082, 0.112, 0.2), rot: Quat::IDENTITY };
    vest.push(throat, CHEST, 0.004, true).push(arm(0), CHEST, 0.004, true).push(arm(1), CHEST, 0.004, true);
    for f in [&shirt, &pants, &vest] {
        b.occlude(f);
    }
    let base = if k.female { Face::lady() } else { Face { jaw: 1.06, chin: 0.98, nose: 1.1, tip: -53.0, soft: 0.45, tilt: 0.06, eye: [34.5, -10.5, 19.5, 11.2], brow: [19.4, 20.0, 4.0, 0.02, 0.14], mouth: [-75.0, 15.0, 0.03, 0.12], ..Face::default() } };
    let old = k.beard > 0.0;
    let looks = Face { iris: k.iris, line: k.line, skin: k.skin, age: if old { 1.0 } else { 0.0 }, brow: if old { [18.0, 21.0, 8.0, -0.10, 0.20] } else { base.brow }, ..base };
    let face = b.face(&looks);
    let hair = Hair { root: k.hair, tip: k.tip, body: if k.hat > 0 { 4.0 } else { 7.0 }, full: if k.hat > 0 || old { 0.0 } else { 11.0 }, part: if k.female { 24.0 } else { 0.0 }, recede: if old { 9.0 } else { 0.0 }, ..Hair::default() };
    let hs = b.build.head;
    // Where a tail of hair is tied, high up behind.
    const TIE: [f32; 3] = [0.0, 40.0, -116.0];
    let tail = k.female && k.hat == 0;
    let plait = k.female && k.hat > 0;
    let mut locks = if tail {
        both(&[
            drawn(&[[16.0, 78.0], [40.0, 72.0], [70.0, 68.0], [96.0, 56.0], [104.0, 40.0]], TIE, 17.0, 14.0),
            drawn(&[[58.0, 42.0], [62.0, 27.0], [67.0, 12.0], [75.0, -4.0]], TIE, 14.0, 13.0),
            drawn(&[[112.0, 12.0], [118.0, -10.0], [134.0, -30.0], [152.0, -42.0], [172.0, -46.0]], TIE, 14.0, 9.0),
            pointed(vec![lock([56.0, 48.0], [77.0, -66.0, 28.0], 8.0, 14.0).split(2, 8.0).bend(-6.0)]),
        ].concat())
    } else if plait {
        both(&[
            drawn(&[[50.0, 50.0], [58.0, 40.0], [63.0, 26.0], [68.0, 11.0], [76.0, -4.0]], [0.0, -34.0, -90.0], 14.0, 8.0),
            drawn(&[[116.0, -14.0], [126.0, -24.0], [142.0, -38.0], [160.0, -46.0]], [0.0, -46.0, -92.0], 12.0, 5.0),
            pointed(vec![lock([60.0, 40.0], [78.0, -58.0, 22.0], 6.5, 11.0).split(2, 7.0).bend(-5.0)]),
        ].concat())
    } else if k.hat > 0 {
        pointed(back(13, [98.0, 262.0], 12.0, -78.0, 90.0, 13.0, 6.0))
    } else {
        pointed(tufts(back(7, [96.0, 264.0], 50.0, -74.0, 94.0, 23.0, 10.0), 2, 26.0))
    };
    if !k.female {
        // Down before the ears.
        locks.extend(pointed(both(&[lock([62.0, 22.0], [73.0, -40.0, 28.0], 10.0, 6.0), lock([78.0, 20.0], [81.0, -30.0, 8.0], 12.0, 7.0)])));
    }
    if old {
        // Combed straight back from the forehead.
        for (i, az) in [-70.0f32, -56.0, -42.0, -30.0, -18.0, -6.0, 6.0, 18.0, 30.0, 42.0, 56.0, 70.0].into_iter().enumerate() {
            let up = [-8.0, 4.0, 16.0, 12.0, 24.0, 16.0, 26.0, 14.0, 22.0, 12.0, 6.0, -10.0][i];
            locks.push(Lock { bend: az * 0.12, hold: 0.5, ..lock([az, 54.0 - az.abs() * 0.52], [az * 1.30, up, -112.0 + az.abs() * 0.55], 13.0, 9.0 + (i % 3) as f32 * 1.2) }.fine().flip(5.0));
        }
    } else {
        locks.extend(pointed(swept(
            &[[-70.0, -42.0, 9.0], [-60.0, -16.0, 10.0], [-49.0, 2.0, 11.0], [-37.0, 12.0, 11.0], [-24.0, 6.0, 11.0], [-11.0, 17.0, 11.0], [2.0, 8.0, 10.0], [14.0, 21.0, 9.0], [36.0, 20.0, 10.0], [48.0, 6.0, 11.0], [59.0, -14.0, 10.0], [70.0, -46.0, 9.0]].map(|[x, y, w]| if k.female { [x, y, w] } else { [-x, y + 4.0, w] }),
            if k.female { 24.0 } else { -24.0 },
            if k.hat > 0 { 7.0 } else { 16.0 },
            0.45,
            0.14,
        )));
    }
    b.hair(&hair, &locks);
    if k.female {
        let (from, dir, out) = (b.head() + v3(0.0, -0.045, 0.098) * hs, v3(0.0, -0.96, 0.20).normalize(), v3(0.0, 0.20, 0.96).normalize());
        if k.hat > 0 {
            b.braid(&hair, from, dir, out, 0.36, 0.032, cloth(k.accent));
        } else {
            let from = b.head() + v3(TIE[0], TIE[1], -TIE[2]) * 0.001 * hs;
            b.mane(&hair, from, dir, out, 0.44, 0.046, 5, 2.0, 0.045);
            // The ribbon it is tied with.
            let mut m = Builder::new();
            m.with(cloth(k.accent));
            let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; from + (out * 0.014 + v3(1.0, 0.0, 0.0) * a.sin() * 0.015 + v3(0.0, 0.93, -0.36) * a.cos() * 0.015) * hs }).collect();
            m.tube(&ring, &[0.0062 * hs; 17], 8, 1.0, out, false);
            // Through the ribbon and over into the tail.
            m.with(hair.mat(0.3).model(model::STANDARD));
            let neck: Vec<Vec3> = [(0.000f32, 0.004f32), (0.016, 0.001), (0.030, -0.006), (0.040, -0.020), (0.044, -0.040)].iter().map(|&(o, y)| from + (out * o + v3(0.0, y, 0.0)) * hs).collect();
            m.tube(&neck, &[0.015 * hs, 0.015 * hs, 0.017 * hs, 0.019 * hs, 0.016 * hs], 10, 1.0, v3(1.0, 0.0, 0.0), true);
            b.attach(HEAD, m);
        }
    }
    if old {
        b.beard(&hair, &looks, k.beard * 1000.0);
        b.moustache(&hair, &looks, &face, 47.0, 10.0, 28.0);
    }
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0170, 0.04, Some(&folds), &|_, _| cloth(k.low));
    if !k.female {
        b.trousers(&pants, cloth(k.low));
    }
    b.wear_folded(&shirt, 0.0145, 0.04, Some(&folds), &|_, _| cloth(k.top));
    b.elbows(&shirt, cloth(k.top));
    b.wear_folded(&vest, 0.0140, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| cloth(k.accent));
    palms(&mut b, k.skin, 0.25, if k.female { 0.72 } else { 0.46 }, 0.0064);
    b.neckline(&whole, throat, 0.0085, cloth(k.accent).tint(0.55));
    b.armholes(&whole, &arm, 0.0075, cloth(k.accent).tint(0.55));
    b.darts(&vest, cloth(k.accent), (n.y - 0.170, h.y + 0.062), if k.female { (0.102, 0.074) } else { (0.118, 0.096) });
    if k.female {
        b.cuffs(&shirt, &[(0.74, 0.0075)], cloth(k.accent));
    } else {
        b.turned(&shirt, 0.40, 0.040, cloth(k.top).tint(1.08));
        for x in [-1.0f32, 1.0] {
            b.stud(&vest, v3(x * 0.082, h.y + 0.105, -0.3), |m| {
                m.with(cloth(k.accent).tint(0.55));
                m.cube(Vec3::Z * 0.001, v3(0.030, 0.0055, 0.0020), 0.0008);
            });
        }
    }
    b.placket(&whole, cloth(k.accent), (h.y + 0.092, h.y + 0.060), 1, gold());
    let r = if k.female { 0.047 } else { 0.056 };
    b.flaps(&shirt, Vec2::splat(r), 0.034, 0.026, 0.044, 0.20, cloth(k.top).tint(1.08));
    if k.female {
        b.bow(&shirt, v3(0.0, n.y - 0.042, -0.2), 0.038, cloth(k.low));
    }
    b.boots(0.012, 0.42, leather(0x5a4430), sole(), None);
    if k.female {
        let c = cloth(k.accent);
        skirt_with(&mut b, 0.0, 1.0, 0.16, 0.110, 0.0, cloth(k.low), Some((c, 0.004)), [vec![Cord::level(c, 0.0050, 0.86), Cord::zigzag(c, 0.0022, (0.885, 0.945), 34)], Cord::folds(cloth(k.low).tint(0.42), 0.0032, 11)].concat());
        let c = cloth(k.low).tint(1.1);
        skirt_with(&mut b, 0.36, 0.64, 0.34, 0.085, 0.016, cloth(0xd8d0bc), None, [vec![Cord::level(c, 0.0022, 0.90), Cord::zigzag(c, 0.0020, (0.915, 0.965), 12)], Cord::folds(cloth(0xd8d0bc).tint(0.50), 0.0026, 3)].concat());
    } else if old {
        // He sits all day: his shirt lies on his thighs instead of hanging from the belt.
        let tails = lap(&b, 0.030, 0.66);
        b.wear_folded(&tails, 0.0112, 0.05, Some(&|p| folds(p) * 0.5), &|_, _| cloth(k.top));
    } else {
        skirt(&mut b, 0.0, 1.0, 0.66, 0.030, 0.0, cloth(k.top), None);
    }
    belt(&mut b, &vest, 0.040, 0.040, leather(0x5a4028), Some(steel(0x9a8a6a, 0.4)));
    let c = b.head();
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs * 0.96), Quat::from_rotation_x(0.10), c + v3(0.0, 0.050, 0.010) * hs));
    match k.hat {
        1 => {
            // Straw hat.
            let straw = Mat::hex(0xd0b060, layer::CLOTH, 0.9).tint(1.5);
            m.with(straw);
            m.lathe(&rounded(&[(0.205, -0.030), (0.190, -0.012), (0.114, 0.004), (0.108, 0.050), (0.090, 0.078), (0.046, 0.088), (0.0, 0.089)], 20), 44, false);
            m.with(straw.tint(0.6));
            m.lathe(&[(0.0, 0.076), (0.074, 0.070), (0.094, 0.046), (0.102, -0.002), (0.188, -0.018), (0.205, -0.032)], 30, false);
            m.with(cloth(k.accent));
            m.lathe(&[(0.1165, 0.003), (0.1135, 0.028)], 36, true);
        }
        2 => {
            // Headscarf.
            let c = cloth(k.accent);
            b.skullcap(15.0, 2.6, c, (c.tint(1.25), 3.0), &|a| lerp(-36.0, 52.0, smoothstep(140.0, 40.0, a.abs())));
            for x in [-1.0f32, 1.0] {
                let from = b.head() + v3(x * 0.012, -0.055, 0.110) * hs;
                b.ribbon(HEAD, from, v3(x * 0.50, -0.80, 0.30).normalize(), v3(0.8, x * 0.3, -0.3).normalize(), 0.15, (0.028, 0.050), 3, c, 2.0);
            }
        }
        _ => {}
    }
    m.pop();
    b.attach(HEAD, m);
    b
}

fn villager(i: usize) -> Body {
    let man = Build { leg: 1.08, torso: 0.93, shoulders: 0.84, hips: 0.90, head: 1.26, bulk: 0.82, scale: 0.95, ..Build::default() };
    let woman = Build { leg: 1.11, torso: 0.90, arm: 0.94, shoulders: 0.70, hips: 0.90, head: 1.30, low: 0.008, bulk: 0.71, scale: 0.90 };
    let d = Folk { female: false, build: man, skin: 0xeab994, hair: 0x4a2c18, tip: 0x8a5a34, top: 0xd8c8a0, low: 0x5a5040, accent: 0x7a6236, hat: 1, beard: 0.0, iris: [0x3c5230, 0xa0c878], line: 0x382214 };
    folk(match i {
        0 => d,
        1 => Folk { female: true, build: woman, skin: 0xfad2b8, top: 0xf0e4cc, low: 0xa04a5c, accent: 0x3f8f88, hat: 2, hair: 0x7a3a18, tip: 0xc07840, iris: [0x5a3018, 0xd89050], line: 0x5a2a14, ..d },
        2 => Folk { build: Build { leg: 0.98, shoulders: 0.78, bulk: 0.76, scale: 0.93, ..man }, skin: 0xe8c0a4, hair: 0xb0aeb4, tip: 0xf4f2f0, top: 0x9aa08c, low: 0x4a4a46, accent: 0x46607c, hat: 0, beard: 0.17, iris: [0x44505c, 0xa8bccc], line: 0x8c8a90, ..d },
        _ => Folk { female: true, skin: 0xb67a50, top: 0xf0e0b0, low: 0x2f7480, accent: 0xd88430, hat: 0, hair: 0x1c1418, tip: 0x46343a, iris: [0x3a2010, 0xb87838], line: 0x140c0c, build: woman, ..d },
    })
}

// ---------------------------------------------------------------- Roll call

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Who {
    Hero,
    Maren,
    Dagna,
    Sylwen,
    Tobb,
    Pip,
    Mikka,
    Bram,
    Farmer,
    Weaver,
    Elder,
    Potter,
    Goblin,
    Knight,
    King,
    Prodder,
    Foreman,
    Captain,
    /// The hero, an evening earlier.
    Before,
    Temp,
    /// Three who came the same way.
    Souta,
    Noriko,
    Idris,
    /// And one who was next.
    Collector,
    Bailiff,
}

impl Who {
    pub fn goblin(self) -> bool {
        matches!(self, Who::Goblin | Who::Prodder | Who::Foreman)
    }
    /// Empty armour, more or less.
    pub fn sleepless(self) -> bool {
        matches!(self, Who::Knight | Who::Captain | Who::King)
    }
}

pub const ALL: [(Who, &str); 25] = [
    (Who::Hero, "hero"),
    (Who::Maren, "maren"),
    (Who::Dagna, "dagna"),
    (Who::Sylwen, "sylwen"),
    (Who::Tobb, "tobb"),
    (Who::Pip, "pip"),
    (Who::Mikka, "mikka"),
    (Who::Bram, "bram"),
    (Who::Farmer, "farmer"),
    (Who::Weaver, "weaver"),
    (Who::Elder, "elder"),
    (Who::Potter, "potter"),
    (Who::Goblin, "goblin"),
    (Who::Knight, "knight"),
    (Who::King, "king"),
    (Who::Prodder, "prodder"),
    (Who::Foreman, "foreman"),
    (Who::Captain, "captain"),
    (Who::Before, "before"),
    (Who::Temp, "temp"),
    (Who::Souta, "souta"),
    (Who::Noriko, "noriko"),
    (Who::Idris, "idris"),
    (Who::Collector, "collector"),
    (Who::Bailiff, "bailiff"),
];

pub fn make(who: Who) -> Body {
    let mut b = dress(who);
    b.mesh.verts.shrink_to_fit();
    b.mesh.ink();
    b
}

fn dress(who: Who) -> Body {
    match who {
        Who::Hero => hero(),
        Who::Maren => maren(),
        Who::Dagna => dagna(),
        Who::Sylwen => sylwen(),
        Who::Tobb => tobb(),
        Who::Pip => pip(),
        Who::Mikka => mikka(),
        Who::Bram => bram(),
        Who::Farmer => villager(0),
        Who::Weaver => villager(1),
        Who::Elder => villager(2),
        Who::Potter => villager(3),
        Who::Goblin => goblin(Job::Cutter),
        Who::Prodder => goblin(Job::Prodder),
        Who::Foreman => goblin(Job::Foreman),
        Who::Knight => knight(false),
        Who::Captain => knight(true),
        Who::King => king(),
        Who::Before => crate::strangers::before(),
        Who::Temp => crate::strangers::temp(),
        Who::Souta => crate::reborn::souta(),
        Who::Noriko => crate::reborn::noriko(),
        Who::Idris => crate::reborn::idris(),
        Who::Collector => crate::reborn::collector(),
        Who::Bailiff => crate::reborn::bailiff(),
    }
}
