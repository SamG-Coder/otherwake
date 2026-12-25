//! People who are not trying to kill anyone.

use super::Game;
use crate::anim::{bearing, drag, locomotion, sit, stride, Loco, Manner, Move};
use crate::beast::Kind;
use crate::cast::{carries, Who};
use crate::doll::{Human, Look, Mood};
use crate::gesture::Say;
use crate::math::*;
use crate::rig::{bone, Pose, R};
use crate::scene::DrawList;
use glam::{Quat, Vec2, Vec3};

/// What someone does all day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Habit {
    /// Stands around and now and then does one of these.
    Stand(&'static [Move]),
    Sit,
    /// At the anvil.
    Forge,
    /// Runs round a point: radius.
    Circle(f32),
    /// Strolls between places.
    Stroll(&'static [(f32, f32)]),
    /// Goes wherever it is told to from moment to moment.
    Road,
    /// Has gone down on one knee, and stays there.
    Kneel,
}

pub struct Folk {
    pub who: Who,
    pub pos: Vec3,
    pub yaw: f32,
    pub body: Human,
    pub(super) home: Vec3,
    pub(super) face: f32,
    pub(super) habit: Habit,
    /// Someone is talking to them.
    pub turn_to: Option<Vec3>,
    /// A move they perform and how much longer.
    pub play: Option<(Move, f32)>,
    /// What their hands do while they speak.
    pub say: Option<Say>,
    /// Seconds into that move.
    pub(super) at: f32,
    wait: f32,
    leg: usize,
    speed: f32,
    phase: f32,
    waved: bool,
    /// Where they have been sent, which way to look there, and how fast to go.
    pub sent: Option<(Vec3, f32, f32)>,
    /// For those on the road: where to, and how fast.
    pub way: Option<(Vec3, f32)>,
    /// What they keep an eye on, and turn to when they stand.
    pub heed: Option<Vec3>,
    /// Not here: somebody else is doing the fighting in their name.
    pub hidden: bool,
}

impl Folk {
    /// Somebody who is not from the village.
    pub fn stranger(stage: &crate::doll::Stage, who: Who, pos: Vec3, yaw: f32) -> Folk {
        let mut body = Human::new(stage, Kind::Person(who), carries(who), 0.41);
        body.drawn = true;
        Folk { who, pos, yaw, body, home: pos, face: yaw, habit: Habit::Stand(&[Move::Shrug]), turn_to: None, play: None, say: None, at: 0.0, wait: 9.0, leg: 0, speed: 0.0, phase: 0.0, waved: true, sent: None, way: None, heed: None, hidden: false }
    }
    /// They belong here now.
    pub fn settle(&mut self, stage: &crate::doll::Stage, pos: Vec3, yaw: f32) {
        (self.pos, self.home, self.yaw, self.face) = (pos, pos, yaw, yaw);
        self.sent = None;
        self.speed = 0.0;
        self.body.settle(stage);
    }
    pub fn does(&mut self, stage: &crate::doll::Stage, m: Move) {
        self.body.cross(0.25);
        self.play = Some((m, stage.moves[m].len));
        self.at = 0.0;
    }

    /// Name in the script.
    pub fn key(&self) -> &'static str {
        match self.who {
            Who::Maren => "maren",
            Who::Dagna => "dagna",
            Who::Sylwen => "sylwen",
            Who::Tobb => "tobb",
            Who::Pip => "pip",
            Who::Mikka => "mikka",
            Who::Bram => "bram",
            Who::Farmer => "farmer",
            Who::Weaver => "weaver",
            Who::Elder => "elder",
            Who::Potter => "potter",
            Who::Temp => "temp",
            Who::Souta => "souta",
            Who::Noriko => "noriko",
            Who::Idris => "idris",
            Who::Collector => "collector",
            _ => "aldovic",
        }
    }
    /// Height compared to a grown person.
    pub fn tall(&self) -> f32 {
        match self.who {
            Who::Pip => 0.68,
            Who::Dagna => 0.80,
            Who::Collector => 1.17,
            _ if self.habit == Habit::Sit && self.turn_to.is_none() => 0.72,
            _ => 1.0,
        }
    }
}

impl Game {
    /// Benches stand round the fountain and look outwards.
    pub fn bench(&self, i: usize) -> (Vec3, f32) {
        let a = i as f32 * PI * 0.5 + 0.62;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        (self.world.terrain.at(Vec2::new(d.x * 5.2, 22.0 + d.z * 5.2)) + d * 0.02, dir_yaw(d))
    }

    /// Everyone takes their place.
    pub fn fill_village(&mut self) {
        let s = |n: &str| self.world.spot(n);
        let at = |x: f32, z: f32| {
            let p = Vec2::new(x, z);
            self.world.terrain.at(p)
        };
        let c = at(0.0, 22.0);
        let to_c = |p: Vec3| dir_yaw(flat(c - p));
        let (maren, dagna, sylwen, tobb, pip, mikka, bram) = (s("maren"), s("dagna"), s("sylwen"), s("tobb"), s("pip"), s("mikka"), s("innkeep"));
        let (sit_at, sit_yaw) = self.bench(1);
        let potter = at(9.6, 33.4);
        let weaver = at(12.8, 14.2);
        let list: Vec<(Who, Vec3, f32, Habit)> = vec![
            (Who::Maren, maren.pos, maren.yaw, Habit::Stand(&[Move::Shrug, Move::Explain])),
            (Who::Dagna, dagna.pos, dagna.yaw, Habit::Forge),
            (Who::Sylwen, sylwen.pos, sylwen.yaw, Habit::Stand(&[Move::Pick, Move::Explain])),
            (Who::Tobb, tobb.pos, tobb.yaw, Habit::Stand(&[Move::Shrug])),
            (Who::Pip, pip.pos, pip.yaw, Habit::Circle(4.05)),
            (Who::Mikka, mikka.pos, mikka.yaw, Habit::Stand(&[Move::Wave, Move::Explain, Move::Cheer])),
            (Who::Bram, bram.pos, bram.yaw, Habit::Stand(&[Move::Wave, Move::Explain])),
            (Who::Farmer, at(-58.0, 30.0), 0.4, Habit::Stroll(&[(-58.0, 30.0), (-52.0, 40.0), (-57.0, 52.0), (-47.0, 60.0)])),
            (Who::Weaver, weaver, to_c(weaver), Habit::Stand(&[Move::Explain, Move::Shrug])),
            (Who::Elder, sit_at, sit_yaw, Habit::Sit),
            (Who::Potter, potter, to_c(potter), Habit::Stand(&[Move::Shrug, Move::Pick])),
        ];
        let mut out = vec![];
        for (i, (who, pos, yaw, habit)) in list.into_iter().enumerate() {
            let seed = 0.13 + i as f32 * 0.37;
            let mut body = Human::new(&self.stage, Kind::Person(who), carries(who), seed.fract());
            // Swords and staffs stay out of the way unless they are the job.
            body.drawn = !matches!(who, Who::Sylwen);
            out.push(Folk { who, pos, yaw, body, home: pos, face: yaw, habit, turn_to: None, play: None, say: None, at: 0.0, wait: 2.0 + 3.0 * seed.fract(), leg: 0, speed: 0.0, phase: 0.0, waved: false, sent: None, way: None, heed: None, hidden: false });
        }
        self.folk = out;
    }

    pub fn step_folk(&mut self, dt: f32) {
        let hero = self.hero.pos;
        let eye = self.cam.view.pos;
        let wind = self.wind();
        // When the spark speaks, everyone looks at it for a while.
        let spark = self.talk.as_ref().is_some_and(|t| t.who == "aldovic" && !t.done());
        let stall = self.stall.as_ref().filter(|s| s.said < 3.2).map(|s| (s.with, s.mood));
        let mut all = std::mem::take(&mut self.folk);
        for (i, f) in all.iter_mut().enumerate() {
            if f.hidden {
                continue;
            }
            // Nobody poses for an empty street.
            if f.pos.distance(eye) > 130.0 && f.pos.distance(hero) > 130.0 {
                continue;
            }
            let close = f.pos.distance(hero) < 7.0;
            let time = self.time + f.body.seed * 50.0;
            f.at += dt;
            f.wait -= dt;
            let talking = f.turn_to.is_some();
            let mut goal: Option<Vec3> = None;
            let mut pace = 1.3;
            if let Some((_, left)) = &mut f.play {
                *left -= dt;
                if *left <= 0.0 {
                    f.play = None;
                    f.at = 0.0;
                    f.body.cross(0.25);
                }
            }
            if let Some((p, yaw, fast)) = f.sent {
                if flat(p - f.pos).length() < 0.12 {
                    f.sent = None;
                    (f.home, f.face) = (p, yaw);
                } else {
                    (goal, pace) = (Some(p), fast);
                }
            } else if let (Some(t), true) = (f.turn_to, f.habit != Habit::Sit) {
                f.yaw = damp_angle(f.yaw, dir_yaw(flat(t - f.pos)), 6.0, dt);
            } else if !talking {
                match f.habit {
                    Habit::Stand(moves) => {
                        // Turns to whoever comes near.
                        let want = if close { dir_yaw(flat(hero - f.pos)) } else { f.face };
                        let want = f.face + wrap_angle(want - f.face).clamp(-1.0, 1.0);
                        f.yaw = damp_angle(f.yaw, want, 2.5, dt);
                        if close && !f.waved && matches!(f.who, Who::Mikka | Who::Bram | Who::Tobb) && f.play.is_none() {
                            f.waved = true;
                            f.body.cross(0.2);
                            f.play = Some((Move::Wave, 1.45));
                            f.at = 0.0;
                        } else if f.wait <= 0.0 && f.play.is_none() {
                            f.wait = self.rng.range(7.0, 16.0);
                            let m = *self.rng.pick(moves);
                            f.body.cross(0.25);
                            f.play = Some((m, self.stage.moves[m].len));
                            f.at = 0.0;
                        }
                        if !close && f.pos.distance(hero) > 25.0 {
                            f.waved = false;
                        }
                    }
                    Habit::Forge => {
                        f.yaw = damp_angle(f.yaw, f.face, 4.0, dt);
                        if f.wait <= 0.0 && f.play.is_none() {
                            f.wait = self.rng.range(7.0, 11.0);
                            f.body.cross(0.25);
                            f.play = Some((Move::Hammer, 4.2));
                            f.at = 0.0;
                        }
                    }
                    Habit::Circle(r) => {
                        let c = self.world.spot("pip").pos;
                        let c = Vec3::new(0.0, c.y, 22.0);
                        // A knight patrols, then fights the air, then rests.
                        let beat = (time * 0.055).fract();
                        if beat < 0.55 {
                            let d = flat(f.pos - c);
                            let a = d.z.atan2(d.x) + 0.35;
                            goal = Some(c + Vec3::new(a.cos(), 0.0, a.sin()) * r);
                            pace = 2.9;
                        } else if beat < 0.72 && f.play.is_none() {
                            f.body.cross(0.1);
                            let m = *self.rng.pick(&[Move::Slash1, Move::Slash2, Move::Slash3, Move::Cheer]);
                            f.play = Some((m, self.stage.moves[m].len));
                            f.at = 0.0;
                        } else if close {
                            f.yaw = damp_angle(f.yaw, dir_yaw(flat(hero - f.pos)), 4.0, dt);
                        }
                    }
                    Habit::Stroll(points) => {
                        if f.wait <= 0.0 {
                            let (x, z) = points[f.leg % points.len()];
                            let p = Vec3::new(x, f.pos.y, z);
                            if flat(p - f.pos).length() < 0.5 {
                                f.leg += 1;
                                f.wait = self.rng.range(4.0, 11.0);
                            } else {
                                goal = Some(p);
                            }
                        }
                    }
                    Habit::Road => match f.way {
                        Some((p, fast)) if flat(p - f.pos).length() > 0.12 => (goal, pace) = (Some(p), fast),
                        _ => {
                            if let Some(t) = f.heed.or(close.then_some(hero)) {
                                f.yaw = damp_angle(f.yaw, dir_yaw(flat(t - f.pos)), 5.0, dt);
                            }
                        }
                    },
                    Habit::Sit | Habit::Kneel => {}
                }
            }
            // Walking there.
            let step = goal.map_or(Vec3::ZERO, |g| flat(g - f.pos).normalize_or(Vec3::ZERO));
            let near_hero = flat(hero - f.pos).length() < 0.9 && step.dot(flat(hero - f.pos)) > 0.0;
            let want = if goal.is_some() && !near_hero { pace } else { 0.0 };
            f.speed = damp(f.speed, want, 6.0, dt);
            if f.speed > 0.03 && step != Vec3::ZERO {
                let q = self.world.push_out(f.pos + step * f.speed * dt, 0.3);
                f.pos = Vec3::new(q.x, f.pos.y, q.z);
                f.yaw = damp_angle(f.yaw, dir_yaw(step), 7.0, dt);
            }
            let floor = self.world.floor(f.pos + Vec3::Y * 0.4);
            f.pos.y = damp(f.pos.y, floor, 15.0, dt.max(1e-3));
            let scale = f.body.scale(&self.stage);
            f.phase += f.speed / scale * dt / stride(f.speed / scale);
            // The pose.
            let sitting = f.habit == Habit::Sit;
            let hold = self.stage.rig(f.body.kind);
            let mut pose: Pose = if sitting {
                let mut p = sit(time);
                p.head.x -= 0.30;
                p
            } else if f.habit == Habit::Kneel && f.play.is_none() {
                let c = &self.stage.moves[Move::Kneel];
                let mut p = c.at(c.len * 0.5);
                // Spoken to, one looks up in the end.
                let up = self.talk.as_ref().filter(|t| t.with == Some(i)).map_or(0.0, |t| if t.n > 1 { 1.0 } else { smoothstep(0.7, 2.2, t.t) });
                p.torso.x -= 0.14 * up;
                p.head.x -= 0.50 * up;
                p.lids *= 1.0 - up;
                p
            } else if let Some((m, _)) = f.play {
                let c = &self.stage.moves[m];
                if m == Move::Hammer {
                    // Sparks on every blow.
                    let before = ((f.at - dt) / c.len).fract() * c.len;
                    let now = (f.at / c.len).fract() * c.len;
                    if before < c.hit.0 && now >= c.hit.0 {
                        let (_, tip) = f.body.blade(&self.stage);
                        self.fx.sparks(tip, Vec3::Y, Vec3::new(4.0, 1.9, 0.5), 9, 3.0);
                        self.fx.sound("anvil", tip, 0.8);
                    }
                    c.at(now)
                } else if f.free_hand().1 || matches!(m, Move::Slash1 | Move::Slash2 | Move::Slash3) {
                    c.at(f.at.min(c.len))
                } else {
                    // The right hand has something to hold: what the clip does with it, the left one does.
                    let own = bearing(hold, Manner::of(f.who), time);
                    let mut p = own.split(&c.at(f.at.min(c.len)).mirrored(), 1.0, 0.0);
                    (p.hand[R], p.aim[R], p.elbow[R]) = (own.hand[R], own.aim[R], own.elbow[R]);
                    p
                }
            } else if f.speed > 0.05 {
                locomotion(&Loco { phase: f.phase, speed: f.speed / scale, dir: Vec2::Y, armed: 0.0, time, ..Loco::default() })
            } else {
                bearing(self.stage.rig(f.body.kind), Manner::of(f.who), time)
            };
            // Some swords want to be asked.
            if f.who == Who::Noriko && f.body.gear.is_some() && f.play.is_none() && !sitting {
                let rig = self.stage.rig(f.body.kind);
                let walk = smoothstep(0.1, 0.9, f.speed);
                drag(rig, &mut pose, crate::cast::reach(crate::cast::Gear::Holy) / rig.scale, walk);
                if walk > 0.5 && self.rng.chance((dt * 26.0).min(0.9)) {
                    let (_, tip) = f.body.blade(&self.stage);
                    self.fx.sparks(tip, -yaw_dir(f.yaw) + Vec3::Y * 0.5, Vec3::new(4.0, 2.2, 0.8), 2, 2.2);
                    if self.rng.chance(0.10) {
                        self.fx.sound_at("sheathe", tip, 0.35, self.rng.range(0.85, 1.15));
                    }
                }
            }
            if let Some(mut s) = f.say {
                let (hand, two) = f.free_hand();
                s.over(self.stage.rig(f.body.kind), &mut pose, hand, two);
                f.say = s.step(dt).then_some(s);
            }
            let calm = Mood::of(f.who);
            f.body.mood = self.talk.as_ref().filter(|t| t.who == f.key() || (t.who == "sword" && f.who == Who::Noriko)).map_or(calm, |t| if t.played { calm.put(t.mood) } else { calm.plus(t.mood) });
            if let Some((_, m)) = stall.filter(|s| s.0 == i) {
                f.body.mood = calm.put(m);
            }
            f.body.look = if talking && spark {
                Some(self.aldovic.pos)
            } else if let (Some(t), false) = (f.heed, talking) {
                Some(t + Vec3::Y * 1.4)
            } else if talking || close {
                Some(hero + Vec3::Y * 1.55)
            } else {
                None
            };
            let rot = Quat::from_rotation_y(f.yaw);
            let ground = (!sitting).then_some(&self.world);
            f.body.act(&self.stage, ground, &pose, f.pos, rot, wind, time, dt.max(1e-4));
            if f.habit != Habit::Road && f.home.distance(f.pos) > 60.0 {
                f.pos = f.home;
            }
        }
        self.folk = all;
    }

    pub fn draw_folk(&self, list: &mut DrawList) {
        for (i, f) in self.folk.iter().enumerate() {
            if f.hidden || f.pos.distance(list.view.pos) > 130.0 {
                continue;
            }
            // Whoever steps before the lens is there, but does not stand in the way.
            let fade = if self.quiet() { 0.0 } else { self.cam.aside(f.pos + Vec3::Y * 1.2, 0.35, self.hero.pos + Vec3::Y * 1.3, 0.35) };
            let look = Look { dissolve: -fade, aura: self.halo(f.who), ..Look::default() };
            f.body.draw(&self.stage, 10 + i as u32, &look, list);
            list.push.push(f.pos.extend(0.5));
        }
    }

    /// Head of someone, for markers above it.
    pub fn folk_head(&self, i: usize) -> Vec3 {
        self.folk[i].body.joint(bone::HEAD) + Vec3::Y * 0.42
    }
}
