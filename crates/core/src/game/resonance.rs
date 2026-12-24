//! Resonance: the hero and Aldovic in step.
//!
//! A gauge fills with everything done well. Once it is full, V makes the two of them one for a
//! while: Aldovic takes the left eye, every cut is followed by a second one from the other side,
//! all Echoes come for nothing, and V once more ends it with a blow that stops everything.
//! Afterimages, the answer to a perfect dodge and the look into someone's eyes live here as well.

use super::cam::Stand;
use super::hero::{walk, Act};
use super::story::Beat;
use super::{Btn, By, Game, Hit};
use crate::anim::Move;
use crate::doll::{Human, Look, TWIN};
use crate::fx::{EMBER, SYSTEM};
use crate::math::*;
use crate::rig::bone;
use crate::scene::{mark, shape, DrawList, Light, Shape, ShapeMesh};
use crate::world::in_crypt;
use glam::{Quat, Vec3};

/// How long it lasts, in the hero's seconds.
pub const LAST: f32 = 12.0;
/// How long everything waits for the look in his eyes.
const LOOK: f32 = 0.95;
/// From the start of the last cut until he is somewhere else, and from there until it is noticed.
const BLINK: f32 = 0.34;
const NOTICE: f32 = 0.46;
/// How far he goes.
const LANE: f32 = 8.6;
/// How long there is to answer after a perfect dodge.
const ANSWER: f32 = 1.3;

/// Where someone was a moment ago.
struct Ghost {
    body: Human,
    color: Vec3,
    age: f32,
    life: f32,
    key: u32,
}

/// Aldovic's cut: a moment after the hero's, and from the other side.
struct Follow {
    wait: f32,
    t: f32,
    at: Vec3,
    yaw: f32,
    tilt: f32,
    side: f32,
    ids: Vec<u32>,
    dmg: f32,
    key: u32,
    done: bool,
}

/// The way of the last cut, and how much was left when it began.
struct Lane {
    a: Vec3,
    b: Vec3,
    power: f32,
}

/// A look into the eyes of the hero, or of a foe.
struct Close {
    t: f32,
    len: f32,
    who: Option<u32>,
    /// What happens when the world goes on.
    then: fn(&mut Game),
}

#[derive(Default)]
pub struct Resonance {
    /// How far they are in step, 0 to 1.
    pub sync: f32,
    /// Seconds left of it; 0 when it is not going on.
    pub left: f32,
    close: Option<Close>,
    /// Whoever just missed, and how long there is to answer.
    answer: Option<(u32, f32)>,
    /// What the next blow gets on top.
    pub boost: f32,
    follows: Vec<Follow>,
    ghosts: Vec<Ghost>,
    /// Seconds for which he goes on leaving himself behind, and until the next one.
    wake: (f32, f32),
    lane: Option<Lane>,
    /// Whoever the last cut is meant for.
    prey: Option<u32>,
    /// The Echoes came only for this.
    called: bool,
    n: u32,
}

/// Whoever is not an enemy is looked at under a number from here on: his place among the folk.
pub const FOLK: u32 = 1 << 24;

impl Resonance {
    pub fn ready(&self) -> bool {
        self.sync >= 1.0 && self.left <= 0.0
    }
    /// How far the look into someone's eyes has got, 0 to 1.
    pub fn looking(&self) -> Option<f32> {
        self.close.as_ref().map(|c| saturate(c.t / c.len))
    }
    /// The same, if it is this creature's eyes.
    pub fn looking_at(&self, id: u32) -> Option<f32> {
        self.looking().filter(|_| self.close.as_ref().is_some_and(|c| c.who == Some(id)))
    }
    pub fn stop_looking(&mut self) {
        self.close = None;
    }
}

impl Game {
    pub fn resonating(&self) -> bool {
        self.reso.left > 0.0
    }
    /// How quickly the hero strikes.
    pub fn tempo(&self) -> f32 {
        self.sheet.tempo() * if self.resonating() { 1.15 } else { 1.0 }
    }
    /// Whether they know each other well enough for it.
    pub fn attuned(&self) -> bool {
        self.story.beat >= Beat::Wolves
    }
    /// What the world and the hero have to wait for: a look, or the last cut.
    pub fn held(&self) -> Option<(f32, f32)> {
        match &self.reso.close {
            Some(c) if c.who.is_none() => return Some((0.02, 0.35)),
            Some(_) => return Some((0.03, 0.03)),
            None => {}
        }
        (self.hero.act == Act::Sever && self.hero.t < BLINK + NOTICE).then_some((0.03, 1.0))
    }

    /// Something went well.
    pub fn attune(&mut self, k: f32) {
        if !self.attuned() || self.others.taken || self.resonating() || self.reso.sync >= 1.0 || self.hero.act == Act::Dead {
            return;
        }
        self.reso.sync = (self.reso.sync + k).min(1.0);
        if self.reso.sync < 1.0 {
            return;
        }
        let p = self.hero.chest();
        self.fx.ui("in_tune");
        self.fx.ring(p, SYSTEM * 0.5, 0.2, 1.3, 0.5);
        self.fx.ring(p, EMBER * 0.5, 0.1, 1.0, 0.6);
        if self.story.has("resonance") {
            self.say_once("in tune", 45.0, "We're in step. V, whenever you like.");
            return;
        }
        self.story.set("resonance");
        self.say("Hold on. We're breathing at the same time. Press V before one of us notices.");
        self.emit(|j| {
            j.str("e", "learn").str("k", "V").str("t", "Resonance").str("x", "For a while you and Aldovic are one. Every cut lands twice and your Echoes come for free. Press V again to end it with a single blow.");
        });
    }

    /// V: become one, or put everything that is left into one cut.
    pub fn resonate(&mut self) {
        if !self.attuned() || self.reso.close.is_some() || matches!(self.story.beat, Beat::Ask | Beat::Strike | Beat::End) {
            return;
        }
        if matches!(self.hero.act, Act::Sever | Act::Down | Act::Rise) {
            return;
        }
        if self.resonating() {
            return self.wind_up();
        }
        if self.others.taken {
            self.fx.ui("deny");
            return;
        }
        if self.reso.sync < 1.0 {
            self.fx.ui("deny");
            self.say_once("out of tune", 14.0, "We're not in step yet. Dodge late, parry, hit where it's open. It adds up.");
            return;
        }
        self.stop_thinking();
        self.charge = 0.0;
        self.reso.left = LAST;
        let near = self.seek(yaw_dir(self.cam.yaw), 14.0).map(|i| self.foes[i].pos);
        let sp = self.sheet.max_sp();
        let h = &mut self.hero;
        if let Some(q) = near {
            h.yaw = dir_yaw(flat(q - h.pos));
        }
        h.sp = sp;
        h.armed = 9.0;
        h.ready = 1.0;
        h.safe = 1.6;
        h.speed = 0.0;
        h.sprint = false;
        h.buffer = None;
        h.vel = Vec3::ZERO;
        h.go(Act::Free, 0.02);
        self.look_at(None, LOOK, Game::unleash);
        self.fx.ui("resonate");
        self.aldovic.hush();
        let l = *self.rng.pick(&["I'll take the left eye.", "On three. Or now. Now is fine.", "Two heads, one sword."]);
        self.say(l);
    }

    /// Everything stops for a look into someone's eyes.
    pub fn look_at(&mut self, who: Option<u32>, secs: f32, then: fn(&mut Game)) {
        if self.eyes_of(who).is_none() || self.quiet() {
            return then(self);
        }
        if who.is_some() {
            self.fx.ui("glare");
        }
        self.fx.shake = 0.0;
        self.reso.close = Some(Close { t: 0.0, len: secs, who, then });
    }

    /// And then it is there all at once.
    fn unleash(&mut self) {
        let p = self.hero.pos;
        self.hero.go(Act::Do(Move::Draw), 0.03);
        self.hero.safe = 0.8;
        let r = yaw_dir(self.hero.yaw - PI * 0.5);
        self.fx.tongues(p + r * 0.45, SYSTEM, 11, 1.15);
        self.fx.tongues(p - r * 0.45, EMBER, 11, 1.15);
        self.fx.light(p + r + Vec3::Y, 9.0, SYSTEM * 1.3, 0.6);
        self.fx.light(p - r + Vec3::Y, 9.0, EMBER * 1.3, 0.6);
        self.fx.mark(mark::WAVE, p, 6.0, SYSTEM * 0.8, 0.5, true);
        self.fx.mark(mark::WAVE, p, 4.4, EMBER * 0.8, 0.6, true);
        self.fx.dust_ring(p, Vec3::new(0.50, 0.47, 0.42), 18, 1.6, 6.0);
        self.fx.flakes(p + Vec3::Y, Vec3::Y, SYSTEM * 0.7, 26, 6.0, 0.06);
        self.fx.flakes(p + Vec3::Y, Vec3::Y, EMBER * 0.7, 26, 6.0, 0.06);
        self.fx.jolt(0.5);
        self.fx.ui("unleash");
        self.push_back(p, 4.2, 8.0);
        if self.echoes.is_empty() && !self.sheet.echoes.is_empty() && self.story.binding {
            self.summon(None);
            self.reso.called = true;
        }
    }

    pub fn end_resonance(&mut self) {
        if !self.resonating() {
            return;
        }
        self.reso.left = 0.0;
        self.reso.sync = 0.0;
        self.fx.ui("apart");
        let p = self.hero.chest();
        self.fx.motes(p, SYSTEM * 0.7, 16, 0.6, 1.2);
        self.fx.motes(p, EMBER * 0.7, 16, 0.6, 1.2);
        if std::mem::take(&mut self.reso.called) {
            self.dismiss();
        }
        if self.hero.act != Act::Dead {
            self.say_once("apart", 40.0, "And we're two people again.");
        }
    }

    pub fn step_resonance(&mut self, dh: f32, real: f32) {
        if let Some(c) = &mut self.reso.close {
            let before = c.t;
            c.t += real;
            let (now, who) = (c.t, c.who);
            if c.t >= c.len {
                let then = c.then;
                self.reso.close = None;
                then(self);
            } else if let Some(i) = who.and_then(|id| id.checked_sub(FOLK)) {
                self.unmask(i as usize, before, now, real);
            }
            return;
        }
        self.reso.ghosts.retain_mut(|g| {
            g.age += dh;
            g.age < g.life
        });
        if let Some(a) = &mut self.reso.answer {
            a.1 -= dh;
            if a.1 <= 0.0 {
                self.reso.answer = None;
            }
        }
        // He is quicker than the eye.
        if self.resonating() && self.hero.act == Act::Dodge && self.hero.t < 0.30 {
            self.reso.wake.0 = self.reso.wake.0.max(dh * 1.5);
        }
        if self.reso.wake.0 > 0.0 {
            self.reso.wake.0 -= dh;
            self.reso.wake.1 -= dh;
            if self.reso.wake.1 <= 0.0 {
                self.reso.wake.1 = 0.055;
                let color = TWIN[self.reso.n as usize % 2];
                self.ghost(self.hero.pos, color, 0.42);
            }
        }
        self.step_follows(dh);
        if !self.resonating() {
            return;
        }
        // It does not run out while somebody talks.
        if !self.quiet() && !matches!(self.hero.act, Act::Led | Act::Lie | Act::Sever) {
            self.reso.left = (self.reso.left - dh).max(1e-3);
        }
        if self.reso.left <= 1e-3 || self.hero.act == Act::Dead {
            self.end_resonance();
        }
    }

    // ------------------------------------------------------------ Afterimages

    fn ghost(&mut self, at: Vec3, color: Vec3, life: f32) {
        if self.reso.ghosts.len() >= 10 {
            self.reso.ghosts.remove(0);
        }
        let mut body = self.hero.body.clone();
        if at.distance(self.hero.pos) > 0.01 {
            body.world.w_axis = at.extend(1.0);
            body.settle(&self.stage);
        }
        self.reso.n += 1;
        let key = (1 << 19) + self.reso.n % 1024;
        self.reso.ghosts.push(Ghost { body, color, age: 0.0, life, key });
    }

    /// Something of him stays behind for a moment when he moves faster than one can look.
    pub fn streak(&mut self, way: Vec3) {
        // Only where one can see it from the side: from behind it would hide him.
        if way.dot(yaw_dir(self.cam.yaw - PI * 0.5)).abs() > 0.45 {
            self.ghost(self.hero.pos, Vec3::new(0.06, 0.16, 0.50), 0.30);
            if let Some(g) = self.reso.ghosts.last_mut() {
                g.age = 0.12;
            }
        }
    }

    /// The blow went through somebody who was no longer there.
    pub fn missed(&mut self, foe: Option<u32>) {
        self.ghost(self.hero.pos, TWIN[0], 0.75);
        self.reso.wake = (0.30, 0.05);
        self.reso.answer = foe.map(|id| (id, ANSWER));
        self.attune(0.20);
    }

    /// The first blow after a perfect dodge is an answer: he stands before whoever it was at once.
    pub fn answer_back(&mut self) -> bool {
        let Some((id, _)) = self.reso.answer.take() else { return false };
        let Some(f) = self.foes.iter().find(|f| f.id == id && f.hostile()) else { return false };
        let (a, q, r) = (self.hero.pos, f.pos, f.radius());
        let d = flat(q - a);
        let far = d.length() - r - 1.2;
        if far > 9.0 || (q.y - a.y).abs() > 2.5 {
            return false;
        }
        if far > 0.4 {
            let (b, _) = walk(&self.world, a, d.normalize() * far, 0.32);
            let b = Vec3::new(b.x, self.world.floor(b + Vec3::Y * 1.2), b.z);
            for k in 0..3 {
                self.ghost(a.lerp(b, k as f32 / 3.0), TWIN[1], 0.34 + 0.08 * k as f32);
            }
            self.hero.pos = b;
        }
        self.hero.yaw = dir_yaw(flat(q - self.hero.pos));
        self.start_swing(2);
        self.hero.safe = 0.45;
        self.reso.boost = 1.2;
        let p = self.hero.chest();
        self.fx.pop(p + Vec3::Y * 0.7, "Counter", "word");
        self.fx.sound("counter", p, 0.9);
        true
    }

    // ------------------------------------------------------------ Two cuts for one

    /// The hero hit them; now Aldovic does.
    pub fn follow_up(&mut self, ids: Vec<u32>, dmg: f32) {
        self.reso.n += 1;
        let n = self.reso.n;
        let side = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
        let tilt = side * self.rng.range(0.35, 0.95);
        let at = self.hero.chest() + yaw_dir(self.hero.yaw) * 0.35;
        self.reso.follows.push(Follow { wait: 0.13, t: 0.0, at, yaw: self.hero.yaw, tilt, side, ids, dmg, key: (1 << 19) + n % 1024, done: false });
    }

    fn step_follows(&mut self, dt: f32) {
        const SWEEP: f32 = 0.13;
        let mut all = std::mem::take(&mut self.reso.follows);
        for f in &mut all {
            if f.wait > 0.0 {
                f.wait -= dt;
                if f.wait <= 0.0 {
                    self.fx.sound_at("swing", f.at, 0.5, 1.35);
                }
                continue;
            }
            let t0 = f.t;
            f.t += dt;
            let turn = Quat::from_rotation_y(f.yaw) * Quat::from_rotation_z(f.tilt);
            for k in 1..=6 {
                let t = lerp(t0, f.t, k as f32 / 6.0) / SWEEP;
                if t <= 1.0 {
                    let a = lerp(-2.0, 2.0, smoothstep(0.0, 1.0, t)) * f.side;
                    let d = turn * Vec3::new(a.sin(), 0.0, -a.cos());
                    self.fx.black_trail(f.key, f.at + d * 0.60, f.at + d * 1.75, EMBER * 0.9, self.fx.time - dt * (1.0 - k as f32 / 6.0));
                }
            }
            if !f.done && f.t > SWEEP * 0.5 {
                f.done = true;
                for id in &f.ids {
                    if let Some(i) = self.foes.iter().position(|q| q.id == *id && q.alive()) {
                        let at = self.foes[i].center();
                        self.hurt_foe(i, Hit { dmg: f.dmg, poise: 8.0, from: f.at, at, push: 0.6, elem: None, weight: 0.5, by: By::Aldovic, magic: true });
                    }
                }
            }
        }
        all.retain(|f| f.t < SWEEP + 0.05);
        all.append(&mut self.reso.follows);
        self.reso.follows = all;
    }

    // ------------------------------------------------------------ Full stop

    /// Everything that is left goes into one cut.
    fn wind_up(&mut self) {
        if !self.hero.ground {
            return;
        }
        self.stop_thinking();
        self.charge = 0.0;
        let target = self.seek(yaw_dir(self.cam.yaw), LANE + 3.0).map(|i| (self.foes[i].id, self.foes[i].pos));
        self.reso.prey = target.map(|(id, _)| id);
        let look = self.cam.yaw;
        let h = &mut self.hero;
        h.yaw = target.map_or(look, |(_, q)| dir_yaw(flat(q - h.pos)));
        h.vel = Vec3::ZERO;
        h.speed = 0.0;
        h.sprint = false;
        h.buffer = None;
        h.armed = 9.0;
        h.safe = 2.5;
        h.go(Act::Sever, 0.05);
        let p = self.hero.pos;
        self.fx.ui("sever_in");
        self.fx.mark(mark::WAVE, p, 2.6, SYSTEM * 0.7, 0.3, true);
        let hand = self.hero.body.joint(bone::HAND[1]);
        self.fx.glint(hand, SYSTEM * 1.4, 1.1, 0.35);
    }

    pub fn sever(&mut self, t0: f32, wish: Vec3) {
        let t = self.hero.t;
        self.hero.safe = self.hero.safe.max(0.3);
        self.hero.vel = Vec3::ZERO;
        if t0 < BLINK && t >= BLINK {
            self.blink();
        }
        if t0 < BLINK + NOTICE && t >= BLINK + NOTICE {
            self.full_stop();
        }
        if t > self.stage.moves[Move::Sever].len || (t > 1.02 && (wish.length_squared() > 0.1 || self.hero.buffer.is_some())) {
            self.hero.go(Act::Free, 0.22);
        }
    }

    /// He is here, and then he is there: well past whoever is meant, however far away they stand.
    fn blink(&mut self) {
        let a = self.hero.pos;
        let mut f = yaw_dir(self.hero.yaw);
        let prey = self.reso.prey.take().and_then(|id| self.foes.iter().find(|q| q.id == id && q.hostile())).map(|q| (q.pos, q.radius()));
        let far = prey.map_or(LANE, |(q, r)| LANE.max(flat(q - a).length() + r + 2.8));
        let (mut b, _) = walk(&self.world, a, f * far, 0.32);
        if let Some((c, r)) = self.arena {
            let v = flat(b - c);
            if v.length() > r {
                b = Vec3::new(c.x, b.y, c.z) + v.normalize() * r;
            }
        }
        // No room behind them: then he is back before them, and has turned round.
        if let Some((q, r)) = prey.filter(|(q, r)| flat(b - *q).length() < r + 1.4) {
            let near = (flat(q - a).length() - r - 1.7).max(0.0);
            b = walk(&self.world, a, f * near, 0.32).0;
            f = -f;
            self.hero.yaw = dir_yaw(f);
        }
        let b = Vec3::new(b.x, self.world.floor(b + Vec3::Y * 1.5), b.z);
        for k in 0..5 {
            self.ghost(a.lerp(b, k as f32 / 5.4), TWIN[k % 2], 0.60 + 0.07 * k as f32);
        }
        self.hero.pos = b;
        let up = Vec3::Y * 1.15;
        self.fx.slit(a + up - f * 1.6, b + up + f * 2.4, SYSTEM, 0.20, 0.52);
        let r = Vec3::new(-f.z, 0.0, f.x);
        for (k, s) in [(0.30, 1.0), (0.55, -1.0), (0.78, 1.0)] {
            let m = a.lerp(b, k) + up;
            let d = (f * 0.5 + r * s + Vec3::Y * 0.45 * s).normalize() * 2.6;
            self.fx.slit(m - d, m + d, EMBER, 0.12, 0.48);
        }
        let mid = a.lerp(b, 0.5) + up;
        self.reso.lane = Some(Lane { a, b, power: saturate(self.reso.left / LAST) });
        if self.flashes {
            self.black = (mid, self.real);
        }
        self.fx.ui("sever");
        // From in front of him, so that one can see what he does not look at.
        self.cam.jump(b, dir_yaw(-f) + 0.30);
    }

    /// And then everyone notices.
    fn full_stop(&mut self) {
        let Some(l) = self.reso.lane.take() else { return };
        let dmg = self.sheet.atk() * (4.0 + 2.5 * l.power);
        let ids: Vec<u32> = self
            .foes
            .iter()
            .filter(|q| q.hostile() && seg_dist2(xz(q.pos), xz(l.a), xz(l.b)).0.sqrt() < q.radius() + 1.6 && (q.pos.y - l.a.y).abs() < 4.0)
            .map(|q| q.id)
            .collect();
        for id in ids {
            let Some(i) = self.foes.iter().position(|f| f.id == id) else { continue };
            let (at, r) = (self.foes[i].center(), self.foes[i].radius());
            let d = self.rng.unit3() * (r + 1.4);
            self.fx.slit(at - d, at + d, EMBER, 0.10, 0.35);
            self.fx.flakes(at, Vec3::Y * 0.5, SYSTEM * 0.7, 22, 7.0, 0.07);
            self.hurt_foe(i, Hit { dmg, poise: 60.0, from: l.a, at, push: 3.0, elem: None, weight: 1.3, by: By::Hero, magic: true });
        }
        let m = l.a.lerp(l.b, 0.5);
        self.fx.mark(mark::CRACKS, m, 3.6, SYSTEM * 0.7, 3.0, true);
        self.fx.mark(mark::WAVE, m, 6.0, EMBER * 0.8, 0.6, true);
        self.fx.dust_ring(m, Vec3::new(0.50, 0.47, 0.42), 20, 2.6, 7.0);
        self.fx.light(m + Vec3::Y, 14.0, EMBER * 1.2, 0.4);
        self.fx.jolt(0.75);
        self.fx.ui("sever_hit");
        self.shout("Full stop.");
        self.end_resonance();
    }

    // ------------------------------------------------------------ A look into someone's eyes

    /// Between the eyes, which way they look, and how big a head it is.
    fn eyes_of(&self, who: Option<u32>) -> Option<(Vec3, Vec3, f32)> {
        use super::foe::Body;
        let man = |h: &Human| {
            let k = h.scale(&self.stage);
            let (up, front) = h.facing();
            (h.joint(bone::HEAD) + (up * 0.136 + front * 0.09) * k, front, k)
        };
        match who {
            None => Some(man(&self.hero.body)),
            Some(id) if id >= FOLK => self.folk.get((id - FOLK) as usize).map(|f| man(&f.body)),
            Some(id) => {
                let f = self.foes.iter().find(|f| f.id == id)?;
                match &f.body {
                    Body::Man(h) => Some(man(h)),
                    Body::Dog(d) => Some((d.eye(), yaw_dir(f.yaw), d.size * 1.7)),
                    Body::Gel(_) => None,
                }
            }
        }
    }

    pub fn close_stand(&self) -> Option<Stand> {
        let c = self.reso.close.as_ref()?;
        let (eyes, front, k) = self.eyes_of(c.who)?;
        let t = saturate(c.t / c.len);
        let front = flat(front).normalize_or(Vec3::NEG_Z);
        let side = Vec3::new(-front.z, 0.0, front.x);
        // Slowly in, a little from below.
        let d = lerp(1.21, 1.01, ease_out(t));
        // A muzzle shows its shape from the side only, and the old scar is on the left.
        let beast = c.who.and_then(|id| self.foes.iter().find(|f| f.id == id)).is_some_and(|f| matches!(f.body, super::foe::Body::Dog(_)));
        let aside = if beast { -0.72 } else { 0.10 };
        let eye = eyes + (front * d + side * aside - Vec3::Y * 0.05) * k;
        Some(Stand { eye, look: eyes, fov: 0.140, ease: -1.0 })
    }

    /// Nothing but the face, and two colours rushing past behind it.
    pub fn draw_close(&self, list: &mut DrawList) {
        let Some(c) = &self.reso.close else { return };
        let Some((eyes, _, k)) = self.eyes_of(c.who) else { return };
        match c.who {
            // The face in the dark, so that there is nothing but the eyes.
            None => self.hero.body.draw(&self.stage, 1, &Look { tint: Vec3::new(0.30, 0.29, 0.50), rim: 0.9, ..self.hero.look }, list),
            Some(id) if id >= FOLK => {
                let i = (id - FOLK) as usize;
                self.folk[i].body.draw(&self.stage, 10 + i as u32, &Look { rim: 0.9, ..Look::default() }, list);
                self.fx.draw_splinters(list);
            }
            Some(id) => self.draw_one(id, list),
        }
        let v = list.view;
        let (ahead, right) = (v.rot * Vec3::NEG_Z, v.rot * Vec3::X);
        let color = match c.who {
            None => TWIN[1],
            Some(id) if id >= FOLK => Vec3::new(0.26, 0.22, 0.85),
            Some(_) => Vec3::new(0.9, 0.10, 0.08),
        };
        let mut s = Shape::new(shape::RUSH, eyes + ahead * 0.84 * k, 1.2 * k, color);
        s.rot = v.rot.into();
        s.progress = self.real.fract();
        s.seed = if c.who.is_none() { 1.0 } else { 0.0 };
        list.shapes.push((ShapeMesh::Disc, s));
        let near = eyes - ahead * 0.62 * k;
        // Where it is dark the same light goes a longer way.
        let dark = if in_crypt(self.hero.pos) { 1.0 } else { self.night() };
        let lit = smoothstep(0.18, 0.40, saturate(c.t / c.len)) * lerp(1.0, 0.22, dark);
        // His right side is on our left.
        let (a, b) = if c.who.is_none() { (TWIN[1], TWIN[0]) } else { (color, color) };
        list.lights.push(Light::new(near - right * 0.45 * k, 1.8 * k, a * 1.1 * lit * k * k));
        list.lights.push(Light::new(near + right * 0.45 * k, 1.8 * k, b * 1.1 * lit * k * k));
    }

    pub fn draw_ghosts(&self, list: &mut DrawList) {
        for g in &self.reso.ghosts {
            let k = g.age / g.life;
            let look = Look { spectral: 2.0, glow: g.color, dissolve: -(0.12 + 0.88 * k), ..Look::default() };
            g.body.draw(&self.stage, g.key, &look, list);
        }
    }

    /// The name that belongs to the close-up, for the page.
    /// How far the look has got, whose it is, and whether that is us (0), a foe (1) or a person (2).
    pub fn close_name(&self) -> Option<(f32, &'static str, u32)> {
        let c = self.reso.close.as_ref()?;
        let name = match c.who {
            None => "Resonance",
            Some(id) if id >= FOLK => if self.folk[(id - FOLK) as usize].body.mask.is_some() { "The Collector" } else { "Number 4,022,000" },
            Some(id) => self.foes.iter().find(|f| f.id == id).map_or("", |f| f.info().name),
        };
        Some((saturate(c.t / c.len), name, c.who.map_or(0, |id| 1 + (id >= FOLK) as u32)))
    }

    /// Keys that belong to it.
    pub fn resonance_key(&mut self) {
        if self.input.take(Btn::Resonate) {
            self.resonate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::bout::real_world;
    use super::super::data::Breed;
    use super::super::input::Input;
    use super::super::story::Beat;
    use super::*;

    fn run(g: &mut Game, secs: f32, keys: &[Btn]) {
        let dt = 1.0 / 60.0;
        for i in 0..(secs / dt).ceil() as i32 {
            let mut k = Input::default();
            if i == 0 {
                keys.iter().for_each(|b| k.press(*b));
            }
            g.update(dt, k);
        }
    }
    /// Somewhere flat, with a slime that cannot fight back any more than the rest of us.
    fn field(breed: Breed, dist: f32) -> (Game, u32) {
        let mut g = real_world();
        g.hero.safe = 0.0;
        let at = g.hero.pos + yaw_dir(g.hero.yaw) * dist;
        let i = g.spawn(breed, 5, at, g.hero.yaw + PI, usize::MAX);
        g.foes[i].aware = true;
        g.cam.yaw = g.hero.yaw;
        let id = g.foes[i].id;
        (g, id)
    }

    #[test]
    fn it_has_to_be_earned() {
        let (mut g, _) = field(Breed::Moss, 6.0);
        run(&mut g, 0.1, &[Btn::Resonate]);
        assert!(!g.resonating() && g.reso.looking().is_none(), "started for nothing");
        g.attune(0.6);
        assert!(!g.reso.ready());
        g.attune(0.6);
        assert!(g.reso.ready() && g.story.has("resonance"));
        run(&mut g, 0.1, &[Btn::Resonate]);
        assert!(g.resonating() && g.reso.looking().is_some(), "did not start");
    }

    #[test]
    fn it_ends_by_itself() {
        let (mut g, id) = field(Breed::Moss, 26.0);
        g.attune(1.0);
        run(&mut g, LOOK + 0.3, &[Btn::Resonate]);
        assert!(g.reso.looking().is_none() && g.reso.left > LAST - 1.0, "{}", g.reso.left);
        g.foes.retain(|f| f.id != id);
        run(&mut g, LAST + 0.5, &[]);
        assert!(!g.resonating() && g.reso.sync == 0.0, "{} left", g.reso.left);
        // And the gauge fills again.
        g.attune(1.0);
        assert!(g.reso.ready());
    }

    #[test]
    fn it_waits_for_the_last_scene() {
        let (mut g, _) = field(Breed::Moss, 6.0);
        g.attune(1.0);
        for b in [Beat::Ask, Beat::Strike, Beat::End] {
            g.story.beat = b;
            g.resonate();
            assert!(!g.resonating(), "{b:?}");
        }
        g.story.beat = Beat::Guild;
        g.reso.sync = 0.0;
        g.attune(1.0);
        assert_eq!(g.reso.sync, 0.0, "nobody has told them yet");
    }

    #[test]
    fn full_stop_cuts_everyone_on_the_way() {
        let (mut g, a) = field(Breed::Moss, 4.0);
        let at = g.hero.pos + yaw_dir(g.hero.yaw) * 7.0;
        let i = g.spawn(Breed::Moss, 5, at, 0.0, usize::MAX);
        let b = g.foes[i].id;
        let off = g.hero.pos - yaw_dir(g.hero.yaw) * 12.0;
        let i = g.spawn(Breed::Moss, 5, off, 0.0, usize::MAX);
        let c = g.foes[i].id;
        g.foes.iter_mut().for_each(|f| (f.max, f.hp) = (9000.0, 9000.0));
        g.attune(1.0);
        run(&mut g, LOOK + 0.6, &[Btn::Resonate]);
        let from = g.hero.pos;
        run(&mut g, 1.6, &[Btn::Resonate]);
        let hp = |id: u32| g.foes.iter().find(|f| f.id == id).unwrap().hp;
        assert!(g.hero.pos.distance(from) > 3.0, "he stayed where he was");
        assert!(hp(a) < 9000.0 && hp(b) < 9000.0, "{} {}", hp(a), hp(b));
        assert_eq!(hp(c), 9000.0, "behind him");
        assert!(!g.resonating(), "it should be over");
    }

    #[test]
    fn full_stop_never_ends_inside_someone() {
        for (d, wall) in [(2.5, 60.0), (6.0, 60.0), (8.6, 60.0), (10.5, 60.0), (12.4, 60.0), (5.0, 6.0), (9.0, 9.5), (2.2, 2.6)] {
            let (mut g, id) = field(Breed::Golem, d);
            let from = g.hero.pos;
            g.foes[0].max = 9000.0;
            g.foes[0].hp = 9000.0;
            g.arena = Some((from, wall));
            g.attune(1.0);
            g.reso.left = 3.0;
            g.hero.go(Act::Free, 0.0);
            g.cam.yaw = g.hero.yaw;
            run(&mut g, 0.42, &[Btn::Resonate]);
            let f = g.foes.iter().find(|f| f.id == id).unwrap();
            let (gap, past) = (flat(g.hero.pos - f.pos).length() - f.radius(), flat(g.hero.pos - f.pos).dot(flat(f.pos - from)) > 0.0);
            assert!(gap > 0.7, "{d} {wall}: only {gap} between them");
            assert!(past || wall < 60.0, "{d}: he never got there");
            assert!(yaw_dir(g.hero.yaw).dot(flat(f.pos - g.hero.pos)) < 0.0, "{d} {wall}: he should not look");
            run(&mut g, 0.8, &[]);
            assert!(g.foes.iter().find(|f| f.id == id).unwrap().hp < 9000.0, "{d} {wall}: missed");
        }
    }

    #[test]
    fn a_perfect_dodge_is_answered() {
        // The same blow twice, once out of the blue and once as an answer.
        let mut dealt = [0.0; 2];
        for (k, d) in dealt.iter_mut().enumerate() {
            let (mut g, id) = field(Breed::Moss, if k == 0 { 1.9 } else { 6.0 });
            g.foes[0].max = 9000.0;
            g.foes[0].hp = 9000.0;
            if k == 1 {
                g.missed(Some(id));
                assert!(g.reso.sync > 0.15);
            } else {
                g.start_swing(2);
            }
            run(&mut g, 0.5, if k == 1 { &[Btn::Attack] } else { &[] });
            *d = 9000.0 - g.foes.iter().find(|f| f.id == id).unwrap().hp;
        }
        assert!(dealt[0] > 0.0 && dealt[1] > dealt[0] * 1.3, "{dealt:?}");
    }

    #[test]
    fn echoes_come_and_go_with_it() {
        let (mut g, _) = field(Breed::Moss, 9.0);
        for b in [Breed::Alpha, Breed::Foreman, Breed::Captain] {
            g.sheet.echoes.push((b, 9));
        }
        g.attune(1.0);
        run(&mut g, LOOK + 0.5, &[Btn::Resonate]);
        assert_eq!(g.echoes.len(), 3, "all of them, for nothing");
        g.reso.left = 0.05;
        run(&mut g, 0.5, &[]);
        assert!(g.echoes.is_empty());
    }
}
