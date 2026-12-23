//! What hands, shoulders and heads do while people talk: laid over however someone stands.

use crate::math::*;
use crate::rig::{bone::*, Pose, Rig, SIDE};
use glam::Vec3;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// A hand comes up, palm to the sky, and keeps time.
    Open,
    /// Both hands: what can one do.
    Both,
    /// A raised hand: listen to this.
    Point,
    /// A fist that counts every word.
    Fist,
    /// A hand on the heart.
    Heart,
    /// A hand at the back of the neck.
    Neck,
    /// A hand at the chin, the head to one side.
    Chin,
    /// Shoulders and eyes go down.
    Droop,
    /// Back, hands up.
    Recoil,
    /// Fists to the chest and up on the toes.
    Joy,
    /// It is waved away.
    Off,
    /// Only the head: yes.
    Nod,
    /// Only the head: no.
    Shake,
    /// Only the head: is that so?
    Tilt,
    /// Up to what one wears on it, and down again without it.
    Crown,
}

pub const GESTURES: [(Gesture, &str); 15] = [
    (Gesture::Crown, "crown"),
    (Gesture::Open, "open"),
    (Gesture::Both, "both"),
    (Gesture::Point, "point"),
    (Gesture::Fist, "fist"),
    (Gesture::Heart, "heart"),
    (Gesture::Neck, "neck"),
    (Gesture::Chin, "chin"),
    (Gesture::Droop, "droop"),
    (Gesture::Recoil, "recoil"),
    (Gesture::Joy, "joy"),
    (Gesture::Off, "off"),
    (Gesture::Nod, "nod"),
    (Gesture::Shake, "shake"),
    (Gesture::Tilt, "tilt"),
];

impl Gesture {
    /// What goes with a face the script asks for. `n` counts lines, so that nobody repeats themselves.
    pub fn with(face: &str, n: u32) -> Gesture {
        use Gesture::*;
        let of = |l: &[Gesture]| l[n as usize % l.len()];
        match face {
            "angry" => of(&[Fist, Off]),
            "keen" => of(&[Point, Fist, Open]),
            "wary" => of(&[Tilt, Chin]),
            "flat" => of(&[Off, Both, Shake]),
            "tired" | "gloom" | "sad" => Droop,
            "smug" => of(&[Open, Off]),
            "proud" => of(&[Heart, Open]),
            "happy" => of(&[Joy, Both]),
            "glad" => of(&[Open, Both]),
            "soft" | "touched" => Heart,
            "shy" | "sweat" => Neck,
            "awe" => Joy,
            "puzzled" => of(&[Chin, Tilt, Both]),
            "shock" | "scared" => Recoil,
            _ => Open,
        }
    }
    /// Short words need no hands, unless they are strong ones.
    pub fn brief(self) -> Gesture {
        match self {
            Gesture::Open | Gesture::Both | Gesture::Heart | Gesture::Point => Gesture::Nod,
            Gesture::Off => Gesture::Shake,
            Gesture::Chin | Gesture::Neck => Gesture::Tilt,
            g => g,
        }
    }
    pub fn named(name: &str) -> Option<Gesture> {
        GESTURES.iter().find(|g| g.1 == name).map(|g| g.0)
    }
}

/// A gesture under way.
#[derive(Clone, Copy, Debug)]
pub struct Say {
    pub what: Gesture,
    pub t: f32,
    pub len: f32,
}

impl Say {
    pub fn new(what: Gesture, len: f32) -> Say {
        let least = match what {
            Gesture::Nod | Gesture::Shake => 0.95,
            Gesture::Recoil => 1.2,
            _ => 1.35,
        };
        // It starts a breath before the voice does, and it is not held for ever.
        Say { what, t: 0.0, len: len.clamp(least, 3.4) }
    }
    /// Goes on; false when it is over.
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.t < self.len
    }

    /// Lays it over a pose. `s` is the hand that is free, `two` whether the other one is as well.
    pub fn over(&self, rig: &Rig, p: &mut Pose, s: usize, two: bool) {
        use Gesture::*;
        let (t, len) = (self.t, self.len);
        let quick = if self.what == Recoil { 0.18 } else { 0.32 };
        let k = smoothstep(0.0, quick, t) * smoothstep(len, len - 0.50, t);
        if k <= 0.0 {
            return;
        }
        // Three beats, each smaller than the one before.
        let beat = (t * 8.6).sin() * smoothstep(0.22, 0.45, t) * (1.0 - 0.25 * (t * 8.6 / TAU).floor()).max(0.25) * k;
        let r = &rig.rest;
        let at = |b: u8| r[b as usize];
        let arm = rig.arm_len();
        let (shoulder, chest, head) = (at(ARM[1]), at(CHEST).y, at(HEAD).y);
        let sx = shoulder.x;
        let front = 0.125 * (at(THIGH[1]).x / 0.088).max(rig.bulk);
        let both = if two { 2 } else { 1 };
        // A wrist goes to a place on the body, x outwards, and round the body rather than through it.
        let reach = |p: &mut Pose, s: usize, w: Vec3, aim: Vec3, elbow: Vec3, k: f32| {
            let m = |q: Vec3| v(q.x * SIDE[s], q.y, q.z);
            let from = p.hand[s];
            let to = (m(w) - at(ARM[s])) / arm;
            let through = if from.z > 0.05 && to.z < 0.0 { 0.45 } else { 0.06 };
            p.hand[s] = from.lerp(to, k) + v(SIDE[s] * through * 4.0 * k * (1.0 - k), 0.0, 0.0);
            p.aim[s] = p.aim[s].normalize_or(Vec3::NEG_Z).lerp(m(aim).normalize(), k).normalize_or(Vec3::NEG_Z);
            p.elbow[s] = p.elbow[s].lerp(m(elbow), k);
        };
        // Both hands or the one that is free, starting with it.
        let hands = [s, 1 - s];
        let x = SIDE[s];
        match self.what {
            Open => {
                reach(p, s, v(sx + 0.075, shoulder.y - 0.225 + 0.022 * beat, -0.285 - 0.018 * beat), v(0.88, 0.36, -0.10), v(0.62, -0.55, 0.55), k);
                p.torso += v(0.045, x * 0.09, 0.0) * k;
                p.head += v(0.035 * beat, -x * 0.05 * k, -x * 0.055 * k);
            }
            Both => {
                for &s in &hands[..both] {
                    reach(p, s, v(sx + 0.080, shoulder.y - 0.235 + 0.014 * beat, -0.265), v(0.92, 0.30, 0.10), v(0.42, -0.60, 0.75), k);
                }
                p.torso.x -= 0.030 * k;
                p.head += v(0.020 * k + 0.030 * beat, 0.0, x * 0.105 * k);
            }
            Point => {
                reach(p, s, v(sx + 0.040, shoulder.y - 0.045 + 0.030 * beat, -0.235 - 0.020 * beat), v(-0.80, 0.10, 0.45), v(0.45, -1.0, 0.05), k);
                p.torso += v(0.075, x * 0.08, 0.0) * k;
                p.head += v(0.040 * beat - 0.02 * k, -x * 0.06 * k, 0.0);
            }
            Fist => {
                reach(p, s, v(sx - 0.030, shoulder.y - 0.165 + 0.050 * beat, -0.275), v(-0.35, 0.92, 0.20), v(0.75, -0.75, 0.25), k);
                p.torso += v(0.115 + 0.035 * beat, x * 0.07, 0.0) * k;
                p.lean.x += 0.04 * k;
                p.head += v(0.050 * beat, 0.0, 0.0);
            }
            Heart => {
                reach(p, s, v(0.030, chest + 0.070, -front - 0.052), v(-0.10, 0.99, 0.10), v(0.85, -0.55, 0.05), k);
                p.torso.x += 0.03 * k;
                p.head += v(0.085 * k + 0.020 * beat, 0.0, x * 0.085 * k);
            }
            Neck => {
                reach(p, s, v(0.085, head - 0.020 + 0.010 * beat, 0.100), v(0.05, -0.98, 0.20), v(1.0, 0.30, 0.15), k);
                p.torso += v(-0.02, -x * 0.05, 0.0) * k;
                p.head += v(0.070, x * 0.12, x * 0.090) * k;
            }
            Chin => {
                if two {
                    reach(p, 1 - s, v(-sx + 0.030, shoulder.y - 0.205, -front - 0.030), v(0.0, 1.0, -0.15), v(0.80, -0.65, -0.05), k);
                }
                reach(p, s, v(0.030, head - 0.074, -0.150), v(-0.62, 0.30, 0.72), v(0.30, -1.0, -0.15), k);
                p.head += v(0.060, 0.0, x * 0.110) * k;
            }
            Droop => {
                p.hips.y -= 0.012 * k;
                p.torso.x += 0.115 * k;
                p.head += v(0.200 * k + 0.012 * beat, -x * 0.07 * k, 0.0);
                for s in hands {
                    p.hand[s] += v(-SIDE[s] * 0.012, -0.012, -0.030) * k;
                }
            }
            Recoil => {
                // All at once, and then only slowly less so.
                let k = k * lerp(1.0, 0.55, smoothstep(0.5, 1.5, t));
                for &s in &hands[..both] {
                    reach(p, s, v(sx + 0.020, shoulder.y - 0.075, -0.235), v(-0.95, 0.20, 0.15), v(0.42, -1.0, 0.25), k);
                }
                p.hips.z += 0.028 * k;
                p.lean.x -= 0.050 * k;
                p.torso.x -= 0.175 * k;
                p.head += v(0.070, 0.0, x * 0.05) * k;
            }
            Joy => {
                let hop = (t * 9.5).sin().max(0.0) * smoothstep(1.5, 0.9, t) * k;
                for &s in &hands[..both] {
                    reach(p, s, v(sx - 0.055, shoulder.y - 0.105 + 0.018 * hop, -0.225), v(-0.45, 0.85, 0.30), v(0.75, -0.95, 0.20), k);
                }
                p.hips.y += 0.020 * hop;
                p.torso.x -= 0.050 * k;
                p.head += v(-0.040 * k, 0.0, x * 0.09 * (t * 4.7).sin() * k);
                for s in 0..2 {
                    p.sole[s].x += 0.24 * hop;
                    p.sole[s].z += 0.20 * hop;
                    p.foot[s].y += 0.026 * hop;
                }
            }
            Off => {
                let out = smoothstep(0.26, 0.52, t);
                reach(p, s, v(lerp(sx - 0.070, sx + 0.190, out), shoulder.y - lerp(0.165, 0.205, out), lerp(-0.300, -0.235, out)), v(lerp(-0.75, 0.10, out), 0.75, 0.10), v(0.65, -0.70, 0.40), k);
                p.torso.y -= x * 0.05 * out * k;
                p.head += v(0.0, -x * 0.13 * out * k, -x * 0.05 * k);
            }
            Nod => p.head.x += 0.17 * nods(t, 0.46),
            Shake => p.head.y += 0.20 * (t * 11.0).sin() * smoothstep(0.0, 0.10, t) * smoothstep(0.95, 0.55, t),
            Crown => {
                reach(p, s, v(0.180, head + 0.200, 0.010), v(-0.30, 0.90, 0.30), v(1.0, -0.15, -0.25), k);
                p.head += v(0.10, -x * 0.04, x * 0.06) * k;
            }
            Tilt => p.head += v(0.02, -x * 0.06, x * 0.155) * k,
        }
    }
}

/// Two nods, the second one smaller.
fn nods(t: f32, each: f32) -> f32 {
    let i = (t / each).floor();
    if i > 1.0 {
        return 0.0;
    }
    (0.5 - 0.5 * (t / each * TAU).cos()) * (1.0 - 0.45 * i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{bearing, Manner};
    use crate::rig::Build;

    /// A gesture begins and ends where the body was, whatever the body was doing.
    #[test]
    fn gestures_come_and_go() {
        let rig = Rig::new(&Build::default());
        for (what, name) in GESTURES {
            for m in [Manner::Easy, Manner::Behind, Manner::Crossed, Manner::Akimbo] {
                let base = bearing(&rig, m, 0.0);
                let mut say = Say::new(what, 2.0);
                let mut last = base;
                loop {
                    let mut p = base;
                    say.over(&rig, &mut p, 1, true);
                    for s in 0..2 {
                        assert!(p.hand[s].is_finite() && p.hand[s].distance(last.hand[s]) < 0.24, "{name}: a hand jumps at {}", say.t);
                    }
                    assert!(p.head.distance(last.head) < 0.12, "{name}: the head jumps at {}", say.t);
                    last = p;
                    if !say.step(1.0 / 60.0) {
                        break;
                    }
                }
                assert!(last.hand[1].distance(base.hand[1]) < 0.02 && last.head.distance(base.head) < 0.03, "{name} does not end where it began");
            }
        }
    }
}
