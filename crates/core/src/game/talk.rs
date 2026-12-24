//! Conversations. The words are in `script.txt`; this reads and performs them.

use super::cam::Stand;
use super::foe::Body;
use super::hero::Act;
use super::story::Beat;
use super::Game;
use crate::cast::Who;
use crate::doll::Mood;
use crate::game::data::Breed;
use crate::gesture::{Gesture, Say};
use crate::math::*;
use crate::rig::{bone, L, R};
use glam::{Vec3, Vec4};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug)]
pub enum Line {
    /// Who, with what face (if not the one the words suggest), and the words.
    Say(&'static str, Option<&'static str>, &'static str),
    Pick(&'static str, &'static str),
    Goto(&'static str),
    Any(Vec<&'static str>),
    Do(&'static str),
}

#[derive(Debug)]
pub struct Step {
    pub cond: Vec<&'static str>,
    pub line: Line,
}

pub struct Script {
    pub blocks: HashMap<&'static str, Vec<Step>>,
}

/// Letters per second while a line is being said.
const SPEED: f32 = 52.0;

fn parse(text: &'static str) -> Result<Script, String> {
    let mut blocks: HashMap<&'static str, Vec<Step>> = HashMap::new();
    let mut now = "";
    for (n, raw) in text.lines().enumerate() {
        let mut s = raw.trim();
        let bad = |why: &str| Err(format!("line {}: {why}: {raw}", n + 1));
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        if let Some(l) = s.strip_prefix("= ") {
            now = l.trim();
            if blocks.insert(now, vec![]).is_some() {
                return bad("label used twice");
            }
            continue;
        }
        let mut cond = vec![];
        if let Some(rest) = s.strip_prefix('[') {
            let Some((c, rest)) = rest.split_once(']') else { return bad("no closing bracket") };
            cond = c.split(',').map(|x| x.trim()).collect();
            s = rest.trim();
        }
        let line = if let Some(l) = s.strip_prefix("? ") {
            let Some((t, to)) = l.rsplit_once("->") else { return bad("a choice leads nowhere") };
            Line::Pick(t.trim(), to.trim())
        } else if let Some(l) = s.strip_prefix("-> ") {
            Line::Goto(l.trim())
        } else if let Some(l) = s.strip_prefix("~ ") {
            Line::Any(l.split_whitespace().collect())
        } else if let Some(l) = s.strip_prefix("! ") {
            Line::Do(l.trim())
        } else if let Some((w, t)) = s.split_once(": ") {
            let w = w.trim();
            let (who, face) = match w.split_once(" (") {
                Some((who, f)) => {
                    let f = f.trim_end_matches(')');
                    if Mood::named(f).is_none() {
                        return bad("no such face");
                    }
                    (who, Some(f))
                }
                None => (w, None),
            };
            Line::Say(who, face, t.trim())
        } else {
            return bad("what is this");
        };
        match blocks.get_mut(now) {
            Some(b) => b.push(Step { cond, line }),
            None => return bad("before the first label"),
        }
    }
    Ok(Script { blocks })
}

pub fn script() -> &'static Script {
    static S: OnceLock<Script> = OnceLock::new();
    S.get_or_init(|| parse(include_str!("script.txt")).expect("script.txt"))
}

/// What to call a speaker.
pub fn name_of(who: &str) -> &'static str {
    match who {
        "aldovic" => "Aldovic",
        "maren" => "Maren Holt",
        "dagna" => "Dagna",
        "sylwen" => "Sylwen",
        "tobb" => "Corporal Tobb",
        "pip" => "Pip",
        "mikka" => "Mikka",
        "bram" => "Bram",
        "farmer" => "Harl",
        "weaver" => "Ilsa",
        "elder" => "Old Oda",
        "potter" => "Wick",
        "king" => "The Unwaking King",
        "temp" => "Temp",
        "souta" => "Souta",
        "noriko" => "Noriko",
        "sword" => "The Holy Sword",
        "idris" => "Idris",
        "collector" => "The Collector",
        _ => "?",
    }
}

/// How a line is filmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// Both of them from the side: where we are and who is here.
    Two,
    /// Past the hero's shoulder at whoever speaks.
    Over,
    /// Whoever speaks, down to the chest.
    Single,
    /// Nothing but the face, coming slowly closer.
    Close,
    /// The hero, who has been asked something.
    Hero,
    /// The hero with the spark at his ear.
    Aldovic,
    /// The same from the other side and closer.
    Whisper,
    /// A face and the spark before it.
    Near,
    /// Down where a sword would look from.
    Blade,
    /// From below, for as long as it takes to be introduced.
    Intro,
}

pub struct Talk {
    block: &'static str,
    at: usize,
    pub who: &'static str,
    pub text: String,
    pub picks: Vec<(String, &'static str)>,
    /// Whom the hero faces, as an index into `folk`.
    pub with: Option<usize>,
    /// Seconds into the present line.
    pub t: f32,
    /// Counts lines, so that the page notices a new one.
    pub n: u32,
    /// Something else happens before it goes on.
    pub wait: f32,
    /// Camera side: over the right (1) or left (-1) shoulder.
    pub side: f32,
    /// How the present line is said, and whether the script says so.
    pub mood: Mood,
    pub played: bool,
    pub shot: Shot,
    /// Seconds into it.
    since: f32,
    /// Counts them, so that the camera notices a new one.
    pub cuts: u32,
    /// The last one of whoever stands opposite.
    last: Shot,
    /// Eyes of the hero and of the other, at rest: a camera does not nod along.
    eyes: [Vec3; 2],
    /// Where the hero steps back to, and the time left for it.
    pub back: Option<(Vec3, f32)>,
    /// How big a face the other one has.
    big: f32,
}

/// Reads a face out of a line.
fn mood_of(text: &str) -> Mood {
    let t = text.to_lowercase();
    let any = |l: &[&str]| l.iter().any(|w| t.contains(w));
    let mut m = Mood::default();
    if any(&["sorry", "dead", "died", "lost", "gone", "afraid", "alone", "grave", "missing", "hurt", "scared", "nightmare", "worse", "never came", "worry", "worried"]) {
        m = m.plus(Mood::new(0.60, -0.55));
    } else if any(&["thank", "good", "welcome", "ha!", "hah", "glad", "well done", "friend", "lovely", "love", "proud", "wonderful", "best", "luck", "hero"]) {
        m = m.plus(Mood { blush: 0.15, ..Mood::new(0.10, 0.45) });
    } else if any(&["damn", "curse", "don't you", "fool", "goblin", "kill", "fight", "enough", "listen", "careful"]) {
        m = m.plus(Mood::new(-0.55, -0.20));
    }
    if t.ends_with('?') {
        m = m.plus(Mood::new(0.30, 0.0));
    }
    m
}

impl Talk {
    /// How many letters have been said so far.
    pub fn shown(&self) -> usize {
        let n = self.text.chars().count();
        ((self.t * SPEED) as usize).min(n)
    }
    pub fn done(&self) -> bool {
        self.wait <= 0.0 && self.shown() >= self.text.chars().count()
    }
}

impl Game {
    /// Does a condition from the script hold?
    pub fn holds(&self, c: &str) -> bool {
        if let Some(c) = c.strip_prefix('!') {
            return !self.holds(c);
        }
        let beat = |s: &str| super::story::Beat::from_key(s).unwrap_or_else(|| panic!("no beat called {s}"));
        if let Some(b) = c.strip_prefix("beat:") {
            return self.story.beat == beat(b);
        }
        if let Some(b) = c.strip_prefix("before:") {
            return self.story.beat < beat(b);
        }
        if let Some(b) = c.strip_prefix("after:") {
            return self.story.beat > beat(b);
        }
        if let Some(p) = c.strip_prefix("parcel:") {
            return self.parcel_is(p);
        }
        if let Some(p) = c.strip_prefix("other:") {
            return self.other_is(p);
        }
        if let Some(n) = c.strip_prefix("gold>=") {
            return self.sheet.gold >= n.parse().unwrap_or(0);
        }
        match c {
            "night" => self.night() > 0.4,
            "echoout" => !self.echoes.is_empty(),
            _ => self.story.has(c),
        }
    }

    pub fn fill(&self, text: &str) -> String {
        if !text.contains('{') {
            return text.to_string();
        }
        self.fill_others(text.replace("{name}", &self.sheet.name).replace("{rank}", super::data::rank(self.sheet.lvl)))
    }

    pub fn begin_talk(&mut self, label: &'static str, with: Option<usize>) {
        self.hero.speed = 0.0;
        self.hero.vel = Vec3::ZERO;
        self.hero.armed = 0.0;
        self.stop_thinking();
        self.aldovic.hush();
        if let Some(i) = with {
            let f = &mut self.folk[i];
            f.turn_to = Some(self.hero.pos);
            if f.play.take().is_some() {
                f.body.cross(0.35);
            }
            self.hero.yaw = dir_yaw(flat(f.pos - self.hero.pos));
        }
        let back = with.and_then(|i| self.give_room(i));
        let (n, cuts) = self.talk.as_ref().map_or((0, 0), |t| (t.n, t.cuts));
        self.talk = Some(Talk {
            block: label,
            at: 0,
            who: "",
            text: String::new(),
            picks: vec![],
            with,
            t: 0.0,
            n,
            wait: 0.0,
            side: 1.0,
            mood: Mood::default(),
            played: false,
            shot: Shot::Two,
            since: 0.0,
            cuts,
            last: Shot::Two,
            eyes: [self.hero.pos + Vec3::Y * 1.62; 2],
            back,
            big: 1.0,
        });
        self.meet_eyes(1.0);
        self.take_side();
        self.talk_on();
    }

    /// Nobody talks nose to nose, and a lens behind the hero would see nothing but his back.
    fn give_room(&self, i: usize) -> Option<(Vec3, f32)> {
        let (p, q) = (self.hero.pos, self.folk[i].pos);
        let d = flat(p - q);
        if d.length() > 1.25 || self.hero.act != Act::Free || self.story.past.is_some() {
            return None;
        }
        let to = p + d.normalize_or(-yaw_dir(self.hero.yaw)) * (1.40 - d.length());
        let to = p.lerp(to, self.world.arm(p + Vec3::Y, to + Vec3::Y, 0.34));
        let to = to.with_y(self.world.floor(to + Vec3::Y * 0.6));
        ((to.y - p.y).abs() < 0.4 && to.distance(p) > 0.08).then_some((to, 1.2))
    }

    /// On to the next thing someone says; effects happen on the way.
    fn talk_on(&mut self) {
        for _ in 0..64 {
            let Some(t) = &mut self.talk else { return };
            let label = t.block;
            let Some(step) = script().blocks[label].get(t.at) else {
                return self.end_talk();
            };
            t.at += 1;
            if !step.cond.iter().all(|c| self.holds(c)) {
                continue;
            }
            match &step.line {
                Line::Say(who, face, text) => {
                    let text = self.fill(text);
                    let picks = self.picks_here();
                    let t = self.talk.as_mut().unwrap();
                    t.who = who;
                    t.mood = face.and_then(Mood::named).unwrap_or_else(|| mood_of(&text));
                    t.played = face.is_some();
                    t.text = text;
                    t.picks = picks;
                    t.t = 0.0;
                    t.n += 1;
                    if *who == "aldovic" {
                        self.aldovic.glow = 1.0;
                    }
                    self.turn_to_speaker();
                    self.film_line();
                    self.act_line(*face);
                    self.fx.ui(match *who {
                        "aldovic" => "talk_aldovic",
                        "king" => "talk_king",
                        "pip" | "mikka" | "sylwen" | "weaver" | "souta" => "talk_high",
                        "maren" | "elder" | "dagna" | "temp" | "noriko" => "talk_mid",
                        "sword" => "talk_sword",
                        "collector" => "talk_mask",
                        _ => "talk_low",
                    });
                    return;
                }
                // Reached without a line before it: nothing to choose from.
                Line::Pick(..) => {}
                Line::Goto(to) => self.talk_to(to),
                Line::Any(list) => {
                    // Not the same one twice running.
                    let last = self.story.last.get(label).copied().unwrap_or(usize::MAX);
                    let mut k = self.rng.below(list.len());
                    if k == last {
                        k = (k + 1) % list.len();
                    }
                    self.story.last.insert(label, k);
                    self.talk_to(list[k]);
                }
                Line::Do(what) => {
                    self.effect(what);
                    if self.talk.as_ref().is_some_and(|t| t.wait > 0.0) {
                        return;
                    }
                }
            }
        }
    }

    fn talk_to(&mut self, label: &'static str) {
        if let Some(t) = &mut self.talk {
            t.block = label;
            t.at = 0;
        }
    }

    /// The choices that directly follow the present line.
    fn picks_here(&mut self) -> Vec<(String, &'static str)> {
        let Some(t) = &self.talk else { return vec![] };
        let block = &script().blocks[t.block];
        let mut out = vec![];
        let mut at = t.at;
        while let Some(Step { cond, line: Line::Pick(text, to) }) = block.get(at) {
            if cond.iter().all(|c| self.holds(c)) {
                out.push((self.fill(text), *to));
            }
            at += 1;
        }
        self.talk.as_mut().unwrap().at = at;
        out
    }

    pub fn talk_pick(&mut self, i: usize) {
        let Some(t) = &self.talk else { return };
        let Some((text, to)) = t.picks.get(i).cloned() else { return };
        self.fx.ui("pick");
        self.talk_to(to);
        // He says it, and it goes on by itself.
        let t = self.talk.as_mut().unwrap();
        t.who = "hero";
        t.mood = mood_of(&text);
        t.played = false;
        t.text = text;
        t.picks = vec![];
        t.t = 0.0;
        t.n += 1;
        if self.opposite(self.talk.as_ref().unwrap().with).is_some() && self.talk.as_ref().unwrap().shot != Shot::Hero {
            self.cut_to(Shot::Hero);
        }
        self.act_line(None);
    }

    /// The player presses on.
    pub fn talk_next(&mut self) {
        let Some(t) = &mut self.talk else { return };
        if t.wait > 0.0 {
            return;
        }
        if !t.done() {
            t.t = 99.0;
        } else if t.picks.len() == 1 {
            self.talk_pick(0);
        } else if t.picks.is_empty() {
            self.fx.ui("next");
            self.talk_on();
        }
    }

    pub fn end_talk(&mut self) {
        if let Some(t) = self.talk.take() {
            if t.with.is_some() {
                for f in &mut self.folk {
                    f.turn_to = None;
                    f.say = None;
                    f.body.speak = 0.0;
                }
            }
            self.hero.body.speak = 0.0;
            self.hero.alone = self.hero.alone.max(5.0);
        }
    }

    pub fn step_talk(&mut self, real: f32) {
        self.meet_eyes(1.0 - (-2.2 * real).exp());
        self.film(real);
        let Some(t) = &mut self.talk else { return };
        t.t += real;
        if let Some((to, left)) = &mut t.back {
            *left -= real;
            if *left <= 0.0 || flat(*to - self.hero.pos).length() < 0.07 {
                t.back = None;
            }
        }
        if t.wait > 0.0 {
            t.wait -= real;
            if t.wait <= 0.0 {
                self.talk_on();
            }
            return;
        }
        let speaking = !t.done();
        self.hero.body.speak = damp(self.hero.body.speak, (speaking && t.who == "hero") as u8 as f32, 14.0, real);
        if t.who == "hero" && t.t > t.text.chars().count() as f32 / SPEED + 0.60 {
            return self.talk_on();
        }
        if speaking && t.who == "aldovic" {
            self.aldovic.glow = 1.0;
        }
        for f in self.folk.iter_mut().filter(|f| f.turn_to.is_some() || f.body.speak > 0.0) {
            let mine = speaking && t.who == f.key();
            f.body.speak = damp(f.body.speak, mine as u8 as f32, 12.0, real);
        }
        use super::Btn;
        for (i, b) in [Btn::Spell1, Btn::Spell2, Btn::Spell3, Btn::Spell4].into_iter().enumerate() {
            if self.input.take(b) {
                self.talk_pick(i);
                return;
            }
        }
        if self.input.take(Btn::Use) || self.input.take(Btn::Attack) || self.input.take(Btn::Jump) {
            self.talk_next();
        }
    }
}

// ---------------------------------------------------------------- Camera and gestures

impl Game {
    /// Whoever stands opposite: feet, eyes, and how big a face.
    fn opposite(&self, with: Option<usize>) -> Option<(Vec3, Vec3, f32)> {
        let of = |pos: Vec3, h: &crate::doll::Human| {
            let k = h.scale(&self.stage) * self.stage.rig(h.kind).head;
            (pos, h.joint(bone::HEAD) + Vec3::Y * 0.125 * k, k)
        };
        if let Some(i) = with {
            return Some(of(self.folk[i].pos, &self.folk[i].body));
        }
        self.king_face().filter(|_| self.story.beat == Beat::End)
    }

    /// The king: feet, eyes, and how big a face.
    pub fn king_face(&self) -> Option<(Vec3, Vec3, f32)> {
        let f = self.foes.iter().find(|f| f.breed == Breed::King)?;
        let Body::Man(h) = &f.body else { return None };
        let k = h.scale(&self.stage) * self.stage.rig(h.kind).head;
        Some((f.pos, h.joint(bone::HEAD) + Vec3::Y * 0.125 * k, k))
    }

    /// The king has called the spark to him, and it has come: where it is.
    pub fn called(&self) -> Option<Vec3> {
        let t = self.talk.as_ref().filter(|t| t.block == "king_bye" && (t.who == "aldovic" || t.text.starts_with("Little light")))?;
        let (_, eyes, _) = self.opposite(t.with)?;
        let d = flat(self.hero.pos - eyes).normalize_or(Vec3::Z);
        let r = Vec3::new(d.z, 0.0, -d.x) * t.side;
        Some(eyes + d * 0.80 + r * 0.16 + Vec3::Y * 0.06)
    }

    /// Whom the hero looks at while he listens: the spark for a moment, else whoever is there.
    pub fn partner(&self) -> Option<Vec3> {
        let t = self.talk.as_ref()?;
        let other = self.opposite(t.with).map(|o| o.1);
        if t.who == "aldovic" && (t.t < 1.4 || other.is_none()) {
            return Some(self.aldovic.pos);
        }
        other
    }

    /// Follows the eyes of both, `k` of the way there.
    fn meet_eyes(&mut self, k: f32) {
        let Some(with) = self.talk.as_ref().map(|t| t.with) else { return };
        let at = self.talk.as_ref().and_then(|t| t.back).map_or(self.hero.pos, |b| b.0);
        let hero = at.with_y(self.hero.body.joint(bone::HEAD).y + 0.125);
        let other = self.opposite(with);
        let t = self.talk.as_mut().unwrap();
        t.eyes[0] = t.eyes[0].lerp(hero, k);
        if let Some((pos, eyes, big)) = other {
            t.eyes[1] = t.eyes[1].lerp(pos.with_y(eyes.y), k);
            t.big = big;
        }
    }

    /// Whichever side has more room for a camera.
    fn take_side(&mut self) {
        let Some(t) = &self.talk else { return };
        if self.opposite(t.with).is_none() {
            return;
        }
        let room = |side: f32| {
            [(Shot::Two, 1.0), (Shot::Over, 1.5), (Shot::Single, 1.5), (Shot::Hero, 1.0), (Shot::Aldovic, 1.0)].iter().map(|(s, w)| self.room(t, *s, side) * w).sum::<f32>()
        };
        let side = if room(-1.0) > room(1.0) + 0.05 { -1.0 } else { 1.0 };
        self.talk.as_mut().unwrap().side = side;
    }

    /// Whoever speaks next is the one he looks at, if there are more than two of them.
    fn turn_to_speaker(&mut self) {
        let Some(t) = &self.talk else { return };
        let who = if t.who == "sword" { "noriko" } else { t.who };
        let Some(now) = t.with.filter(|_| !matches!(who, "aldovic" | "hero" | "")) else { return };
        let hero = self.hero.pos;
        if self.folk[now].key() == who {
            return;
        }
        let Some(i) = self.folk.iter().position(|f| f.key() == who && !f.hidden && f.pos.distance(hero) < 14.0) else { return };
        self.folk[i].turn_to = Some(hero);
        self.hero.yaw = dir_yaw(flat(self.folk[i].pos - hero));
        let t = self.talk.as_mut().unwrap();
        t.with = Some(i);
        t.last = Shot::Two;
        self.meet_eyes(1.0);
        self.take_side();
    }

    /// Somebody is introduced: the next few seconds belong to them.
    pub fn introduce(&mut self, secs: f32) {
        if let Some(t) = &mut self.talk {
            t.wait = secs;
        }
        self.cut_to(Shot::Intro);
    }

    /// How much of a shot's way from the face to the lens is free.
    fn room(&self, t: &Talk, shot: Shot, side: f32) -> f32 {
        let (face, s) = self.set_up(t, shot, side);
        if self.in_truck(s.eye) {
            return 0.0;
        }
        let free = self.world.clear(face, s.eye, 0.16);
        // A pole before a face is as bad as a wall.
        let seen = match shot {
            Shot::Two => t.eyes.iter().all(|e| self.world.sees(*e, s.eye) && self.world.sees(*e - Vec3::Y * 0.5, s.eye)),
            Shot::Over => self.world.sees(t.eyes[1], s.eye),
            _ => self.world.sees(face, s.eye),
        };
        if seen { free } else { free * 0.5 }
    }

    /// A new line: from where do we watch it?
    fn film_line(&mut self) {
        // Something is being shown, and stays in the picture for one line.
        if self.story.past.as_mut().is_some_and(|p| p.shows()) {
            let t = self.talk.as_mut().unwrap();
            t.cuts += 1;
            t.since = 0.0;
            return;
        }
        let Some(t) = &self.talk else { return };
        let alone = self.opposite(t.with).is_none();
        let m = &t.mood;
        let strong = t.played && (m.brow.abs() > 0.78 || m.gloom > 0.6 || m.shrink > 0.3 || m.gape > 0.4);
        let shot = if self.called().is_some() {
            if t.shot == Shot::Near {
                return;
            }
            Shot::Near
        } else if t.cuts == 0 && !alone && t.with.is_none() {
            // The first thing one sees of him is his face.
            Shot::Close
        } else if t.who == "sword" {
            Shot::Blade
        } else if t.cuts == 0 && t.with.is_some_and(|i| self.folk[i].habit == super::folk::Habit::Kneel) {
            // Whoever is on the ground is what everybody is looking at.
            Shot::Intro
        } else if t.who == "aldovic" || alone {
            if t.shot == Shot::Aldovic { Shot::Whisper } else { Shot::Aldovic }
        } else if t.cuts == 0 && t.with.is_some() {
            Shot::Two
        } else if strong && t.last != Shot::Close {
            Shot::Close
        } else if t.last == Shot::Over {
            Shot::Single
        } else {
            Shot::Over
        };
        self.cut_to(shot);
    }

    fn cut_to(&mut self, shot: Shot) {
        let Some(t) = &self.talk else { return };
        // Without room for a wide one, a close one.
        let shot = match shot {
            Shot::Two if flat(t.eyes[1] - t.eyes[0]).length() > 4.6 || self.room(t, shot, t.side) < 0.80 => Shot::Over,
            Shot::Over if self.room(t, shot, t.side) < 0.60 => Shot::Single,
            s => s,
        };
        let t = self.talk.as_mut().unwrap();
        t.shot = shot;
        t.since = 0.0;
        t.cuts += 1;
        if !matches!(shot, Shot::Hero | Shot::Aldovic | Shot::Whisper) {
            t.last = shot;
        }
        self.meet_eyes(1.0);
    }

    /// Cuts within a line.
    fn film(&mut self, real: f32) {
        let Some(t) = &mut self.talk else { return };
        t.since += real;
        let opposite = !matches!(t.who, "aldovic" | "hero" | "");
        if t.wait > 0.0 {
            // Something is being done: from further away.
            if !matches!(t.shot, Shot::Two | Shot::Intro) && t.with.is_some() && self.story.assay <= 0.0 {
                self.cut_to(Shot::Two);
            }
        } else if t.shot == Shot::Two && opposite && t.since > 1.5 {
            self.cut_to(Shot::Over);
        } else if opposite && !t.picks.is_empty() && t.done() && t.shot != Shot::Hero && t.since > 0.9 {
            // A question has been put. What does he say?
            if t.t > t.text.chars().count() as f32 / SPEED + 0.7 {
                let n = t.n as usize;
                self.cut_to(Shot::Hero);
                if self.hero.act == Act::Free {
                    self.hero.body.cross(0.3);
                    self.hero.say = Some(Say::new([Gesture::Chin, Gesture::Tilt, Gesture::Neck][n % 3], 3.2));
                }
            }
        }
    }

    /// Whose face a shot is about, and where the camera stands for it.
    fn set_up(&self, t: &Talk, shot: Shot, side: f32) -> (Vec3, Stand) {
        let [h, o] = t.eyes;
        let up = Vec3::Y;
        let stand = |eye: Vec3, look: Vec3, fov: f32| Stand { eye, look, fov, ease: if t.cuts <= 1 && self.story.beat != Beat::End { 0.6 } else { 0.0 } };
        let k = t.big;
        let slow = smoothstep(0.0, 6.0, t.since);
        let gap = flat(o - h);
        if self.opposite(t.with).is_none() {
            // Only the two of us.
            let (f, r) = (yaw_dir(self.hero.yaw), yaw_dir(self.hero.yaw - PI * 0.5));
            return (h, match shot {
                Shot::Whisper => stand(h + f * 1.15 - r * (1.05 - 0.10 * slow) + up * 0.06, h - up * 0.03 - r * 0.16, 0.50),
                _ => stand(h + f * 1.75 + r * (0.80 - 0.25 * slow) - up * 0.08, h - up * 0.07 - r * 0.10, 0.60),
            });
        }
        let d = gap.normalize_or(Vec3::NEG_Z);
        let r = Vec3::new(-d.z, 0.0, d.x) * side;
        match shot {
            Shot::Two => {
                let mid = (h + o) * 0.5;
                let back = 2.45 + 0.30 * gap.length() - 0.16 * slow;
                (mid, stand(mid + r * back - d * 0.95 + up * 0.04, mid - up * 0.20, 0.52))
            }
            Shot::Over => {
                let short = (h.y - o.y).clamp(0.0, 0.6);
                let mut eye = h - d * 0.62 + r * (0.56 + 0.20 * short + 0.04 * slow) + up * 0.02;
                eye.y = eye.y.min(o.y + 0.52);
                let far = eye.distance(o);
                (h, stand(eye, o - r * 0.22 * k - up * 0.16 * k, (2.0 * (0.50 * k / far).atan()).clamp(0.30, 0.66)))
            }
            Shot::Close => (o, stand(o - d * 1.42 * k + r * 0.58 * k - up * 0.02, o - up * 0.055 * k + r * 0.02, 0.43 * (1.0 - 0.08 * smoothstep(0.0, 2.8, t.since)))),
            Shot::Hero => (h, stand(h + d * 1.36 + r * 0.66 - up * 0.02, h - up * 0.13, 0.58 - 0.02 * slow)),
            Shot::Aldovic => {
                // Past whoever is listening, unless that is a king.
                let near = (gap.length() + 0.10).min(1.95);
                (h, stand(h + d * near + r * 0.80 + up * 0.05, h - up * 0.10 + r * 0.03, 0.47 - 0.015 * slow))
            }
            Shot::Near => (o, stand(o - d * 1.75 + r * 1.70 - up * 0.02, o - d * 0.34 + r * 0.02 - up * 0.10 * k, 0.60 - 0.04 * slow)),
            Shot::Whisper => (h, stand(h + d * 1.15 - r * 0.42 + up * 0.03, h - up * 0.08, 0.56 - 0.02 * slow)),
            Shot::Blade => {
                // Its own face is the stone in the guard; hers is above it.
                let g = self.holy().unwrap_or(o - up * 0.8);
                let out = flat(g - o).normalize_or(-d);
                let eye = g + (out - d * 0.4).normalize() * (1.02 - 0.06 * slow) - up * 0.10;
                (g, stand(eye, g.lerp(o, 0.36), 0.86))
            }
            Shot::Intro => (o, stand(o - d * (2.15 - 0.10 * slow) * k + r * 0.62 * k - up * 0.66 * k, o - up * 0.27 * k + r * 0.05, 0.62)),
            _ => {
                // Whoever has much to say is worth a long look.
                let long = smoothstep(90.0, 150.0, t.text.len() as f32) * smoothstep(0.0, 7.5, t.since);
                (o, stand(o - d * 1.32 * k + r * (0.70 - 0.05 * slow) * k - up * 0.02, o - up * lerp(0.135, 0.07, long) * k, 0.60 * (1.0 - 0.27 * long)))
            }
        }
    }

    pub fn talk_stand(&self, t: &Talk) -> Stand {
        let (face, mut s) = self.parcel_stand(t).unwrap_or_else(|| self.set_up(t, t.shot, t.side));
        // Something in the way: closer, with a wider lens, so that the face stays as big as it was.
        let free = self.world.clear(face, s.eye, 0.16);
        if free < 1.0 {
            let k = (free - 0.04).max(0.30);
            s.eye = face.lerp(s.eye, k);
            s.fov = (2.0 * ((s.fov * 0.5).tan() / k).atan()).min(1.0);
        }
        s
    }

    /// Where the lens is sharp in a conversation. See [`crate::scene::Env::lens`].
    pub fn lens(&self, s: Option<&Stand>) -> Vec4 {
        if let (Some(c), Some(s)) = (&self.story.cine, s) {
            // From up there one wants to see all of it.
            if c.name == "sky" && c.t < 3.1 {
                return Vec4::ZERO;
            }
            return self.gaze_of(c.on()).map_or(Vec4::ZERO, |e| Vec4::new(s.eye.distance(e), 0.0085, 0.30, 1.0));
        }
        if let (Some(l), true) = (s.and_then(|s| self.stall_lens(s.eye)), self.talk.is_none()) {
            return l;
        }
        let (Some(t), Some(s)) = (&self.talk, s) else { return Vec4::ZERO };
        if self.title_on || self.story.assay > 0.0 {
            return Vec4::ZERO;
        }
        if self.hero.act == Act::Lie {
            return Vec4::new(s.eye.distance(self.hero.body.joint(bone::HEAD)), 0.0045, 0.30, 1.0);
        }
        if let Some(p) = self.parcel_at() {
            return Vec4::new(s.eye.distance(p.lerp(t.eyes[0], 0.5)), 0.0022, 0.32, 1.0);
        }
        let (at, k) = match t.shot {
            Shot::Two => ((t.eyes[0] + t.eyes[1]) * 0.5, 0.0030),
            Shot::Over => (t.eyes[1], 0.0070),
            Shot::Single => (t.eyes[1], 0.0060),
            Shot::Close => (t.eyes[1], 0.0085),
            Shot::Hero => (t.eyes[0], 0.0060),
            Shot::Aldovic => (t.eyes[0], 0.0050),
            Shot::Whisper => (t.eyes[0], 0.0070),
            Shot::Near => (t.eyes[1], 0.0040),
            Shot::Blade => (t.eyes[1], 0.0016),
            Shot::Intro => (t.eyes[1], 0.0045),
        };
        Vec4::new(s.eye.distance(at), k, 0.32, 1.0)
    }

    /// Hands for the words, and something for those who listen.
    fn act_line(&mut self, face: Option<&'static str>) {
        let Some(t) = &self.talk else { return };
        let (who, n, with) = (t.who, t.n, t.with);
        let letters = t.text.chars().count();
        let secs = letters as f32 / SPEED;
        let asks = t.text.ends_with('?');
        let mut what = match face {
            Some(f) => Gesture::with(f, n),
            None if asks => [Gesture::Tilt, Gesture::Open][n as usize % 2],
            None => [Gesture::Open, Gesture::Nod, Gesture::Both][n as usize % 3],
        };
        if letters < 34 {
            what = what.brief();
        }
        if let Some(f) = with.map(|i| &mut self.folk[i]) {
            if who == "sword" {
                // She would like to be somewhere else.
                f.gesture(Say::new([Gesture::Droop, Gesture::Tilt, Gesture::Neck][n as usize % 3], secs + 0.6));
            } else if who == f.key() {
                f.gesture(Say::new(what, secs + 0.9));
            } else if n % 2 == 0 {
                f.gesture(Say::new(if asks { Gesture::Tilt } else { Gesture::Nod }, 1.2));
            }
        }
        // The hero listens with his whole face.
        if self.hero.act != Act::Free {
            return;
        }
        let over = self.talk.as_ref().is_some_and(|t| t.shot == Shot::Over);
        let mut own = if who == "hero" {
            if asks { Gesture::Open } else { what }
        } else if who == "aldovic" {
            [Gesture::Tilt, Gesture::Nod][n as usize % 2]
        } else {
            match face {
                Some("shock" | "scared" | "angry") => Gesture::Recoil,
                Some("sad" | "gloom" | "touched") => Gesture::Droop,
                Some("puzzled" | "wary" | "flat") => Gesture::Neck,
                _ if asks => Gesture::Tilt,
                _ => Gesture::Nod,
            }
        };
        if over {
            // No hands before the lens.
            own = own.brief();
        }
        if n > 1 {
            self.hero.body.cross(0.25);
            self.hero.say = Some(Say::new(own, 1.6));
        }
    }
}

impl super::folk::Folk {
    /// The hand that has nothing to hold, and whether the other one is free as well.
    pub fn free_hand(&self) -> (usize, bool) {
        match self.who {
            Who::Dagna | Who::Tobb | Who::Pip => (L, false),
            Who::Mikka => (L, true),
            Who::Noriko if self.body.gear.is_some() => (L, false),
            _ => (R, true),
        }
    }
    pub fn gesture(&mut self, s: Say) {
        self.body.cross(0.25);
        self.say = Some(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_road_leads_somewhere() {
        let s = script();
        let mut used: HashSet<&str> = HashSet::new();
        for (label, block) in &s.blocks {
            assert!(!block.is_empty(), "{label} is empty");
            for step in block {
                for c in &step.cond {
                    let c = c.trim_start_matches('!');
                    if let Some((kind, b)) = c.split_once(':') {
                        if kind == "parcel" {
                            assert!(["shaken", "cat", "growls", "hums"].contains(&b), "{label}: {c}");
                            continue;
                        }
                        if kind == "other" {
                            assert!(crate::game::others::ASKS.contains(&b), "{label}: {c}");
                            continue;
                        }
                        assert!(["beat", "before", "after"].contains(&kind), "{label}: {c}");
                        assert!(Beat::from_key(b).is_some(), "{label}: no beat {b}");
                    }
                }
                match &step.line {
                    Line::Say(w, _, t) => {
                        assert_ne!(name_of(w), "?", "{label}: who is {w}?");
                        assert!(t.len() < 260, "{label}: too long for one window: {t}");
                    }
                    Line::Pick(_, to) | Line::Goto(to) => {
                        assert!(s.blocks.contains_key(to), "{label} leads to {to}");
                        used.insert(to);
                    }
                    Line::Any(list) => {
                        assert!(list.len() > 1);
                        for to in list {
                            assert!(s.blocks.contains_key(to), "{label} leads to {to}");
                            used.insert(to);
                        }
                    }
                    Line::Do(e) => assert!(crate::game::story::known_effect(e), "{label}: unknown effect {e}"),
                }
            }
        }
        // Everything is either led to or started by the game.
        let roots = ["delivery", "desk", "wake", "tobb", "maren", "dagna", "sylwen", "mikka", "pip", "bram", "farmer", "weaver", "elder", "potter", "plate", "tablet1", "tablet2", "tablet3", "ask", "king_end", "after", "parcel", "survey", "souta", "souta_done", "noriko", "duel_won", "duel_lost", "idris", "collector", "collected", "support", "boulder"];
        for l in s.blocks.keys() {
            assert!(used.contains(l) || roots.contains(l), "nobody ever gets to {l}");
        }
    }
}
