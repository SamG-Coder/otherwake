//! How bodies move: walking and running worked out from speed, attacks from key poses.

use crate::beast::Stance;
use crate::cast::Who;
use crate::math::*;
use crate::rig::{bone, Pose, Rig, L, R, SIDE};
use glam::{Vec2, Vec3};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Metres covered by one full cycle (two steps) at a speed, for a grown man.
pub fn stride(speed: f32) -> f32 {
    0.95 + 0.40 * speed
}

#[derive(Clone, Copy, Debug)]
pub struct Loco {
    /// In cycles; the left foot strikes at 0, the right one at 0.5.
    pub phase: f32,
    /// Metres per second at scale 1.
    pub speed: f32,
    /// Where the body moves in its own frame: x right, y forward.
    pub dir: Vec2,
    /// 0 arms swing free, 1 a weapon is drawn.
    pub armed: f32,
    /// Leaning into a turn, radians.
    pub bank: f32,
    pub time: f32,
    /// 0 upright, 1 hunched like a goblin.
    pub hunch: f32,
    /// 0 nimble, 1 as heavy as rock.
    pub heavy: f32,
    /// How it is being sped up or slowed down, in its own frame like `dir`, metres per second squared.
    pub push: Vec2,
}

impl Default for Loco {
    fn default() -> Self {
        Loco { phase: 0.0, speed: 0.0, dir: Vec2::Y, armed: 0.0, bank: 0.0, time: 0.0, hunch: 0.0, heavy: 0.0, push: Vec2::ZERO }
    }
}

/// Standing about: breath and a slow shift of weight.
pub fn idle(time: f32, armed: f32, hunch: f32) -> Pose {
    let mut p = Pose::stand();
    let b = (time * 1.7).sin();
    // Every few seconds the weight goes from one leg to the other.
    let w = smoothstep(-0.35, 0.35, (time * 0.43).sin()) * 2.0 - 1.0;
    // Weight on the right leg, the other one eased: nobody in a drawing stands to attention.
    p.hips += v(0.022 + 0.022 * w, -0.010 - 0.004 * b, 0.0);
    p.lean += v(0.0, 0.10, 0.044 + 0.022 * w);
    p.torso += v(0.014 * b - 0.02, -0.06 - 0.03 * w, -0.075 - 0.032 * w);
    p.head += v(-0.012 * b, 0.10 * (time * 0.31).sin(), 0.050);
    p.foot = [v(-0.120, 0.105, -0.085), v(0.085, 0.105, 0.030)];
    p.sole = [v(0.0, 0.42, 0.0), v(0.0, 0.14, 0.0)];
    p.hand = [v(-0.085, -0.950, -0.14), v(0.105, -0.935, -0.02)];
    p.elbow = [v(-0.45, 0.0, 1.0), v(0.60, 0.0, 1.0)];
    for s in 0..2 {
        p.hand[s] += v(SIDE[s] * 0.012 * b, 0.010 * b, 0.0);
    }
    if armed > 0.0 {
        let mut g = guard();
        g.hips.y += 0.008 * b;
        g.hand[R] += v(0.0, 0.018 * b, 0.0);
        g.hand[L] += v(0.0, 0.014 * (time * 1.7 - 0.5).sin(), 0.0);
        g.torso.x += 0.02 * b;
        p = p.lerp(&g, armed);
    }
    hunched(p, hunch)
}

fn hunched(mut p: Pose, k: f32) -> Pose {
    if k > 0.0 {
        p.hips.y -= 0.10 * k;
        p.lean.x += 0.22 * k;
        p.torso.x += 0.42 * k;
        p.head.x -= 0.62 * k;
        for s in 0..2 {
            p.hand[s] += v(SIDE[s] * 0.10, 0.10, -0.14) * k;
            p.foot[s].x += SIDE[s] * 0.05 * k;
        }
    }
    p
}

/// How someone carries themselves while nothing is going on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manner {
    Easy,
    /// Hands folded in front.
    Folded,
    Crossed,
    /// Fists on the hips.
    Akimbo,
    /// One fist on the hip.
    OneHip,
    Behind,
    /// Tool or sword over the shoulder, the other fist on the hip.
    Shouldered,
    /// Leaning on nothing, with a spear upright beside them.
    Post,
    /// One arm across, the other hand at the chin.
    Musing,
    /// Hands behind the back, bending forward a little, head to one side.
    Curious,
}

impl Manner {
    pub fn of(who: Who) -> Manner {
        match who {
            Who::Maren => Manner::Musing,
            Who::Sylwen => Manner::Folded,
            Who::Weaver => Manner::Curious,
            Who::Bram => Manner::Akimbo,
            Who::Mikka => Manner::OneHip,
            Who::Potter => Manner::Crossed,
            Who::Elder | Who::Farmer => Manner::Behind,
            Who::Dagna | Who::Pip => Manner::Shouldered,
            Who::Tobb => Manner::Post,
            Who::Idris => Manner::Folded,
            Who::Collector => Manner::Behind,
            _ => Manner::Easy,
        }
    }
}

/// Something long in the right hand that does not want to be carried: while she walks the point of
/// it runs along the ground behind her, and when she stands it leans on the ground before her.
pub fn drag(rig: &Rig, p: &mut Pose, len: f32, walk: f32) {
    let at = |b: u8| rig.rest[b as usize];
    let w = v(at(bone::THIGH[R]).x + 0.170, at(bone::HIPS).y - 0.045, lerp(-0.045, 0.130, walk));
    p.hand[R] = (w - at(bone::ARM[R])) / rig.arm_len();
    let down = ((w.y + p.hips.y * rig.leg_len() - 0.015) / len).min(0.97);
    let out = (1.0 - down * down).sqrt();
    p.aim[R] = v(lerp(0.42, 0.10, walk), -down / out, lerp(-0.90, 1.0, walk)).normalize();
    p.elbow[R] = v(0.55, 0.0, 1.0);
    p.torso.z -= 0.05;
    p.torso.y -= 0.07 * walk;
}

/// Standing about in one's own way.
pub fn bearing(rig: &Rig, m: Manner, time: f32) -> Pose {
    let mut p = idle(time, 0.0, 0.0);
    let r = &rig.rest;
    let at = |b: u8| r[b as usize];
    let arm = rig.arm_len();
    let k = (at(bone::THIGH[R]).x / 0.088).max(rig.bulk);
    // Half width and depth of the waist with something on.
    let (wx, wz) = (0.150 * k + 0.015, 0.112 * k + 0.015);
    let (hip, chest) = (at(bone::HIPS).y, at(bone::CHEST).y);
    let b = 0.004 * (time * 1.7).sin();
    // A wrist at a place on the body at rest, x outwards; the rest mirrored for the left.
    let put = |p: &mut Pose, s: usize, w: Vec3, aim: Vec3, elbow: Vec3| {
        let m = |q: Vec3| v(q.x * SIDE[s], q.y, q.z);
        p.hand[s] = (m(w) - at(bone::ARM[s])) / arm + v(0.0, b, 0.0);
        p.aim[s] = m(aim).normalize();
        p.elbow[s] = m(elbow);
    };
    let fist = |p: &mut Pose, s: usize| put(p, s, v(wx + 0.052, hip + 0.075, 0.030), v(-0.1, 0.5, 0.85), v(0.80, 0.0, 1.0));
    let wide = |p: &mut Pose| {
        p.hips.x *= 0.3;
        p.lean.z *= 0.3;
        p.torso.z *= 0.3;
        p.head.z *= 0.4;
        p.foot = [v(-0.165, 0.105, -0.050), v(0.165, 0.105, 0.010)];
        p.sole = [v(0.0, 0.34, 0.0), v(0.0, 0.34, 0.0)];
    };
    match m {
        Manner::Easy => {}
        Manner::Folded => {
            put(&mut p, L, v(0.058, hip + 0.028, -wz - 0.055), v(-0.30, 0.75, -0.55), v(0.85, 0.0, 0.7));
            put(&mut p, R, v(0.052, hip + 0.046, -wz - 0.078), v(-0.30, 0.75, -0.55), v(0.85, 0.0, 0.7));
            p.head.x += 0.03;
        }
        Manner::Crossed => {
            let z = -0.125 * k;
            put(&mut p, L, v(-0.075, chest + 0.030, z - 0.052), v(0.0, 1.0, -0.15), v(0.80, -0.65, -0.05));
            put(&mut p, R, v(-0.060, chest - 0.004, z - 0.088), v(0.0, 1.0, -0.15), v(0.80, -0.65, -0.05));
            p.torso.x -= 0.03;
        }
        Manner::Akimbo => {
            wide(&mut p);
            fist(&mut p, L);
            fist(&mut p, R);
            p.torso.x -= 0.05;
        }
        Manner::OneHip => fist(&mut p, R),
        Manner::Behind => {
            wide(&mut p);
            put(&mut p, L, v(0.045, hip + 0.050, wz + 0.040), v(-0.2, 0.9, 0.3), v(0.50, 0.0, 1.0));
            put(&mut p, R, v(0.035, hip + 0.070, wz + 0.062), v(-0.2, 0.9, 0.3), v(0.50, 0.0, 1.0));
            p.torso.x += 0.05;
        }
        Manner::Musing => {
            let s = at(bone::ARM[R]);
            put(&mut p, L, v(-s.x + 0.020, s.y - 0.200, -0.150), v(0.0, 1.0, -0.15), v(0.80, -0.65, -0.05));
            put(&mut p, R, v(0.030, at(bone::HEAD).y - 0.074, -0.150), v(-0.62, 0.30, 0.72), v(0.30, -1.0, -0.15));
            p.head.x += 0.05;
            p.head.z += 0.05;
        }
        Manner::Curious => {
            put(&mut p, L, v(0.030, hip + 0.040, wz + 0.040), v(-0.2, 0.9, 0.3), v(0.50, 0.0, 1.0));
            put(&mut p, R, v(0.020, hip + 0.056, wz + 0.060), v(-0.2, 0.9, 0.3), v(0.50, 0.0, 1.0));
            p.torso.x += 0.10;
            p.head.x -= 0.10;
            p.head.z += 0.11;
        }
        Manner::Shouldered => {
            wide(&mut p);
            fist(&mut p, L);
            let s = at(bone::ARM[R]);
            put(&mut p, R, v(s.x + 0.045, s.y - 0.120, -0.175), v(0.10, 0.55, 0.83), v(0.55, -0.90, 0.10));
            p.torso.x -= 0.04;
        }
        Manner::Post => {
            wide(&mut p);
            p.torso.z = 0.0;
            p.lean.z = 0.0;
            // As high as it takes for the butt to stand on the ground.
            put(&mut p, R, v(at(bone::ARM[R]).x + 0.115, 0.985, -0.215), v(0.0, 1.0, -0.03), v(0.65, -0.70, 0.45));
        }
    }
    p
}

/// On a throne or a bench, hands on the knees.
pub fn sit(time: f32) -> Pose {
    let b = (time * 0.9).sin();
    let mut p = Pose::stand();
    p.hips = v(0.0, -0.50, 0.10);
    p.lean = v(-0.06, 0.0, 0.0);
    p.torso = v(0.20 + 0.02 * b, 0.0, 0.03);
    p.head = v(0.42 + 0.02 * b, 0.06, 0.05);
    p.foot = [v(-0.17, 0.105, -0.46), v(0.18, 0.105, -0.42)];
    p.sole = [v(0.0, 0.2, 0.0), v(0.0, 0.2, 0.0)];
    p.hand = [v(-0.10, -0.62, -0.52), v(0.10, -0.62, -0.52)];
    p.aim = [v(0.75, 0.0, -0.65), v(-0.75, 0.0, -0.65)];
    p.elbow = [v(-0.8, 0.0, 0.5), v(0.8, 0.0, 0.5)];
    p
}

/// A heap of rocks with moss on it, as long as nobody asks.
pub fn heap() -> Pose {
    let mut p = Pose::stand();
    p.hips = v(0.0, -0.62, 0.12);
    p.lean = v(0.28, 0.0, 0.0);
    p.torso = v(0.80, 0.10, 0.06);
    p.head = v(0.75, 0.10, 0.10);
    p.foot = [v(-0.27, 0.105, -0.30), v(0.29, 0.105, -0.24)];
    p.hand = [v(-0.10, -0.86, -0.22), v(0.06, -0.80, -0.34)];
    p.elbow = [v(-0.9, 0.0, 0.4), v(0.9, 0.0, 0.4)];
    p
}

/// Ready to fight: side on, knees bent, blade between you and them.
pub fn guard() -> Pose {
    Pose {
        hips: v(0.02, -0.085, 0.02),
        lean: v(0.06, -0.38, 0.0),
        torso: v(0.10, 0.06, 0.0),
        head: v(-0.08, 0.30, 0.0),
        hand: [v(-0.16, -0.48, -0.44), v(0.22, -0.52, -0.42)],
        aim: [v(0.25, 0.35, -0.9), v(-0.28, 0.62, -0.72)],
        elbow: [v(-0.7, -0.5, 0.5), v(0.8, -0.4, 0.5)],
        foot: [v(-0.16, 0.105, -0.24), v(0.18, 0.105, 0.24)],
        sole: [v(0.0, 0.05, 0.0), v(0.10, 0.65, 0.10)],
        mouth: 0.0,
        lids: 0.0,
    }
}

/// Moves of the feet and everything that follows from them.
pub fn locomotion(k: &Loco) -> Pose {
    let still = idle(k.time, k.armed, k.hunch);
    let go = smoothstep(0.05, 0.9, k.speed);
    // A body leans into what speeds it up and against what stops it.
    let into = |p: &mut Pose| {
        let (f, s) = ((k.push.y * 0.0125).clamp(-0.27, 0.27), (k.push.x * 0.0110).clamp(-0.22, 0.22));
        p.lean.x += f * 0.55;
        p.torso.x += f * 0.45;
        p.head.x -= f * 0.55;
        p.lean.z -= s;
        p.head.z += s * 0.6;
        // Braking lowers it, and the arms swing on.
        let stop = (-f).max(0.0);
        p.hips.y -= 0.30 * stop;
        p.hips.z += 0.10 * stop;
        for h in 0..2 {
            p.hand[h] += v(SIDE[h] * 0.25, 0.35, -0.55) * stop * (1.0 - k.armed * h as f32);
        }
    };
    if go <= 0.0 {
        let mut p = still;
        into(&mut p);
        return p;
    }
    let run = smoothstep(2.2, 4.6, k.speed) * (1.0 - 0.75 * k.heavy);
    let sprint = smoothstep(6.0, 8.2, k.speed);
    let mut p = Pose::stand();
    let duty = lerp(lerp(0.62, 0.38, run), 0.29, sprint);
    let travel = stride(k.speed) * duty / 0.835;
    let dir = v(k.dir.x, 0.0, -k.dir.y);
    let side = k.dir.x.abs();
    for s in 0..2 {
        let x = SIDE[s];
        let ph = (k.phase + 0.5 * s as f32).rem_euclid(1.0);
        let (along, lift, pitch, toe);
        if ph < duty {
            let t = ph / duty;
            along = lerp(0.5, -0.5, t);
            lift = 0.0;
            // Heel first when walking, roll onto the toes at the end.
            let off = smoothstep(0.62, 1.0, t);
            pitch = lerp(-0.24 * (1.0 - run), 0.0, smoothstep(0.0, 0.25, t)) + off * lerp(0.55, 0.85, run);
            toe = off * lerp(0.45, 0.65, run);
        } else {
            let t = (ph - duty) / (1.0 - duty);
            along = lerp(-0.5, 0.5, t * t * (3.0 - 2.0 * t) * 0.6 + t * 0.4) + 0.05 * run * (t * PI).sin();
            // Running heels fly up behind before the knee comes through.
            let early = (t.powf(0.62) * PI).sin();
            lift = lerp(0.10, 0.36, run) * early + 0.12 * sprint * early;
            pitch = lerp(lerp(0.55, 0.85, run), -0.24 * (1.0 - run), smoothstep(0.35, 0.95, t)) + run * 0.55 * early * (1.0 - t);
            toe = 0.4 * (1.0 - t).powi(3);
        }
        let narrow = lerp(0.105, 0.055, run) + 0.05 * side + 0.06 * k.hunch + 0.05 * k.heavy;
        p.foot[s] = v(x * narrow, 0.105 + lift * lerp(1.0, 0.7, k.heavy), 0.0) + dir * (along * travel - 0.02);
        p.sole[s] = v(pitch, lerp(0.14, 0.05, run), toe);
    }
    let a = k.phase * TAU;
    let (sn, cs) = a.sin_cos();
    let c2 = (a * 2.0 + lerp(0.5, 1.15, run)).cos();
    let fwd = k.dir.y;
    p.hips = v(0.020 * sn * (1.0 - run), lerp(-0.045 + 0.016 * c2, -0.085 - 0.040 * c2, run) - 0.02 * sprint - 0.05 * k.heavy, 0.0);
    p.lean = v(lerp(0.03, 0.13, run) * fwd + 0.17 * sprint, lerp(0.10, 0.20, run) * cs, k.bank * 0.7 + 0.035 * sn * (1.0 - run) + k.dir.x * -0.07 * run);
    p.torso = v(lerp(0.02, 0.15, run) * fwd + 0.13 * sprint, -lerp(0.18, 0.44, run) * cs, k.bank * 0.3 + 0.06 * k.heavy * sn);
    p.head = v(-lerp(0.02, 0.20, run) * fwd - 0.27 * sprint, lerp(0.08, 0.24, run) * cs, -k.bank * 0.6);
    for s in 0..2 {
        let x = SIDE[s];
        // Arms swing against the legs.
        let w = if s == 0 { -cs } else { cs };
        let walk = v(x * 0.19, -0.93 + 0.05 * w * w, -0.06 - 0.26 * w);
        let jog = v(x * (0.20 - 0.10 * w.max(0.0)), -0.50 + 0.17 * w, -0.20 - 0.38 * w);
        p.hand[s] = walk.lerp(jog, run);
        p.aim[s] = v(-x * 0.25, lerp(-0.25, 0.75, run), lerp(-0.95, -0.55, run));
        p.elbow[s] = v(x * 0.35, lerp(0.0, -0.25, run), 1.0);
    }
    if k.armed > 0.0 {
        // The blade trails behind on the run.
        let low = v(0.34, -0.72, 0.16 + 0.07 * cs);
        let up = v(0.24, -0.58, -0.34 - 0.05 * cs);
        let h = up.lerp(low, run);
        let aim = v(-0.28, 0.55, -0.78).lerp(v(0.22, -0.18, 0.96), smoothstep(0.35, 0.8, run)).normalize_or(Vec3::X);
        p.hand[R] = p.hand[R].lerp(h, k.armed);
        p.aim[R] = p.aim[R].lerp(aim, k.armed);
        p.elbow[R] = p.elbow[R].lerp(v(0.8, 0.1, 0.6), k.armed);
    }
    p = hunched(p, k.hunch);
    let mut p = still.lerp(&p, go);
    into(&mut p);
    p
}

/// In the air: `rise` is 1 going up, -1 coming down.
pub fn airborne(rise: f32, armed: f32) -> Pose {
    let mut up = Pose::stand();
    up.hips = v(0.0, 0.02, 0.0);
    up.lean = v(0.10, 0.0, 0.0);
    up.torso = v(0.06, 0.12, 0.0);
    up.foot = [v(-0.10, 0.52, -0.26), v(0.11, 0.24, 0.22)];
    up.sole = [v(0.45, 0.1, 0.0), v(0.95, 0.1, 0.3)];
    up.hand = [v(-0.42, -0.35, -0.42), v(0.45, -0.42, 0.18)];
    let mut down = up;
    down.torso = v(0.22, 0.05, 0.0);
    down.head = v(0.10, 0.0, 0.0);
    down.foot = [v(-0.13, 0.22, -0.12), v(0.14, 0.30, 0.10)];
    down.sole = [v(0.35, 0.1, 0.0), v(0.5, 0.1, 0.0)];
    down.hand = [v(-0.70, -0.10, -0.25), v(0.68, -0.05, 0.02)];
    let mut p = down.lerp(&up, smoothstep(-0.8, 0.8, rise));
    if armed > 0.0 {
        p.aim[R] = v(0.35, 0.10, 0.9);
        p.elbow[R] = v(0.9, -0.1, 0.4);
    }
    p
}

// ---------------------------------------------------------------- Key poses

#[derive(Clone, Copy)]
pub struct Key {
    pub t: f32,
    pub pose: Pose,
    /// Come to rest here instead of flowing through.
    pub stop: bool,
}

#[derive(Clone)]
pub struct Clip {
    pub keys: Vec<Key>,
    pub len: f32,
    /// When the blow lands, start and end.
    pub hit: (f32, f32),
    /// Whole-body turn in radians over the clip, start and end of the turn.
    pub spin: (f32, f32, f32),
}

impl Clip {
    fn new(hit: (f32, f32), keys: Vec<Key>) -> Clip {
        let len = keys.last().unwrap().t;
        Clip { keys, len, hit, spin: (0.0, 0.0, 1.0) }
    }
    pub fn at(&self, t: f32) -> Pose {
        let k = &self.keys;
        let n = k.len();
        if t <= k[0].t {
            return k[0].pose;
        }
        if t >= k[n - 1].t {
            return k[n - 1].pose;
        }
        let i = (0..n - 1).find(|&i| t < k[i + 1].t).unwrap();
        let (a, b) = (&k[i], &k[i + 1]);
        let h = b.t - a.t;
        let x = (t - a.t) / h;
        // Cubic Hermite with slopes taken from the neighbours.
        let (h00, h10, h01, h11) = (2.0 * x * x * x - 3.0 * x * x + 1.0, x * x * x - 2.0 * x * x + x, -2.0 * x * x * x + 3.0 * x * x, x * x * x - x * x);
        let mut p = a.pose.lerp(&b.pose, h01 / (h00 + h01));
        if !a.stop && i > 0 {
            p = p.add(&k[i - 1].pose, &b.pose, h10 * h / (b.t - k[i - 1].t));
        }
        if !b.stop && i + 2 < n {
            p = p.add(&a.pose, &k[i + 2].pose, h11 * h / (k[i + 2].t - a.t));
        }
        p
    }
    pub fn turn(&self, t: f32) -> f32 {
        let (a, t0, t1) = self.spin;
        a * smoothstep(t0, t1, t)
    }
}

/// Small edits on top of a pose, so that keys stay readable.
impl Pose {
    pub fn body(mut self, hips: Vec3, lean: Vec3, torso: Vec3) -> Pose {
        self.hips = hips;
        self.lean = lean;
        self.torso = torso;
        // Eyes stay on the enemy.
        self.head = v(-0.55 * (lean.x + torso.x), -(lean.y + torso.y).clamp(-1.1, 1.1), 0.0);
        self
    }
    pub fn right(mut self, hand: Vec3, aim: Vec3) -> Pose {
        self.hand[R] = hand;
        self.aim[R] = aim.normalize();
        self
    }
    pub fn left(mut self, hand: Vec3, aim: Vec3) -> Pose {
        self.hand[L] = hand;
        self.aim[L] = aim.normalize();
        self
    }
    pub fn elbows(mut self, l: Vec3, r: Vec3) -> Pose {
        self.elbow = [l, r];
        self
    }
    /// Feet on the ground: x and z of the left foot, then of the right one.
    pub fn feet(mut self, l: (f32, f32), r: (f32, f32)) -> Pose {
        self.foot = [v(l.0, 0.105, l.1), v(r.0, 0.105, r.1)];
        let heel = |z: f32| if z > 0.30 { 0.55 } else { 0.0 };
        self.sole = [v(heel(l.1), 0.12, heel(l.1) * 0.8), v(heel(r.1), 0.40, heel(r.1) * 0.8)];
        self
    }
    /// The left hand joins the right one on a long grip.
    pub fn both(mut self) -> Pose {
        // Hands are measured from their own shoulders, 0.65 arm lengths apart.
        self.hand[L] = self.hand[R] + v(0.65, 0.0, 0.0) - self.aim[R] * 0.17;
        self.aim[L] = self.aim[R];
        self
    }
}

fn key(t: f32, pose: Pose) -> Key {
    Key { t, pose, stop: false }
}
fn hold(t: f32, pose: Pose) -> Key {
    Key { t, pose, stop: true }
}

/// Named moves. Times are for a quick human; slower fighters stretch them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Move {
    Slash1,
    Slash2,
    Slash3,
    Finisher,
    Heavy,
    Thrust,
    Overhead,
    Sweep,
    Slam,
    Stomp,
    Punch,
    LeapSlash,
    Cast,
    CastBoth,
    Throw,
    Dash,
    Flinch,
    Fall,
    Rise,
    Die,
    Drink,
    Pick,
    Kneel,
    Wave,
    Cheer,
    Explain,
    Shrug,
    Bow,
    Hammer,
    Roar,
    Block,
    Parried,
    Draw,
    Sever,
    Touch,
    /// Dodges with the eyes on somebody: straight back, and to the right.
    Back,
    Aside,
}

pub const MOVES: [(Move, &str); 37] = [
    (Move::Slash1, "slash1"),
    (Move::Slash2, "slash2"),
    (Move::Slash3, "slash3"),
    (Move::Finisher, "finisher"),
    (Move::Heavy, "heavy"),
    (Move::Thrust, "thrust"),
    (Move::Overhead, "overhead"),
    (Move::Sweep, "sweep"),
    (Move::Slam, "slam"),
    (Move::Stomp, "stomp"),
    (Move::Punch, "punch"),
    (Move::LeapSlash, "leap"),
    (Move::Cast, "cast"),
    (Move::CastBoth, "castboth"),
    (Move::Throw, "throw"),
    (Move::Dash, "dash"),
    (Move::Flinch, "flinch"),
    (Move::Fall, "fall"),
    (Move::Rise, "rise"),
    (Move::Die, "die"),
    (Move::Drink, "drink"),
    (Move::Pick, "pick"),
    (Move::Kneel, "kneel"),
    (Move::Wave, "wave"),
    (Move::Cheer, "cheer"),
    (Move::Explain, "explain"),
    (Move::Shrug, "shrug"),
    (Move::Bow, "bow"),
    (Move::Hammer, "hammer"),
    (Move::Roar, "roar"),
    (Move::Block, "block"),
    (Move::Parried, "parried"),
    (Move::Draw, "draw"),
    (Move::Sever, "sever"),
    (Move::Touch, "touch"),
    (Move::Back, "backstep"),
    (Move::Aside, "aside"),
];

/// Every move, worked out once.
pub struct Moves(Vec<Clip>);

impl std::ops::Index<Move> for Moves {
    type Output = Clip;
    fn index(&self, m: Move) -> &Clip {
        &self.0[m as usize]
    }
}

impl Default for Moves {
    fn default() -> Self {
        Moves(MOVES.iter().map(|m| clip(m.0)).collect())
    }
}

fn clip(m: Move) -> Clip {
    let g = guard();
    let s = Pose::stand();
    let el = |x: f32| (v(-0.7, -0.4, 0.6), v(0.9, x, 0.4));
    match m {
        // Down from the right shoulder to the left hip.
        Move::Slash1 => {
            let wind = g.body(v(0.03, -0.10, 0.06), v(0.02, -0.50, 0.04), v(-0.04, -0.52, 0.06)).right(v(0.52, 0.42, 0.14), v(0.30, 0.62, 0.72)).left(v(-0.30, -0.10, -0.62), v(0.3, 0.3, -0.9)).feet((-0.15, -0.16), (0.17, 0.30));
            let mid = g.body(v(0.0, -0.14, -0.06), v(0.12, -0.05, 0.0), v(0.14, 0.02, 0.0)).right(v(0.26, 0.18, -0.88), v(0.05, 0.55, -0.84)).left(v(-0.42, -0.42, -0.22), v(0.2, 0.0, -1.0)).feet((-0.15, -0.36), (0.17, 0.30));
            let end = g.body(v(-0.02, -0.16, -0.10), v(0.16, 0.26, -0.02), v(0.22, 0.42, -0.04)).right(v(-0.34, -0.42, -0.62), v(-0.86, -0.42, -0.30)).left(v(-0.52, -0.52, 0.10), v(0.2, -0.2, -1.0)).feet((-0.15, -0.38), (0.18, 0.30));
            let e = el(-0.1);
            Clip::new((0.13, 0.24), vec![key(0.0, g), hold(0.10, wind.elbows(e.0, e.1)), key(0.165, mid.elbows(e.0, e.1)), key(0.225, end), hold(0.275, end.right(v(-0.46, -0.54, -0.42), v(-0.76, -0.40, 0.52))), hold(0.36, end.right(v(-0.42, -0.52, -0.46), v(-0.86, -0.42, 0.28))), hold(0.62, g)])
        }
        // Back across, left to right.
        Move::Slash2 => {
            let wind = g.body(v(-0.02, -0.14, -0.04), v(0.10, 0.36, 0.0), v(0.10, 0.52, 0.0)).right(v(-0.50, -0.02, -0.36), v(-0.62, 0.22, 0.74)).left(v(-0.40, -0.55, 0.05), v(0.2, -0.2, -1.0)).feet((-0.15, -0.30), (0.18, 0.22));
            let mid = g.body(v(0.0, -0.15, -0.08), v(0.12, 0.0, 0.0), v(0.14, 0.0, 0.0)).right(v(0.02, 0.02, -0.96), v(-0.30, 0.10, -0.95)).left(v(-0.55, -0.30, 0.16), v(0.2, 0.0, -1.0)).feet((-0.15, -0.22), (0.17, -0.10));
            let end = g.body(v(0.02, -0.14, -0.10), v(0.10, -0.34, 0.0), v(0.10, -0.52, 0.0)).right(v(0.80, 0.02, -0.30), v(0.88, 0.05, 0.40)).left(v(-0.60, -0.20, 0.10), v(0.2, 0.0, -1.0)).feet((-0.16, 0.10), (0.17, -0.34));
            let e = (v(-0.7, -0.4, 0.6), v(0.6, -0.8, 0.2));
            Clip::new((0.11, 0.22), vec![key(0.0, g), hold(0.085, wind.elbows(e.0, e.1)), key(0.145, mid.elbows(e.0, e.1)), key(0.205, end.elbows(e.0, e.1)), hold(0.26, end.right(v(0.74, -0.06, 0.06), v(0.56, 0.12, 0.82))), hold(0.35, end.right(v(0.72, -0.08, 0.02), v(0.74, 0.08, 0.64))), hold(0.62, g)])
        }
        // Both hands, straight down.
        Move::Slash3 => {
            let wind = g.body(v(0.0, -0.03, 0.05), v(-0.08, -0.10, 0.0), v(-0.22, 0.0, 0.0)).right(v(-0.12, 0.80, 0.06), v(-0.05, 0.42, 0.90)).both().feet((-0.13, -0.22), (0.15, 0.20));
            let mid = g.body(v(0.0, -0.10, -0.08), v(0.12, 0.0, 0.0), v(0.14, 0.0, 0.0)).right(v(-0.14, 0.34, -0.80), v(0.0, 0.62, -0.78)).both().feet((-0.13, -0.40), (0.16, 0.28));
            let end = g.body(v(0.0, -0.20, -0.14), v(0.26, 0.04, 0.0), v(0.36, 0.0, 0.0)).right(v(-0.16, -0.42, -0.76), v(0.0, -0.42, -0.90)).both().feet((-0.13, -0.42), (0.16, 0.36));
            let e = (v(-0.9, -0.2, 0.2), v(0.9, -0.2, 0.2));
            Clip::new((0.17, 0.28), vec![key(0.0, g), hold(0.14, wind.elbows(e.0, e.1)), key(0.205, mid.elbows(e.0, e.1)), key(0.26, end), hold(0.31, end.right(v(-0.14, -0.58, -0.62), v(0.0, -0.72, -0.70)).both()), hold(0.42, end.right(v(-0.14, -0.54, -0.66), v(0.0, -0.58, -0.82)).both()), hold(0.72, g)])
        }
        // A full turn with the blade at arm's length.
        Move::Finisher => {
            let wind = g.body(v(0.0, -0.20, 0.0), v(0.10, -0.55, 0.0), v(0.14, -0.62, 0.0)).right(v(0.52, -0.20, 0.42), v(0.45, 0.10, 0.90)).left(v(-0.25, -0.20, -0.65), v(0.3, 0.2, -0.9)).feet((-0.17, -0.20), (0.18, 0.20));
            let fly = g.body(v(0.0, 0.04, 0.0), v(0.10, 0.10, 0.08), v(0.06, 0.12, 0.0)).right(v(0.70, 0.05, -0.62), v(0.55, 0.08, -0.84)).left(v(-0.75, 0.10, 0.20), v(0.2, 0.0, -1.0));
            let mut fly = fly;
            fly.foot = [v(-0.12, 0.40, 0.10), v(0.14, 0.26, 0.16)];
            fly.sole = [v(0.6, 0.1, 0.0), v(0.5, 0.1, 0.0)];
            let land = g.body(v(0.0, -0.26, -0.06), v(0.22, 0.34, 0.0), v(0.22, 0.46, 0.0)).right(v(-0.40, -0.30, -0.66), v(-0.92, -0.10, -0.20)).left(v(-0.62, -0.10, 0.34), v(0.2, 0.0, -1.0)).feet((-0.20, -0.40), (0.22, 0.36));
            let e = (v(-0.7, -0.4, 0.6), v(0.6, -0.8, 0.2));
            let mut c = Clip::new((0.20, 0.46), vec![key(0.0, g), hold(0.18, wind.elbows(e.0, e.1)), key(0.30, fly.elbows(e.0, e.1)), key(0.42, fly.elbows(e.0, e.1)), key(0.50, land), hold(0.72, land.right(v(-0.46, -0.42, -0.50), v(-0.90, -0.22, 0.30))), hold(1.05, g)]);
            c.spin = (TAU, 0.17, 0.50);
            c
        }
        // Held back, then everything at once.
        Move::Heavy => {
            let wind = g.body(v(0.04, -0.20, 0.10), v(0.04, -0.70, 0.0), v(0.0, -0.60, 0.0)).right(v(0.42, -0.36, 0.52), v(0.30, -0.20, 0.93)).both().feet((-0.18, -0.26), (0.22, 0.34));
            let over = g.body(v(0.0, 0.10, -0.04), v(-0.04, -0.10, 0.0), v(-0.18, 0.0, 0.0)).right(v(-0.10, 0.82, -0.12), v(0.0, 0.66, 0.75)).both();
            let mut over = over;
            over.foot = [v(-0.12, 0.44, -0.22), v(0.14, 0.24, 0.30)];
            over.sole = [v(0.3, 0.1, 0.0), v(0.9, 0.1, 0.2)];
            let end = g.body(v(0.0, -0.36, -0.16), v(0.34, 0.0, 0.0), v(0.40, 0.0, 0.0)).right(v(-0.16, -0.42, -0.74), v(0.0, -0.36, -0.93)).both().feet((-0.18, -0.46), (0.20, 0.34));
            let e = (v(-0.9, -0.2, 0.2), v(0.9, -0.2, 0.2));
            Clip::new((0.50, 0.62), vec![key(0.0, g), hold(0.26, wind), key(0.44, over.elbows(e.0, e.1)), key(0.54, end), hold(0.82, end), hold(1.20, g)])
        }
        Move::Thrust => {
            let wind = g.body(v(0.02, -0.14, 0.12), v(0.04, -0.72, 0.0), v(0.04, -0.52, 0.0)).right(v(0.30, -0.12, 0.34), v(-0.10, 0.06, -1.0)).left(v(-0.20, -0.02, -0.80), v(0.3, 0.2, -0.9)).feet((-0.15, -0.20), (0.18, 0.28));
            let end = g.body(v(0.0, -0.22, -0.22), v(0.24, 0.10, 0.0), v(0.24, 0.42, 0.0)).right(v(0.02, 0.02, -1.0), v(-0.02, 0.02, -1.0)).left(v(-0.50, -0.30, 0.48), v(0.2, 0.0, 1.0)).feet((-0.16, -0.20), (0.15, -0.52));
            Clip::new((0.24, 0.36), vec![key(0.0, g), hold(0.22, wind), key(0.31, end), hold(0.50, end), hold(0.86, g)])
        }
        Move::Overhead => {
            let wind = g.body(v(0.0, -0.02, 0.08), v(-0.12, -0.30, 0.0), v(-0.24, -0.20, 0.0)).right(v(0.18, 0.86, 0.14), v(0.05, 0.30, 0.95)).left(v(-0.30, 0.05, -0.70), v(0.3, 0.2, -0.9)).feet((-0.15, -0.18), (0.17, 0.24));
            let mid = g.body(v(0.0, -0.10, -0.06), v(0.10, 0.0, 0.0), v(0.10, 0.0, 0.0)).right(v(0.10, 0.36, -0.86), v(0.0, 0.62, -0.78)).left(v(-0.45, -0.35, -0.10), v(0.2, 0.0, -1.0)).feet((-0.15, -0.38), (0.17, 0.28));
            let end = g.body(v(0.0, -0.22, -0.14), v(0.28, 0.14, 0.0), v(0.36, 0.14, 0.0)).right(v(-0.02, -0.52, -0.74), v(0.0, -0.45, -0.89)).left(v(-0.55, -0.40, 0.30), v(0.2, 0.0, -1.0)).feet((-0.15, -0.42), (0.17, 0.34));
            let e = el(0.0);
            Clip::new((0.40, 0.52), vec![key(0.0, g), hold(0.36, wind.elbows(e.0, e.1)), key(0.43, mid.elbows(e.0, e.1)), key(0.49, end), hold(0.72, end), hold(1.10, g)])
        }
        // Wide and low, for long reaches.
        Move::Sweep => {
            let wind = g.body(v(0.04, -0.18, 0.08), v(0.06, -0.80, 0.0), v(0.06, -0.72, 0.0)).right(v(0.66, -0.10, 0.44), v(0.60, 0.05, 0.80)).left(v(-0.22, -0.18, -0.70), v(0.3, 0.2, -0.9)).feet((-0.20, -0.24), (0.22, 0.30));
            let mid = g.body(v(0.0, -0.22, -0.04), v(0.16, 0.0, 0.0), v(0.14, 0.0, 0.0)).right(v(0.30, -0.14, -0.92), v(0.22, -0.05, -0.97)).left(v(-0.55, -0.30, 0.05), v(0.2, 0.0, -1.0)).feet((-0.20, -0.34), (0.22, 0.26));
            let end = g.body(v(-0.03, -0.20, -0.06), v(0.12, 0.62, 0.0), v(0.10, 0.70, 0.0)).right(v(-0.60, -0.10, -0.52), v(-0.92, 0.02, 0.38)).left(v(-0.60, -0.25, 0.36), v(0.2, 0.0, -1.0)).feet((-0.20, -0.36), (0.22, 0.24));
            let e = (v(-0.7, -0.4, 0.6), v(0.6, -0.8, 0.2));
            Clip::new((0.40, 0.60), vec![key(0.0, g), hold(0.38, wind.elbows(e.0, e.1)), key(0.48, mid.elbows(e.0, e.1)), key(0.58, end.elbows(e.0, e.1)), hold(0.80, end), hold(1.20, g)])
        }
        // Two fists into the ground.
        Move::Slam => {
            let wind = s.body(v(0.0, 0.0, 0.06), v(-0.16, 0.0, 0.0), v(-0.34, 0.0, 0.0)).right(v(0.16, 0.92, 0.10), v(-0.2, 0.6, 0.7)).left(v(-0.16, 0.92, 0.10), v(0.2, 0.6, 0.7)).feet((-0.20, -0.10), (0.20, 0.10));
            let end = s.body(v(0.0, -0.40, -0.10), v(0.55, 0.0, 0.0), v(0.55, 0.0, 0.0)).right(v(0.10, -0.42, -0.86), v(-0.3, -0.1, -0.95)).left(v(-0.10, -0.42, -0.86), v(0.3, -0.1, -0.95)).feet((-0.24, -0.26), (0.24, 0.10));
            let e = (v(-1.0, 0.0, 0.0), v(1.0, 0.0, 0.0));
            Clip::new((0.56, 0.68), vec![key(0.0, s), hold(0.46, wind.elbows(e.0, e.1)), key(0.60, end), hold(0.95, end), hold(1.45, s)])
        }
        Move::Stomp => {
            let mut wind = s.body(v(-0.07, -0.02, 0.05), v(-0.14, 0.0, 0.16), v(-0.06, 0.0, -0.10)).right(v(0.70, 0.0, 0.0), v(0.0, 0.2, -1.0)).left(v(-0.70, 0.0, 0.0), v(0.0, 0.2, -1.0));
            wind.foot[R] = v(0.20, 0.72, -0.40);
            wind.sole[R] = v(-0.3, 0.1, 0.0);
            let end = s.body(v(0.05, -0.18, -0.10), v(0.24, 0.0, -0.05), v(0.22, 0.0, 0.0)).right(v(0.55, -0.55, -0.10), v(0.0, 0.0, -1.0)).left(v(-0.55, -0.55, -0.10), v(0.0, 0.0, -1.0)).feet((-0.14, 0.20), (0.20, -0.42));
            Clip::new((0.48, 0.58), vec![key(0.0, s), hold(0.42, wind), key(0.52, end), hold(0.80, end), hold(1.20, s)])
        }
        Move::Punch => {
            let wind = s.body(v(0.03, -0.10, 0.10), v(0.0, -0.60, 0.0), v(0.0, -0.60, 0.0)).right(v(0.45, 0.05, 0.42), v(-0.2, 0.9, -0.2)).left(v(-0.25, -0.05, -0.75), v(0.3, 0.6, -0.6)).feet((-0.20, -0.24), (0.22, 0.26));
            let end = s.body(v(0.0, -0.20, -0.20), v(0.26, 0.36, 0.0), v(0.24, 0.52, 0.0)).right(v(-0.10, -0.12, -1.0), v(-0.2, 0.95, 0.0)).left(v(-0.50, -0.35, 0.35), v(0.2, 0.0, -1.0)).feet((-0.20, -0.40), (0.22, 0.32));
            Clip::new((0.42, 0.54), vec![key(0.0, s), hold(0.38, wind), key(0.48, end), hold(0.72, end), hold(1.10, s)])
        }
        // From above.
        Move::LeapSlash => {
            let wind = g.body(v(0.0, -0.32, 0.02), v(0.26, -0.20, 0.0), v(0.20, -0.20, 0.0)).right(v(0.40, -0.20, 0.45), v(0.20, 0.10, 0.95)).left(v(-0.30, -0.40, 0.10), v(0.2, 0.0, -1.0)).feet((-0.18, -0.10), (0.20, 0.20));
            let mut fly = g.body(v(0.0, 0.05, 0.0), v(-0.05, -0.10, 0.0), v(-0.22, 0.0, 0.0)).right(v(0.06, 0.86, 0.10), v(0.0, 0.34, 0.94)).left(v(-0.40, 0.40, -0.60), v(0.3, 0.2, -0.9));
            fly.foot = [v(-0.12, 0.50, -0.20), v(0.14, 0.34, 0.24)];
            fly.sole = [v(0.3, 0.1, 0.0), v(0.9, 0.1, 0.0)];
            let end = g.body(v(0.0, -0.34, -0.12), v(0.34, 0.10, 0.0), v(0.36, 0.10, 0.0)).right(v(0.0, -0.48, -0.76), v(0.0, -0.40, -0.92)).left(v(-0.55, -0.30, 0.30), v(0.2, 0.0, -1.0)).feet((-0.20, -0.40), (0.22, 0.30));
            Clip::new((0.72, 0.86), vec![key(0.0, g), hold(0.28, wind), key(0.48, fly), key(0.68, fly), key(0.77, end), hold(1.05, end), hold(1.45, g)])
        }
        Move::Cast => {
            let wind = g.body(v(0.0, -0.09, 0.06), v(0.0, -0.05, 0.0), v(-0.04, 0.42, 0.0)).left(v(-0.42, 0.10, 0.10), v(0.4, 0.8, 0.2)).right(v(0.36, -0.60, 0.10), v(0.2, -0.3, 0.9)).feet((-0.15, -0.14), (0.17, 0.24));
            let end = g.body(v(0.0, -0.14, -0.08), v(0.12, -0.30, 0.0), v(0.10, -0.46, 0.0)).left(v(0.06, 0.12, -0.98), v(0.5, 0.85, 0.0)).right(v(0.45, -0.58, 0.28), v(0.3, -0.3, 0.9)).feet((-0.15, -0.36), (0.17, 0.28));
            Clip::new((0.20, 0.24), vec![key(0.0, g), hold(0.15, wind), key(0.21, end), hold(0.42, end), hold(0.70, g)])
        }
        Move::CastBoth => {
            let wind = s.body(v(0.0, -0.10, 0.04), v(0.10, 0.0, 0.0), v(0.16, 0.0, 0.0)).left(v(-0.14, -0.30, -0.42), v(0.5, 0.8, -0.2)).right(v(0.14, -0.30, -0.42), v(-0.5, 0.8, -0.2)).feet((-0.16, -0.10), (0.16, 0.12));
            let end = s.body(v(0.0, 0.0, 0.0), v(-0.08, 0.0, 0.0), v(-0.26, 0.0, 0.0)).left(v(-0.66, 0.62, -0.18), v(0.5, 0.6, 0.5)).right(v(0.66, 0.62, -0.18), v(-0.5, 0.6, 0.5)).feet((-0.17, -0.12), (0.17, 0.14));
            let mut end = end;
            end.head = v(-0.30, 0.0, 0.0);
            Clip::new((0.50, 0.56), vec![key(0.0, s), hold(0.36, wind), key(0.54, end), hold(1.05, end), hold(1.45, s)])
        }
        Move::Throw => {
            let low = s.body(v(0.0, -0.42, -0.04), v(0.55, 0.0, 0.0), v(0.50, 0.0, 0.0)).right(v(0.10, -0.70, -0.62), v(-0.3, 0.0, -0.95)).left(v(-0.10, -0.70, -0.62), v(0.3, 0.0, -0.95)).feet((-0.22, -0.10), (0.22, 0.10));
            let up = s.body(v(0.0, 0.0, 0.08), v(-0.18, -0.30, 0.0), v(-0.30, -0.30, 0.0)).right(v(0.20, 0.90, 0.16), v(-0.3, 0.5, 0.8)).left(v(-0.12, 0.70, -0.30), v(0.3, 0.5, 0.8)).feet((-0.20, -0.20), (0.20, 0.24));
            let end = s.body(v(0.0, -0.18, -0.14), v(0.30, 0.24, 0.0), v(0.34, 0.24, 0.0)).right(v(0.0, 0.10, -0.98), v(-0.4, 0.8, -0.3)).left(v(-0.45, -0.40, 0.20), v(0.2, 0.0, -1.0)).feet((-0.20, -0.40), (0.20, 0.30));
            Clip::new((0.98, 1.02), vec![key(0.0, s), hold(0.36, low), hold(0.84, up), key(0.99, end), hold(1.22, end), hold(1.65, s)])
        }
        Move::Dash => {
            // Off one leg, low over the ground with both arms thrown back, down on the other foot, and a slide.
            let mut off = g.body(v(0.0, -0.30, -0.10), v(0.54, 0.0, 0.0), v(0.30, 0.12, 0.0)).right(v(0.40, -0.60, 0.44), v(0.20, -0.05, 0.98)).left(v(-0.38, -0.55, 0.40), v(0.2, 0.0, -0.98));
            off.foot = [v(-0.10, 0.26, -0.34), v(0.12, 0.14, 0.74)];
            off.sole = [v(0.3, 0.0, 0.0), v(0.9, 0.0, 0.6)];
            let mut fly = g.body(v(0.0, -0.20, -0.16), v(0.66, 0.0, 0.0), v(0.24, -0.10, 0.0)).right(v(0.44, -0.40, 0.62), v(0.20, 0.10, 0.98)).left(v(-0.44, -0.40, 0.60), v(0.2, 0.0, -0.98));
            fly.foot = [v(-0.10, 0.36, -0.50), v(0.12, 0.46, 0.76)];
            fly.sole = [v(-0.1, 0.0, 0.0), v(1.2, 0.0, 0.3)];
            fly.head = v(-0.62, 0.0, 0.0);
            let mut land = g.body(v(0.0, -0.34, 0.04), v(0.18, -0.20, 0.0), v(0.30, 0.10, 0.0)).right(v(0.52, -0.46, 0.20), v(0.40, 0.10, 0.90)).left(v(-0.40, -0.40, -0.34), v(0.3, 0.3, -0.9));
            land.foot = [v(-0.13, 0.105, -0.56), v(0.17, 0.16, 0.34)];
            land.sole = [v(-0.12, 0.1, 0.0), v(0.7, 0.3, 0.5)];
            let mut slide = g.body(v(0.0, -0.36, 0.10), v(0.02, -0.34, 0.0), v(0.26, 0.10, 0.0)).right(v(0.50, -0.42, 0.10), v(0.45, 0.20, 0.85)).left(v(-0.44, -0.30, -0.44), v(0.3, 0.4, -0.85));
            slide.foot = [v(-0.16, 0.105, -0.48), v(0.20, 0.105, 0.36)];
            slide.sole = [v(0.0, 0.1, 0.0), v(0.1, 0.7, 0.1)];
            Clip::new((0.0, 0.0), vec![key(0.0, g), key(0.045, off), key(0.13, fly), key(0.21, land), hold(0.31, slide), hold(0.50, g)])
        }
        Move::Back => {
            let mut off = g.body(v(0.0, -0.24, 0.06), v(0.04, -0.30, 0.0), v(0.36, 0.06, 0.0)).right(v(0.36, -0.40, -0.40), v(-0.10, 0.55, -0.83)).left(v(-0.36, -0.30, -0.56), v(0.3, 0.4, -0.85));
            off.foot = [v(-0.14, 0.15, -0.42), v(0.16, 0.20, 0.10)];
            off.sole = [v(0.6, 0.1, 0.5), v(0.2, 0.3, 0.0)];
            let mut fly = g.body(v(0.0, -0.12, 0.10), v(-0.16, -0.30, 0.0), v(0.34, 0.06, 0.0)).right(v(0.46, -0.20, -0.36), v(0.10, 0.70, -0.70)).left(v(-0.46, -0.10, -0.50), v(0.3, 0.5, -0.8));
            fly.foot = [v(-0.12, 0.42, -0.42), v(0.15, 0.32, -0.02)];
            fly.sole = [v(-0.2, 0.1, 0.0), v(0.2, 0.2, 0.0)];
            let mut land = g.body(v(0.0, -0.38, 0.02), v(0.30, -0.34, 0.0), v(0.30, 0.10, 0.0)).right(v(0.52, -0.26, 0.34), v(0.40, 0.20, 0.90)).left(v(-0.18, -0.86, -0.36), v(0.4, 0.2, -0.9));
            land.foot = [v(-0.18, 0.105, -0.40), v(0.21, 0.105, 0.40)];
            Clip::new((0.0, 0.0), vec![key(0.0, g), key(0.045, off), key(0.14, fly), key(0.23, land), hold(0.32, land), hold(0.52, g)])
        }
        // To the right; the other way is its mirror image.
        Move::Aside => {
            let mut off = g.body(v(0.04, -0.28, 0.0), v(0.14, -0.10, -0.34), v(0.18, 0.06, -0.10)).right(v(0.52, -0.36, -0.36), v(0.10, 0.55, -0.80)).left(v(-0.52, -0.46, -0.06), v(0.3, 0.2, -0.9));
            off.foot = [v(-0.46, 0.13, 0.04), v(0.36, 0.26, -0.10)];
            off.sole = [v(0.4, 0.0, 0.4), v(0.1, 0.0, 0.0)];
            let mut fly = g.body(v(0.04, -0.14, 0.0), v(0.12, -0.10, -0.46), v(0.16, 0.06, 0.06)).right(v(0.60, -0.20, -0.30), v(0.20, 0.65, -0.72)).left(v(-0.62, -0.20, 0.10), v(0.3, 0.2, -0.9));
            fly.foot = [v(-0.36, 0.44, 0.16), v(0.34, 0.34, -0.14)];
            fly.sole = [v(0.7, 0.0, 0.2), v(0.0, 0.0, 0.0)];
            let mut land = g.body(v(-0.02, -0.36, 0.02), v(0.16, -0.20, 0.10), v(0.24, 0.06, -0.06)).right(v(0.52, -0.40, -0.10), v(0.30, 0.40, -0.86)).left(v(-0.40, -0.40, -0.40), v(0.3, 0.3, -0.9));
            land.foot = [v(-0.24, 0.12, 0.02), v(0.40, 0.105, -0.06)];
            Clip::new((0.0, 0.0), vec![key(0.0, g), key(0.045, off), key(0.13, fly), key(0.22, land), hold(0.31, land), hold(0.50, g)])
        }
        Move::Flinch => {
            let hit = g.body(v(0.02, -0.10, 0.16), v(-0.24, -0.20, 0.06), v(-0.30, -0.24, 0.06)).right(v(0.50, -0.40, -0.10), v(0.5, 0.2, -0.8)).left(v(-0.55, -0.05, -0.30), v(0.3, 0.7, -0.4)).feet((-0.16, -0.06), (0.18, 0.40));
            let mut hit = hit;
            hit.head = v(-0.20, 0.30, 0.10);
            hit.mouth = 0.6;
            hit.lids = 0.6;
            Clip::new((0.0, 0.0), vec![key(0.0, g), hold(0.07, hit), hold(0.16, hit), hold(0.42, g)])
        }
        Move::Fall => {
            let mut hit = s.body(v(0.0, 0.04, 0.10), v(-0.62, 0.0, 0.10), v(-0.30, 0.0, 0.0)).right(v(0.62, 0.10, -0.55), v(0.0, 0.5, -0.8)).left(v(-0.62, 0.10, -0.55), v(0.0, 0.5, -0.8));
            hit.foot = [v(-0.14, 0.34, -0.44), v(0.14, 0.46, -0.36)];
            hit.mouth = 0.8;
            hit.lids = 0.8;
            let mut down = s.body(v(0.0, -0.92, 0.10), v(-1.42, 0.0, 0.0), v(0.10, 0.0, 0.0)).right(v(0.80, -0.55, 0.14), v(0.4, 0.0, -0.9)).left(v(-0.80, -0.50, 0.14), v(-0.4, 0.0, -0.9));
            down.foot = [v(-0.18, 0.12, -0.88), v(0.20, 0.13, -0.80)];
            down.sole = [v(-1.0, 0.3, 0.0), v(-1.0, 0.3, 0.0)];
            down.head = v(0.10, 0.2, 0.0);
            down.lids = 1.0;
            Clip::new((0.0, 0.0), vec![key(0.0, s), key(0.14, hit), key(0.40, down), hold(0.60, down)])
        }
        Move::Rise => {
            let mut down = clip(Move::Fall).keys.last().unwrap().pose;
            down.lids = 0.2;
            let sit = s.body(v(0.0, -0.80, 0.16), v(-0.30, 0.10, 0.0), v(0.40, 0.0, 0.0)).right(v(0.40, -0.72, 0.42), v(0.3, 0.0, -0.9)).left(v(-0.20, -0.45, -0.60), v(0.2, 0.2, -0.9)).feet((-0.16, -0.38), (0.18, -0.10));
            let knee = s.body(v(0.0, -0.44, 0.02), v(0.34, 0.0, 0.0), v(0.30, 0.0, 0.0)).right(v(0.26, -0.80, -0.30), v(-0.2, 0.0, -0.95)).left(v(-0.12, -0.50, -0.55), v(0.3, 0.2, -0.9)).feet((-0.14, -0.26), (0.16, 0.34));
            Clip::new((0.0, 0.0), vec![hold(0.0, down), key(0.42, sit), key(0.80, knee), hold(1.15, s)])
        }
        Move::Die => {
            let mut hit = s.body(v(0.0, -0.10, 0.06), v(-0.20, 0.10, 0.0), v(-0.26, 0.0, 0.08)).right(v(0.45, -0.50, 0.10), v(0.3, -0.3, -0.9)).left(v(-0.10, -0.25, -0.35), v(0.6, 0.2, -0.6)).feet((-0.14, -0.10), (0.16, 0.20));
            hit.mouth = 0.6;
            let mut knees = s.body(v(0.0, -0.52, -0.02), v(0.10, 0.10, 0.04), v(0.36, 0.0, 0.10)).right(v(0.30, -0.95, 0.05), v(0.2, -0.6, -0.7)).left(v(-0.26, -0.95, 0.0), v(0.2, -0.3, -0.9));
            knees.foot = [v(-0.14, 0.12, 0.42), v(0.15, 0.12, 0.44)];
            knees.sole = [v(1.35, 0.0, 0.3), v(1.35, 0.0, 0.3)];
            knees.head = v(0.45, 0.0, 0.10);
            knees.lids = 0.7;
            let mut down = s.body(v(0.0, -0.93, -0.32), v(1.42, 0.10, 0.10), v(0.02, 0.0, 0.0)).right(v(0.66, 0.30, -0.10), v(-0.5, 0.8, 0.0)).left(v(-0.55, -0.60, -0.06), v(0.3, -0.9, 0.0));
            down.foot = [v(-0.16, 0.11, 0.72), v(0.18, 0.11, 0.76)];
            down.sole = [v(1.5, 0.2, 0.0), v(1.5, 0.2, 0.0)];
            down.head = v(0.0, 0.9, 0.0);
            down.lids = 1.0;
            Clip::new((0.0, 0.0), vec![key(0.0, s), key(0.18, hit), key(0.62, knees), hold(0.92, knees), key(1.22, down), hold(1.40, down)])
        }
        Move::Drink => {
            let mut up = s.body(v(0.0, -0.01, 0.0), v(0.0, 0.0, 0.0), v(-0.06, 0.05, 0.0)).left(v(0.02, 0.16, -0.36), v(0.75, 0.55, 0.30)).right(v(0.22, -0.92, -0.10), v(-0.2, -0.3, -0.9));
            up.head = v(-0.30, 0.0, 0.0);
            up.lids = 0.8;
            up.elbow[L] = v(-1.0, -0.3, 0.0);
            Clip::new((0.45, 0.50), vec![key(0.0, s), hold(0.26, up), hold(0.66, up.left(v(0.02, 0.18, -0.35), v(0.80, 0.20, 0.55))), hold(0.95, s)])
        }
        Move::Pick => {
            let mut low = s.body(v(0.0, -0.46, 0.0), v(0.42, 0.10, 0.0), v(0.44, 0.10, 0.0)).left(v(0.10, -0.86, -0.42), v(0.5, 0.0, -0.85)).right(v(0.28, -0.60, -0.10), v(-0.2, 0.0, -0.9)).feet((-0.13, -0.26), (0.16, 0.28));
            low.head = v(0.12, 0.0, 0.0);
            Clip::new((0.42, 0.46), vec![key(0.0, s), hold(0.36, low), hold(0.60, low), hold(0.95, s)])
        }
        Move::Kneel => {
            let mut low = s.body(v(0.0, -0.50, 0.04), v(0.12, 0.0, 0.0), v(0.24, 0.0, 0.0)).right(v(0.16, -0.60, -0.48), v(0.0, -1.0, -0.05)).left(v(-0.10, -0.52, -0.44), v(0.6, 0.0, -0.6)).feet((-0.15, -0.30), (0.16, 0.30));
            low.sole[R] = v(1.2, 0.1, 0.6);
            low.head = v(0.36, 0.0, 0.0);
            low.lids = 0.6;
            Clip::new((0.0, 0.0), vec![key(0.0, s), hold(0.55, low), hold(1.0, low)])
        }
        Move::Wave => {
            let a = |x: f32| {
                let mut p = s.body(v(0.02, -0.01, 0.0), v(0.0, 0.0, -0.03), v(-0.03, -0.05, -0.06)).right(v(0.42 + x * 0.14, 0.72, -0.18), v(-0.75, x * 0.5, 0.2)).left(v(-0.22, -0.92, -0.08), v(0.2, -0.3, -0.9));
                p.elbow[R] = v(0.9, -0.6, 0.2);
                p.head = v(-0.05, 0.0, -0.08);
                p.mouth = 0.35;
                p
            };
            Clip::new((0.0, 0.0), vec![key(0.0, s), key(0.28, a(-1.0)), key(0.46, a(1.0)), key(0.64, a(-1.0)), key(0.82, a(1.0)), key(1.0, a(-1.0)), hold(1.45, s)])
        }
        Move::Cheer => {
            let mut up = s.body(v(0.0, 0.0, 0.0), v(-0.05, 0.0, 0.0), v(-0.16, 0.0, 0.0)).right(v(0.36, 0.88, 0.0), v(-0.2, 0.9, 0.0)).left(v(-0.36, 0.88, 0.0), v(0.2, 0.9, 0.0));
            up.foot = [v(-0.11, 0.24, 0.02), v(0.11, 0.24, 0.0)];
            up.sole = [v(0.6, 0.1, 0.0), v(0.6, 0.1, 0.0)];
            up.head = v(-0.20, 0.0, 0.0);
            up.mouth = 0.8;
            let mut low = s.body(v(0.0, -0.16, 0.0), v(0.10, 0.0, 0.0), v(0.10, 0.0, 0.0)).right(v(0.35, 0.10, -0.40), v(-0.2, 0.9, 0.0)).left(v(-0.35, 0.10, -0.40), v(0.2, 0.9, 0.0));
            low.mouth = 0.5;
            Clip::new((0.0, 0.0), vec![key(0.0, s), hold(0.16, low), key(0.34, up), hold(0.52, low), key(0.70, up), hold(0.88, low), hold(1.2, s)])
        }
        // A hand on something at the height of the chest, until that turns out to have been unwise.
        Move::Touch => {
            let mut on = s.body(v(0.0, -0.03, -0.05), v(0.08, 0.0, 0.0), v(0.12, 0.0, 0.0)).left(v(0.02, 0.04, -0.97), v(0.98, 0.10, 0.10)).elbows(v(-0.25, -0.95, 0.1), s.elbow[R]);
            on.head = v(0.24, 0.20, 0.0);
            let mut off = s.body(v(0.0, -0.07, 0.12), v(-0.16, 0.16, 0.0), v(-0.22, 0.20, 0.0)).left(v(-0.30, 0.22, -0.52), v(0.3, 0.9, -0.2)).right(v(0.44, -0.30, -0.36), v(-0.2, 0.6, -0.7)).feet((-0.17, 0.30), (0.15, -0.02));
            off.head = v(-0.10, -0.14, 0.0);
            off.mouth = 0.4;
            Clip::new((0.0, 0.0), vec![hold(0.0, s), hold(0.25, s), hold(0.85, on), hold(4.2, on), hold(4.3, off), hold(4.9, off), hold(5.5, s)])
        }
        Move::Explain => {
            let a = s.body(v(0.0, -0.01, 0.0), v(0.02, 0.06, 0.0), v(0.02, 0.08, 0.0)).right(v(0.30, -0.36, -0.58), v(-0.55, 0.80, -0.20)).left(v(-0.24, -0.72, -0.34), v(0.4, 0.4, -0.8));
            let b = s.body(v(0.01, -0.02, 0.0), v(0.02, -0.06, 0.0), v(0.03, -0.10, 0.02)).right(v(0.44, -0.30, -0.50), v(-0.30, 0.95, 0.10)).left(v(-0.40, -0.42, -0.50), v(0.4, 0.9, 0.0));
            Clip::new((0.0, 0.0), vec![key(0.0, s), key(0.40, a), key(0.85, b), key(1.30, a), key(1.75, b), hold(2.3, s)])
        }
        Move::Shrug => {
            let mut a = s.body(v(0.0, -0.01, 0.0), v(0.0, 0.0, 0.0), v(-0.02, 0.0, 0.04)).right(v(0.52, -0.34, -0.42), v(0.30, 0.90, 0.30)).left(v(-0.52, -0.34, -0.42), v(-0.30, 0.90, 0.30));
            a.head = v(0.06, 0.0, 0.16);
            Clip::new((0.0, 0.0), vec![key(0.0, s), hold(0.35, a), hold(0.80, a), hold(1.25, s)])
        }
        Move::Bow => {
            let mut a = s.body(v(0.0, -0.04, 0.05), v(0.28, 0.0, 0.0), v(0.42, 0.0, 0.0)).right(v(-0.06, -0.38, -0.36), v(-0.8, 0.2, -0.2)).left(v(-0.24, -0.92, 0.06), v(0.2, -0.3, -0.9));
            a.head = v(0.24, 0.0, 0.0);
            a.lids = 1.0;
            Clip::new((0.0, 0.0), vec![key(0.0, s), hold(0.45, a), hold(0.95, a), hold(1.45, s)])
        }
        Move::Hammer => {
            let up = s.body(v(0.02, -0.06, 0.02), v(0.10, -0.12, 0.0), v(0.10, -0.24, 0.0)).right(v(0.36, 0.42, -0.24), v(0.05, 0.72, 0.68)).left(v(-0.10, -0.50, -0.62), v(0.4, 0.2, -0.9)).feet((-0.17, -0.16), (0.18, 0.18));
            let down = s.body(v(0.0, -0.12, -0.02), v(0.18, 0.02, 0.0), v(0.26, 0.10, 0.0)).right(v(0.06, -0.36, -0.72), v(0.0, 0.05, -1.0)).left(v(-0.10, -0.50, -0.62), v(0.4, 0.2, -0.9)).feet((-0.17, -0.16), (0.18, 0.18));
            Clip::new((0.42, 0.46), vec![hold(0.0, down), hold(0.34, up), hold(0.44, down), key(0.52, down.right(v(0.08, -0.24, -0.68), v(0.0, 0.35, -0.94))), hold(0.62, down), hold(1.05, down)])
        }
        Move::Roar => {
            let wind = s.body(v(0.0, -0.18, 0.04), v(0.24, 0.0, 0.0), v(0.42, 0.0, 0.0)).right(v(0.20, -0.45, -0.52), v(-0.3, 0.8, -0.3)).left(v(-0.20, -0.45, -0.52), v(0.3, 0.8, -0.3)).feet((-0.20, -0.12), (0.20, 0.12));
            let mut end = s.body(v(0.0, -0.10, 0.0), v(-0.05, 0.0, 0.0), v(-0.20, 0.0, 0.0)).right(v(0.86, -0.18, 0.10), v(0.0, 0.8, -0.5)).left(v(-0.86, -0.18, 0.10), v(0.0, 0.8, -0.5)).feet((-0.22, -0.14), (0.22, 0.14));
            // Chest out, but whoever stands below still sees a face.
            end.head = v(-0.06, 0.0, 0.0);
            end.mouth = 1.0;
            Clip::new((0.45, 0.60), vec![key(0.0, s), hold(0.36, wind), key(0.52, end), hold(1.20, end), hold(1.65, s)])
        }
        Move::Block => {
            let a = g.body(v(0.02, -0.14, 0.08), v(0.02, -0.42, 0.0), v(0.10, 0.06, 0.0)).right(v(0.12, -0.10, -0.58), v(-0.86, 0.42, -0.28)).left(v(-0.34, 0.02, -0.52), v(0.35, 0.80, -0.30)).feet((-0.17, -0.26), (0.19, 0.30));
            Clip::new((0.0, 0.0), vec![key(0.0, g), hold(0.07, a), hold(1.0, a)])
        }
        Move::Parried => {
            let hit = g.body(v(0.02, -0.12, 0.22), v(-0.20, -0.60, 0.0), v(-0.26, -0.40, 0.0)).right(v(0.80, 0.50, 0.20), v(0.50, 0.60, 0.60)).left(v(-0.60, -0.30, -0.10), v(0.3, 0.3, -0.8)).feet((-0.16, 0.02), (0.20, 0.42));
            let sag = g.body(v(0.02, -0.24, 0.16), v(0.10, -0.40, 0.0), v(0.36, -0.10, 0.0)).right(v(0.52, -0.72, 0.16), v(0.35, -0.70, -0.55)).left(v(-0.24, -0.66, -0.32), v(0.3, 0.0, -0.9)).feet((-0.16, 0.02), (0.20, 0.38));
            Clip::new((0.0, 0.0), vec![key(0.0, g), hold(0.10, hit), key(0.45, sag), hold(1.20, sag), hold(1.60, g)])
        }
        // Low, the blade held back at the left hip; then he is somewhere else, and it is over.
        Move::Sever => {
            let low = g.body(v(0.02, -0.34, 0.06), v(0.34, -0.42, 0.0), v(0.24, -0.46, 0.0)).right(v(-0.46, -0.66, -0.30), v(-0.30, 0.02, 0.95)).left(v(0.02, -0.72, -0.26), v(-0.2, 0.3, -0.9)).feet((-0.18, -0.46), (0.21, 0.42));
            let deep = g.body(v(0.02, -0.40, 0.10), v(0.42, -0.50, 0.0), v(0.28, -0.52, 0.0)).right(v(-0.50, -0.68, -0.20), v(-0.24, 0.06, 0.97)).left(v(0.00, -0.74, -0.24), v(-0.2, 0.3, -0.9)).feet((-0.18, -0.48), (0.21, 0.44));
            let mid = g.body(v(0.0, -0.34, -0.14), v(0.40, 0.0, 0.0), v(0.20, 0.10, 0.0)).right(v(0.16, -0.02, -0.94), v(0.55, 0.05, -0.83)).left(v(-0.44, -0.40, 0.20), v(0.2, 0.0, -1.0)).feet((-0.18, -0.50), (0.21, 0.42));
            let end = g.body(v(0.0, -0.36, -0.16), v(0.36, -0.30, 0.0), v(0.10, -0.50, 0.0)).right(v(0.86, 0.12, 0.16), v(0.62, 0.34, 0.70)).left(v(-0.46, -0.44, 0.34), v(0.2, 0.0, -1.0)).feet((-0.20, -0.54), (0.22, 0.46));
            let e = (v(-0.8, -0.2, 0.5), v(0.8, -0.3, 0.4));
            Clip::new((0.34, 0.42), vec![key(0.0, g), hold(0.16, low), hold(0.32, deep), key(0.36, mid.elbows(e.0, e.1)), hold(0.41, end.elbows(e.0, e.1)), hold(0.98, end.elbows(e.0, e.1)), hold(1.34, g)])
        }
        Move::Draw => {
            let mut back = s.body(v(0.0, -0.03, 0.0), v(0.0, -0.10, 0.0), v(-0.04, -0.30, 0.0)).right(v(0.24, 0.62, 0.30), v(-0.30, -0.80, 0.50)).left(v(-0.26, -0.70, -0.30), v(0.2, 0.2, -0.9));
            back.elbow[R] = v(0.8, 0.6, 0.0);
            let out = g.body(v(0.0, -0.06, 0.0), v(0.04, -0.20, 0.0), v(0.02, 0.0, 0.0)).right(v(0.42, 0.50, -0.42), v(0.30, 0.85, 0.40)).left(v(-0.34, -0.50, -0.20), v(0.2, 0.2, -0.9));
            Clip::new((0.14, 0.15), vec![key(0.0, s), hold(0.14, back), key(0.24, out), hold(0.40, g)])
        }
    }
}

// ---------------------------------------------------------------- Wolves

/// Metres per cycle for a wolf.
pub fn wolf_stride(speed: f32) -> f32 {
    lerp(1.05 + 0.32 * speed, 2.0 + 0.26 * speed, smoothstep(4.5, 7.0, speed))
}

/// Walk, trot and gallop.
pub fn wolf_gait(phase: f32, speed: f32, turn: f32, time: f32, low: f32) -> Stance {
    let mut p = Stance::default();
    let b = (time * 2.1).sin();
    // Standing: breathe, look about, tail low.
    p.hips.y = -0.008 + 0.005 * b;
    p.spine.x = 0.012 * b;
    p.neck.x = -0.03 + 0.02 * b;
    p.head.y = 0.12 * (time * 0.5).sin();
    p.jaw = 0.12 + 0.08 * (time * 5.0).sin().max(0.0);
    let go = smoothstep(0.1, 1.0, speed);
    let gallop = smoothstep(4.8, 6.8, speed);
    let trot = smoothstep(1.4, 2.6, speed);
    // Footfall order: diagonal pairs at a trot, bounding pairs at a gallop.
    let walk = [0.25f32, 0.75, 0.0, 0.5];
    let pair = [0.0f32, 0.5, 0.5, 0.0];
    let bound = [0.52f32, 0.62, 0.02, 0.12];
    let duty = lerp(lerp(0.64, 0.46, trot), 0.30, gallop);
    let travel = wolf_stride(speed) * duty;
    for i in 0..4 {
        let off = if gallop > 0.5 { bound[i] } else if trot > 0.5 { pair[i] } else { walk[i] };
        let ph = (phase + off).rem_euclid(1.0);
        let (z, y, c);
        if ph < duty {
            let t = ph / duty;
            z = lerp(-0.5, 0.5, t);
            y = 0.0;
            c = smoothstep(0.7, 1.0, t) * 0.6;
        } else {
            let t = (ph - duty) / (1.0 - duty);
            z = lerp(0.5, -0.5, smoothstep(0.0, 1.0, t));
            y = (t.powf(0.75) * PI).sin();
            c = lerp(0.6, -0.15, t) + 0.9 * y * (1.0 - t);
        }
        let reach = if i < 2 { 1.0 } else { 0.92 };
        p.paws[i] = Vec3::new(0.0, y * lerp(0.09, 0.20, gallop), z * travel * reach) * go;
        p.curl[i] = c * go;
    }
    let a = phase * TAU;
    let g = gallop * go;
    p.hips += v(0.0, lerp(0.012 * (a * 2.0).sin() * trot, 0.055 * (a + 0.4).sin(), gallop) - 0.02 * trot - 0.05 * g, 0.0) * go;
    p.lean.x = 0.13 * g * (a - 0.5).sin();
    p.spine.x += 0.36 * g * (a + 1.3).sin();
    p.lean.y = 0.05 * (1.0 - gallop) * go * a.sin();
    p.lean.z = -turn * 0.25 * go;
    p.spine.y = -p.lean.y * 1.5 + turn * 0.35;
    p.neck.y = turn * 0.30;
    p.head.y = p.head.y * (1.0 - go) + turn * 0.25;
    p.neck.x += (0.16 * trot + 0.22 * g) * go - 0.22 * g * (a + 1.3).sin();
    p.head.x = -(0.12 * trot + 0.10 * g) * go;
    p.ears = 0.45 * g;
    p.jaw += 0.25 * g;
    p.tail = 0.25 * trot + 0.35 * g;
    // Stalking: head low, shoulders high.
    p.hips.y -= 0.10 * low;
    p.neck.x += 0.42 * low;
    p.head.x -= 0.40 * low;
    p.ears += 0.7 * low;
    p.jaw += 0.18 * low;
    p
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WolfMove {
    Bite,
    Pounce,
    Tail,
    Howl,
    Flinch,
    Die,
    Stagger,
}

pub struct WolfClip {
    pub keys: Vec<(f32, Stance)>,
    pub hit: (f32, f32),
    pub len: f32,
}

pub fn wolf_clip(m: WolfMove) -> WolfClip {
    let s = Stance { jaw: 0.1, ..Default::default() };
    let low = Stance { hips: v(0.0, -0.10, 0.10), lean: v(0.0, 0.0, 0.0), spine: v(0.05, 0.0, 0.0), neck: v(0.35, 0.0, 0.0), head: v(-0.42, 0.0, 0.0), ears: 1.0, jaw: 0.35, paws: [v(0.0, 0.0, 0.05); 4], ..s };
    let mk = |hit, keys: Vec<(f32, Stance)>| WolfClip { hit, len: keys.last().unwrap().0, keys };
    match m {
        WolfMove::Bite => {
            let wind = Stance { hips: v(0.0, -0.13, 0.16), neck: v(-0.25, 0.25, 0.0), head: v(0.10, 0.15, 0.25), jaw: 0.9, ears: 1.0, ..low };
            let snap = Stance { hips: v(0.0, -0.05, -0.22), spine: v(0.10, -0.10, 0.0), neck: v(0.42, -0.20, 0.0), head: v(-0.30, -0.15, -0.35), jaw: 0.0, ears: 1.0, paws: [v(0.0, 0.0, -0.22), v(0.0, 0.0, -0.06), v(0.0, 0.0, 0.08), v(0.0, 0.0, 0.0)], ..low };
            mk((0.40, 0.52), vec![(0.0, s), (0.34, wind), (0.44, Stance { jaw: 1.2, ..snap }), (0.50, snap), (0.70, snap), (1.0, s)])
        }
        WolfMove::Pounce => {
            let crouch = Stance { hips: v(0.0, -0.24, 0.16), lean: v(0.06, 0.0, 0.0), neck: v(0.30, 0.0, 0.0), head: v(-0.45, 0.0, 0.0), jaw: 0.5, ears: 1.0, ..low };
            let fly = Stance { hips: v(0.0, 0.10, 0.0), lean: v(-0.30, 0.0, 0.0), spine: v(-0.20, 0.0, 0.0), neck: v(0.20, 0.0, 0.0), head: v(0.05, 0.0, 0.0), jaw: 1.2, ears: 0.8, paws: [v(0.0, 0.34, -0.34), v(0.0, 0.26, -0.30), v(0.0, 0.10, 0.30), v(0.0, 0.10, 0.26)], curl: [-0.3, -0.3, 1.1, 1.1], tail: 0.6 };
            let land = Stance { hips: v(0.0, -0.16, -0.06), lean: v(0.20, 0.0, 0.0), neck: v(0.25, 0.0, 0.0), head: v(-0.30, 0.0, 0.0), jaw: 0.1, ears: 0.8, paws: [v(0.0, 0.0, -0.20), v(0.0, 0.0, -0.12), v(0.0, 0.0, -0.10), v(0.0, 0.0, -0.06)], ..low };
            mk((0.56, 0.86), vec![(0.0, s), (0.46, crouch), (0.62, fly), (0.80, Stance { lean: v(0.10, 0.0, 0.0), ..fly }), (0.92, land), (1.35, s)])
        }
        WolfMove::Tail => {
            let wind = Stance { hips: v(0.0, -0.12, 0.0), lean: v(0.0, 0.5, 0.0), spine: v(0.0, 0.5, 0.0), neck: v(0.2, 0.4, 0.0), ears: 1.0, jaw: 0.6, ..s };
            let end = Stance { hips: v(0.0, -0.06, 0.0), lean: v(0.0, -0.4, 0.0), spine: v(0.0, -0.4, 0.0), neck: v(0.1, -0.3, 0.0), jaw: 0.8, ..s };
            mk((0.44, 0.66), vec![(0.0, s), (0.40, wind), (0.60, end), (0.78, end), (1.10, s)])
        }
        WolfMove::Howl => {
            let sit = Stance { hips: v(0.0, -0.16, 0.05), lean: v(-0.30, 0.0, 0.0), spine: v(-0.10, 0.0, 0.0), neck: v(-0.55, 0.0, 0.0), head: v(-0.55, 0.0, 0.0), jaw: 0.75, ears: 0.8, ..s };
            mk((0.60, 0.70), vec![(0.0, s), (0.24, low), (0.62, sit), (1.75, Stance { jaw: 0.9, ..sit }), (2.2, s)])
        }
        WolfMove::Flinch => {
            let hit = Stance { hips: v(0.0, -0.08, 0.16), lean: v(-0.10, 0.12, 0.10), spine: v(-0.10, 0.20, 0.0), neck: v(-0.30, 0.35, 0.0), head: v(0.15, 0.2, 0.3), jaw: 0.9, ears: 1.0, ..s };
            mk((0.0, 0.0), vec![(0.0, s), (0.07, hit), (0.16, hit), (0.42, s)])
        }
        WolfMove::Stagger => {
            let sag = Stance { hips: v(0.0, -0.26, 0.05), lean: v(0.12, 0.05, 0.10), spine: v(0.1, 0.0, 0.0), neck: v(0.55, 0.1, 0.0), head: v(-0.1, 0.1, 0.2), jaw: 0.6, ears: 1.0, paws: [v(-0.08, 0.0, -0.12), v(0.09, 0.0, 0.06), v(-0.06, 0.0, 0.0), v(0.07, 0.0, 0.05)], ..s };
            mk((0.0, 0.0), vec![(0.0, s), (0.16, sag), (1.6, Stance { hips: v(0.0, -0.24, 0.05), ..sag }), (2.0, s)])
        }
        WolfMove::Die => {
            let hit = Stance { hips: v(0.0, -0.06, 0.10), lean: v(-0.10, 0.0, 0.25), neck: v(-0.40, 0.2, 0.0), jaw: 1.0, ears: 1.0, ..s };
            let side = Stance { hips: v(0.26, -0.64, 0.0), lean: v(0.0, 0.0, 1.45), spine: v(0.10, 0.0, 0.0), neck: v(0.15, 0.0, 0.10), head: v(0.10, 0.0, 0.1), jaw: 0.5, ears: 1.0, paws: [v(0.52, 0.20, -0.10), v(0.42, 0.05, -0.22), v(0.52, 0.18, 0.06), v(0.42, 0.04, 0.14)], curl: [0.5, 0.3, 0.6, 0.4], tail: 0.0 };
            mk((0.0, 0.0), vec![(0.0, s), (0.14, hit), (0.58, side), (0.80, side)])
        }
    }
}

impl WolfClip {
    pub fn at(&self, t: f32) -> Stance {
        let k = &self.keys;
        let n = k.len();
        if t >= k[n - 1].0 {
            return k[n - 1].1;
        }
        let i = (0..n - 1).find(|&i| t < k[i + 1].0).unwrap_or(0);
        let x = saturate((t - k[i].0) / (k[i + 1].0 - k[i].0));
        k[i].1.lerp(&k[i + 1].1, x * x * (3.0 - 2.0 * x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::{bone, Build, Rig};

    #[test]
    fn moves_are_in_order() {
        for (i, m) in MOVES.iter().enumerate() {
            assert_eq!(m.0 as usize, i, "{}", m.1);
        }
        assert_eq!(MOVES.len(), Moves::default().0.len());
    }

    #[test]
    fn feet_do_not_slide() {
        // During the stance phase a foot must travel back exactly as fast as the body moves forward.
        let rig = Rig::new(&Build::default());
        for speed in [1.5f32, 5.0, 8.5] {
            let at = |phase: f32| rig.solve(&locomotion(&Loco { phase, speed, ..Default::default() })).pos[bone::FOOT[0] as usize];
            let (a, b) = (at(0.08), at(0.14));
            let moved = 0.06 * stride(speed);
            assert!(((b.z - a.z) - moved).abs() < 0.025, "{speed}: {} instead of {moved}", b.z - a.z);
        }
    }

    #[test]
    fn nothing_jumps() {
        let rig = Rig::new(&Build::default());
        let moves = Moves::default();
        for (m, name) in MOVES {
            let c = &moves[m];
            let mut last = rig.solve(&c.at(0.0)).pos[bone::HAND[1] as usize];
            let mut t = 0.0;
            while t < c.len {
                t += 0.004;
                let p = rig.solve(&c.at(t)).pos[bone::HAND[1] as usize];
                assert!(p.is_finite() && p.distance(last) < 0.16, "{name} at {t}: {}", p.distance(last));
                last = p;
            }
        }
    }
}
