//! Aldovic, as this world has it: a spark of light with opinions. Everything it
//! says is written down here and in `mind.rs`; nothing leaves the machine.

pub mod lore;
pub mod mind;
#[cfg(test)]
mod tests;
pub mod words;

use super::data::*;
use super::hero::Act;
use super::story::Beat;
use super::{Game, Note};
use crate::fx::{Puff, EMBER};
use crate::math::*;
use crate::scene::{mark, part, DrawList, Light, Mark, Particle};
use crate::world::in_crypt;
use glam::Vec3;
use mind::Mind;
use std::collections::VecDeque;

pub struct Line {
    pub text: String,
    secs: f32,
    /// Shouted in a fight: short, and replaced at once by the next.
    pub call: bool,
    /// When it was thought of, and in which chapter: old news is not worth saying.
    born: f32,
    beat: Beat,
}

pub struct Aldovic {
    pub pos: Vec3,
    vel: Vec3,
    pub line: Option<Line>,
    t: f32,
    /// Counts lines, so that the page notices a new one.
    pub n: u32,
    queue: VecDeque<Line>,
    /// Bright while speaking or helping.
    pub glow: f32,
    /// The way it is showing, and for how much longer.
    pub lead: Vec<Vec3>,
    pub lead_t: f32,
    last_call: f32,
    /// Asked to talk less, until then.
    pub hushed: f32,
    pub mind: Mind,
}

impl Aldovic {
    pub fn new(pos: Vec3) -> Aldovic {
        Aldovic { pos, vel: Vec3::ZERO, line: None, t: 0.0, n: 0, queue: VecDeque::new(), glow: 0.5, lead: vec![], lead_t: 0.0, last_call: -9.0, hushed: 0.0, mind: Mind::default() }
    }
    pub fn jump(&mut self, p: Vec3) {
        self.pos = p;
        self.vel = Vec3::ZERO;
        self.lead.clear();
    }
    /// Stops talking in mid-sentence, because something else begins.
    pub fn hush(&mut self) {
        self.line = None;
        self.queue.clear();
    }
    pub fn speaking(&self) -> bool {
        self.line.as_ref().is_some_and(|l| !l.call && self.t < l.text.len() as f32 / 52.0)
    }
}

impl Game {
    /// Aldovic says something, after what it is saying already.
    pub fn say(&mut self, text: &str) {
        if !self.story.met || self.others.taken || text.is_empty() {
            return;
        }
        let text = self.fill(text);
        let (born, beat) = (self.real, self.story.beat);
        let c = &mut self.aldovic;
        if c.queue.len() < 4 && c.line.as_ref().is_none_or(|l| l.text != text) {
            let secs = (1.8 + text.chars().count() as f32 * 0.076) * self.patience;
            c.queue.push_back(Line { text, secs, call: false, born, beat });
        }
    }

    /// A warning in the middle of a fight.
    pub fn shout(&mut self, text: &str) {
        if self.others.taken {
            return;
        }
        let (born, beat) = (self.real, self.story.beat);
        let c = &mut self.aldovic;
        // Never over the top of a proper sentence that has just begun.
        if c.line.as_ref().is_some_and(|l| !l.call) && c.t < 1.2 {
            return;
        }
        c.line = Some(Line { text: text.into(), secs: 1.5, call: true, born, beat });
        c.t = 0.0;
        c.n += 1;
        c.glow = 1.0;
        self.fx.ui("callout");
    }

    /// Aldovic acts: the page shows which tool it used.
    pub fn aldovic_does(&mut self, what: &str, line: &str) {
        self.aldovic.glow = 1.6;
        self.attune(0.08);
        self.emit(|j| {
            j.str("e", "tool").str("k", what);
        });
        if !line.is_empty() {
            self.shout(line);
        }
    }

    pub fn step_aldovic(&mut self, real: f32) {
        self.step_wits(real);
        // Words.
        let talking = self.quiet() || self.hero.act == Act::Lie;
        let (now, beat) = (self.real, self.story.beat);
        let c = &mut self.aldovic;
        if self.talk.is_some() || self.chat {
            // Nothing grows stale while others are speaking.
            c.queue.iter_mut().for_each(|l| l.born += real);
        }
        c.queue.retain(|l| now - l.born < if l.beat == beat { 16.0 } else { 2.5 });
        c.t += real;
        if c.line.as_ref().is_some_and(|l| c.t > l.secs) {
            c.line = None;
        }
        // Scenes may use this voice too, conversations have their own. Whoever is calling out may
        // finish first, unless they never do.
        let waits = self.fx.calls() && c.queue.front().is_some_and(|l| now - l.born < 6.0);
        if c.line.is_none() && self.talk.is_none() && !self.chat && !waits {
            if let Some(l) = c.queue.pop_front() {
                c.line = Some(l);
                c.t = 0.0;
                c.n += 1;
                self.fx.ui("talk_aldovic");
            }
        }
        let c = &mut self.aldovic;
        if c.speaking() {
            c.glow = c.glow.max(0.8 + 0.3 * (c.t * 11.0).sin());
        }
        c.glow = damp(c.glow, 0.45, 3.0, real);
        // Whereabouts.
        let time = self.real;
        let h = &self.hero;
        let f = yaw_dir(h.yaw);
        let r = yaw_dir(h.yaw - PI * 0.5);
        let cam = yaw_dir(self.cam.yaw);
        let cam_r = yaw_dir(self.cam.yaw - PI * 0.5);
        let bob = Vec3::new((time * 1.3).sin() * 0.05, (time * 1.9).sin() * 0.06, (time * 1.1).cos() * 0.05);
        let bob = if self.called().is_some() { bob * 0.5 } else { bob };
        let head = h.pos + Vec3::Y * 1.62;
        let called = self.called();
        let last = self.last_blow();
        let past = self.spark_then();
        let held = self.spark_held();
        let c = &mut self.aldovic;
        c.lead_t -= real;
        if c.lead_t <= 0.0 {
            c.lead.clear();
        }
        let mut goal = head - cam_r * 0.62 + cam * 0.10 + Vec3::Y * 0.14;
        let mut speed = 5.0;
        if let Some(p) = called.or(past) {
            goal = p;
            speed = 4.0;
        } else if let Some(p) = held {
            goal = p;
            speed = 6.5;
        } else if let Some(t) = last {
            // At his temple, and then beside him all the way.
            goal = if t < 1.05 { head - r * 0.40 - f * 0.55 + Vec3::Y * 0.16 } else { head - r * 0.55 - f * 0.25 + Vec3::Y * 0.30 };
            speed = 16.0;
        } else if h.act == Act::Lie {
            let up = h.body.joint(crate::rig::bone::HEAD);
            goal = up + Vec3::Y * 0.52 + f * 0.10 - r * 0.16;
        } else if let Some(t) = &self.talk {
            // On the far side from the camera: close to the lens he would outshine everyone.
            goal = head - r * 0.50 * t.side + f * 0.16 + Vec3::Y * 0.12;
        } else if self.chat {
            goal = head + cam_r * 0.75 - cam * 0.45 + Vec3::Y * 0.05;
        } else if h.act == Act::Dead {
            goal = h.pos + Vec3::Y * 0.8;
        } else if !c.lead.is_empty() && !talking {
            // A little ahead on the way, waiting when nobody follows.
            let near = (0..c.lead.len()).min_by(|a, b| c.lead[*a].distance(h.pos).total_cmp(&c.lead[*b].distance(h.pos))).unwrap();
            let ahead = (near + 3).min(c.lead.len() - 1);
            goal = c.lead[ahead] + Vec3::Y * 1.7;
            speed = 3.2;
        } else if h.sprint {
            goal += f * 0.2 - Vec3::Y * 0.05;
            speed = 9.0;
        }
        let goal = goal + bob;
        if goal.distance(c.pos) > 60.0 {
            c.jump(goal);
        }
        // A critically damped spring, in small steps.
        let n = (real / 0.01).ceil().max(1.0);
        let dt = real / n;
        for _ in 0..n as i32 {
            let a = (goal - c.pos) * speed * speed - c.vel * 2.0 * speed;
            c.vel += a * dt;
            c.pos += c.vel * dt;
        }
        // Keep up with someone who runs.
        let lag = c.pos - goal;
        if c.lead.is_empty() && held.is_none() && lag.length() > 1.6 {
            c.pos = goal + lag.normalize() * 1.6;
        }
        let (p, v) = (c.pos, c.vel);
        if self.story.met && self.rng.chance((real * (5.0 + v.length() * 3.0)).min(0.9)) {
            let o = self.rng.unit3() * 0.035;
            let life = self.rng.range(0.5, 1.1);
            self.fx.puff(Puff::new(part::GLOW, p + o, EMBER * 0.8, 0.018, life).vel(v * 0.08 + o * 3.0 - Vec3::Y * 0.12).fall(0.15, 1.5).grow(0.004));
        }
    }

    // ------------------------------------------------------------ The way

    /// Shows the way to wherever the story goes next.
    pub fn guide(&mut self) {
        match self.objective().2 {
            Some(p) => {
                self.lead_to(p);
            }
            None => {
                let line = match self.story.beat {
                    Beat::Craft => "No walking needed for this one. Press T and tell me about the spell.",
                    Beat::Cast => "Pick a direction you don't like and press 1.",
                    Beat::Points => "Nowhere to be. Press Tab, spend your points, feel powerful.",
                    _ => "Nothing on the map wants us right now. That's rare. Shall we wander?",
                };
                self.say_once("nowhere", 8.0, line);
            }
        }
    }

    /// Lights a trail to some place.
    pub fn lead_to(&mut self, p: Vec3) -> f32 {
        let from = self.hero.pos;
        self.scan = Some((from, 0.0, EMBER * 0.8));
        self.fx.ui("scan");
        self.aldovic.glow = 1.4;
        // Between the valley and the crypt there is only the Gate.
        let p = if in_crypt(from) && !in_crypt(p) { self.world.spot("crypt return").pos } else { p };
        let path = self.nav.path(&self.world, from, p);
        let len: f32 = path.windows(2).map(|x| x[0].distance(x[1])).sum();
        self.aldovic.lead = path;
        self.aldovic.lead_t = 14.0;
        self.emit(|j| {
            j.str("e", "tool").str("k", "path").num("m", len);
        });
        len
    }

    // ------------------------------------------------------------ Remarks

    /// Something happened. Is it worth a word?
    pub fn remark(&mut self, n: Note) {
        if !self.story.met || self.quiet() {
            return;
        }
        if self.real < self.aldovic.hushed && matches!(n, Note::Water | Note::Edge | Note::Dodge | Note::Parry | Note::Weak | Note::Level(_)) {
            return;
        }
        match n {
            Note::Water => self.say_once("water", 50.0, "I can't swim. I'm made of light. And you're wearing a wool coat."),
            Note::Edge => self.say_once("edge", 40.0, "That's as far as the valley goes. Past here it's fog, and then somebody else's story."),
            Note::Dodge => {
                let l = *self.rng.pick(&["Clean.", "It hit where you were. Lovely.", "I didn't even get to finish the warning."]);
                self.say_once("dodge", 26.0, l);
            }
            Note::Parry => {
                let l = *self.rng.pick(&["Oh, that was good. Now, while it's open!", "Parried. I'm framing that one.", "It looked surprised. Slightly fewer feelings now."]);
                self.say_once("parry", 28.0, l);
            }
            Note::Hurt => {
                if self.hero.hp < self.sheet.max_hp() * 0.38 {
                    if self.hero.assist <= 0.0 {
                        self.say_once("low", 18.0, "You're low. Press Q and I'll patch what I can.");
                    } else if self.sheet.item(Item::Potion) > 0 {
                        self.say_once("low", 18.0, "You're low, and I'm still catching my breath. Drink something red. H.");
                    } else {
                        self.say_once("low", 18.0, "You're low. Step back. There's no prize for finishing early.");
                    }
                }
            }
            Note::Caught => self.shout("Nope. Not today."),
            Note::Died => {}
            Note::Weak => self.say_once("weak", 40.0, "There! That's the spot."),
            Note::Warded => self.shout("Got it. Got it. Okay. Now it's our turn."),
            Note::Seen(b) => {
                let i = b as usize;
                if self.sheet.known[i] <= 0.0 {
                    self.sheet.known[i] = 0.05;
                    let info = b.info();
                    let text = format!("{}, rank {}. {}", info.name, info.rank, info.lore[0]);
                    self.say(&text);
                    self.emit(|j| {
                        j.str("e", "tool").str("k", "scan");
                    });
                }
            }
            Note::Kill(b) => {
                let i = b as usize;
                let (k, info) = (self.sheet.known[i], b.info());
                let step = if k >= 0.95 { 3 } else if k >= 0.6 { 2 } else if k >= 0.3 { 1 } else { 0 };
                let key = format!("lore{i}-{step}");
                if step > 0 && !self.story.has(&key) {
                    self.story.set(&key);
                    if step < 3 {
                        self.say(info.lore[step]);
                        self.toast("lore", &format!("Field notes: {}", info.name), &format!("Confidence {} %", (k * 100.0) as u32));
                    } else {
                        self.toast("lore", &format!("Field notes complete: {}", info.name), "Aldovic is as sure as it gets");
                    }
                }
            }
            Note::WindUp { breed, call, mark, eta, .. } => {
                if call.is_empty() || eta < 0.25 {
                    return;
                }
                let info = breed.info();
                let known = self.sheet.known[breed as usize];
                // Less talk once we both know the tune.
                let worth = info.boss || mark || known < 0.6;
                if worth && self.real - self.aldovic.last_call > if info.boss { 1.3 } else { 3.2 } {
                    self.aldovic.last_call = self.real;
                    self.shout(call);
                }
            }
            Note::Remnant(b) => {
                if !self.story.has("bound") || self.sheet.echoes.iter().all(|e| e.0 != b) {
                    self.say_once("remnant", 45.0, "There's something left of it. Stand close and press F, if you'd like it on our side.");
                }
            }
            Note::EchoLost(_) => self.say_once("echo lost", 25.0, "It's all right. I still remember it. Give me a moment and we can call it back."),
            Note::Bound(b, first) => {
                if first {
                    self.say("Got it. I've got it at the back of my mind. It's looking around. It seems to like the view.");
                    self.title("Keeper of Echoes");
                } else {
                    let l = format!("{}. Bound, and already making itself at home.", b.info().name);
                    self.say(&l);
                }
            }
            Note::Cast(_) => {}
            Note::Level(n) => match n {
                2 => self.say("You've gone up a level. Does it tickle? You looked like it tickled."),
                5 => self.say("Level five. Rank D, by the guild's table. Maren will pretend not to be impressed."),
                9 => self.say("Level nine. I can hold two Echoes in mind at once now. It's getting lively in here."),
                _ => {
                    let l = *self.rng.pick(&["Level up. You're getting suspiciously good at this.", "Another level. I've updated the spreadsheet. There's a spreadsheet.", "That's a level. Points are waiting in the System."]);
                    self.say_once("level", 60.0, l);
                }
            },
        }
    }

    // ------------------------------------------------------------ The spark itself

    pub fn draw_aldovic(&self, list: &mut DrawList) {
        if self.story.beat == Beat::Wake && self.story.t < 1.2 || self.story.past.as_ref().is_some_and(|p| !p.spark()) {
            return;
        }
        let c = &self.aldovic;
        let t = self.real;
        let (p, g) = (c.pos, c.glow);
        let pulse = 1.0 + 0.10 * (t * 2.6).sin();
        let mut puff = |kind: f32, size: f32, color: Vec3, rot: f32| {
            list.particles.push(Particle { pos: p.into(), size, color: color.into(), kind, rot, age: 0.2, seed: 0.37, ..Default::default() });
        };
        puff(part::GLOW, 0.30 * pulse + 0.20 * g, EMBER * (0.10 + 0.16 * g), 0.0);
        // A small, friendly flame.
        puff(part::WISP, (0.15 + 0.06 * g) * pulse, EMBER, 0.12 * (t * 1.7).sin());
        // Close to a face it must stay a glow, not a lamp.
        let head = self.hero.pos + Vec3::Y * if self.hero.act == Act::Lie { 0.2 } else { 1.6 };
        let near = lerp(0.35, 1.0, smoothstep(0.35, 1.3, p.distance(head)));
        // Paler than the spark itself: things should look lit, not painted red.
        list.lights.push(Light { size: -0.75, ..Light::new(p, 6.4 + 2.0 * g, Vec3::new(3.2, 1.95, 0.85) * (1.2 + 2.0 * g) * near) });
        // The lit way.
        if !c.lead.is_empty() {
            let hero = self.hero.pos;
            let near = (0..c.lead.len()).min_by(|a, b| c.lead[*a].distance(hero).total_cmp(&c.lead[*b].distance(hero))).unwrap();
            let fade = saturate(c.lead_t / 1.5);
            for (n, i) in (near + 1..c.lead.len().saturating_sub(1)).take(22).enumerate() {
                let q = c.lead[i];
                let d = flat(c.lead[i + 1] - c.lead[i - 1]);
                let far = 1.0 - n as f32 / 22.0;
                let run = (t * 1.1 - n as f32 * 0.11).rem_euclid(1.0);
                list.marks.push(Mark {
                    pos: q.into(),
                    radius: 0.62,
                    kind: mark::TRAIL,
                    progress: run,
                    yaw: dir_yaw(d),
                    color: (EMBER * 1.5).into(),
                    strength: fade * (0.25 + 0.75 * far),
                    ..Default::default()
                });
            }
        }
    }
}
