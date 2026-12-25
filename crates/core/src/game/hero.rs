//! The player: running, fighting, casting, and what happens when it goes wrong.

use super::data::*;
use super::fate::Lot;
use super::foe::State;
use super::spell::Spell;
use super::{Btn, By, Game, Hit, Note};
use crate::anim::{airborne, locomotion, stride, Loco, Move};
use crate::doll::{Human, Look, Mood, Stage};
use crate::fx::{Elem, EMBER};
use crate::gesture::Say;
use crate::math::*;
use crate::rig::Pose;
use crate::scene::part;
use crate::terrain::place;
use crate::city::away;
use crate::world::{in_crypt, World};
use glam::{Quat, Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Free,
    Swing(u8),
    Heavy,
    Plunge,
    Guard,
    Dodge,
    Flinch,
    Down,
    Rise,
    Cast(u8),
    Drink,
    Dead,
    /// Plays a move and returns to `Free`.
    Do(Move),
    /// Lying on a hill, new to all this.
    Lie,
    /// Told where to go by a scene.
    Led,
    /// The last cut of a Resonance.
    Sever,
}

/// Move, damage, reach, half angle, poise damage.
const COMBO: [(Move, f32, f32, f32, f32); 4] = [
    (Move::Slash1, 1.20, 2.35, 1.05, 14.0),
    (Move::Slash2, 1.25, 2.35, 1.15, 14.0),
    (Move::Slash3, 1.65, 2.55, 0.75, 24.0),
    (Move::Finisher, 1.30, 2.90, PI, 21.0),
];
/// When the next cut may follow: after this one has been seen to its end.
const CHAIN: [f32; 4] = [0.325, 0.315, 0.41, 0.60];
const HEAVY: (f32, f32, f32, f32) = (2.7, 3.1, 0.7, 48.0);

pub const RUN: f32 = 5.4;
pub const SPRINT: f32 = 8.8;
const JUMP: f32 = 6.4;
/// When a draught begins to help, after so many seconds of drinking.
const SIP: f32 = 0.45;
const GRAVITY: f32 = 18.5;

/// What the save file keeps about the player.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub name: String,
    pub lvl: u32,
    pub xp: u32,
    pub points: u32,
    pub stats: [u32; 5],
    pub gold: u32,
    pub items: [u32; ITEMS.len()],
    pub weapon: usize,
    pub owned: u32,
    pub plus: u32,
    pub trinkets: u32,
    pub spells: [Option<Spell>; 4],
    pub echoes: Vec<(Breed, u32)>,
    pub kills: [u32; BREEDS.len()],
    /// How well Aldovic knows each creature, 0..1.
    pub known: [f32; BREEDS.len()],
    pub titles: Vec<String>,
}

impl Default for Sheet {
    fn default() -> Self {
        Sheet {
            name: "Traveller".into(),
            lvl: 1,
            xp: 0,
            points: 0,
            stats: [5; 5],
            gold: 0,
            items: [0; ITEMS.len()],
            weapon: 0,
            owned: 1,
            plus: 0,
            trinkets: 0,
            spells: [None, None, None, None],
            echoes: vec![],
            kills: [0; BREEDS.len()],
            known: [0.0; BREEDS.len()],
            titles: vec![],
        }
    }
}

impl Sheet {
    pub fn str(&self) -> f32 {
        self.stats[0] as f32
    }
    pub fn agi(&self) -> f32 {
        self.stats[1] as f32
    }
    pub fn vit(&self) -> f32 {
        self.stats[2] as f32
    }
    pub fn int(&self) -> f32 {
        self.stats[3] as f32
    }
    pub fn per(&self) -> f32 {
        self.stats[4] as f32
    }
    pub fn max_hp(&self) -> f32 {
        90.0 + 12.0 * self.lvl as f32 + 7.0 * self.vit()
    }
    pub fn max_mp(&self) -> f32 {
        40.0 + 4.0 * self.lvl as f32 + 5.0 * self.int() + if self.has(Trinket::Charm) { 30.0 } else { 0.0 }
    }
    pub fn max_sp(&self) -> f32 {
        90.0 + 2.0 * self.agi()
    }
    pub fn atk(&self) -> f32 {
        (WEAPONS[self.weapon].atk + 3.0 * self.plus as f32 + 1.7 * self.str() + self.lvl as f32) * if self.has(Trinket::Pass) { 1.08 } else { 1.0 }
    }
    pub fn magic(&self) -> f32 {
        12.0 + 2.4 * self.int() + 2.0 * self.lvl as f32
    }
    pub fn def(&self) -> f32 {
        1.6 * self.vit() + self.lvl as f32
    }
    pub fn crit(&self) -> f32 {
        (0.03 + 0.007 * self.agi()).min(0.5)
    }
    pub fn crit_dmg(&self) -> f32 {
        1.45 + 0.02 * self.per()
    }
    pub fn tempo(&self) -> f32 {
        (1.0 + 0.011 * (self.agi() - 5.0)).min(1.35)
    }
    pub fn focus_time(&self) -> f32 {
        3.4 + 0.14 * self.per()
    }
    pub fn has(&self, t: Trinket) -> bool {
        self.trinkets & (1 << t as u32) != 0
    }
    /// How many Echoes Aldovic can hold in mind.
    pub fn window(&self) -> usize {
        1 + (self.lvl >= 9) as usize + (self.lvl >= 15) as usize + self.has(Trinket::Window) as usize
    }
    pub fn item(&self, i: Item) -> u32 {
        self.items[i as usize]
    }
}

pub struct Hero {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub ground: bool,
    coyote: f32,
    pub act: Act,
    pub t: f32,
    /// Last press that could not be acted on yet.
    pub buffer: Option<(Btn, f32)>,
    combo_left: f32,
    next: u8,
    /// How many of the current swing's hits have landed.
    swung: u8,
    /// The button has been down ever since the swing began.
    firm: bool,
    lunge: Vec3,
    /// Travelled so far, in cycles.
    pub phase: f32,
    pub speed: f32,
    dir: Vec2,
    bank: f32,
    /// Seconds until the sword goes back.
    pub armed: f32,
    pub ready: f32,
    pub sprint: bool,
    /// How he is being sped up or slowed down, in his own frame.
    push: Vec2,
    /// Seconds since he came down from a jump, and how hard.
    down: (f32, f32),
    step_at: f32,
    pub body: Human,
    pub lock: Option<u32>,
    pub hp: f32,
    pub mp: f32,
    pub sp: f32,
    sp_wait: f32,
    pub ward: f32,
    pub ward_max: f32,
    pub ward_t: f32,
    pub ward_elem: Elem,
    pub edge: Option<(Elem, f32, f32)>,
    /// Cannot be hurt for this long.
    pub safe: f32,
    pub flash: f32,
    /// Red after the white: how much he still feels the last blow.
    pub sore: f32,
    pub hurt: f32,
    /// Long Thought left, 0..1.
    pub focus: f32,
    pub thinking: bool,
    pub cools: [f32; 4],
    pub assist: f32,
    pub potion: f32,
    /// Aldovic can catch one fatal blow between rests.
    pub net: bool,
    pub look: Look,
    /// Where the last cast was aimed.
    pub aim: Vec3,
    /// Damage of the last few seconds, for Aldovic's remarks.
    pub recent: f32,
    pub wet: f32,
    pub alone: f32,
    /// Seconds of being pleased with oneself.
    pub glee: f32,
    /// What he does while somebody talks to him, or when nothing at all goes on.
    pub say: Option<Say>,
    /// Seconds of nothing going on.
    bored: f32,
    /// Who hurt the hero last.
    pub by: Option<Breed>,
    /// Hangs there, wherever the ground may be.
    pub hang: bool,
}

impl Hero {
    pub fn new(stage: &Stage, sheet: &Sheet, pos: Vec3, yaw: f32) -> Hero {
        Hero {
            pos,
            vel: Vec3::ZERO,
            yaw,
            ground: true,
            coyote: 0.0,
            act: Act::Free,
            t: 0.0,
            buffer: None,
            combo_left: 0.0,
            next: 0,
            swung: 0,
            firm: false,
            lunge: Vec3::ZERO,
            phase: 0.0,
            speed: 0.0,
            dir: Vec2::Y,
            bank: 0.0,
            armed: 0.0,
            ready: 0.0,
            sprint: false,
            push: Vec2::ZERO,
            down: (9.0, 0.0),
            step_at: 0.0,
            body: Human::new(stage, crate::beast::Kind::Person(crate::cast::Who::Hero), Some(WEAPONS[sheet.weapon].gear), 0.3),
            lock: None,
            hp: sheet.max_hp(),
            mp: sheet.max_mp(),
            sp: sheet.max_sp(),
            sp_wait: 0.0,
            ward: 0.0,
            ward_max: 1.0,
            ward_t: 0.0,
            ward_elem: Elem::Light,
            edge: None,
            safe: 0.0,
            flash: 0.0,
            sore: 0.0,
            hurt: 0.0,
            focus: 1.0,
            thinking: false,
            cools: [0.0; 4],
            assist: 0.0,
            potion: 0.0,
            net: true,
            look: Look::default(),
            aim: Vec3::ZERO,
            recent: 0.0,
            wet: 0.0,
            alone: 99.0,
            glee: 0.0,
            say: None,
            bored: 0.0,
            by: None,
            hang: false,
        }
    }
    pub fn chest(&self) -> Vec3 {
        self.pos + Vec3::Y * 1.25 * self.body.size
    }
    /// Which way he goes in his own frame, which way he leaps, and how fast he rises: for those who watch.
    pub fn heading(&self) -> Vec2 {
        self.dir
    }
    pub fn leaps(&self) -> (f32, f32) {
        (self.lunge.dot(yaw_dir(self.yaw)), self.lunge.dot(yaw_dir(self.yaw - PI * 0.5)))
    }
    pub fn rising(&self) -> f32 {
        (self.vel.y / JUMP).clamp(-1.0, 1.0)
    }
    pub fn busy(&self) -> bool {
        !matches!(self.act, Act::Free | Act::Guard)
    }
    pub fn go(&mut self, a: Act, blend: f32) {
        self.act = a;
        self.t = 0.0;
        self.swung = 0;
        self.body.cross(blend);
    }
    /// Puts the hero somewhere else at once.
    pub fn place(&mut self, pos: Vec3, yaw: f32) {
        self.pos = pos;
        self.yaw = yaw;
        self.vel = Vec3::ZERO;
        self.ground = true;
        self.lock = None;
    }
}

/// Can feet go here? Deep water, cliffs and the edge of the map say no.
pub fn walkable(w: &World, from: Vec3, to: Vec3) -> Result<(), Stop> {
    if in_crypt(to) || away(to) {
        return Ok(());
    }
    let f = w.floor(to + Vec3::Y * 0.4);
    if f < -1.05 && f < w.floor(from + Vec3::Y * 0.4) {
        return Err(Stop::Water);
    }
    if xz(to).distance(Vec2::new(0.0, -150.0)) > 1050.0 && xz(to).length() > xz(from).length() {
        return Err(Stop::Edge);
    }
    let d = xz(to).distance(xz(from));
    let rise = w.terrain.height(to.x, to.z) - w.terrain.height(from.x, from.z);
    if f > from.y - 0.5 && rise > 1.15 * d && rise > 0.02 && w.terrain.normal(to.x, to.z).y < 0.70 {
        return Err(Stop::Cliff);
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stop {
    Water,
    Edge,
    Cliff,
}

/// Slides along obstacles. Returns the new position and what stopped it.
pub fn walk(w: &World, p: Vec3, d: Vec3, r: f32) -> (Vec3, Option<Stop>) {
    let mut stop = None;
    let mut q = p;
    let n = (d.length() / 0.25).ceil().max(1.0);
    for _ in 0..n as i32 {
        let s = d / n;
        let mut done = false;
        for m in [s, Vec3::new(s.x, 0.0, 0.0), Vec3::new(0.0, 0.0, s.z)] {
            match walkable(w, q, q + m) {
                Ok(()) => {
                    q += m;
                    done = true;
                    break;
                }
                Err(e) => stop = Some(e),
            }
        }
        if !done {
            break;
        }
        q = w.push_out(q, r);
    }
    (q, stop)
}

impl Game {
    /// Direction the stick or keys ask for, in the world. Forward is where one looks, or towards
    /// whoever one has an eye on.
    fn wish(&self) -> Vec3 {
        if let Some((to, _)) = self.talk.as_ref().and_then(|t| t.back) {
            return flat(to - self.hero.pos).normalize_or(Vec3::ZERO) * 0.36;
        }
        let m = self.input.mv.clamp_length_max(1.0);
        let foe = self.hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id));
        let yaw = match foe {
            Some(f) if !self.hero.sprint => dir_yaw(f.pos - self.hero.pos),
            _ => self.cam.yaw,
        };
        yaw_dir(yaw) * m.y + yaw_dir(yaw - PI * 0.5) * m.x
    }

    /// Best enemy to hit in a direction.
    pub fn seek(&self, dir: Vec3, range: f32) -> Option<usize> {
        let p = self.hero.pos;
        let mut best = (f32::MAX, None);
        for (i, f) in self.foes.iter().enumerate() {
            if !f.hostile() {
                continue;
            }
            let d = flat(f.pos - p);
            let dist = (d.length() - f.radius()).max(0.0);
            if dist > range || (f.pos.y - p.y).abs() > 3.0 {
                continue;
            }
            let a = d.normalize_or(dir).dot(dir).clamp(-1.0, 1.0).acos();
            let mut score = dist + a * 2.2;
            if Some(f.id) == self.hero.lock {
                score -= 6.0;
            }
            if score < best.0 && (a < 1.7 || dist < 1.2) {
                best = (score, Some(i));
            }
        }
        best.1
    }

    pub(super) fn start_swing(&mut self, i: u8) {
        self.reso.boost = 0.0;
        let wish = self.wish();
        let dir = if wish.length_squared() > 0.05 { wish.normalize() } else { yaw_dir(self.hero.yaw) };
        let target = self.seek(dir, 4.6);
        let h = &mut self.hero;
        h.lunge = Vec3::ZERO;
        if let Some(k) = target {
            let f = &self.foes[k];
            let d = flat(f.pos - h.pos);
            h.yaw = dir_yaw(d);
            let gap = d.length() - f.radius() - if i == 2 { 1.45 } else { 1.15 };
            // Every cut takes a step, unless they already stand on each other's toes.
            h.lunge = d.normalize_or(dir) * if gap > -0.4 { gap.clamp(0.24, 3.3) } else { -0.15 };
        } else {
            h.yaw = dir_yaw(dir);
            h.lunge = dir * if wish.length_squared() > 0.05 { 1.1 } else { 0.35 };
        }
        h.go(Act::Swing(i), if i == 0 { 0.05 } else { 0.07 });
        h.firm = true;
        h.armed = 9.0;
        h.combo_left = 0.0;
        self.fx.sound_at("swing", self.hero.chest(), 0.55, [1.0, 1.08, 0.92, 0.84][i as usize]);
        self.announce(["DIAGONAL CUT!", "OTHER DIAGONAL CUT!", "SLIGHTLY LOWER CUT!", "SPINNING ENDING!"][i as usize]);
    }

    pub fn step_hero(&mut self, dt: f32, real: f32) {
        // Nobody moves while the picture is only a pair of eyes.
        if self.reso.looking().is_some() {
            let t0 = self.hero.t;
            self.hero.t += dt;
            return self.pose_hero(t0, dt);
        }
        self.hero_timers(dt, real);
        let wish = if matches!(self.hero.act, Act::Led | Act::Lie | Act::Dead) { Vec3::ZERO } else { self.wish() };
        // Remember the last press for a moment, so nothing gets lost between moves.
        for b in [Btn::Attack, Btn::Dodge, Btn::Jump, Btn::Spell1, Btn::Spell2, Btn::Spell3, Btn::Spell4, Btn::Potion] {
            if self.input.pressed(b) {
                self.hero.buffer = Some((b, 0.32));
            }
        }
        // Nobody asks for a draught in passing. In the middle of something else it comes right after that.
        let later = matches!(self.hero.act, Act::Flinch | Act::Down | Act::Rise | Act::Swing(_) | Act::Heavy | Act::Plunge | Act::Dodge | Act::Cast(_));
        if let Some((b, t)) = &mut self.hero.buffer {
            if !(later && *b == Btn::Potion) {
                *t -= real;
            }
            if *t <= 0.0 {
                self.hero.buffer = None;
            }
        }
        self.lock_on();
        let tempo = self.tempo();
        let t0 = self.hero.t;
        self.hero.t += dt;
        match self.hero.act {
            Act::Free => self.free(wish, dt),
            Act::Swing(i) => self.swing(i, t0, tempo, wish),
            Act::Heavy => self.heavy(t0, tempo, dt),
            Act::Plunge => self.plunge(dt),
            Act::Guard => {
                self.hero.armed = 9.0;
                if !self.act_on_buffer(wish) {
                    self.steer(wish, 2.1, dt);
                    if !self.input.held(Btn::Guard) && self.hero.t > 0.14 {
                        self.hero.go(Act::Free, 0.12);
                    }
                }
            }
            Act::Dodge => {
                let h = &mut self.hero;
                // Through the air at once, down on one foot, and the rest is a slide.
                let v = h.lunge * lerp(16.5, 3.0, smoothstep(0.13, 0.36, h.t));
                let p = h.pos;
                self.glide(v * dt);
                for (at, n, size) in [(0.205, 4, 0.20), (0.27, 2, 0.15), (0.33, 2, 0.12)] {
                    if t0 < at && self.hero.t >= at {
                        self.kick_dust(p, n, size, 1.3);
                    }
                }
                for at in [0.05, 0.12] {
                    if t0 < at && self.hero.t >= at {
                        self.streak(self.hero.lunge);
                    }
                }
                if self.hero.t > 0.22 && self.act_on_buffer(wish) {
                } else if self.hero.t > 0.40 || (self.hero.t > 0.27 && wish.length_squared() > 0.1 && self.hero.sprint && self.input.held(Btn::Dodge)) {
                    let on = wish.length_squared() > 0.1;
                    let v = self.hero.lunge * if on { SPRINT * 0.8 } else { 2.0 };
                    self.hero.go(Act::Free, 0.16);
                    self.hero.speed = flat(v).length();
                    self.hero.vel = Vec3::new(v.x, self.hero.vel.y, v.z);
                }
            }
            Act::Flinch => {
                let h = &mut self.hero;
                let v = h.lunge * (1.0 - saturate(h.t / 0.25)) * 7.0;
                self.glide(v * dt);
                if self.hero.t > 0.24 && self.hero.buffer.is_some_and(|b| b.0 == Btn::Dodge) {
                    self.act_on_buffer(wish);
                } else if self.hero.t > 0.40 {
                    self.hero.go(Act::Free, 0.12);
                }
            }
            Act::Down => {
                let h = &mut self.hero;
                h.safe = 0.2;
                let v = h.lunge * (1.0 - saturate(h.t / 0.45)) * 10.0;
                self.glide(v * dt);
                if self.hero.t > 0.55 && self.hero.buffer.is_some_and(|b| b.0 == Btn::Dodge) {
                    self.act_on_buffer(wish);
                } else if self.hero.t > 0.85 {
                    self.hero.go(Act::Rise, 0.05);
                }
            }
            Act::Rise => {
                self.hero.safe = 0.2;
                if self.hero.t > 0.95 {
                    self.hero.go(Act::Free, 0.15);
                }
            }
            Act::Cast(i) => {
                if t0 < 0.21 && self.hero.t >= 0.21 {
                    self.cast(i as usize);
                }
                let h = &mut self.hero;
                h.vel *= Vec3::new(0.0, 1.0, 0.0);
                if self.hero.t > 0.36 && self.act_on_buffer(wish) {
                } else if self.hero.t > 0.52 || (self.hero.t > 0.40 && wish.length_squared() > 0.1) {
                    self.hero.go(Act::Free, 0.16);
                }
            }
            Act::Drink => {
                self.steer(wish, 1.9, dt);
                if t0 < SIP && self.hero.t >= SIP {
                    self.drink();
                }
                if self.hero.t > 0.80 {
                    self.hero.go(Act::Free, 0.15);
                }
            }
            Act::Do(m) => {
                if self.hero.t > self.stage.moves[m].len {
                    self.hero.go(Act::Free, 0.2);
                }
            }
            Act::Sever => self.sever(t0, wish),
            Act::Dead | Act::Lie | Act::Led => {}
        }
        self.fall(dt);
        self.pose_hero(t0, dt);
    }

    fn hero_timers(&mut self, dt: f32, real: f32) {
        let s = &self.sheet;
        let (max_sp, max_mp, max_hp) = (s.max_sp(), s.max_mp(), s.max_hp());
        let focus_time = s.focus_time() * if self.resonating() { 2.0 } else { 1.0 };
        let mochi = s.has(Trinket::Charm);
        let h = &mut self.hero;
        h.safe = (h.safe - dt).max(0.0);
        h.flash = (h.flash - dt * 7.0).max(0.0);
        h.sore = (h.sore - dt * 2.6).max(0.0);
        h.down.0 += dt;
        h.hurt = (h.hurt - real * 1.9).max(0.0);
        h.recent = (h.recent - dt * 8.0).max(0.0);
        h.assist = (h.assist - dt).max(0.0);
        h.potion = (h.potion - dt).max(0.0);
        h.armed = (h.armed - dt).max(0.0);
        h.combo_left -= dt;
        h.ward_t -= dt;
        if h.ward_t <= 0.0 {
            h.ward = 0.0;
        }
        for c in &mut h.cools {
            *c = (*c - dt).max(0.0);
        }
        if let Some(e) = &mut h.edge {
            e.1 -= dt;
            if e.1 <= 0.0 {
                h.edge = None;
            }
        }
        h.sp_wait -= dt;
        if h.sp_wait <= 0.0 {
            h.sp = (h.sp + dt * if h.act == Act::Guard { 14.0 } else { 38.0 }).min(max_sp);
        }
        h.mp = (h.mp + dt * (0.9 + max_mp * 0.012) * if mochi { 1.5 } else { 1.0 }).min(max_mp);
        h.alone += dt;
        if h.alone > 7.0 && h.act != Act::Dead {
            h.hp = (h.hp + dt * max_hp * 0.035).min(max_hp);
            h.mp = (h.mp + dt * max_mp * 0.05).min(max_mp);
        }
        if h.thinking {
            h.focus -= real / focus_time;
            if h.focus <= 0.0 {
                h.focus = 0.0;
                self.stop_thinking();
            }
        } else {
            h.focus = (h.focus + dt * 0.022).min(1.0);
        }
    }

    pub fn stop_thinking(&mut self) {
        if self.hero.thinking {
            self.hero.thinking = false;
            self.fx.ui("focus_off");
            let t = self.thought;
            self.emit(|j| {
                j.str("e", "thought").num("t", t);
            });
        }
    }

    fn lock_on(&mut self) {
        if self.input.pressed(Btn::Lock) && self.hero.lock.take().is_none() {
            let dir = yaw_dir(self.cam.yaw);
            self.hero.lock = self.seek(dir, 26.0).map(|i| self.foes[i].id);
            self.fx.ui(if self.hero.lock.is_some() { "lock" } else { "deny" });
        }
        if let Some(id) = self.hero.lock {
            let ok = self.foes.iter().any(|f| f.id == id && f.hostile() && f.pos.distance(self.hero.pos) < 34.0);
            if !ok {
                // On to the next one, if there is one.
                let dir = yaw_dir(self.cam.yaw);
                self.hero.lock = None;
                self.hero.lock = self.seek(dir, 13.0).filter(|&i| self.foes[i].aware).map(|i| self.foes[i].id);
            }
        }
    }

    /// Starts whatever is waiting in the buffer. True if something began.
    fn act_on_buffer(&mut self, wish: Vec3) -> bool {
        let Some((b, _)) = self.hero.buffer else { return false };
        let ok = match b {
            Btn::Attack => {
                if !self.hero.ground {
                    if self.hero.pos.y > self.world.floor(self.hero.pos) + 0.35 {
                        self.hero.go(Act::Plunge, 0.10);
                        self.hero.armed = 9.0;
                        self.hero.vel.y = self.hero.vel.y.max(2.0);
                        self.announce("COMING DOWN NOW!");
                    }
                } else {
                    if !self.answer_back() {
                        let n = if self.hero.combo_left > 0.0 || matches!(self.hero.act, Act::Swing(_)) { self.hero.next } else { 0 };
                        self.start_swing(n);
                    }
                }
                true
            }
            Btn::Dodge => self.dodge(wish),
            Btn::Jump => {
                let can = self.hero.ground || self.hero.coyote > 0.0;
                if can {
                    let spring = self.spring();
                    let h = &mut self.hero;
                    h.go(Act::Free, 0.10);
                    h.vel.y = JUMP * spring;
                    h.ground = false;
                    h.coyote = 0.0;
                    self.fx.sound("jump", self.hero.pos, 0.4);
                    self.announce("JUMPING!");
                }
                can
            }
            Btn::Spell1 | Btn::Spell2 | Btn::Spell3 | Btn::Spell4 => self.try_cast(b as usize - Btn::Spell1 as usize),
            Btn::Potion => {
                if self.sheet.item(Item::Potion) == 0 {
                    self.fx.ui("deny");
                    self.say_once("no potions", 20.0, "We're out of draughts. Sylwen brews them if you bring her glowcaps.");
                    self.hero.buffer = None;
                    return false;
                }
                // For somebody of the wrong size it is medicine.
                let full = self.hero.hp >= self.sheet.max_hp() - 1.0 && !self.under(Lot::Tiny);
                if full {
                    // Said at once, and not kept for the next wound.
                    self.fx.ui("deny");
                    self.hero.buffer = None;
                    return false;
                }
                self.hero.go(Act::Drink, 0.12);
                self.announce("REFRESHMENT!");
                true
            }
            _ => false,
        };
        if ok || matches!(b, Btn::Spell1 | Btn::Spell2 | Btn::Spell3 | Btn::Spell4) {
            self.hero.buffer = None;
        }
        ok
    }

    /// Two breathe easier than one.
    fn thrift(&self) -> f32 {
        self.effort() * if self.resonating() { 0.5 } else { 1.0 }
    }

    fn dodge(&mut self, wish: Vec3) -> bool {
        let cost = if self.sheet.has(Trinket::Boots) { 13.0 } else { 19.0 } * self.thrift() * if self.under(Lot::Tiny) { 0.5 } else { 1.0 };
        if self.hero.sp < cost * 0.6 {
            self.fx.ui("deny");
            self.hero.buffer = None;
            return false;
        }
        let h = &mut self.hero;
        let back = -yaw_dir(h.yaw);
        let dir = if wish.length_squared() > 0.05 { wish.normalize() } else { back };
        // Outside of a fight it is just the first step of a sprint.
        if h.alone < 6.0 || h.armed > 0.0 {
            h.sp = (h.sp - cost).max(0.0);
            h.sp_wait = 0.55;
        }
        h.lunge = dir;
        // With an eye on somebody he does not turn it away.
        if dir.dot(back) < 0.99 && (h.lock.is_none() || dir.dot(-back) > 0.70) {
            h.yaw = dir_yaw(dir);
        }
        h.go(Act::Dodge, 0.05);
        h.sprint = true;
        self.dodged = false;
        let p = self.hero.pos;
        self.fx.sound("dodge", p, 0.6);
        self.kick_dust(p, 5, 0.22, 1.2);
        self.announce("SIDESTEPPING!");
        true
    }

    fn free(&mut self, wish: Vec3, dt: f32) {
        if self.act_on_buffer(wish) {
            return;
        }
        if self.hero.ground && self.input.held(Btn::Guard) {
            self.hero.go(Act::Guard, 0.06);
            self.hero.armed = 9.0;
            self.hero.sprint = false;
            return;
        }
        // In a fight a thumb goes past the edge of its stick all the time. That begins no sprint there,
        // but one that is under way goes on.
        let run = self.input.held(Btn::Dodge) || (self.input.held(Btn::Run) && (self.hero.sprint || self.hero.alone > 5.0));
        if !run || wish.length_squared() < 0.05 {
            self.hero.sprint = false;
        } else if self.hero.t > 0.1 {
            self.hero.sprint = true;
        }
        let max = if self.story.past.is_some() {
            // Somebody on their way home, with an umbrella.
            if self.hero.sprint { 3.1 } else { 1.75 }
        } else if self.input.held(Btn::Walk) {
            1.7
        } else if self.hero.sprint {
            SPRINT + 0.03 * self.sheet.agi()
        } else {
            RUN
        };
        let max = max * self.pace();
        self.steer(wish, max, dt);
        // Sprinting in a fight costs breath.
        if self.hero.sprint && self.hero.alone < 5.0 && self.hero.speed > 6.0 {
            self.hero.sp -= 13.0 * dt * self.thrift();
            self.hero.sp_wait = 0.4;
            if self.hero.sp <= 0.0 {
                self.hero.sp = 0.0;
                self.hero.sprint = false;
            }
        }
    }

    /// Walks and runs, turning the body the right way.
    fn steer(&mut self, wish: Vec3, max: f32, dt: f32) {
        let target = self.hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id)).map(|f| f.pos);
        // One step back from whoever is spoken to, with the eyes on them.
        let target = self.talk.as_ref().filter(|t| t.back.is_some() || flat(self.hero.vel).length() > 0.02).and_then(|t| t.with).map(|i| self.folk[i].pos).or(target);
        let h = &mut self.hero;
        let deep = if in_crypt(h.pos) { 0.0 } else { saturate((-h.pos.y - 0.15) / 1.0) };
        let push = wish.length().min(1.0);
        let want = wish.normalize_or(Vec3::ZERO) * max * push * (1.0 - 0.55 * deep);
        let rate = if h.ground { if push > 0.05 { 10.0 } else { 9.5 } } else { 2.2 };
        let v = damp3(flat(h.vel), want, rate, dt);
        let gain = (v - flat(h.vel)) / dt.max(1e-4);
        h.vel = Vec3::new(v.x, h.vel.y, v.z);
        let speed = v.length();
        let strafe = (target.is_some() || h.act == Act::Guard) && !h.sprint;
        let old = h.yaw;
        if let (Some(t), true) = (target, strafe) {
            h.yaw = damp_angle(h.yaw, dir_yaw(t - h.pos), 12.0, dt);
        } else if h.act == Act::Guard {
            h.yaw = damp_angle(h.yaw, self.cam.yaw, 9.0, dt);
        } else if speed > 0.4 {
            h.yaw = damp_angle(h.yaw, dir_yaw(v), if h.ground { 11.0 } else { 3.0 }, dt);
        }
        let turn = wrap_angle(h.yaw - old) / dt.max(1e-4);
        h.bank = damp(h.bank, (turn * speed * 0.012).clamp(-0.36, 0.36), 7.0, dt);
        let f = yaw_dir(h.yaw);
        let r = yaw_dir(h.yaw - PI * 0.5);
        let gain = if h.ground { Vec2::new(gain.dot(r), gain.dot(f)) } else { Vec2::ZERO };
        h.push = h.push.lerp(gain, 1.0 - (-16.0 * dt).exp());
        let d = if speed > 0.3 && strafe { Vec2::new(v.dot(r), v.dot(f)) / speed } else { Vec2::Y };
        h.dir = h.dir.lerp(d, 1.0 - (-10.0 * dt).exp());
        let before = h.pos;
        self.glide(v * dt);
        let h = &mut self.hero;
        let moved = flat(h.pos - before).length() / dt.max(1e-4);
        h.speed = damp(h.speed, moved.min(speed + 0.5), 14.0, dt);
        if h.ground {
            h.phase += h.speed * dt / stride(h.speed);
        }
        h.dir = h.dir.normalize_or(Vec2::Y);
        self.footsteps(deep);
    }

    fn footsteps(&mut self, deep: f32) {
        let h = &mut self.hero;
        if !h.ground || h.speed < 0.6 || h.phase - h.step_at < 0.5 {
            return;
        }
        h.step_at = (h.phase * 2.0).floor() * 0.5;
        let p = h.pos;
        let loud = 0.16 + 0.035 * h.speed;
        let on = self.surface(p);
        self.fx.sound(on, p, loud);
        if self.under(Lot::Lead) {
            self.fx.sound_at("thud", p, 0.30, 1.25);
            self.kick_dust(p, 4, 0.26, 1.0);
            self.fx.jolt(0.05);
        }
        if deep > 0.02 {
            self.fx.droplets(p + Vec3::Y * 0.1, Vec3::new(0.55, 0.75, 0.95), 7, 2.6, 0.03, -0.05);
        } else if self.hero.speed > 7.0 {
            self.kick_dust(p, 2, 0.16, 0.6);
        }
    }

    /// Name of the footstep sound.
    pub fn surface(&self, p: Vec3) -> &'static str {
        if in_crypt(p) || away(p) {
            return "step_stone";
        }
        let g = self.world.terrain.height(p.x, p.z);
        if p.y > g + 0.25 {
            return "step_wood";
        }
        if g < -0.02 {
            return "step_water";
        }
        let b = self.world.terrain.biome_at(p.x, p.z);
        if xz(p).distance(place::VILLAGE) < 26.0 || xz(p).distance(place::RUINS) < 24.0 {
            "step_stone"
        } else if b[0] > 0.4 || b[2] > 0.5 {
            "step_dirt"
        } else {
            "step_grass"
        }
    }

    /// The colour of what flies up from the ground at `p`. Water keeps its own.
    pub fn earth(&self, p: Vec3) -> Option<Vec3> {
        Some(match self.surface(p) {
            "step_grass" => Vec3::new(0.50, 0.49, 0.31),
            "step_water" => return None,
            "step_stone" if in_crypt(p) || away(p) => Vec3::new(0.42, 0.42, 0.48),
            "step_stone" => Vec3::new(0.60, 0.54, 0.44),
            _ => Vec3::new(0.60, 0.47, 0.32),
        })
    }
    pub fn kick_dust(&mut self, p: Vec3, n: usize, size: f32, speed: f32) {
        if let Some(c) = self.earth(p) {
            self.fx.dust(p, c, n, size, speed);
        }
    }

    /// Moves across the ground, around obstacles and people.
    fn glide(&mut self, d: Vec3) {
        let (mut p, stop) = walk(&self.world, self.hero.pos, d, 0.32);
        // Bodies are solid, unless you are dodging through them.
        if self.hero.act != Act::Dodge {
            for f in self.foes.iter().filter(|f| f.solid()) {
                let v = flat(p - f.pos);
                let min = f.radius() + 0.30;
                if v.length() < min && (f.pos.y - p.y).abs() < 2.0 {
                    p += v.normalize_or(Vec3::X) * (min - v.length()) * 0.6;
                }
            }
            for f in self.folk.iter() {
                let v = flat(p - f.pos);
                if v.length() < 0.62 {
                    p += v.normalize_or(Vec3::X) * (0.62 - v.length()) * 0.5;
                }
            }
        }
        if let Some(r) = self.arena {
            let v = flat(p - r.0);
            if v.length() > r.1 {
                p = Vec3::new(r.0.x, p.y, r.0.z) + v.normalize() * r.1;
            }
        }
        self.hero.pos = Vec3::new(p.x, self.hero.pos.y, p.z);
        if stop == Some(Stop::Water) && d.length_squared() > 1e-6 {
            self.note(Note::Water);
        } else if stop == Some(Stop::Edge) {
            self.note(Note::Edge);
        }
    }

    fn fall(&mut self, dt: f32) {
        let floor = self.world.floor(self.hero.pos + Vec3::Y * 0.05);
        let weight = self.weight();
        let h = &mut self.hero;
        if h.hang {
            h.ground = true;
            return;
        }
        if h.act == Act::Led || h.act == Act::Lie {
            h.pos.y = floor;
            h.ground = true;
            return;
        }
        if h.ground {
            let drop = h.pos.y - floor;
            if drop > 0.55 {
                h.ground = false;
                h.coyote = 0.12;
                h.vel.y = 0.0;
            } else {
                // Smooth out steps and ripples.
                h.pos.y = if drop.abs() < 0.03 { floor } else { damp(h.pos.y, floor, 22.0, dt) };
                h.vel.y = 0.0;
            }
        } else {
            h.coyote -= dt;
            // Down faster than up: nobody floats.
            h.vel.y -= GRAVITY * if h.vel.y < 0.0 { 1.35 } else { 1.0 } * weight * dt;
            h.pos.y += h.vel.y * dt;
            if h.vel.y <= 0.0 && h.pos.y <= floor {
                let hard = -h.vel.y;
                h.pos.y = floor;
                h.vel.y = 0.0;
                h.ground = true;
                let p = h.pos;
                if h.act == Act::Plunge {
                    self.land_plunge();
                } else {
                    if h.act == Act::Free {
                        h.body.cross(0.07);
                        h.down = (0.0, smoothstep(1.0, 13.0, hard));
                    }
                    let g = (0.25 + hard * 0.03).min(0.8);
                    let on = self.surface(p);
                    self.fx.sound(on, p, g);
                    self.kick_dust(p, 4, 0.18, 0.9);
                    if self.under(Lot::Lead) && hard > 3.0 {
                        self.quake(p);
                    }
                }
            }
        }
        // Breathe the wading ripples.
        let h = &mut self.hero;
        h.wet = damp(h.wet, if h.pos.y < -0.1 && !in_crypt(h.pos) { 1.0 } else { 0.0 }, 3.0, dt);
    }

    fn swing(&mut self, i: u8, t0: f32, tempo: f32, wish: Vec3) {
        let (m, dmg, reach, half, poise) = COMBO[i as usize];
        let clip = &self.stage.moves[m];
        let (hit, len) = (clip.hit, clip.len);
        // Held down in the wind-up: gather strength for a heavy blow.
        self.hero.firm &= self.input.held(Btn::Attack);
        if i == 0 && self.hero.firm && self.hero.t * tempo > 0.115 && self.hero.t < 0.6 {
            if self.hero.t > 0.24 && self.hero.sp > 12.0 {
                self.hero.sp -= 24.0 * self.thrift();
                self.hero.sp = self.hero.sp.max(0.0);
                self.hero.sp_wait = 0.7;
                self.hero.go(Act::Heavy, 0.10);
                let p = self.hero.chest();
                self.fx.sound("charge", p, 0.6);
                return;
            }
            if self.hero.t <= 0.24 {
                self.hero.t = self.hero.t.min(0.24);
                return;
            }
        }
        let t = self.hero.t * tempo;
        // Close the distance before the blade arrives.
        let k = |t: f32| smoothstep(0.0, hit.0, t * tempo);
        let step = self.hero.lunge * (k(self.hero.t) - k(t0));
        self.glide(step);
        self.hero.vel = Vec3::new(0.0, self.hero.vel.y, 0.0);
        let hits: &[f32] = if m == Move::Finisher { &[0.27, 0.43] } else { &[0.5] };
        if let Some(h) = hits.get(self.hero.swung as usize) {
            let at = if m == Move::Finisher { *h } else { lerp(hit.0, hit.1, *h) };
            if t >= at {
                self.hero.swung += 1;
                let last = i == 3 && self.hero.swung == 2;
                self.melee(dmg, reach, half, poise * if last { 2.0 } else { 1.0 }, if last { 5.0 } else if i == 2 { 2.4 } else { 1.6 }, if last { 1.4 } else if i == 2 { 1.2 } else { 1.0 });
            }
        }
        let on = if self.hero.buffer.is_some_and(|b| b.0 == Btn::Attack) { CHAIN[i as usize] } else { hit.1 + 0.02 };
        if t > on {
            self.hero.next = (i + 1) % 4;
            self.hero.combo_left = 0.55;
            if self.act_on_buffer(wish) {
                return;
            }
            if self.input.held(Btn::Guard) {
                self.hero.go(Act::Guard, 0.08);
                return;
            }
        } else if t > 0.03 && self.hero.buffer.is_some_and(|b| b.0 == Btn::Dodge) && t < hit.0 {
            // Dodging out of a wind-up is always allowed.
            self.act_on_buffer(wish);
            return;
        }
        if t > len || (t > hit.1 + 0.17 && wish.length_squared() > 0.1) {
            self.hero.go(Act::Free, 0.16);
            self.hero.speed = 0.0;
        }
    }

    fn heavy(&mut self, t0: f32, tempo: f32, dt: f32) {
        let clip = &self.stage.moves[Move::Heavy];
        let (hit, len) = (clip.hit, clip.len);
        // Hold to keep the blade back, let go to release.
        if self.hero.t * tempo > 0.24 && t0 * tempo <= 0.26 && self.input.held(Btn::Attack) && self.charge < 1.0 {
            self.hero.t = 0.25 / tempo;
            self.charge += dt / 0.9;
            if self.charge >= 1.0 {
                let p = self.hero.body.joint(crate::rig::bone::HAND[1]);
                self.fx.glint(p, EMBER * 1.5, 0.9, 0.35);
                self.fx.sound("ready", p, 0.7);
            }
            let wish = self.wish();
            if wish.length_squared() > 0.05 {
                self.hero.yaw = damp_angle(self.hero.yaw, dir_yaw(wish), 6.0, dt);
            }
            if self.hero.buffer.is_some_and(|b| b.0 == Btn::Dodge) {
                self.charge = 0.0;
                self.act_on_buffer(wish);
            }
            return;
        }
        let t = self.hero.t * tempo;
        if t0 * tempo < 0.27 && t >= 0.27 {
            let dir = yaw_dir(self.hero.yaw);
            let target = self.seek(dir, 6.0);
            let h = &mut self.hero;
            h.lunge = dir * 1.6;
            if let Some(i) = target {
                let d = flat(self.foes[i].pos - h.pos);
                h.yaw = dir_yaw(d);
                h.lunge = d.normalize_or(dir) * (d.length() - self.foes[i].radius() - 1.4).clamp(0.0, 4.4);
            }
            let p = self.hero.chest();
            self.fx.sound_at("swing", p, 0.9, 0.7);
            self.announce("VERY HEAVY CUT!");
        }
        let k = |t: f32| smoothstep(0.27, hit.0, t * tempo);
        let step = self.hero.lunge * (k(self.hero.t) - k(t0)) * (t > 0.27) as u8 as f32;
        self.glide(step);
        self.hero.vel = Vec3::new(0.0, self.hero.vel.y, 0.0);
        if self.hero.swung == 0 && t >= hit.0 + 0.03 {
            self.hero.swung = 1;
            let c = self.charge;
            self.charge = 0.0;
            let (dmg, reach, half, poise) = HEAVY;
            self.melee(dmg * (1.0 + 0.55 * c), reach, half, poise * (1.0 + 0.5 * c), 4.0, 1.5 + c);
            let at = self.hero.pos + yaw_dir(self.hero.yaw) * 1.7;
            self.kick_dust(at, 10, 0.35, 2.4);
            self.fx.jolt(0.22 + 0.2 * c);
            self.fx.sound("thud", at, 0.8);
            if c >= 1.0 {
                self.fx.mark(crate::scene::mark::WAVE, at, 3.4, EMBER * 0.8, 0.5, true);
            }
        }
        let wish = self.wish();
        if t > hit.1 + 0.10 && self.act_on_buffer(wish) {
            return;
        }
        if t > len || (t > hit.1 + 0.26 && wish.length_squared() > 0.1) {
            self.hero.go(Act::Free, 0.2);
        }
    }

    fn plunge(&mut self, dt: f32) {
        if self.hero.ground {
            self.hero.vel = Vec3::new(0.0, self.hero.vel.y, 0.0);
            if self.hero.t > 0.42 {
                self.hero.go(Act::Free, 0.16);
            }
        } else {
            if self.hero.t > 0.16 {
                self.hero.vel.y = self.hero.vel.y.min(-15.0);
            }
            let v = flat(self.hero.vel);
            self.glide(v * dt);
        }
    }

    fn land_plunge(&mut self) {
        self.hero.t = 0.0;
        self.hero.body.cross(0.04);
        self.melee(1.9, 2.5, PI, 36.0, 3.0, 1.4);
        self.count(Lot::Feather, 1.0);
        let p = self.hero.pos;
        if self.under(Lot::Lead) {
            self.quake(p);
        }
        self.fx.mark(crate::scene::mark::WAVE, p, 3.2, Vec3::new(1.8, 1.5, 1.1), 0.45, true);
        self.kick_dust(p, 12, 0.35, 2.6);
        self.fx.jolt(0.3);
        self.fx.sound("thud", p, 0.9);
    }

    /// The blade passes: everyone in the arc is hit.
    fn melee(&mut self, mult: f32, reach: f32, half: f32, poise: f32, push: f32, weight: f32) {
        let (p, dir) = (self.hero.pos, yaw_dir(self.hero.yaw));
        let reach = reach + (crate::cast::reach(WEAPONS[self.sheet.weapon].gear) - 0.8);
        let atk = self.sheet.atk() * (1.0 + std::mem::take(&mut self.reso.boost)) * if self.resonating() { 1.5 } else { 1.0 };
        let ids: Vec<u32> = self
            .foes
            .iter()
            .filter(|f| {
                let d = flat(f.pos - p);
                let l = d.length();
                f.hostile() && l - f.radius() < reach && (f.pos.y + f.lift - p.y).abs() < 2.2 && (l < f.radius() + 0.5 || d.dot(dir) / l > half.cos())
            })
            .map(|f| f.id)
            .collect();
        for &id in &ids {
            let Some(i) = self.foes.iter().position(|f| f.id == id) else { continue };
            let f = &self.foes[i];
            let to = flat(f.pos - p).normalize_or(dir);
            let at = f.pos + Vec3::Y * (f.lift + (f.height() * 0.62).min(1.35)) - to * f.radius() * 0.7;
            let elem = self.hero.edge.map(|e| e.0);
            let mut dmg = atk * mult;
            if let Some((_, _, k)) = self.hero.edge {
                dmg += self.sheet.magic() * k * mult.min(1.5);
            }
            self.hurt_foe(i, Hit { dmg, poise, from: p, at, push, elem, weight, by: By::Hero, magic: false });
        }
        if !ids.is_empty() {
            let h = &mut self.hero;
            h.mp = (h.mp + 2.5).min(self.sheet.max_mp());
            h.focus = (h.focus + 0.018).min(1.0);
            self.attune(0.016 * weight.max(1.0));
            if self.resonating() {
                self.follow_up(ids, atk * mult * 0.4);
            }
        }
    }

    /// Something hits the hero. Guard, dodge and wards have their say first.
    pub fn hurt_hero(&mut self, dmg: f32, from: Vec3, foe: Option<u32>, heavy: bool, parry: bool) {
        if self.hero.act == Act::Dead || self.hero.safe > 0.0 || self.quiet() {
            return;
        }
        self.hero.alone = 0.0;
        if let Some(f) = foe.and_then(|id| self.foes.iter().find(|f| f.id == id)) {
            self.hero.by = Some(f.breed);
        }
        let to = flat(from - self.hero.pos).normalize_or(-yaw_dir(self.hero.yaw));
        if self.hero.act == Act::Dodge && self.hero.t < 0.32 {
            if !self.dodged && self.hero.t < 0.26 && foe.is_some() {
                self.dodged = true;
                self.hero.safe = 0.35;
                self.hero.focus = (self.hero.focus + 0.14).min(1.0);
                self.hero.sp = (self.hero.sp + 14.0).min(self.sheet.max_sp());
                self.slow(0.22, 0.85);
                let p = self.hero.chest();
                self.fx.pop(p + Vec3::Y * 0.6, "Perfect dodge", "word");
                self.fx.ring(p, EMBER * 0.5, 0.3, 1.6, 0.5);
                self.fx.ui("slowmo");
                self.missed(foe);
                self.count(Lot::Paper, 1.0);
                self.count(Lot::Hiccups, 1.0);
                self.note(Note::Dodge);
            }
            return;
        }
        let facing = yaw_dir(self.hero.yaw).dot(to) > -0.2;
        if self.hero.act == Act::Guard && facing {
            let at = self.hero.chest() + to * 0.55;
            if self.hero.t < 0.19 && parry {
                self.fx.pop(at + Vec3::Y * 0.5, "Parry", "word");
                self.fx.strike(at, to, Vec3::new(4.0, 2.6, 1.2), 1.4);
                self.fx.ring(at, Vec3::new(1.8, 1.3, 0.7), 0.15, 0.9, 0.28);
                self.fx.sound("parry", at, 1.0);
                self.fx.jolt(0.25);
                self.hero.sp = (self.hero.sp + 26.0).min(self.sheet.max_sp());
                self.hero.mp = (self.hero.mp + 6.0).min(self.sheet.max_mp());
                self.hero.focus = (self.hero.focus + 0.10).min(1.0);
                self.hero.safe = 0.25;
                self.hero.t = 0.0;
                self.stop(0.09);
                self.slow(0.35, 0.28);
                self.impact(at, Vec3::new(4.0, 2.6, 1.2));
                if let Some(i) = foe.and_then(|id| self.foes.iter().position(|f| f.id == id)) {
                    self.parried(i);
                }
                self.attune(0.18);
                self.count(Lot::Paper, 1.0);
                self.count(Lot::Hiccups, 1.0);
                self.note(Note::Parry);
                return;
            }
            let cost = dmg * 0.75 + if heavy { 26.0 } else { 9.0 };
            self.hero.sp -= cost;
            self.hero.sp_wait = 0.9;
            self.fx.strike(at, to, Vec3::new(2.4, 2.0, 1.5), 0.5);
            self.fx.sound("block", at, 0.8);
            self.fx.jolt(0.12);
            if self.hero.sp > 0.0 {
                let d = dmg * self.harm * if parry { 0.15 } else { 0.45 };
                self.take(d, "block");
                self.hero.lunge = -to;
                return;
            }
            self.hero.sp = 0.0;
            self.fx.pop(at + Vec3::Y * 0.5, "Guard broken", "word");
        }
        if self.shielded(from) {
            return;
        }
        if self.hero.ward > 0.0 {
            let used = self.hero.ward.min(dmg);
            self.hero.ward -= used;
            let c = self.hero.ward_elem.color();
            let at = self.hero.chest() + to * 0.9;
            self.fx.ring(at, c * 0.6, 0.2, 0.9, 0.3);
            self.fx.sound("ward_hit", at, 0.8);
            self.answer(foe);
            if self.hero.ward <= 0.0 {
                self.fx.shards(self.hero.chest(), c * 0.7, 40, 5.0, 0.12);
                self.fx.sound("ward_break", at, 0.9);
            }
            if used >= dmg * 0.95 {
                return;
            }
            return self.hurt_hero(dmg - used, from, foe, false, false);
        }
        let d = dmg * self.harm * self.taken() * 100.0 / (100.0 + self.sheet.def());
        self.stop(0.05);
        self.fx.strike(self.hero.chest(), -to, Vec3::new(4.0, 0.5, 0.35), 0.7);
        self.fx.sound("hurt", self.hero.chest(), 0.9);
        self.fx.jolt(0.25 + d / self.sheet.max_hp());
        self.hero.flash = 1.0;
        self.hero.sore = 1.0;
        self.hero.hurt = (self.hero.hurt + 0.35 + 1.6 * d / self.sheet.max_hp()).min(1.0);
        self.hero.recent += d;
        self.charge = 0.0;
        let big = heavy && d > self.sheet.max_hp() * 0.12;
        let armour = (matches!(self.hero.act, Act::Heavy) && !big) || self.under(Lot::Lead);
        if big {
            self.count(Lot::Hiccups, 1.0);
        }
        self.take(d, "hurt");
        if self.hero.act == Act::Dead {
            return;
        }
        if !armour {
            // Knocked out of his hand before the first sip: once he stands again he takes another go at it.
            if self.hero.act == Act::Drink && self.hero.t < SIP {
                self.hero.buffer.get_or_insert((Btn::Potion, 0.32));
            }
            self.hero.lunge = -to;
            self.hero.yaw = dir_yaw(to);
            if self.hero.ground {
                self.hero.go(if big { Act::Down } else { Act::Flinch }, 0.05);
            }
            self.hero.safe = if big { 1.0 } else { 0.55 };
            if self.under(Lot::Feather) {
                // Off he goes.
                let h = &mut self.hero;
                h.go(Act::Free, 0.10);
                h.vel = -to * 11.5 + Vec3::Y * 6.5;
                h.ground = false;
                h.safe = 0.9;
                self.fx.leaves(h.chest(), 8, 0.6);
            }
        }
        self.note(Note::Hurt);
    }

    /// Everybody near looks down for a moment.
    fn quake(&mut self, p: Vec3) {
        let dmg = self.sheet.atk() * 0.5;
        self.fx.mark(crate::scene::mark::WAVE, p, 3.6, Vec3::new(1.5, 1.1, 0.7), 0.45, true);
        self.fx.mark(crate::scene::mark::CRACKS, p, 1.7, Vec3::new(0.5, 0.35, 0.2), 1.6, true);
        self.kick_dust(p, 14, 0.40, 3.0);
        self.fx.jolt(0.34);
        self.fx.sound("thud", p, 1.0);
        self.fx.sound("stone", p, 0.6);
        self.burst(p + Vec3::Y * 0.4, 3.4, dmg, Elem::Earth, 38.0, 3.0, false);
    }

    /// Something that no guard helps against.
    pub fn bite(&mut self, d: f32) {
        if self.hero.act == Act::Dead || self.hero.safe > 0.0 || self.quiet() {
            return;
        }
        self.hero.alone = 0.0;
        self.hero.by = None;
        self.hero.flash = 0.8;
        self.hero.hurt = (self.hero.hurt + 0.35).min(1.0);
        let d = d * self.harm;
        self.take(d, "hurt");
    }

    /// Loses health for real.
    fn take(&mut self, d: f32, kind: &'static str) {
        let d = d.max(1.0).round();
        let p = self.hero.chest() + Vec3::Y * 0.7;
        self.fx.pop(p, format!("{d}"), kind);
        self.hero.hp -= d;
        if self.hero.hp > 0.0 {
            return;
        }
        if self.hero.net && self.story.met && !self.others.duel() {
            // Aldovic catches one.
            self.hero.net = false;
            self.hero.hp = self.sheet.max_hp() * 0.35;
            self.hero.safe = 2.2;
            self.hero.focus = (self.hero.focus + 0.5).min(1.0);
            self.slow(0.15, 1.3);
            let p = self.hero.pos;
            self.fx.pillar(p, EMBER, 0.8, 5.0, 1.2);
            self.fx.blast(Elem::Light, p + Vec3::Y, 2.2);
            self.fx.ui("catch");
            self.push_back(p, 5.0, 9.0);
            self.note(Note::Caught);
        } else if !self.not_yet() {
            self.hero.hp = 0.0;
            self.hero.go(Act::Dead, 0.10);
            self.stop_thinking();
            self.hero.lock = None;
            self.slow(0.25, 1.6);
            self.fx.ui("death");
            self.dead_t = 0.0;
            self.died_again();
        }
    }

    pub fn heal(&mut self, d: f32) {
        let max = self.sheet.max_hp();
        let d = d.min(max - self.hero.hp).max(0.0).round();
        self.hero.hp = (self.hero.hp + d).min(max);
        if d > 0.0 {
            let p = self.hero.chest() + Vec3::Y * 0.7;
            self.fx.pop(p, format!("+{d}"), "heal");
        }
    }

    pub(super) fn drink(&mut self) {
        if self.sheet.items[Item::Potion as usize] == 0 {
            return;
        }
        self.sheet.items[Item::Potion as usize] -= 1;
        self.count(Lot::Tiny, 1.0);
        let d = self.sheet.max_hp() * 0.45;
        self.heal(d);
        let p = self.hero.chest();
        self.fx.motes(p, Vec3::new(3.0, 0.5, 0.5), 26, 0.6, 1.4);
        self.fx.sound("drink", p, 0.8);
        self.hero.potion = 1.0;
    }

    /// Works out the pose from what is going on.
    fn pose_hero(&mut self, t0: f32, dt: f32) {
        let time = self.time;
        let tempo = self.tempo();
        let fighting = self.hero.armed > 0.0;
        let one = self.resonating();
        let looking = self.reso.looking();
        let great = self.great_one();
        // One breath before the last blow.
        let oath = self.last_blow();
        let past = self.story.past.as_ref().map(|p| p.manner());
        let gear = WEAPONS[self.sheet.weapon].gear;
        let partner = self.partner();
        let locked = self.hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id)).map(|f| f.pos + Vec3::Y * f.height() * 0.7);
        // A scarf streams best on a hilltop, behind a title.
        let wind = self.wind() * if self.title_on { 1.9 } else { 1.0 };
        let h = &mut self.hero;
        h.body.gear = Some(gear);
        h.ready = damp(h.ready, if fighting { 1.0 } else { 0.0 }, 9.0, dt);
        // The sword changes places in the middle of the blend.
        let was = h.body.drawn;
        h.body.drawn = h.ready > 0.45 && self.story.sword;
        if !self.story.sword {
            h.body.gear = None;
        }
        if let Some(p) = &past {
            h.body.gear = p.gear.or(h.body.gear);
            h.body.drawn |= p.gear.is_some();
        }
        if was != h.body.drawn && h.act == Act::Free && self.story.sword && past.is_none() {
            let p = h.chest();
            self.fx.sound(if fighting { "draw" } else { "sheathe" }, p, 0.4);
        }
        let h = &mut self.hero;
        let moves = &self.stage.moves;
        let loco = Loco { phase: h.phase, speed: h.speed, dir: h.dir, armed: h.ready, bank: h.bank, time, push: h.push, ..Loco::default() };
        let mut spin = 0.0;
        let mut trail = None;
        let mut feet = h.ground;
        let mut look = locked;
        let mut pose: Pose = match h.act {
            Act::Free | Act::Led => {
                if h.ground {
                    locomotion(&loco)
                } else {
                    airborne((h.vel.y / JUMP).clamp(-1.0, 1.0), h.ready)
                }
            }
            Act::Swing(i) => {
                let m = COMBO[i as usize].0;
                let c = &moves[m];
                spin = c.turn(h.t * tempo);
                trail = Some((m, t0 * tempo, h.t * tempo));
                feet = m != Move::Finisher;
                c.at(h.t * tempo)
            }
            Act::Heavy => {
                trail = Some((Move::Heavy, t0 * tempo, h.t * tempo));
                feet = false;
                moves[Move::Heavy].at(h.t * tempo)
            }
            Act::Plunge => {
                let c = &moves[Move::LeapSlash];
                if h.ground {
                    trail = Some((Move::LeapSlash, 0.70 + t0, 0.70 + h.t));
                    c.at(0.74 + h.t * 0.9)
                } else {
                    c.at(0.50 + h.t.min(0.14))
                }
            }
            Act::Guard => {
                let up = moves[Move::Block].at(h.t);
                let lo = locomotion(&Loco { armed: 1.0, ..loco });
                lo.split(&up, 1.0, 1.0 - smoothstep(0.2, 0.9, h.speed))
            }
            Act::Dodge => {
                look = None;
                feet = false;
                let (ahead, right) = h.leaps();
                if ahead > 0.70 {
                    moves[Move::Dash].at(h.t)
                } else if ahead < -0.70 {
                    moves[Move::Back].at(h.t)
                } else if right > 0.0 {
                    moves[Move::Aside].at(h.t)
                } else {
                    moves[Move::Aside].at(h.t).mirrored()
                }
            }
            Act::Flinch => moves[Move::Flinch].at(h.t),
            Act::Down => {
                look = None;
                moves[Move::Fall].at(h.t)
            }
            Act::Rise => {
                look = None;
                moves[Move::Rise].at(h.t * 1.2)
            }
            Act::Cast(_) => moves[Move::Cast].at(h.t),
            Act::Drink => {
                let up = moves[Move::Drink].at(h.t);
                locomotion(&loco).split(&up, 1.0, 1.0 - smoothstep(0.2, 0.9, h.speed))
            }
            Act::Dead => {
                look = None;
                moves[Move::Die].at(h.t)
            }
            Act::Do(m) => moves[m].at(h.t),
            Act::Sever => {
                look = None;
                moves[Move::Sever].at(h.t)
            }
            Act::Lie => {
                look = None;
                let mut p = moves[Move::Rise].at(0.0);
                p.lids = lerp(1.0, 0.0, smoothstep(1.0, 2.2, h.t));
                p.hips.y += 0.004 * (time * 1.7).sin();
                p
            }
        };
        if look.is_none() && h.act == Act::Free && h.speed < 0.5 {
            look = partner.or(great).or(self.gaze);
        }
        if let Some(p) = &past {
            p.pose(&mut pose, h.speed, time);
            feet &= !h.hang;
            look = p.look.or(look).filter(|_| p.phone < 0.5);
        }
        // Knees take what the ground gives back.
        let soft = if h.down.0 < 0.13 { smoothstep(0.0, 0.13, h.down.0) } else { smoothstep(0.36, 0.13, h.down.0) } * h.down.1;
        if soft > 0.0 && h.act == Act::Free {
            pose.hips.y -= 0.25 * soft;
            pose.torso.x += 0.30 * soft;
            pose.lean.x += 0.10 * soft;
            pose.head.x -= 0.20 * soft;
            pose.hand[0] += Vec3::new(-0.22, 0.24, -0.10) * soft;
            pose.hand[1] += Vec3::new(0.22, 0.24, -0.02) * soft;
        }
        if let Some(mut s) = h.say {
            let on = (self.talk.is_some() && h.act == Act::Free) || h.bored < 0.0;
            if on {
                s.over(self.stage.rig(h.body.kind), &mut pose, crate::rig::R, true);
            }
            h.say = (on && s.step(dt)).then_some(s);
        }
        // Left alone for a while, he does what people do.
        let idle = past.is_none() && self.talk.is_none() && self.story.cine.is_none() && h.act == Act::Free && h.ground && h.speed < 0.05 && h.ready < 0.05 && !self.title_on;
        if !idle {
            if h.bored < 0.0 && h.say.is_some() && self.talk.is_none() {
                h.say = None;
                h.body.cross(0.22);
            }
            h.bored = 0.0;
        } else {
            h.bored += dt;
            if h.bored > 6.0 {
                use crate::gesture::Gesture;
                let what = [Gesture::Neck, Gesture::Tilt, Gesture::Chin, Gesture::Droop][(self.rng.f() * 3.99) as usize];
                h.say = Some(Say::new(what, 2.6));
                h.bored = -self.rng.range(4.0, 9.0);
            }
        }
        if looking.is_some() {
            look = None;
        }
        h.body.look = look;
        // The face says how it is going.
        h.glee = (h.glee - dt).max(0.0);
        let calm = Mood::of(crate::cast::Who::Hero);
        let mut mood = match h.act {
            Act::Swing(_) | Act::Heavy | Act::Plunge | Act::Cast(_) => Mood::ANGRY,
            Act::Guard | Act::Dodge | Act::Sever => Mood::KEEN,
            Act::Flinch | Act::Down | Act::Rise => Mood::HURT,
            Act::Dead | Act::Lie | Act::Drink => calm,
            _ if h.glee > 0.0 => Mood::GLAD,
            _ if great.is_some() => Mood::KEEN,
            _ => calm.lerp(Mood::KEEN, h.ready),
        };
        if h.hp < self.sheet.max_hp() * 0.28 {
            mood = mood.lerp(Mood::HURT, 0.35);
        }
        if let Some(t) = &self.talk {
            let k = if t.who == "hero" { 1.0 } else { 0.45 };
            mood = calm.plus(Mood::new(t.mood.brow * k, t.mood.smile * k));
        }
        mood.glow = if one { 2.0 } else if h.thinking { 1.0 } else if h.edge.is_some() { 0.55 } else { 0.0 };
        // He opens his eyes, and one of them is not his.
        if let (Some(k), true) = (looking, one) {
            mood = Mood { glow: mood.glow, ..Mood::KEEN };
            pose.lids = smoothstep(0.34, 0.20, k);
        }
        if let Some(t) = oath.filter(|t| *t < 1.05) {
            pose.lids = smoothstep(0.03, 0.14, t) * smoothstep(0.62, 0.54, t);
            mood = Mood { glow: smoothstep(0.50, 0.62, t), ..Mood::KEEN };
        }
        if let Some(m) = past.as_ref().and_then(|p| p.mood) {
            mood = m;
        }
        h.body.mood = mood;
        // A shout goes with the big blows.
        let shout = match h.act {
            Act::Swing(i) if COMBO[i as usize].0 == Move::Finisher => Some((moves[Move::Finisher].hit, h.t * tempo)),
            Act::Heavy => Some((moves[Move::Heavy].hit, h.t * tempo)),
            Act::Plunge if h.ground => Some(((0.0, 0.25), h.t)),
            _ => None,
        };
        if let Some(((a, b), t)) = shout {
            pose.mouth = pose.mouth.max(0.95 * smoothstep(a - 0.14, a - 0.04, t) * smoothstep(b + 0.22, b + 0.08, t));
        }
        let rot = Quat::from_rotation_y(h.yaw + spin);
        if let Some(p) = &past {
            h.body.size = p.size;
        } else {
            // The wrong size, a big head, no depth: he gets there with a wobble.
            let grow = |now: f32, want: f32, rate: f32| if (now - want).abs() < 0.002 { want } else { damp(now, want, rate, dt) };
            h.body.size = grow(h.body.size, if self.fate.under(Lot::Tiny) { 0.5 } else { 1.0 }, 5.0);
            h.body.head = grow(h.body.head, if self.fate.under(Lot::Head) { 1.9 + 0.05 * (time * 2.3).sin() } else { 1.0 }, 4.0);
            h.body.depth = grow(h.body.depth, if self.fate.under(Lot::Paper) { 0.10 } else { 1.0 }, 7.0);
        }
        // Trails follow the blade in small steps, so fast cuts stay round.
        if let Some((m, a, b)) = trail {
            let c = &moves[m];
            // From the moment the blade goes, not while it is still being drawn back.
            let lo = c.keys.iter().find(|k| k.stop && k.t > 0.0 && k.t < c.hit.0).map_or(c.hit.0 - 0.05, |k| k.t);
            let (lo, hi) = (if m == Move::Finisher { 0.18 } else { lo }, c.hit.1 + 0.05);
            if b > lo && a < hi && b > a {
                let color = h.edge.map_or(if one { crate::fx::SYSTEM } else if h.thinking { EMBER * 0.8 } else { Vec3::new(0.95, 1.25, 1.7) }, |e| e.0.color() * 0.8);
                for k in 1..=8 {
                    let t = lerp(a, b, k as f32 / 8.0);
                    if t > lo && t < hi {
                        let r = Quat::from_rotation_y(h.yaw + c.turn(t));
                        let (g, tip) = h.body.blade_at(&self.stage, &c.at(t), h.pos, r);
                        let at = self.fx.time - dt * (1.0 - k as f32 / 8.0);
                        if one {
                            self.fx.black_trail(0, g, tip, color, at);
                        } else {
                            self.fx.trail(0, g, tip, color, at);
                        }
                    }
                }
            }
        }
        h.body.act(&self.stage, feet.then_some(&self.world), &pose, h.pos, rot, wind, time, dt);
        // The blade glows with what was put on it.
        if let (Some((e, _, _)), true) = (h.edge, h.body.drawn) {
            let (a, b) = h.body.blade(&self.stage);
            let k = self.fx.rng.f();
            let p = a.lerp(b, k);
            let c = e.color();
            let (kind, size) = match e {
                Elem::Storm => (part::SPARK, 0.03),
                Elem::Water => (part::DROP, 0.035),
                Elem::Light | Elem::Ice | Elem::Earth => (part::MOTE, 0.07),
                _ => (part::FLAME, 0.13),
            };
            self.fx.puff(crate::fx::Puff::new(kind, p, c, size, 0.35).vel(Vec3::Y * 0.9).grow(size * 0.3).solid(1.0));
        }
        let veil = self.cam.veil(self.hero.pos + Vec3::Y * 1.5, 0.0);
        // It burns lower as it runs out.
        let left = self.reso.left;
        let aura = if one && looking.is_none() { Vec3::ONE.extend(1.0 + 0.95 * smoothstep(0.0, 2.5, left)) } else { glam::Vec4::ZERO };
        let h = &mut self.hero;
        h.look = Look { dissolve: -veil, flash: smoothstep(0.55, 0.75, h.flash) * 0.85, rim: if h.thinking || one { 0.5 } else { 0.0 }, glow: Vec3::ONE, aura, tint: Vec3::ONE.lerp(Vec3::new(1.55, 0.46, 0.42), smoothstep(0.0, 0.7, h.sore)), ..Look::default() };
    }

    /// Everyone near is thrown back.
    pub fn push_back(&mut self, p: Vec3, r: f32, force: f32) {
        for f in self.foes.iter_mut().filter(|f| f.hostile()) {
            let d = flat(f.pos - p);
            if d.length() < r + f.radius() {
                f.shove(d.normalize_or(Vec3::X) * force);
                if !f.info().boss {
                    f.set(State::Flinch);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::bout::real_world;
    use super::super::input::Input;
    use super::*;

    /// One tap has to be enough, also for somebody who is being knocked over at that moment.
    #[test]
    fn a_draught_asked_for_while_reeling_is_drunk_on_getting_up() {
        let mut g = real_world();
        // Lets time go by, with one tap on the draught in the given picture.
        let run = |g: &mut Game, n: u32, tap: Option<u32>| {
            for i in 0..n {
                let mut k = Input::default();
                if tap == Some(i) {
                    k.press(Btn::Potion);
                }
                g.update(1.0 / 60.0, k);
            }
        };
        for (heavy, tap) in [(false, 0), (false, 3), (false, 20), (true, 0), (true, 20), (true, 60), (true, 100)] {
            g.sheet.items[Item::Potion as usize] = 3;
            g.hero.go(Act::Free, 0.0);
            g.hero.hp = g.sheet.max_hp();
            g.hero.safe = 0.0;
            run(&mut g, 60, None);
            let from = g.hero.pos + Vec3::X;
            g.hurt_hero(g.sheet.max_hp() * 0.6, from, None, heavy, false);
            assert!(g.hero.act == if heavy { Act::Down } else { Act::Flinch });
            run(&mut g, 200, Some(tap));
            assert_eq!(g.sheet.item(Item::Potion), 2, "heavy {heavy}, a tap in picture {tap}");
        }
        // Somebody strikes twice, and the second blow comes before the first sip.
        g.sheet.items[Item::Potion as usize] = 3;
        g.hero.hp = g.sheet.max_hp() * 0.5;
        run(&mut g, 14, Some(0));
        assert!(g.hero.act == Act::Drink && g.sheet.item(Item::Potion) == 3);
        let from = g.hero.pos + Vec3::X;
        g.hurt_hero(5.0, from, None, false, false);
        assert!(g.hero.act == Act::Flinch);
        run(&mut g, 100, None);
        assert_eq!(g.sheet.item(Item::Potion), 2, "one tap, one draught");
        // Whoever has had enough hears so at once, and drinks nothing later.
        g.hero.hp = g.sheet.max_hp();
        g.hero.safe = 0.0;
        run(&mut g, 2, Some(0));
        let from = g.hero.pos + Vec3::X;
        g.hurt_hero(g.sheet.max_hp() * 0.6, from, None, true, false);
        run(&mut g, 200, None);
        assert_eq!(g.sheet.item(Item::Potion), 2, "not kept for the next wound");
    }

    #[test]
    fn past_the_edge_of_the_stick_he_sprints_but_begins_no_sprint_in_a_fight() {
        let mut g = real_world();
        let mut push = |fight: bool| {
            for _ in 0..60 {
                g.hero.alone = if fight { 0.0 } else { 9.0 };
                let mut k = Input::default();
                k.mv = Vec2::Y;
                k.press(Btn::Run);
                g.update(1.0 / 60.0, k);
            }
            (g.hero.sprint, g.hero.speed)
        };
        let (sprint, speed) = push(true);
        assert!(!sprint && speed > 3.0, "in a fight: {speed} m/s");
        let (sprint, speed) = push(false);
        assert!(sprint && speed > RUN + 1.0, "in peace: {speed} m/s");
        assert!(push(true).0, "the one under way goes on");
    }
}
