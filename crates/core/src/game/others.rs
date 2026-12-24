//! The others. He is not the only one who crossed a road on a rainy evening: before him came the
//! customers who took what was on the shelves. One cannot switch off his infinite mana, one is
//! dragged about by a holy sword, and one has had today eleven times already. And one stood right
//! behind him in the queue, and never got anything at all.

use super::data::*;
use super::fate::{along, length, open, FATE};
use super::folk::{Folk, Habit};
use super::foe::{Body, State};
use super::hero::Act;
use super::resonance::FOLK;
use super::story::{cue, Beat, Cine, Take};
use super::{By, Game, Hit, Note};
use crate::anim::Move;
use crate::cast::{Gear, Who};
use crate::doll::{Look, Mood};
use crate::fx::{Elem, EMBER, SYSTEM};
use crate::math::*;
use crate::scene::{mark, DrawList, Inst, Light};
use crate::terrain::place;
use crate::world::{in_crypt, World};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum One {
    Souta,
    Noriko,
    Idris,
    Collector,
}
use One::*;

pub const ONES: [One; 4] = [Souta, Noriko, Idris, Collector];

/// What the script may ask about them (`[other:along]`).
pub const ASKS: [&str; 9] = ["along", "alone", "strong", "busy", "cursed", "ordered", "evening", "died", "far"];
/// And what it may make them do (`! other gift`).
pub const DOES: [&str; 13] = ["intro", "leak", "gift", "practice", "duel", "along", "home", "look", "night", "dawn", "uncurse", "order", "snacks"];

/// How fast they go when nobody is in a hurry.
const PACE: f32 = 1.25;
/// Slimes that lightning has to find, and the seconds it has for that.
const TARGETS: u32 = 8;
const LESSON: f32 = 80.0;
/// Below this share of its strength the sword admits it, and the Collector has had enough.
pub const YIELDS: f32 = 0.08;
/// Where he borrows somebody's magic, and where he borrows somebody.
const BORROWS: f32 = 0.64;
const TAKES: f32 = 0.36;

impl One {
    pub fn who(self) -> Who {
        [Who::Souta, Who::Noriko, Who::Idris, Who::Collector][self as usize]
    }
    pub fn key(self) -> &'static str {
        ["souta", "noriko", "idris", "collector"][self as usize]
    }
    pub fn from_key(k: &str) -> Option<One> {
        ONES.into_iter().find(|o| o.key() == k)
    }
    fn of(who: Who) -> Option<One> {
        ONES.into_iter().find(|o| o.who() == who)
    }
    /// The story remembers under this name that they have met.
    pub fn flag(self) -> &'static str {
        ["met souta", "met noriko", "met idris", "met collector"][self as usize]
    }
    /// What he calls them until he knows better.
    fn stranger(self) -> &'static str {
        ["Boy under a hat", "Woman behind a sword", "Somebody, waiting", "Somebody in a mask"][self as usize]
    }
    /// What they took at the Desk, and what it said underneath.
    fn skill(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Souta => ("Souta", "Infinite Mana. Cannot be switched off.", "S"),
            Noriko => ("Noriko", "The Holy Sword. Will not let go of her.", "S"),
            Idris => ("Idris", "Start Over. Out for repair.", "S"),
            Collector => ("The Collector", "No skill. Only a number.", "?"),
        }
    }
    /// Which road is theirs, and which part of it, in metres.
    fn beat(self) -> (usize, f32, f32) {
        match self {
            Souta => (0, 60.0, 350.0),
            Noriko => (1, 74.0, 276.0),
            _ => (0, 90.0, 340.0),
        }
    }
}

/// Somebody on a road.
#[derive(Clone, Copy)]
struct Walker {
    road: usize,
    at: f32,
    dir: f32,
    /// How long he has been standing there with them, and how long they have had enough of that.
    stood: f32,
    off: f32,
    /// Has said hello, and been pointed out by Aldovic.
    called: bool,
    shown: bool,
    /// Seconds until the next thing goes wrong.
    next: f32,
    /// Sits with the others in the square, because it is evening.
    there: bool,
}

/// Something that somebody of them has started with him.
pub enum Task {
    /// Lightning, and where it is needed.
    Lesson { ids: Vec<u32>, hits: u32, left: f32, aim: f32, more: f32, bolts: Vec<(Vec3, f32)> },
    /// With a sword that has asked for it.
    Duel { id: u32, t: f32, chat: f32 },
    /// With the one who was next.
    Night { id: u32, t: f32, chat: f32, had: f32 },
}

pub struct Others {
    roads: Vec<Vec<Vec3>>,
    walk: [Walker; 4],
    /// Who is on the way to him without his knowing them.
    pub coming: Option<One>,
    /// Seconds of peace, and seconds since he last got to know somebody.
    calm: f32,
    since: f32,
    /// Who walks with him, what they are doing about whom, and since when.
    pub along: Option<One>,
    help: (f32, Option<u32>, bool),
    chat: f32,
    pub task: Option<Task>,
    /// Agreed on in a conversation; happens so many seconds after it.
    later: Option<(f32, &'static str)>,
    /// Lost to somebody who did not want to hurt him.
    lost: bool,
    lasted: f32,
    /// Aldovic is in somebody else's pocket, and how grey the world has become over it.
    pub taken: bool,
    grey: f32,
    /// How often he has died, how many days that took, and on which of them the watch last helped.
    pub deaths: u32,
    day: u32,
    hour: f32,
    watch: u32,
    /// Somebody at the counter has promised a parcel.
    pub ordered: bool,
    /// The sword stands in the ground and sulks: where, how it is turned, and for how much longer.
    stuck: Option<(Vec3, f32, f32)>,
}

/// How high the grip of the sword is when its point is in the ground.
const PLANTED: f32 = 1.06;

/// The nearest place on a line: how many metres along it, and how far away.
fn nearest(line: &[Vec3], p: Vec3) -> (f32, f32) {
    let (mut best, mut at) = ((0.0, f32::MAX), 0.0);
    for w in line.windows(2) {
        let d = flat(w[1] - w[0]);
        let l = d.length().max(1e-3);
        let k = saturate(flat(p - w[0]).dot(d) / (l * l));
        let off = flat(w[0] + d * k - p).length();
        if off < best.1 {
            best = (at + k * l, off);
        }
        at += w[0].distance(w[1]);
    }
    best
}

impl Others {
    pub fn new(w: &World) -> Others {
        // Close enough together that nobody walks through a hill or under a bridge.
        let roads = crate::terrain::paths()
            .into_iter()
            .map(|p| {
                let mut out = vec![];
                for k in p.pts.windows(2) {
                    let n = (k[0].distance(k[1]) / 4.0).ceil().max(1.0) as usize;
                    out.extend((0..n).map(|i| k[0].lerp(k[1], i as f32 / n as f32)));
                }
                out.extend(p.pts.last());
                out.into_iter().map(|q: Vec2| Vec3::new(q.x, w.floor(Vec3::new(q.x, w.terrain.height(q.x, q.y) + 4.0, q.y)), q.y)).collect()
            })
            .collect();
        let mut o = Others {
            roads,
            walk: ONES.map(|o| {
                let (road, from, to) = o.beat();
                Walker { road, at: lerp(from, to, 0.6), dir: -1.0, stood: 0.0, off: 0.0, called: false, shown: false, next: 4.0, there: false }
            }),
            coming: None,
            calm: 0.0,
            since: 0.0,
            along: None,
            help: (0.0, None, false),
            chat: 0.0,
            task: None,
            later: None,
            lost: false,
            lasted: 0.0,
            taken: false,
            grey: 0.0,
            deaths: 0,
            day: 1,
            hour: 0.0,
            watch: 0,
            ordered: false,
            stuck: None,
        };
        o.forget();
        o
    }

    /// Somebody else's story begins.
    pub fn forget(&mut self) {
        self.lift();
        (self.along, self.ordered) = (None, false);
        for w in &mut self.walk {
            w.there = false;
        }
        (self.deaths, self.day, self.watch, self.hour) = (0, 1, 0, 0.0);
        self.since = 60.0;
    }
    /// Whatever was going on is not any more.
    pub fn lift(&mut self) {
        (self.coming, self.task, self.later) = (None, None, None);
        (self.lost, self.taken, self.calm, self.grey) = (false, false, 0.0, 0.0);
        self.help = (0.0, None, false);
        self.stuck = None;
    }

    pub fn store(&self) -> String {
        format!("{} {} {} {} {}", self.deaths, self.day, self.watch, self.ordered as u32, self.along.map_or("-", |o| o.key()))
    }
    pub fn restore(&mut self, text: &str) {
        let mut it = text.split_whitespace();
        let mut n = |or: u32| it.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(or).min(999_999);
        (self.deaths, self.day, self.watch, self.ordered) = (n(0), n(1).max(1), n(0), n(0) > 0);
        self.along = it.next().and_then(One::from_key).filter(|o| matches!(o, Souta | Noriko));
    }

    fn walker(&mut self, o: One) -> &mut Walker {
        &mut self.walk[o as usize]
    }
    /// A sword has been drawn on him.
    pub fn duel(&self) -> bool {
        matches!(self.task, Some(Task::Duel { .. }))
    }
    pub fn night(&self) -> bool {
        matches!(self.task, Some(Task::Night { .. }))
    }
    /// How far the colour has gone out of everything.
    pub fn grey(&self) -> f32 {
        smoothstep(0.0, 1.0, self.grey)
    }
}

// ---------------------------------------------------------------- Asking and answering

impl Game {
    /// Where somebody of them is among the people.
    pub fn other(&self, o: One) -> Option<usize> {
        self.folk.iter().position(|f| f.who == o.who())
    }
    /// What to call somebody whom he may not have met yet.
    pub fn name_here(&self, i: usize) -> &'static str {
        let f = &self.folk[i];
        match One::of(f.who) {
            Some(o) if !self.story.has(o.flag()) => o.stranger(),
            _ => super::talk::name_of(f.key()),
        }
    }
    /// The one he is talking to.
    fn talks_with(&self) -> Option<One> {
        self.talk.as_ref().and_then(|t| t.with).and_then(|i| One::of(self.folk[i].who))
    }

    pub fn other_is(&self, what: &str) -> bool {
        let o = &self.others;
        match what {
            "along" => o.along.is_some() && o.along == self.talks_with(),
            "alone" => o.along.is_none(),
            "strong" => self.sheet.lvl >= 5,
            "busy" => o.task.is_some() || self.fate.event().is_some() || self.danger(),
            "cursed" => self.fate.curses() > 0,
            "ordered" => o.ordered,
            // Everybody has come.
            "evening" => ONES.iter().all(|x| o.walk[*x as usize].there || o.along == Some(*x)),
            "died" => o.deaths > 0,
            // Too far from the village for a parcel to miss it.
            "far" => xz(self.hero.pos).distance(place::VILLAGE) > 66.0,
            _ => false,
        }
    }

    /// Numbers that only some of them know.
    pub fn fill_others(&self, text: String) -> String {
        if !text.contains('{') {
            return text;
        }
        let o = &self.others;
        text.replace("{gold}", &self.sheet.gold.to_string())
            .replace("{lvl}", &self.sheet.lvl.to_string())
            .replace("{opened}", &self.fate.opened.to_string())
            .replace("{broken}", &self.fate.broken.to_string())
            .replace("{kills}", &self.sheet.kills.iter().sum::<u32>().to_string())
            .replace("{deaths}", &o.deaths.to_string())
            .replace("{day}", &o.day.to_string())
            .replace("{lasted}", &format!("{:.0}", o.lasted.max(1.0)))
    }

    /// What somebody does because of what was said.
    pub fn other_does(&mut self, what: &'static str) {
        let (verb, arg) = what.split_once(' ').unwrap_or((what, ""));
        match verb {
            "intro" => {
                let Some(o) = One::from_key(arg) else { return };
                self.story.set(o.flag());
                if o != Collector {
                    self.others.coming = None;
                    (self.others.since, self.others.calm) = (0.0, 0.0);
                    let w = self.others.walker(o);
                    (w.called, w.stood) = (true, 0.0);
                }
                let (name, sub, rank) = o.skill();
                self.emit(|j| {
                    j.str("e", "boss").str("n", name).str("s", sub).str("r", rank).num("d", 3.0).str("k", "person");
                });
                self.fx.ui("intro");
                self.introduce(3.0);
            }
            "leak" => {
                if let Some(i) = self.other(Souta) {
                    let (p, hero) = (self.folk[i].pos, self.hero.pos);
                    let d = flat(p - hero).normalize_or(Vec3::Z);
                    let q = self.on_ground(p + d * 3.4 + Vec3::new(-d.z, 0.0, d.x) * 1.8);
                    self.goes_off(q, 1.7);
                    self.folk[i].does(&self.stage, Move::Flinch);
                }
                if let Some(t) = &mut self.talk {
                    t.wait = 1.1;
                }
            }
            "look" => {
                // He has seen it before.
                for p in &mut self.fate.parcels {
                    p.shaken = true;
                }
                self.fx.ui("scan");
            }
            "uncurse" => {
                self.sheet.gold = self.sheet.gold.saturating_sub(40);
                self.fx.ui("coin");
                self.take_back();
            }
            "order" => {
                self.sheet.gold = self.sheet.gold.saturating_sub(60);
                self.fx.ui("coin");
                self.others.ordered = true;
            }
            "snacks" => {
                self.rest();
                self.fx.ui("heal");
                self.title("Support Group");
            }
            "home" => self.goes_home(),
            // The rest needs the conversation out of the way.
            _ => self.others.later = Some((if verb == "dawn" { 0.0 } else { 0.35 }, what)),
        }
    }

    fn goes_home(&mut self) {
        if let Some(o) = self.others.along.take() {
            let w = self.others.walker(o);
            (w.stood, w.off) = (0.0, 25.0);
            if let Some(i) = self.other(o) {
                let p = self.folk[i].pos;
                self.back_to_road(o, p);
            }
        }
    }
    /// Picks up the road again where it is nearest, if that is on theirs.
    fn back_to_road(&mut self, o: One, p: Vec3) {
        let (road, from, to) = o.beat();
        let (at, _) = nearest(&self.others.roads[road], p);
        let w = self.others.walker(o);
        (w.road, w.at) = (road, at.clamp(from, to));
    }

    fn does_later(&mut self, what: &'static str) {
        let (verb, _) = what.split_once(' ').unwrap_or((what, ""));
        match verb {
            "gift" => {
                let at = self.hero.pos;
                self.begin_lot(super::fate::Lot::Mana, at);
            }
            "practice" => self.begin_lesson(),
            "duel" => self.begin_duel(),
            "night" => self.begin_night(),
            "dawn" => self.fade(1.4, false, |g| g.new_morning()),
            "along" => {
                // `with` is gone by now, so the word says who.
                let o = what.split_once(' ').and_then(|x| One::from_key(x.1));
                if let Some(o) = o {
                    self.goes_home();
                    if o == Noriko {
                        self.takes_it_up();
                    }
                    self.others.along = Some(o);
                    self.others.walker(o).there = false;
                    if let Some(i) = self.other(o) {
                        self.folk[i].habit = Habit::Road;
                    }
                    self.others.help = (1.5, None, false);
                    self.others.chat = 12.0;
                    self.toast("person", &format!("{} is coming along", o.skill().0), "Talk again to part ways");
                    self.fx.ui("quest");
                }
            }
            "won" => self.starts_talking("duel_won", Noriko),
            "lost" => self.starts_talking("duel_lost", Noriko),
            "taught" if self.story.has("souta paid") => self.calls_out(Souta, "Eight again! That's not luck any more, is it?"),
            "taught" => self.starts_talking("souta_done", Souta),
            "over" => self.starts_talking("collected", Collector),
            _ => {}
        }
    }

    /// Somebody begins to talk to him, wherever he is.
    fn starts_talking(&mut self, label: &'static str, o: One) {
        let Some(i) = self.other(o) else { return };
        let (hero, p) = (self.hero.pos, self.folk[i].pos);
        if flat(p - hero).length() > 5.0 {
            // They have come over while nobody was looking.
            let q = self.on_ground(hero + flat(p - hero).normalize_or(Vec3::Z) * 2.4);
            self.folk[i].settle(&self.stage, q, dir_yaw(flat(hero - q)));
        }
        self.begin_talk(label, Some(i));
    }

    fn on_ground(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x, self.world.floor(Vec3::new(p.x, p.y.max(self.world.terrain.height(p.x, p.z)) + 1.6, p.z)), p.z)
    }

    /// Something said out loud, over the head of whoever says it.
    pub fn calls_out(&mut self, o: One, text: &str) {
        let Some(i) = self.other(o) else { return };
        let p = if self.folk[i].hidden { self.stand_in().map(|k| self.foes[k].head()) } else { Some(self.folk_head(i) + Vec3::Y * 0.42) };
        let Some(p) = p else { return };
        if p.distance(self.cam.view.pos) < 46.0 {
            self.fx.pop(p, text, "voice");
            self.fx.sound(if o == Collector { "talk_mask" } else if o == Souta { "talk_high" } else { "talk_mid" }, p, 0.9);
        }
    }
    /// The sword does not have an inside voice.
    pub fn sword_says(&mut self, text: &str) {
        let Some(p) = self.holy() else { return };
        if p.distance(self.cam.view.pos) < 46.0 {
            self.fx.pop(p + Vec3::Y * 0.25, text, "sword");
            self.fx.sound("talk_sword", p, 0.9);
        }
    }
    /// Whoever fights in the name of one of them.
    fn stand_in(&self) -> Option<usize> {
        let (Some(Task::Duel { id, .. }) | Some(Task::Night { id, .. })) = &self.others.task else { return None };
        self.foes.iter().position(|f| f.id == *id)
    }

    /// Everything they started is over, without anybody having won.
    pub fn void_others(&mut self) {
        if self.others.task.is_some() {
            self.slip_off(false);
        }
        let ids: Vec<u32> = match self.others.task.take() {
            Some(Task::Lesson { ids, .. }) => ids,
            Some(Task::Duel { id, .. } | Task::Night { id, .. }) => vec![id],
            None => vec![],
        };
        if std::mem::take(&mut self.others.taken) {
            self.emit(|j| {
                j.str("e", "taken").yes("on", false);
            });
        }
        if !ids.is_empty() {
            self.arena = None;
        }
        self.foes.retain(|f| !ids.contains(&f.id));
        self.others_whole();
        self.others.lift();
    }
    /// Everybody has what belongs to them.
    pub fn others_whole(&mut self) {
        for f in &mut self.folk {
            f.hidden = false;
            if f.who == Who::Noriko {
                f.body.gear = Some(Gear::Holy);
            }
        }
    }

    // ------------------------------------------------------------ A sword of its own mind

    /// Where the stone in its guard is, whoever or whatever holds it.
    pub fn holy(&self) -> Option<Vec3> {
        if let Some((p, _, _)) = self.others.stuck {
            return Some(p + Vec3::Y * (PLANTED - 0.27));
        }
        let i = self.other(Noriko)?;
        match self.stand_in().map(|k| &self.foes[k]) {
            Some(f) if self.folk[i].hidden => match &f.body {
                Body::Man(h) => Some(h.blade(&self.stage).0),
                _ => Some(f.center()),
            },
            _ => Some(self.folk[i].body.blade(&self.stage).0),
        }
    }
    /// It lets go, and does not want to be looked at.
    fn plant(&mut self, i: usize, side: f32, secs: f32) {
        let f = &mut self.folk[i];
        let d = yaw_dir(f.yaw);
        let (p, yaw) = (f.pos + Vec3::new(-d.z, 0.0, d.x) * side + d * 0.12, f.yaw + 0.55);
        f.body.gear = None;
        let p = self.on_ground(p);
        self.others.stuck = Some((p, yaw, secs));
    }
    /// And has thought better of it.
    fn takes_it_up(&mut self) {
        let Some((p, _, _)) = self.others.stuck.take() else { return };
        if let Some(i) = self.other(Noriko) {
            self.folk[i].body.gear = Some(Gear::Holy);
            self.fx.motes(p + Vec3::Y * 0.7, Vec3::new(2.6, 2.1, 1.0), 16, 0.4, 1.4);
        }
    }

    // ------------------------------------------------------------ What the page shows

    /// The slip for whatever has just begun: like those from parcels, but in somebody's handwriting.
    #[allow(clippy::too_many_arguments)]
    fn slip_on(&mut self, key: &str, name: &str, what: &str, but: &str, out: &str, why: &str, secs: f32, of: u32) {
        self.emit(|j| {
            j.str("e", "fate").str("k", "on").str("lot", key).str("t", name).str("s", "event").str("what", what).str("but", but).str("out", out).str("why", why);
            j.num("secs", secs).int("of", of).str("head", "Other customers");
        });
        self.fx.ui("eventful");
    }
    fn slip_off(&mut self, won: bool) {
        let (key, name) = match &self.others.task {
            Some(Task::Duel { .. }) => ("duel", "Trial by Sword"),
            Some(Task::Night { .. }) => ("queue", "Next, Please"),
            _ => ("lesson", "Target Practice"),
        };
        self.emit(|j| {
            j.str("e", "fate").str("k", "off").str("lot", key).str("t", name).str("s", "event").yes("won", won);
        });
    }
    /// The same as a line on the side, while it goes on.
    pub fn others_list(&self) -> Option<String> {
        let line = |key: &str, name: &str, out: &str, f: &dyn Fn(&mut super::json::J)| {
            super::json::object(|j| {
                j.str("k", key).str("t", name).str("s", "event").str("o", out);
                f(j);
            })
        };
        match &self.others.task {
            Some(Task::Lesson { hits, left, .. }) => Some(line("lesson", "Target Practice", "Lead them under his lightning", &|j| {
                j.int("sec", left.max(0.0).ceil() as u32).num("l", saturate(left / LESSON)).int("n", (*hits).min(TARGETS)).int("of", TARGETS);
            })),
            Some(Task::Duel { .. }) => Some(line("duel", "Trial by Sword", "Make it say sorry", &|_| {})),
            Some(Task::Night { .. }) => Some(line("queue", "Next, Please", if self.others.taken { "Make him drop it" } else { "See it through" }, &|_| {})),
            None => None,
        }
    }
    /// Those worth a mark on the map and the compass: whoever he knows, and whoever is about to
    /// change that.
    pub fn people_about(&self) -> impl Iterator<Item = (Vec3, &'static str, bool)> + '_ {
        self.folk.iter().enumerate().filter(|(_, f)| !f.hidden).filter_map(|(i, f)| {
            let o = One::of(f.who)?;
            let known = self.story.has(o.flag());
            (known || self.others.walk[o as usize].shown).then(|| (f.pos, self.name_here(i), known))
        })
    }

    // ------------------------------------------------------------ Every step

    fn they_are_about(&self) -> bool {
        self.story.beat > Beat::Guild && !matches!(self.story.beat, Beat::King | Beat::Ask | Beat::Strike | Beat::End | Beat::Dawn) && self.story.past.is_none() && !self.title_on
    }

    pub fn step_others(&mut self, dt: f32) {
        let hour = self.hour;
        if hour < self.others.hour - 0.01 {
            self.others.day += 1;
        }
        self.others.hour = hour;
        self.others.grey = saturate(self.others.grey + dt * if self.others.taken { 1.6 } else { -1.1 });
        if !self.they_are_about() {
            if self.talk.is_none() {
                self.folk.retain(|f| One::of(f.who).is_none());
            }
            return;
        }
        if self.quiet() || self.hero.act == Act::Dead {
            return;
        }
        if let Some((t, what)) = self.others.later {
            self.others.later = if t > 0.0 { Some((t - dt, what)) } else { None };
            if t <= 0.0 {
                self.does_later(what);
                return;
            }
        }
        self.others.since += dt;
        self.take_their_places();
        if self.story.has("collected") {
            self.mind_the_counter();
        }
        self.next_one(dt);
        for o in [Souta, Noriko, Idris] {
            self.go_about(o, dt);
        }
        self.goes_wrong(dt);
        self.step_task(dt);
        self.next_in_line(dt);
        self.parcel_from_the_counter();
    }

    /// Everybody who should be somewhere is, and nobody else.
    fn take_their_places(&mut self) {
        for o in ONES {
            let want = self.others.coming == Some(o) || self.story.has(if o == Collector { "collected" } else { o.flag() });
            match (want, self.other(o)) {
                (true, None) => {
                    let (pos, yaw) = self.place_of(o);
                    let mut f = Folk::stranger(&self.stage, o.who(), pos, yaw);
                    f.habit = if o == Collector { Habit::Stand(&[Move::Bow]) } else { Habit::Road };
                    if o == Collector && !self.story.has("collected") {
                        f.body.mask = Some(Gear::Mask);
                    }
                    self.folk.push(f);
                }
                (false, Some(i)) => {
                    self.folk.remove(i);
                }
                _ => {}
            }
        }
        // They meet in the square, but nobody ever sees them arrive.
        let evening = self.story.has("collected") && (17.5..22.5).contains(&self.hour);
        for o in ONES {
            if self.others.walk[o as usize].there == evening || self.others.along == Some(o) || self.others.task.is_some() {
                continue;
            }
            let Some(i) = self.other(o) else { continue };
            let (p, yaw) = if evening { self.circle(o) } else { self.place_of(o) };
            if !self.unseen(self.folk[i].pos) || !self.unseen(p) {
                continue;
            }
            self.others.walker(o).there = evening;
            if o == Noriko {
                self.takes_it_up();
            }
            let f = &mut self.folk[i];
            f.settle(&self.stage, p, yaw);
            (f.way, f.heed) = (None, None);
            f.habit = match (o, evening) {
                (Noriko, true) => Habit::Sit,
                (Souta, true) => Habit::Stand(&[Move::Explain, Move::Cheer, Move::Shrug]),
                (Collector, _) => Habit::Stand(&[Move::Bow]),
                (Idris, true) => Habit::Stand(&[Move::Shrug, Move::Explain]),
                _ => Habit::Road,
            };
            if o == Noriko && evening {
                // It has a place of its own.
                self.plant(i, 1.05, f32::INFINITY);
            }
        }
    }
    /// Their places in the evening: a bench, and three who would rather stand round it.
    fn circle(&self, o: One) -> (Vec3, f32) {
        let (b, yaw) = self.bench(2);
        if o == Noriko {
            return (b, yaw);
        }
        let d = yaw_dir(yaw);
        let s = Vec3::new(-d.z, 0.0, d.x);
        let p = b + match o {
            Souta => s * 2.05 + d * 1.35,
            Idris => s * -2.00 + d * 1.15,
            _ => s * -1.15 + d * 3.35,
        };
        let p = self.on_ground(p);
        (p, dir_yaw(flat(b + d * 1.5 - p)))
    }
    fn unseen(&self, p: Vec3) -> bool {
        p.distance(self.hero.pos) > 34.0 && (p.distance(self.cam.view.pos) > 120.0 || self.project(p + Vec3::Y).is_none_or(|a| a.0.abs() > 1.1 || a.1.abs() > 1.2))
    }
    fn place_of(&self, o: One) -> (Vec3, f32) {
        if o == Collector && self.others.coming != Some(Collector) {
            return self.counter();
        }
        let w = &self.others.walk[o as usize];
        let line = &self.others.roads[w.road];
        let p = along(line, w.at);
        (p, if matches!(o, Souta | Noriko) { dir_yaw(flat(along(line, w.at + w.dir) - p)) } else { dir_yaw(flat(self.hero.pos - p)) })
    }
    /// Where the Collector stands since he has something to do.
    pub fn counter(&self) -> (Vec3, f32) {
        let (p, yaw) = self.desk();
        (self.world.terrain.at(xz(p - yaw_dir(yaw) * 0.42)), yaw)
    }
    /// And what he stands behind.
    fn desk(&self) -> (Vec3, f32) {
        let p = self.world.terrain.at(Vec2::new(-5.4, 7.4));
        (p, dir_yaw(flat(Vec3::new(0.0, 0.0, 22.0) - p)))
    }
    /// It was not there when the village was built, so nobody but this knows that it is solid.
    fn mind_the_counter(&mut self) {
        let (c, yaw) = self.desk();
        let (d, off) = (yaw_dir(yaw), flat(self.hero.pos - c));
        if off.length() > 3.0 {
            return;
        }
        let s = Vec3::new(-d.z, 0.0, d.x);
        // Along the counter, and out in front of it.
        let (x, z) = (off.dot(s), off.dot(d) - 0.02);
        let (w, h) = (1.35 + 0.32, 0.56 + 0.32);
        if x.abs() < w && z.abs() < h {
            let push = if w - x.abs() < h - z.abs() { s * (w - x.abs()) * x.signum() } else { d * (h - z.abs()) * z.signum() };
            self.hero.pos += push;
        }
    }

    /// A place on a road that he is about to come to: which road, how far along it, and which way
    /// he will be going there.
    fn ahead(&self, near: f32, far: f32) -> Option<(usize, f32, f32)> {
        let hero = self.hero.pos;
        let look = yaw_dir(if self.hero.speed > 1.0 { self.hero.yaw } else { self.cam.yaw });
        let mut best: Option<(f32, (usize, f32, f32))> = None;
        for (r, line) in self.others.roads.iter().enumerate() {
            let (s, off) = nearest(line, hero);
            if off > 26.0 {
                continue;
            }
            let len = length(line);
            for (dir, k) in [1.0, -1.0].into_iter().flat_map(|d| (0..5).map(move |k| (d, k))) {
                let at = s + dir * lerp(near, far, k as f32 / 4.0);
                if !(6.0..len - 6.0).contains(&at) {
                    continue;
                }
                let p = along(line, at);
                let calm = xz(p).distance(place::VILLAGE) > 62.0 && self.nests.iter().all(|n| flat(n.pos - p).length() > n.r + 11.0);
                let score = flat(p - hero).normalize_or_zero().dot(look) - 0.01 * off;
                if calm && score > -0.1 && best.is_none_or(|b| score > b.0) {
                    best = Some((score, (r, at, dir)));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Peace, and nothing else going on that somebody could walk into.
    fn time_for_company(&self) -> bool {
        !self.danger() && self.fate.event().is_none() && self.others.task.is_none() && self.others.later.is_none() && !in_crypt(self.hero.pos) && self.story.rift.as_ref().is_none_or(|r| r.pos.distance(self.hero.pos) > 90.0)
    }

    /// He gets to know them one at a time, and each of them on the road he is on.
    fn next_one(&mut self, dt: f32) {
        let hero = self.hero.pos;
        if let Some(o) = self.others.coming {
            // Missed each other.
            if o != Collector && self.other(o).is_some_and(|i| self.folk[i].pos.distance(hero) > 175.0) {
                self.others.coming = None;
                self.others.calm = 0.0;
                self.others.walker(o).shown = false;
            }
            return;
        }
        let (has, since, lvl) = (|o: One| self.story.has(o.flag()), self.others.since, self.sheet.lvl);
        let next = if !has(Souta) {
            (self.fate.opened > 0).then_some(Souta)
        } else if !has(Noriko) {
            (lvl >= 5 && since > 150.0).then_some(Noriko)
        } else if !has(Idris) {
            (since > 120.0).then_some(Idris)
        } else {
            None
        };
        // With everybody known, the quiet is left to whoever comes at night.
        let Some(o) = next else { return };
        if !self.time_for_company() {
            self.others.calm = 0.0;
            return;
        }
        self.others.calm += dt;
        if self.others.calm < 9.0 {
            return;
        }
        // And if there is no road here, then further on.
        self.others.calm = 7.5;
        if let Some((road, at, dir)) = self.ahead(66.0, 96.0) {
            self.comes(o, road, at, -dir);
        }
    }
    fn comes(&mut self, o: One, road: usize, at: f32, dir: f32) {
        self.others.walk[o as usize] = Walker { road, at, dir, stood: 0.0, off: 0.0, called: false, shown: false, next: 3.0, there: false };
        self.others.coming = Some(o);
    }

    /// Walking, stopping for him, and walking on.
    fn go_about(&mut self, o: One, dt: f32) {
        let Some(i) = self.other(o) else { return };
        if self.folk[i].hidden || (self.others.walk[o as usize].there && self.others.along != Some(o)) {
            return;
        }
        if o == Noriko && self.sulks(i, dt) {
            return;
        }
        if o == Souta && matches!(self.others.task, Some(Task::Lesson { .. })) {
            // He stands where he stands, and tries to concentrate.
            let f = &mut self.folk[i];
            (f.way, f.heed) = (None, Some(self.hero.pos));
            return;
        }
        if self.others.along == Some(o) {
            return self.keep_up(o, i, dt);
        }
        let hero = self.hero.pos;
        let pos = self.folk[i].pos;
        let d = pos.distance(hero);
        self.greet(o, i, d, dt);
        let w = self.others.walk[o as usize];
        if o == Idris {
            self.folk[i].heed = (d < 70.0).then_some(hero);
            // He is always there already.
            if self.story.has(o.flag()) && d > 150.0 && self.unseen(pos) {
                self.others.walker(o).next -= dt;
                if w.next <= 0.0 {
                    self.others.walker(o).next = 4.0;
                    if let Some((road, at, dir)) = self.ahead(84.0, 124.0) {
                        self.others.walk[Idris as usize] = Walker { road, at, dir: -dir, next: 100.0, called: false, shown: true, stood: 0.0, off: 0.0, there: false };
                        let (p, yaw) = self.place_of(Idris);
                        self.folk[i].settle(&self.stage, p, yaw);
                    }
                }
            }
            return;
        }
        let known = self.story.has(o.flag());
        let (_, from, to) = o.beat();
        let line = &self.others.roads[w.road];
        let len = length(line);
        // Whoever is on the way to him goes on until they meet.
        let (from, to) = if known && w.road == o.beat().0 { (from, to) } else { (4.0, len - 4.0) };
        if d > 130.0 && pos.distance(self.cam.view.pos) > 130.0 {
            // Nobody looks: they only have to have got somewhere.
            let mut n = w;
            n.at += n.dir * PACE * dt;
            if n.at < from || n.at > to {
                (n.at, n.dir) = (n.at.clamp(from, to), -n.dir);
            }
            let p = along(line, n.at);
            let yaw = dir_yaw(flat(along(line, n.at + n.dir) - p));
            self.others.walk[o as usize] = n;
            let f = &mut self.folk[i];
            (f.pos, f.yaw, f.home, f.way) = (p, yaw, p, None);
            return;
        }
        let near = d < 6.8 && !self.danger();
        let mut n = w;
        n.off = (n.off - dt).max(0.0);
        n.stood = if near { n.stood + dt } else { (n.stood - dt * 0.5).max(0.0) };
        if n.stood > 22.0 {
            (n.stood, n.off) = (0.0, 24.0);
        }
        let stops = near && n.off <= 0.0;
        let mut way = None;
        if !stops {
            // A point that runs on before them, never far.
            let c = along(line, n.at);
            if flat(c - pos).length() < 2.6 {
                n.at += n.dir * PACE * 1.5 * dt;
                if n.at < from || n.at > to {
                    (n.at, n.dir) = (n.at.clamp(from, to), -n.dir);
                }
            }
            way = Some((c, PACE));
        }
        self.others.walk[o as usize] = n;
        let f = &mut self.folk[i];
        f.way = way;
        f.heed = stops.then_some(hero);
        f.home = f.pos;
    }

    /// An hour off, or as much of one as a sword can stand.
    fn sulks(&mut self, i: usize, dt: f32) -> bool {
        let hero = self.hero.pos;
        let Some((p, _, left)) = &mut self.others.stuck else { return false };
        *left -= dt;
        let (d, over) = (p.distance(hero), *left <= 0.0);
        (self.folk[i].way, self.folk[i].heed) = (None, (d < 12.0).then_some(hero));
        if over || d > 26.0 {
            if d < 26.0 {
                self.sword_says("THE MOMENT IS OVER.");
                self.calls_out(Noriko, "Seventy seconds! That's nearly a weekend!");
            }
            self.takes_it_up();
            return false;
        }
        true
    }

    /// Aldovic points them out, and they call to him.
    fn greet(&mut self, o: One, i: usize, d: f32, _dt: f32) {
        let known = self.story.has(o.flag());
        let w = self.others.walk[o as usize];
        if !known && !w.shown && d < 58.0 && self.project(self.folk[i].pos + Vec3::Y * 1.4).is_some_and(|a| a.0.abs() < 0.9 && a.1.abs() < 0.9) {
            self.others.walker(o).shown = true;
            self.say(match o {
                Souta => "Somebody's coming the other way. The hat's getting here first.",
                Noriko => "Do you hear that? Somebody's dragging something. Or something's dragging somebody.",
                Idris => "There's someone on the road up there. Just standing. I think they're waiting for us.",
                Collector => "There's somebody standing on the road. They're not moving. I don't like how much they're not moving.",
            });
            self.fx.ui("scan");
        }
        if d > 42.0 {
            self.others.walker(o).called = false;
        }
        if w.called || d > 9.5 || self.danger() {
            return;
        }
        self.others.walker(o).called = true;
        let text = match (o, known) {
            (Souta, false) => "Don't come any closer!",
            (Noriko, false) => "Excuse me! Coming through! Sorry!",
            (Idris, _) => *self.rng.pick(&["There you are.", "Four seconds late.", "Mind the root. There, by your left foot."]),
            (Souta, _) => *self.rng.pick(&["Oh! Hi! Stand back a bit!", "It's you! Duck! No, false alarm!", "Hi! I only burned one tree today!"]),
            (Noriko, _) => *self.rng.pick(&["Oh, hello! Don't mind us.", "Good, a colleague!", "Hello! We're going this way. Apparently."]),
            (Collector, _) => return,
        };
        self.calls_out(o, text);
        if o == Noriko && known {
            let t = *self.rng.pick(&["YOU AGAIN.", "STAND UP STRAIGHT.", "YOUR GRIP HAS NOT IMPROVED. I CAN TELL FROM HERE."]);
            self.sword_says(t);
        }
        if known {
            let i = self.other(o).unwrap();
            if self.folk[i].habit == Habit::Road && o == Souta {
                self.folk[i].does(&self.stage, Move::Wave);
            }
        }
    }

    // ------------------------------------------------------------ Infinite mana

    /// It has to go somewhere.
    fn goes_wrong(&mut self, dt: f32) {
        let Some(i) = self.other(Souta) else { return };
        if self.others.walk[Souta as usize].there || matches!(self.others.task, Some(Task::Lesson { .. })) {
            return;
        }
        let w = self.others.walker(Souta);
        w.next -= dt;
        if w.next > 0.0 {
            return;
        }
        let (p, hero) = (self.folk[i].pos, self.hero.pos);
        let d = p.distance(hero);
        w.next = if d > 60.0 { self.rng.range(9.0, 19.0) } else { self.rng.range(5.0, 9.5) };
        if d > 260.0 {
            return;
        }
        if d > 58.0 {
            // Seen from afar it looks almost like weather.
            let c = *self.rng.pick(&[Elem::Fire, Elem::Storm, Elem::Water, Elem::Light]);
            let q = p + Vec3::new(self.rng.s(), 0.0, self.rng.s()) * 5.0;
            let q = self.on_ground(q);
            self.fx.pillar(q, c.color() * 1.4, 1.5, 34.0, 1.3);
            self.fx.sound_at("boom", q.lerp(hero, 0.72), 0.5, 0.55);
            if !self.story.has(Souta.flag()) {
                self.say_once("far away", 90.0, "Did you see that? That's not weather. Weather doesn't say sorry.");
            }
            return;
        }
        for _ in 0..10 {
            let q = p + yaw_dir(self.rng.range(-PI, PI)) * self.rng.range(2.8, 6.0);
            if q.distance(hero) < 4.8 || self.folk.iter().enumerate().any(|(k, f)| k != i && f.pos.distance(q) < 4.0) {
                continue;
            }
            let q = self.on_ground(q);
            self.goes_off(q, 1.4);
            if self.folk[i].turn_to.is_none() {
                self.folk[i].does(&self.stage, Move::Flinch);
            }
            if d < 26.0 {
                let t = *self.rng.pick(&["Sorry!", "Sorry!!", "Not that one!", "That's fine! That's fine!", "Excuse me!", "I didn't do anything!", "It wasn't that tree's fault!", "Bless you. Bless ME."]);
                self.calls_out(Souta, t);
            }
            break;
        }
    }
    /// One of all the things that magic can be.
    fn goes_off(&mut self, q: Vec3, r: f32) {
        let e = *self.rng.pick(&[Elem::Fire, Elem::Ice, Elem::Storm, Elem::Wind, Elem::Earth, Elem::Water, Elem::Light]);
        self.fx.blast(e, q + Vec3::Y * 0.4, r);
        self.fx.sound("boom", q, 0.7);
        let dmg = self.sheet.magic() * 0.9;
        self.zap(q, r + 1.0, dmg, 30.0, Some(e));
    }

    /// What one of them does to everything that stands there. How many that were.
    fn zap(&mut self, c: Vec3, r: f32, dmg: f32, poise: f32, elem: Option<Elem>) -> u32 {
        let mut n = 0;
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            if !f.hostile() || flat(f.pos - c).length() > r + f.radius() || (f.pos.y - c.y).abs() > 3.5 {
                continue;
            }
            let at = f.center();
            self.hurt_foe(i, Hit { dmg, poise, from: c, at, push: 2.0, elem, weight: 1.0, by: By::Echo, magic: elem.is_some() });
            n += 1;
        }
        n
    }

    // ------------------------------------------------------------ Walking with him

    fn keep_up(&mut self, o: One, i: usize, dt: f32) {
        let hero = self.hero.pos;
        if in_crypt(hero) {
            // They wait outside, and hold the door. It is a gate.
            (self.folk[i].way, self.folk[i].heed) = (None, None);
            return;
        }
        let pos = self.folk[i].pos;
        let d = flat(pos - hero).length();
        if d > 44.0 {
            // Catches up round the last corner.
            let back = -yaw_dir(self.cam.yaw);
            for k in 0..14 {
                let q = hero + yaw_dir(dir_yaw(back) + self.rng.range(-0.5, 0.5)) * (11.0 + 0.6 * k as f32);
                if open(&self.world, xz(q), 0.5) {
                    let q = self.on_ground(q);
                    self.folk[i].settle(&self.stage, q, dir_yaw(flat(hero - q)));
                    break;
                }
            }
            return;
        }
        let foe = self
            .foes
            .iter()
            .filter(|f| f.hostile() && f.aware && !f.calm && f.pos.distance(hero) < 17.0)
            .min_by(|a, b| a.pos.distance(pos).total_cmp(&b.pos.distance(pos)))
            .map(|f| (f.id, f.pos, f.radius()));
        let r = yaw_dir(self.hero.yaw - PI * 0.5);
        // At his side, a little ahead: further back they would walk right before the camera.
        let mut heel = hero + yaw_dir(self.hero.yaw) * 0.5 + r * if o == Souta { -2.0 } else { 2.0 };
        let busy = self.folk[i].play.is_some();
        let (wait, at, struck) = &mut self.others.help;
        *wait -= dt;
        if let Some((id, p, size)) = foe {
            let to = flat(p - pos);
            let gap = to.length() - size;
            let (near, far) = if o == Souta { (7.0, 13.0) } else { (0.0, 1.7) };
            if busy {
                // The blow is on its way; it lands where its clip says.
                let m = self.folk[i].play.unwrap().0;
                let hit = self.stage.moves[m].hit.0;
                if self.folk[i].at >= hit && !*struck {
                    (*struck, *at) = (true, Some(id));
                    self.helps(o, i, p, m);
                }
                (self.folk[i].way, self.folk[i].heed) = (None, Some(p));
                return;
            }
            self.folk[i].heed = Some(p);
            if *wait <= 0.0 && gap < far {
                (*wait, *struck) = if o == Souta { (self.rng.range(3.0, 4.4), false) } else { (self.rng.range(1.5, 2.4), false) };
                let m = if o == Souta { *self.rng.pick(&[Move::Cast, Move::CastBoth]) } else { *self.rng.pick(&[Move::Slash1, Move::Slash2, Move::Slash3, Move::Finisher]) };
                self.folk[i].yaw = dir_yaw(to);
                self.folk[i].does(&self.stage, m);
                self.banter(o);
                return;
            }
            let goal = if gap < near { pos - to.normalize_or(Vec3::Z) * 2.0 } else if gap > far { p - to.normalize_or(Vec3::Z) * (size + far * 0.7) } else { pos };
            self.folk[i].way = (goal != pos).then_some((goal, 5.4));
            return;
        }
        self.folk[i].heed = None;
        // Not on his heels while he stands about.
        if self.hero.speed < 0.4 && d < 4.6 {
            heel = pos;
        }
        let (on, v) = (yaw_dir(self.hero.yaw), self.hero.speed);
        let gap = flat(heel - pos);
        let late = gap.dot(on);
        // Whoever is behind hurries, the more the further. Whoever is ahead strolls on until he is there.
        let (goal, pace) = if v > 0.4 && late < 0.0 && d < 9.0 { (heel + on * (2.0 - late), (v + late * 0.8).max(v * 0.5)) } else { (heel, (v + gap.length() * 0.8).clamp(1.3, 7.8)) };
        self.folk[i].way = (gap.length() > 0.5).then_some((goal, pace));
        self.folk[i].home = pos;
        self.others.chat -= dt;
        if self.others.chat <= 0.0 {
            self.others.chat = self.rng.range(26.0, 48.0);
            let (a, b) = match o {
                Souta => (
                    *self.rng.pick(&["Is it far? It's fine if it's far!", "I had a hamster. Before. I think about the hamster.", "Do you think they've replaced the crossing light?", "I'm not touching anything! It's touching me!", "My mum would LOVE that hill."]),
                    "",
                ),
                _ => *self.rng.pick(&[
                    ("Does anybody here know what day it is?", "TUESDAY."),
                    ("I've stopped getting emails. It's very quiet.", "I CAN SHOUT, IF YOU MISS THEM."),
                    ("My wrist hurts.", "THAT IS CALLED DESTINY."),
                    ("I'm sure the audit went fine without me.", "IT DID NOT."),
                ]),
            };
            self.calls_out(o, a);
            if !b.is_empty() {
                self.sword_says(b);
            }
        }
    }
    /// Their part of a fight.
    fn helps(&mut self, o: One, i: usize, p: Vec3, m: Move) {
        if o == Souta {
            // There is a lot of it, and it is not where he looked.
            let q = p + xz_to(self.rng.in_disc() * 2.3);
            let q = self.on_ground(q);
            let e = *self.rng.pick(&[Elem::Fire, Elem::Storm, Elem::Ice, Elem::Light]);
            self.fx.blast(e, q + Vec3::Y * 0.5, 2.3);
            self.fx.pillar(q, e.color(), 0.9, 12.0, 0.7);
            self.fx.sound("boom", q, 0.9);
            let dmg = self.sheet.magic() * 1.25;
            self.zap(q, 2.9, dmg, 46.0, Some(e));
        } else {
            let d = yaw_dir(self.folk[i].yaw);
            let c = self.folk[i].pos + d * 1.5;
            let (g, tip) = self.folk[i].body.blade(&self.stage);
            self.fx.arc(g, tip, Vec3::new(3.4, 2.8, 1.4), 0.05, 0.16);
            self.fx.sound("swing", c, 0.9);
            let dmg = self.sheet.atk() * if m == Move::Finisher { 1.0 } else { 0.62 };
            self.zap(c, 1.8, dmg, 26.0, None);
        }
    }
    fn banter(&mut self, o: One) {
        if !self.rng.chance(0.4) {
            return;
        }
        if o == Souta {
            let t = *self.rng.pick(&["On your left! My left!", "Fire! I mean, probably fire!", "I meant to do that!", "Heads!", "Was that one of ours?"]);
            self.calls_out(Souta, t);
        } else if self.rng.chance(0.5) {
            let t = *self.rng.pick(&["Sorry! Sorry!", "I really don't want to do this!", "It's not personal!"]);
            self.calls_out(Noriko, t);
        } else {
            let t = *self.rng.pick(&["HA!", "NINE HUNDRED AND TWELVE.", "FINALLY.", "FOLLOW THROUGH, WOMAN.", "THAT ONE OWED ME MONEY."]);
            self.sword_says(t);
        }
    }

    // ------------------------------------------------------------ Lightning, and how to be elsewhere

    fn begin_lesson(&mut self) {
        let Some(i) = self.other(Souta) else { return };
        self.others.task = Some(Task::Lesson { ids: vec![], hits: 0, left: LESSON, aim: 3.4, more: 0.6, bolts: vec![] });
        self.folk[i].way = None;
        self.slip_on(
            "lesson",
            "Target Practice",
            "Souta throws lightning at the spot you are standing on.",
            "He is very accurate, about a second late.",
            "Lead eight slimes under it",
            "He hit a barn, once. The barn was behind him.",
            LESSON,
            TARGETS,
        );
        self.calls_out(Souta, "Okay! Okay. I'm aiming at you. Please don't be there!");
        self.say_once("lesson", 60.0, "So the plan is that you stand somewhere, slimes come, and then you stand somewhere else. I've had worse plans explained to me by professionals.");
    }

    fn step_task(&mut self, dt: f32) {
        let Some(task) = self.others.task.take() else { return };
        let (task, over) = match task {
            Task::Lesson { .. } => self.lesson(task, dt),
            Task::Duel { .. } => self.duel(task, dt),
            Task::Night { .. } => self.night_goes_on(task, dt),
        };
        self.others.task = Some(task);
        let Some(won) = over else { return };
        self.slip_off(won);
        match self.others.task.take().unwrap() {
            Task::Lesson { ids, .. } => {
                self.foes.retain(|f| !(ids.contains(&f.id) && f.alive()));
                if won {
                    self.title("Moving Target");
                    self.gain_xp(90 + 26 * self.sheet.lvl);
                    self.story.set("aimed");
                    self.fx.ui("quest");
                    self.others.later = Some((1.4, "taught"));
                } else {
                    self.fx.ui("expired");
                    self.calls_out(Souta, "That's all right! That was a warm-up! For both of us!");
                }
            }
            Task::Duel { id, .. } => {
                self.leaves_the_field(id, Noriko);
                if let Some(i) = self.other(Noriko).filter(|_| won) {
                    self.plant(i, 0.95, 70.0);
                    let p = self.others.stuck.unwrap().0;
                    self.fx.sparks(p + Vec3::Y * 0.1, Vec3::Y, Vec3::new(4.0, 2.6, 0.9), 18, 3.6);
                    self.fx.dust_ring(p, Vec3::new(0.55, 0.5, 0.44), 9, 0.4, 1.8);
                    self.fx.sound("stab", p, 0.9);
                }
                self.others.later = Some((0.7, if won { "won" } else { "lost" }));
                // She carries bandages. She has had to.
                self.rest();
                if won {
                    self.story.set("duel");
                    self.note_down(Breed::Noriko);
                    self.fx.ui("quest");
                }
            }
            Task::Night { id, .. } => {
                self.leaves_the_field(id, Collector);
                self.note_down(Breed::Collector);
                // The mask has had enough as well.
                self.others.later = Some((1.1, "over"));
                if let Some(i) = self.other(Collector) {
                    self.look_at(Some(FOLK + i as u32), 2.9, |g| {
                        if let Some(i) = g.other(Collector) {
                            g.folk[i].body.mask = None;
                            g.folk[i].body.cross(0.5);
                            g.folk[i].habit = Habit::Kneel;
                        }
                    });
                }
            }
        }
    }
    /// Once it breaks, there is a face behind it, and nobody had expected that less than its owner.
    pub fn unmask(&mut self, i: usize, before: f32, now: f32, real: f32) {
        const BREAKS: f32 = 1.05;
        let Some(f) = self.folk.get_mut(i) else { return };
        let face = f.body.joint(crate::rig::bone::HEAD) + (Vec3::Y * 0.10 + yaw_dir(f.yaw) * 0.12) * f.body.scale(&self.stage);
        f.body.feel(if now < BREAKS + 1.0 { Mood { lids: -0.5, shrink: 0.45, ..Mood::new(0.80, -0.25) } } else { Mood { shrink: 0.15, ..Mood::new(0.80, -0.45) } });
        if before < BREAKS && now >= BREAKS {
            f.body.mask = None;
            for (n, speed, size) in [(30, 0.75, 0.016), (12, 0.45, 0.034)] {
                self.fx.shards(face, Vec3::new(0.95, 0.92, 0.88), n, speed, size);
            }
            self.fx.sound("mask_break", face, 1.0);
            self.impact(face, Vec3::new(0.55, 0.45, 1.0));
        }
        // The colours come back with somebody to look at them.
        self.others.grey = 1.0;
        // The rest of the world holds still, but not the splinters.
        self.fx.step(real * 0.55, Vec3::ZERO);
    }
    /// Won against, though it still stands there.
    fn note_down(&mut self, b: Breed) {
        self.sheet.kills[b as usize] += 1;
        self.sheet.known[b as usize] = 1.0;
        let xp = b.info().xp + 40 * self.sheet.lvl;
        self.gain_xp(xp);
    }
    /// The fight is over: whoever it was stands there again as somebody to talk to.
    fn leaves_the_field(&mut self, id: u32, o: One) {
        self.arena = None;
        self.falls.retain(|f| !f.foe);
        self.waves.clear();
        self.shots.retain(|s| s.aldovic || !s.foe);
        let Some(k) = self.foes.iter().position(|f| f.id == id) else { return };
        let (p, yaw) = (self.foes[k].pos, dir_yaw(flat(self.hero.pos - self.foes[k].pos)));
        self.foes.remove(k);
        if self.hero.lock == Some(id) {
            self.hero.lock = None;
        }
        self.fx.ring(p + Vec3::Y * 0.9, SYSTEM * 0.5, 0.3, 2.6, 0.5);
        self.fx.dust_ring(p, Vec3::new(0.55, 0.5, 0.44), 16, 1.0, 3.4);
        self.slow(0.2, 0.9);
        if let Some(i) = self.other(o) {
            self.folk[i].hidden = false;
            self.folk[i].settle(&self.stage, p, yaw);
            if o == Noriko {
                self.back_to_road(o, p);
            }
        }
    }

    fn lesson(&mut self, mut task: Task, dt: f32) -> (Task, Option<bool>) {
        let Task::Lesson { ids, hits, left, aim, more, bolts } = &mut task else { unreachable!() };
        *left -= dt;
        *aim -= dt;
        *more -= dt;
        let hero = self.hero.pos;
        ids.retain(|id| self.foes.iter().any(|f| f.id == *id && f.alive()));
        let there = self.other(Souta).map(|i| (i, self.folk[i].pos));
        let Some((i, me)) = there.filter(|t| t.1.distance(hero) < 48.0) else {
            self.calls_out(Souta, "Hey! That's too far to miss you!");
            return (task, Some(false));
        };
        if ids.len() < 4 && *more <= 0.0 {
            *more = 3.2;
            let lvl = self.sheet.lvl.saturating_sub(1).max(1);
            for _ in 0..2 {
                let Some(p) = self.clearing(8.0, 13.0, 0.6, None) else { continue };
                let b = if self.rng.chance(0.25) { Breed::Moss } else { Breed::Slime };
                let k = self.spawn(b, lvl, p, dir_yaw(flat(hero - p)), FATE);
                self.foes[k].begin();
                ids.push(self.foes[k].id);
                self.fx.dust(p, Vec3::new(0.5, 0.55, 0.42), 5, 0.4, 1.2);
            }
        }
        if *aim <= 0.0 {
            *aim = 2.7;
            let q = self.on_ground(hero);
            bolts.push((q, 1.15));
            self.fx.mark(mark::SPELL, q, 3.1, Vec3::new(1.6, 1.3, 0.35), 1.15, true);
            self.fx.sound("charge", q, 0.5);
            self.folk[i].does(&self.stage, Move::Cast);
            let _ = me;
        }
        let mut landed = vec![];
        bolts.retain_mut(|b| {
            b.1 -= dt;
            if b.1 <= 0.0 {
                landed.push(b.0);
            }
            b.1 > 0.0
        });
        for q in landed {
            self.fx.blast(Elem::Storm, q + Vec3::Y * 0.4, 2.7);
            self.fx.pillar(q, Vec3::new(2.4, 2.1, 0.8), 0.8, 26.0, 0.45);
            self.fx.sound("boom", q, 1.0);
            let caught = self
                .foes
                .iter()
                .filter(|f| ids.contains(&f.id) && f.alive() && flat(f.pos - q).length() < 3.1 + f.radius())
                .count() as u32;
            self.zap(q, 3.1, 9999.0, 200.0, Some(Elem::Storm));
            *hits += caught;
            if caught > 0 {
                self.fx.pop(q + Vec3::Y * 1.6, if caught > 1 { format!("{caught} at once") } else { "Hit".into() }, "word");
                self.fx.ui("tally");
            }
            if flat(hero - q).length() < 2.5 && (hero.y - q.y).abs() < 2.0 {
                let d = self.sheet.max_hp() * 0.07;
                self.bite(d);
                self.calls_out(Souta, "Sorry!! That one was very good, though!");
            } else if caught == 0 && self.rng.chance(0.3) {
                let t = *self.rng.pick(&["Closer! Bring them closer!", "I hit the grass! That's something!", "Who's teaching who here?"]);
                self.calls_out(Souta, t);
            }
        }
        let over = if *hits >= TARGETS { Some(true) } else { (*left <= 0.0).then_some(false) };
        (task, over)
    }

    // ------------------------------------------------------------ Nine hundred years old, and in a mood

    fn begin_duel(&mut self) {
        let Some(i) = self.other(Noriko) else { return };
        self.takes_it_up();
        if self.others.along == Some(Noriko) {
            self.goes_home();
        }
        let hero = self.hero.pos;
        let p = self.folk[i].pos;
        let p = if flat(p - hero).length() < 9.0 { p } else { self.clearing(3.5, 5.0, 0.6, Some(self.cam.yaw)).unwrap_or(p) };
        let lvl = self.sheet.lvl;
        let k = self.spawn(Breed::Noriko, lvl, p, dir_yaw(flat(hero - p)), FATE);
        let f = &mut self.foes[k];
        f.begin();
        f.wait(1.9);
        let id = f.id;
        self.folk[i].hidden = true;
        self.others.task = Some(Task::Duel { id, t: 0.0, chat: 5.0 });
        self.others.lost = false;
        // Nobody can say afterwards that it was not fair.
        self.rest();
        self.arena = Some((p.lerp(hero, 0.5), 17.0));
        if self.keep_eyes {
            self.hero.lock = Some(id);
        }
        self.fx.whirl(p, Vec3::new(2.6, 2.1, 1.0), 26, 1.3, 0.9);
        self.fx.blast(Elem::Light, p + Vec3::Y, 1.6);
        self.slip_on(
            "duel",
            "Trial by Sword",
            "The Holy Sword tests whether you are worthy.",
            "Noriko is attached to it, and sorry.",
            "Beat it, once",
            "It has tested four kings. It still complains about three of them.",
            0.0,
            0,
        );
    }

    fn duel(&mut self, mut task: Task, dt: f32) -> (Task, Option<bool>) {
        let Task::Duel { id, t, chat } = &mut task else { unreachable!() };
        *t += dt;
        *chat -= dt;
        self.others.lasted = *t;
        let Some(k) = self.foes.iter().position(|f| f.id == *id) else { return (task, Some(false)) };
        let f = &mut self.foes[k];
        f.home = f.pos;
        let share = f.hp / f.max;
        let (lost, stage) = (std::mem::take(&mut self.others.lost), f.stage);
        if lost {
            return (task, Some(false));
        }
        if share <= YIELDS + 0.004 {
            return (task, Some(true));
        }
        if self.hero.pos.distance(self.foes[k].pos) > 60.0 {
            return (task, Some(false));
        }
        // `self.others.task` is empty while this runs, so the voices need to be told whose they are.
        let head = self.foes[k].head();
        let guard = match &self.foes[k].body {
            Body::Man(h) => h.blade(&self.stage).0,
            _ => head,
        };
        let mut she = None;
        let mut it = None;
        if stage == 0 && share < 0.5 {
            self.foes[k].stage = 1;
            self.foes[k].glow = 1.5;
            it = Some("FINE. BOTH HANDS.");
            she = Some("I only have the one free!");
            self.look_at(Some(*id), 0.8, |_| {});
            *chat = 5.0;
        } else if *chat <= 0.0 {
            *chat = self.rng.range(4.5, 7.5);
            if self.rng.chance(0.5) {
                it = Some(*self.rng.pick(&["LEFT. NO. YOUR OTHER LEFT.", "HOLD ME LIKE YOU MEAN IT.", "THAT WAS ALMOST SWORDSMANSHIP.", "I HAVE FOUGHT DRAGONS. THEY ALSO ROLLED ABOUT.", "AGAIN.", "I SAW THAT."]));
            } else {
                she = Some(*self.rng.pick(&["Sorry! It's doing the thing again!", "Mind your head!", "I work in accounting!", "Are you all right? Oh, good. Duck!", "You're doing really well!"]));
            }
        }
        if let Some(s) = she {
            self.fx.pop(head + Vec3::Y * 0.3, s, "voice");
            self.fx.sound("talk_mid", head, 0.9);
        }
        if let Some(s) = it {
            self.fx.pop(guard + Vec3::Y * 0.2, s, "sword");
            self.fx.sound("talk_sword", guard, 0.9);
        }
        (task, None)
    }

    /// He should have fallen just now. True if somebody, or something, will not have it.
    pub fn not_yet(&mut self) -> bool {
        if self.others.duel() || self.others.lost {
            // It only wanted to know.
            self.hero.hp = 1.0;
            self.hero.safe = 4.0;
            self.others.lost = true;
            self.slow(0.2, 1.0);
            return true;
        }
        if self.sheet.has(Trinket::Watch) && self.others.watch != self.others.day {
            self.others.watch = self.others.day;
            self.hero.hp = (self.sheet.max_hp() * 0.45).round();
            self.hero.safe = 2.6;
            self.slow(0.12, 1.5);
            let p = self.hero.pos;
            let c = Vec3::new(2.7, 1.9, 0.8);
            for k in 0..3 {
                self.fx.ring(p + Vec3::Y * (0.6 + 0.4 * k as f32), c, 3.4 - 0.6 * k as f32, 0.2, 0.7 + 0.1 * k as f32);
            }
            self.fx.mark(mark::SPELL, p, 2.6, c, 1.4, true);
            self.fx.motes(p + Vec3::Y, c, 40, 1.0, 1.6);
            self.fx.pop(self.hero.chest() + Vec3::Y * 0.9, "One second back", "word");
            self.fx.ui("rewind");
            self.push_back(p, 5.0, 8.0);
            self.say_once("watch", 40.0, "That didn't happen. I saw it happen, and then it didn't. The watch has stopped again.");
            return true;
        }
        false
    }

    // ------------------------------------------------------------ Next, please

    /// On some night he is standing there.
    fn next_in_line(&mut self, dt: f32) {
        let hero = self.hero.pos;
        if self.others.coming == Some(Collector) {
            let Some(i) = self.other(Collector) else { return };
            if self.others.task.is_some() || self.others.later.is_some() || self.folk[i].habit == Habit::Kneel {
                return;
            }
            let d = self.folk[i].pos.distance(hero);
            self.folk[i].heed = Some(hero);
            self.folk[i].habit = Habit::Road;
            self.folk[i].way = None;
            self.greet(Collector, i, d, dt);
            if d > 95.0 || self.night() < 0.3 {
                // Gone, as if nobody had stood there.
                self.others.coming = None;
                self.others.calm = -45.0;
                self.others.walker(Collector).shown = false;
            } else if d < 8.2 && !self.danger() && self.hero.ground {
                self.begin_talk("collector", Some(i));
            }
            return;
        }
        let ready = self.story.has("warned") && !self.story.has("collected") && self.others.coming.is_none() && self.sheet.lvl >= 8 && self.night() > 0.6;
        if !ready || !self.time_for_company() || xz(hero).distance(place::VILLAGE) < 70.0 {
            self.others.calm = if ready { self.others.calm.min(0.0) } else { self.others.calm };
            return;
        }
        self.others.calm += dt;
        if self.others.calm < 11.0 {
            return;
        }
        self.others.calm = 9.0;
        if let Some((road, at, dir)) = self.ahead(30.0, 44.0) {
            if self.others.along.is_some() {
                self.say("I think we've lost our company. They were right behind us a moment ago.");
                self.goes_home();
            }
            self.comes(Collector, road, at, -dir);
        }
    }

    fn begin_night(&mut self) {
        let Some(i) = self.other(Collector) else { return };
        let hero = self.hero.pos;
        let p = self.folk[i].pos;
        let lvl = self.sheet.lvl;
        let k = self.spawn(Breed::Collector, lvl, p, dir_yaw(flat(hero - p)), FATE);
        let f = &mut self.foes[k];
        if let Body::Man(h) = &mut f.body {
            h.mask = Some(Gear::Mask);
        }
        f.begin();
        f.wait(2.0);
        let id = f.id;
        self.folk[i].hidden = true;
        self.others.task = Some(Task::Night { id, t: 0.0, chat: 7.0, had: 0.0 });
        self.rest();
        self.arena = Some((p.lerp(hero, 0.5), 19.0));
        if self.keep_eyes {
            self.hero.lock = Some(id);
        }
        self.fx.blast(Elem::Shade, p + Vec3::Y, 2.0);
        self.fx.whirl(p, Elem::Shade.color(), 34, 1.5, 1.2);
        self.slip_on(
            "queue",
            "Next, Please",
            "Somebody would like what you took from the shelf.",
            "They have no receipt. They have a number.",
            "Do not hand anything over",
            "Lent out so far: magic, a sword stroke, several shadows. All of it given back.",
            0.0,
            0,
        );
    }

    fn night_goes_on(&mut self, mut task: Task, dt: f32) -> (Task, Option<bool>) {
        let Task::Night { id, t, chat, had } = &mut task else { unreachable!() };
        *t += dt;
        *chat -= dt;
        let Some(k) = self.foes.iter().position(|f| f.id == *id) else { return (task, Some(true)) };
        let f = &mut self.foes[k];
        f.home = f.pos;
        let (share, stage, head, down) = (f.hp / f.max, f.stage, f.head(), f.state == State::Stagger);
        let mut says = None;
        if stage == 0 && share < BORROWS {
            (self.foes[k].stage, self.foes[k].glow) = (1, 1.6);
            says = Some("On loan: Infinite Mana. Returned within the hour.");
            self.look_at(Some(*id), 1.0, |_| {});
            *chat = 6.0;
        } else if stage == 1 && share < TAKES && !self.quiet() {
            self.foes[k].stage = 2;
            *had = share;
            says = Some("Skill: other. One. Received.");
            *chat = 5.0;
            self.take_aldovic(*id);
        } else if self.others.taken && (down || share < *had - 0.17) {
            self.free_aldovic(head);
            says = Some("...Returned.");
            *chat = 6.0;
        } else if stage == 2 && !self.others.taken && share <= YIELDS + 0.004 {
            return (task, Some(true));
        } else if *chat <= 0.0 {
            *chat = self.rng.range(5.5, 8.5);
            says = Some(if self.others.taken {
                *self.rng.pick(&["It asks after you.", "It is warm. Nobody said that it would be warm.", "It will not work for me. It keeps saying please."])
            } else {
                *self.rng.pick(&["Next, please.", "Kindly remain in line.", "This will be returned to you.", "Your number has been called. Mine has not.", "I do not keep things. I only look."])
            });
        }
        if let Some(s) = says {
            self.fx.pop(head + Vec3::Y * 0.25, s, "voice");
            self.fx.sound("talk_mask", head, 1.0);
        }
        (task, None)
    }

    /// The last thing on the shelf changes hands.
    fn take_aldovic(&mut self, id: u32) {
        self.shout("Hey! Hey, that's not a handle, that's my -");
        self.stop_thinking();
        self.end_resonance();
        self.dismiss();
        self.others.taken = true;
        self.hero.focus = 0.0;
        self.hero.net = false;
        let p = self.aldovic.pos;
        self.fx.ring(p, EMBER, 0.2, 2.4, 0.5);
        self.fx.motes(p, EMBER, 34, 0.5, 1.5);
        self.fx.ui("taken");
        self.slow(0.15, 1.2);
        self.push_back(self.hero.pos, 0.1, 0.0);
        self.look_at(Some(id), 1.5, |g| g.aldovic.hush());
        self.emit(|j| {
            j.str("e", "taken").yes("on", true);
        });
    }
    /// And back.
    fn free_aldovic(&mut self, from: Vec3) {
        self.others.taken = false;
        self.hero.net = true;
        self.hero.focus = 1.0;
        self.hero.assist = 0.0;
        let me = self.hero.pos;
        self.fx.pillar(me, EMBER, 0.9, 8.0, 1.2);
        self.fx.blast(Elem::Light, from, 2.2);
        self.fx.ring(me + Vec3::Y, EMBER, 0.4, 5.0, 0.7);
        self.fx.ui("freed");
        self.slow(0.2, 0.9);
        self.impact(from, EMBER);
        self.attune(1.0);
        self.aldovic.hush();
        self.aldovic.glow = 2.0;
        self.say("I'm back! I'm back. Don't ever let anybody put a price tag on me again. Press V, {name}. Together, now!");
        self.emit(|j| {
            j.str("e", "taken").yes("on", false);
        });
    }
    /// Where the spark hangs while it belongs to somebody else.
    pub fn spark_held(&self) -> Option<Vec3> {
        if !self.others.taken {
            return None;
        }
        let f = self.foes.iter().find(|f| f.breed == Breed::Collector)?;
        let d = yaw_dir(f.yaw);
        Some(f.pos + Vec3::Y * 1.52 + d * 0.30 + Vec3::new(-d.z, 0.0, d.x) * 0.16)
    }

    /// The first morning on which somebody is behind the counter.
    fn new_morning(&mut self) {
        self.story.set("collected");
        self.others.coming = None;
        self.others.since = 0.0;
        self.hour = 6.0;
        self.others.hour = 6.0;
        self.others.day += 1;
        self.rest();
        let (p, yaw) = self.counter();
        if let Some(i) = self.other(Collector) {
            self.folk[i].habit = Habit::Stand(&[Move::Bow]);
            (self.folk[i].heed, self.folk[i].way) = (None, None);
            self.folk[i].settle(&self.stage, p, yaw);
        }
        self.first_light();
    }

    /// After a night without any colour: all of them at once, and nobody says anything for a moment.
    fn first_light(&mut self) {
        let (p, yaw) = (self.hero.pos, -PI * 0.5);
        self.hero.place(p, yaw);
        self.hero.armed = 0.0;
        self.hero.body.settle(&self.stage);
        self.cam.jump(p, yaw);
        self.cam.pitch = 0.02;
        let (d, r, up) = (yaw_dir(yaw), yaw_dir(yaw - PI * 0.5), Vec3::Y);
        let head = p + up * 1.55;
        let back = -d * 6.2 + r * 0.9 + up * 0.10;
        let back = back * self.world.arm(head, head + back, 0.3).max(0.35);
        let look = p + d * 9.0 + up * 2.6;
        self.play(
            Cine::new(
                "first light",
                0.0,
                vec![Take { secs: 5.4, eye: (head + back * 0.72, head + back), look: (look + up * 0.5, look), fov: (0.86, 0.90) }],
                vec![
                    cue(0.1, |g| g.fx.ui("dawn")),
                    cue(5.2, |g| {
                        g.title("Next in Line");
                        g.toast("note", "New in Lanternrest", "A counter, and somebody behind it");
                        g.say("He's gone. There's just a ticket on the ground, with nothing on it. ...It's getting light. Let's go home, {name}. All of us.");
                        g.save();
                    }),
                ],
            ),
        );
    }

    /// Something to remember somebody by.
    pub fn gives(&mut self, t: Trinket) {
        if self.sheet.has(t) {
            return;
        }
        self.sheet.trinkets |= 1 << t as u32;
        self.window(&format!("Obtained: {}", t.name()), &[t.text().to_string()]);
    }

    // ------------------------------------------------------------ The counter

    /// A curse goes back without anybody having broken it.
    fn take_back(&mut self) {
        let Some(l) = self.fate.a_curse() else { return };
        self.fx.motes(self.hero.chest(), SYSTEM, 30, 0.7, 1.4);
        self.fx.ui("uncursed");
        self.gives_back(l);
        self.toast("lore", "Curse returned", l.slip().name);
    }
    fn parcel_from_the_counter(&mut self) {
        if self.others.ordered && self.time_for_company() && self.other_is("far") {
            self.fate.asked = 0.0;
            if self.order_parcel(None) {
                self.others.ordered = false;
                self.say_once("ordered", 20.0, "That'll be the one we ordered. Look at that. Somebody ordered one. The Temp's going to need to sit down.");
            }
        }
    }

    // ------------------------------------------------------------ Pictures

    /// Light from the hat, the tags and the stone in the guard.
    pub fn draw_others(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        if let Some((p, yaw, _)) = self.others.stuck.filter(|s| s.0.distance(eye) < 130.0) {
            let m = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(PI - 0.10), p + Vec3::Y * PLANTED);
            self.stage.draw_gear(Gear::Holy, 62, &m, &Look::default(), list);
            list.push.push(p.extend(0.25));
        }
        if self.story.has("collected") && !crate::city::away(eye) {
            let (p, yaw) = self.desk();
            if p.distance(eye) < 260.0 {
                list.props.push((self.world.movers.sets.returns, Inst::new(p, yaw + PI, 1.0)));
                if self.night() > 0.02 {
                    list.lights.push(Light::new(p + Vec3::Y * 1.75 + yaw_dir(yaw) * 0.3, 6.0, Vec3::new(1.0, 0.77, 0.55) * 3.0 * self.night()));
                }
            }
        }
        for f in self.folk.iter().filter(|f| !f.hidden && f.pos.distance(list.view.pos) < 60.0) {
            match f.who {
                Who::Souta => list.lights.push(Light::new(f.pos + Vec3::Y * 1.0 + yaw_dir(f.yaw) * 0.5, 2.6, Elem::Shade.color() * (0.09 + 0.05 * (self.time * 5.0).sin()))),
                // Alone on a road at night. Where there are lamps, he does without.
                Who::Collector if self.night() > 0.2 && f.habit != Habit::Kneel && !self.story.has("collected") => list.lights.push(Light::new(f.pos + Vec3::Y * 1.1 + yaw_dir(f.yaw) * 0.6, 3.0, Vec3::new(0.75, 0.55, 0.22) * 0.6)),
                _ => {}
            }
        }
    }
    /// What pours off somebody who has more than they can hold.
    pub fn halo(&self, who: Who) -> glam::Vec4 {
        match who {
            Who::Souta if !self.others.walk[Souta as usize].there => hex(0x8a4dff).extend(0.34 + 0.08 * (self.time * 3.1).sin()),
            _ => glam::Vec4::ZERO,
        }
    }

    /// For pictures and films: what the script would make them do, and what has happened already.
    pub fn film_does(&mut self, what: &str) {
        self.other_does(Box::leak(what.replace('_', " ").into_boxed_str()));
    }
    pub fn film_knows(&mut self, flag: &str) {
        self.story.set(Box::leak(flag.replace('_', " ").into_boxed_str()));
    }

    /// For pictures and films: how much strength whoever he is fighting has left.
    pub fn film_theirs(&mut self, share: f32) {
        if let Some(k) = self.stand_in() {
            self.foes[k].hp = self.foes[k].max * share;
        }
    }

    /// For pictures and films: one of them in front of him.
    pub fn film_other(&mut self, key: &str, dist: f32) {
        let Some(o) = One::from_key(key) else { return };
        if o == Collector && self.story.has("collected") {
            return;
        }
        let p = self.on_ground(self.hero.pos + yaw_dir(self.hero.yaw) * dist);
        let (road, at, _) = (o.beat().0, 0.0, 0.0);
        self.comes(o, road, at, 1.0);
        self.others.since = -1e9;
        self.take_their_places();
        if let Some(i) = self.other(o) {
            let yaw = dir_yaw(flat(self.hero.pos - p));
            self.folk[i].settle(&self.stage, p, yaw);
            let (s, _) = nearest(&self.others.roads[road], p);
            self.others.walker(o).at = s;
        }
    }
}

fn xz_to(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}

/// He got to know somebody, as far as notes go.
impl Game {
    pub fn died_again(&mut self) {
        self.others.deaths += 1;
        self.note(Note::Died);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::bout::{equip, real_world, Bot};
    use super::*;
    use crate::game::data::Breed;
    use crate::game::Btn;

    const DT: f32 = 1.0 / 60.0;

    /// Somebody of this level on the road over the meadow, at ten in the morning, after the story.
    pub fn ready(lvl: u32) -> Game {
        let mut g = real_world();
        g.new_story("Test");
        g.settle_world();
        g.nests.clear();
        equip(&mut g, lvl);
        g.story.beat = Beat::Free;
        g.story.unlock();
        g.story.sword = true;
        g.story.rift_wait = 1e9;
        g.hour = 10.0;
        g.others.hour = 10.0;
        on_the_road(&mut g);
        g.rest();
        g
    }
    fn on_the_road(g: &mut Game) {
        let p = g.world.terrain.at(Vec2::new(-236.0, 262.0));
        g.hero.go(Act::Free, 0.0);
        // Looking along it, towards the village.
        g.hero.place(p, -1.08);
        g.cam.jump(p, -1.08);
    }
    /// Everything but parcels, which have tests of their own.
    fn step(g: &mut Game, bot: &mut Bot) {
        g.fate.parcels.clear();
        bot.play(g, DT);
        g.events();
    }
    /// Waits until something is the case. False if it never is.
    fn until(g: &mut Game, secs: f32, f: impl Fn(&Game) -> bool) -> bool {
        let mut bot = Bot::new(0.5, 1);
        for _ in 0..(secs / DT) as usize {
            if f(g) {
                return true;
            }
            bot.relax(DT);
            step(g, &mut bot);
        }
        f(g)
    }
    /// Clicks through a conversation, giving the answers that lead to one of `want`, and else the
    /// first one. Returns everything that has been said.
    fn chat(g: &mut Game, want: &[&str]) -> String {
        let mut said = String::new();
        let mut bot = Bot::new(0.5, 1);
        for _ in 0..60_000 {
            let Some(t) = &g.talk else { break };
            if t.done() && !t.picks.is_empty() {
                let k = t.picks.iter().position(|p| want.contains(&p.1)).unwrap_or(0);
                g.talk_pick(k);
            } else {
                if t.t < 0.03 {
                    said += &format!("{}: {}\n", t.who, t.text);
                }
                g.talk_next();
            }
            bot.relax(DT);
            step(g, &mut bot);
        }
        assert!(g.talk.is_none(), "never stops talking: {said}");
        said
    }
    fn knows(g: &mut Game, flags: &[&'static str]) {
        for f in flags {
            g.story.set(f);
        }
    }
    const ALL: [&str; 6] = ["met souta", "met noriko", "met idris", "aimed", "duel", "warned"];

    #[test]
    fn they_turn_up_one_after_another() {
        let mut g = ready(4);
        assert!(!until(&mut g, 20.0, |g| g.others.coming.is_some()), "nobody has opened a parcel yet");
        g.fate.opened = 1;
        for o in [Souta, Noriko, Idris] {
            if o == Noriko {
                assert!(!until(&mut g, 20.0, |g| g.others.coming.is_some()), "too early for a sword");
                g.sheet.lvl = 6;
            }
            g.others.since = 200.0;
            on_the_road(&mut g);
            assert!(until(&mut g, 30.0, |g| g.others.coming == Some(o)), "{} does not come", o.key());
            assert!(until(&mut g, 1.0, |g| g.other(o).is_some()));
            let i = g.other(o).unwrap();
            let d = g.folk[i].pos.distance(g.hero.pos);
            assert!((40.0..130.0).contains(&d), "{} appears {d:.0} m away", o.key());
            assert_eq!(g.name_here(i), o.stranger());
            if o == Idris {
                // He waits.
                let p = g.folk[i].pos;
                g.hero.place(p + yaw_dir(g.folk[i].yaw) * 2.0, 0.0);
            } else {
                assert!(until(&mut g, 110.0, |g| g.folk[i].pos.distance(g.hero.pos) < 7.5), "{} got lost at {:.0}, {:.0} m away", o.key(), g.folk[i].pos, g.folk[i].pos.distance(g.hero.pos));
            }
            assert!(!g.story.has(o.flag()));
            g.begin_talk(o.key(), Some(i));
            let said = chat(&mut g, &[]);
            assert!(g.story.has(o.flag()), "{said}");
            assert_eq!(g.others.coming, None);
            assert_eq!(g.name_here(i), o.skill().0);
            until(&mut g, 2.0, |_| false);
            g.void_others();
            g.void_fate();
        }
        // All three of them have a place of their own, and nobody stands in the hill.
        until(&mut g, 60.0, |_| false);
        for o in [Souta, Noriko, Idris] {
            let p = g.folk[g.other(o).unwrap()].pos;
            assert!((p.y - g.on_ground(p).y).abs() < 1.0, "{} is at {p:.1}", o.key());
        }
        assert!(g.other(Collector).is_none());
    }

    /// The roads they walk are roads, for as long as anybody cares to watch.
    #[test]
    fn they_stay_on_their_road() {
        let mut g = ready(8);
        knows(&mut g, &ALL);
        until(&mut g, 1.0, |_| false);
        for (o, secs) in [(Souta, 420), (Noriko, 420)] {
            for k in 0..secs {
                // Somebody watches from close by, but not close enough to stop them.
                let i = g.other(o).unwrap();
                let p = g.folk[i].pos;
                if k % 20 == 0 {
                    let q = g.on_ground(p + yaw_dir(g.folk[i].yaw + PI * 0.5) * 14.0);
                    g.hero.place(q, 0.0);
                    g.hero.hp = g.sheet.max_hp();
                    g.cam.jump(q, 0.0);
                }
                until(&mut g, 1.0, |_| false);
                let p = g.folk[i].pos;
                let w = g.others.walk[o as usize];
                let (_, off) = nearest(&g.others.roads[w.road], p);
                assert!(off < 7.0, "{} is {off:.0} m off the road at {p:.0}", o.key());
                assert!((p.y - g.on_ground(p).y).abs() < 1.2, "{} hangs at {p:.1}", o.key());
            }
        }
    }

    #[test]
    fn lightning_can_be_taught() {
        // Runs in circles, stands still, or goes home.
        for (way, wins) in [("circle", true), ("wait", true), ("leave", false)] {
            let mut g = ready(6);
            knows(&mut g, &["met souta"]);
            g.film_other("souta", 3.0);
            g.other_does("practice souta");
            assert!(until(&mut g, 2.0, |g| g.others.task.is_some()));
            let mut bot = Bot::new(0.5, 3);
            let low = &mut 1.0_f32;
            let mut secs = 0.0;
            while g.others.task.is_some() {
                bot.relax(DT);
                match way {
                    "circle" => {
                        g.cam.yaw += 0.95 * DT;
                        bot.input.mv = Vec2::Y;
                    }
                    "leave" => bot.input.mv = Vec2::Y,
                    _ => {}
                }
                step(&mut g, &mut bot);
                *low = low.min(g.hero.hp / g.sheet.max_hp());
                secs += DT;
                assert!(secs < LESSON + 5.0);
            }
            println!("{way:<8} {secs:>4.0} s, health down to {:.0} %", *low * 100.0);
            assert_eq!(g.story.has("aimed"), wins, "{way}");
            assert!(g.hero.act != Act::Dead, "{way} is deadly");
            assert!(!g.foes.iter().any(|f| f.nest == FATE && f.alive()), "somebody stays behind");
            if wins {
                assert!(until(&mut g, 6.0, |g| g.talk.is_some()));
                chat(&mut g, &["souta_comes"]);
                assert!(g.sheet.has(Trinket::Charm));
                assert!(g.sheet.titles.iter().any(|t| t == "Moving Target"));
            }
        }
    }

    /// Fights whoever has asked for it. Whether he won, how long it took, and what it cost.
    fn fights(g: &mut Game, skill: f32, seed: u64) -> (bool, f32, f32) {
        let mut bot = Bot::new(skill, seed);
        let (mut harm, mut hp) = (0.0, g.hero.hp);
        g.rng = Rng::new(seed);
        while g.others.task.is_some() && g.hero.act != Act::Dead {
            bot.relax(DT);
            if g.quiet() {
                bot.input.mv = Vec2::ZERO;
            } else {
                bot.fight(g, 1e9);
            }
            step(g, &mut bot);
            harm += (hp - g.hero.hp).max(0.0) / g.sheet.max_hp();
            hp = g.hero.hp;
            assert!(bot.t < 300.0, "goes on for ever");
        }
        (g.hero.act != Act::Dead && !g.others.lost, bot.t, harm)
    }

    #[test]
    fn the_sword_can_be_beaten() {
        let mut won = 0;
        for lvl in [5, 8, 12, 17] {
            for skill in [0.35, 0.65, 0.9] {
                let mut line = format!("Noriko    lvl {lvl:>2} skill {skill:.2} ");
                for seed in 1..3 {
                    let mut g = ready(lvl);
                    knows(&mut g, &["met souta", "met noriko"]);
                    g.film_other("noriko", 4.0);
                    g.other_does("duel");
                    assert!(until(&mut g, 2.0, |g| g.others.duel()));
                    let i = g.other(Noriko).unwrap();
                    assert!(g.folk[i].hidden);
                    let (_, secs, harm) = fights(&mut g, skill, seed);
                    let ok = g.story.has("duel");
                    won += ok as u32;
                    line += &format!("| {} {secs:>3.0} s harm {harm:.1} ", if ok { "won " } else { "lost" });
                    assert!(g.hero.act != Act::Dead, "nobody dies in a duel");
                    assert!(!g.folk[i].hidden && g.arena.is_none() && !g.foes.iter().any(|f| f.breed == Breed::Noriko));
                    assert!(until(&mut g, 5.0, |g| g.talk.is_some()), "nobody says anything");
                    assert_eq!(g.hero.hp, g.sheet.max_hp());
                    chat(&mut g, &["noriko_later"]);
                    assert_eq!((ok, ok), (g.sheet.has(Trinket::Pass), g.others.stuck.is_some()));
                    if ok {
                        // It has an hour off, and then she has none.
                        assert!(g.folk[i].body.gear.is_none());
                        assert!(until(&mut g, 90.0, |g| g.others.stuck.is_none()));
                        assert!(g.folk[i].body.gear == Some(Gear::Holy));
                    }
                    assert_eq!(g.others.deaths, 0);
                }
                println!("{line}");
            }
        }
        assert!((12..=24).contains(&won), "{won} of 24 won");
    }

    #[test]
    fn the_night_ends() {
        let mut won = 0;
        for lvl in [8, 11, 16] {
            for skill in [0.35, 0.65, 0.9] {
                let mut line = format!("Collector lvl {lvl:>2} skill {skill:.2} ");
                for seed in 1..3 {
                    let mut g = ready(lvl);
                    knows(&mut g, &ALL);
                    g.hour = 23.0;
                    g.others.hour = 23.0;
                    assert!(until(&mut g, 40.0, |g| g.others.coming == Some(Collector)), "he does not come");
                    assert!(until(&mut g, 1.0, |g| g.other(Collector).is_some()));
                    let i = g.other(Collector).unwrap();
                    // One has to walk up to him.
                    assert!(!until(&mut g, 4.0, |g| g.talk.is_some()));
                    let p = g.folk[i].pos + yaw_dir(g.folk[i].yaw) * 6.5;
                    let p = g.on_ground(p);
                    g.hero.place(p, 0.0);
                    assert!(until(&mut g, 2.0, |g| g.talk.is_some()));
                    chat(&mut g, &[]);
                    assert!(until(&mut g, 2.0, |g| g.others.night()));
                    let mut taken = false;
                    let (mut harm, mut hp) = (0.0, g.hero.hp);
                    let mut bot = Bot::new(skill, seed);
                    g.rng = Rng::new(seed);
                    while g.others.task.is_some() && g.hero.act != Act::Dead {
                        bot.relax(DT);
                        if !g.quiet() {
                            bot.fight(&mut g, 1e9);
                        }
                        step(&mut g, &mut bot);
                        taken |= g.others.taken;
                        harm += (hp - g.hero.hp).max(0.0) / g.sheet.max_hp();
                        hp = g.hero.hp;
                        assert!(bot.t < 300.0, "goes on for ever");
                    }
                    let ok = g.hero.act != Act::Dead;
                    won += ok as u32;
                    line += &format!("| {} {:>3.0} s harm {harm:.1} ", if ok { "won " } else { "died" }, bot.t);
                    if ok {
                        assert!(taken, "he never got what he came for");
                        assert!(!g.others.taken && g.arena.is_none());
                        assert!(until(&mut g, 8.0, |g| g.talk.is_some()), "nobody says anything");
                        assert!(g.folk[g.other(Collector).unwrap()].body.mask.is_none(), "the mask is still on");
                        chat(&mut g, &[]);
                        assert!(until(&mut g, 8.0, |g| g.story.has("collected") && !g.quiet()));
                        assert!((5.0..7.5).contains(&g.hour), "it is {}", g.hour);
                        let i = g.other(Collector).unwrap();
                        assert!(g.folk[i].pos.distance(g.counter().0) < 0.5 && !g.folk[i].hidden);
                    } else {
                        // Gets up again, and so may he.
                        assert!(until(&mut g, 20.0, |g| g.hero.act != Act::Dead && !g.quiet()));
                        assert!(!g.others.taken && g.others.task.is_none() && !g.foes.iter().any(|f| f.breed == Breed::Collector));
                        assert!(!g.story.has("collected"));
                        assert_eq!(g.others.deaths, 1);
                    }
                }
                println!("{line}");
            }
        }
        assert!((8..=18).contains(&won), "{won} of 18 won");
    }

    /// Nobody who loses is worse off for it, and everybody may try again.
    #[test]
    fn losing_is_allowed() {
        let fall = |g: &mut Game| {
            g.hero.net = false;
            g.hero.safe = 0.0;
            g.hero.hp = 3.0;
            g.harm = 1.0;
            g.bite(9999.0);
        };
        let mut g = ready(9);
        knows(&mut g, &["met souta", "met noriko"]);
        g.film_other("noriko", 4.0);
        g.other_does("duel");
        for _ in 0..2 {
            assert!(until(&mut g, 3.0, |g| g.others.duel()));
            until(&mut g, 3.0, |_| false);
            fall(&mut g);
            assert!(g.hero.act != Act::Dead && g.others.deaths == 0);
            assert!(until(&mut g, 6.0, |g| g.talk.is_some()));
            assert!(g.others.task.is_none() && g.arena.is_none() && g.hero.hp == g.sheet.max_hp());
            let said = chat(&mut g, &["noriko_fight"]);
            assert!(said.contains("YOU LASTED 3 SECONDS") || said.contains("YOU LASTED 4 SECONDS") || said.contains("YOU LASTED 2 SECONDS"), "{said}");
        }
        g.void_others();
        assert!(!g.story.has("duel") && !g.sheet.has(Trinket::Pass));

        knows(&mut g, &ALL);
        for (k, had) in [(0, false), (1, true)] {
            on_the_road(&mut g);
            g.hour = 23.0;
            g.others.hour = 23.0;
            assert!(until(&mut g, 60.0, |g| g.others.coming == Some(Collector) && g.other(Collector).is_some()), "he does not come back");
            let i = g.other(Collector).unwrap();
            let p = g.on_ground(g.folk[i].pos + yaw_dir(g.folk[i].yaw) * 6.0);
            g.hero.place(p, 0.0);
            assert!(until(&mut g, 2.0, |g| g.talk.is_some()));
            chat(&mut g, &[]);
            assert!(until(&mut g, 2.0, |g| g.others.night()));
            until(&mut g, 2.5, |_| false);
            if had {
                for share in [0.6, 0.3] {
                    g.film_theirs(share);
                    until(&mut g, 4.0, |_| false);
                    g.hero.hp = g.sheet.max_hp();
                }
                assert!(g.others.taken);
                // Without Aldovic there is nobody to ask, and nothing falls over because of it.
                g.ask("hello?");
                until(&mut g, 1.0, |_| false);
                assert!(g.hud(1280.0, 720.0).contains("\"lost\":true"), "the page does not know");
            }
            fall(&mut g);
            assert!(g.hero.act == Act::Dead, "round {k}");
            assert!(until(&mut g, 20.0, |g| g.hero.act != Act::Dead && !g.quiet()));
            assert!(!g.others.taken && g.others.task.is_none() && g.arena.is_none() && !g.foes.iter().any(|f| f.breed == Breed::Collector));
            assert!(!g.story.has("collected") && g.others.deaths == k + 1);
            until(&mut g, 3.0, |_| false);
            assert!(!g.hud(1280.0, 720.0).contains("\"lost\":true"));
        }
    }

    #[test]
    fn a_second_comes_back_once_a_day() {
        let mut g = ready(6);
        g.gives(Trinket::Watch);
        until(&mut g, 1.0, |_| false);
        for (day, helps) in [(1, true), (1, false), (2, true)] {
            if day == 2 {
                assert!(until(&mut g, 20.0, |g| g.hero.act != Act::Dead && !g.quiet()));
                g.hour = 23.99;
                until(&mut g, 2.0, |_| false);
                assert!(g.hour < 1.0);
                assert_eq!(g.others.day, 2);
            }
            // Without the net that Aldovic holds.
            g.hero.net = false;
            g.hero.safe = 0.0;
            g.hero.hp = g.hero.hp.min(5.0);
            g.harm = 1.0;
            g.bite(9999.0);
            assert_eq!(g.hero.act != Act::Dead, helps, "day {day}");
        }
    }

    #[test]
    fn they_meet_in_the_evening() {
        let mut g = ready(9);
        knows(&mut g, &ALL);
        knows(&mut g, &["collected"]);
        until(&mut g, 1.0, |_| false);
        g.hour = 17.4;
        until(&mut g, 20.0, |_| false);
        assert!(g.other_is("evening"), "somebody is missing");
        let b = g.bench(2).0;
        for o in ONES {
            let p = g.folk[g.other(o).unwrap()].pos;
            assert!(p.distance(b) < 5.5, "{} is {:.0} m away", o.key(), p.distance(b));
        }
        // They stay when somebody joins them, and talk to him.
        let p = g.on_ground(b + yaw_dir(g.bench(2).1) * 4.6);
        g.hero.place(p, 0.0);
        g.cam.jump(p, 0.0);
        until(&mut g, 3.0, |_| false);
        assert!(g.other_is("evening"));
        let i = g.other(Souta).unwrap();
        g.begin_talk("souta", Some(i));
        let said = chat(&mut g, &[]);
        assert!(g.story.has("support"), "{said}");
        // Later they are gone, as soon as nobody looks.
        on_the_road(&mut g);
        g.hour = 22.6;
        until(&mut g, 30.0, |_| false);
        assert!(!ONES.iter().any(|o| g.others.walk[*o as usize].there));
        assert!(g.folk[g.other(Noriko).unwrap()].body.gear == Some(Gear::Holy) && g.others.stuck.is_none());
    }

    #[test]
    fn company_keeps_up() {
        for o in [Souta, Noriko] {
            let mut g = ready(8);
            knows(&mut g, &ALL);
            g.film_other(o.key(), 2.5);
            g.other_does(if o == Souta { "along souta" } else { "along noriko" });
            assert!(until(&mut g, 2.0, |g| g.others.along == Some(o)));
            let i = g.other(o).unwrap();
            let mut bot = Bot::new(0.5, 1);
            let asks = |g: &Game| matches!(g.reach(), Some((super::super::places::Use::Talk(j), ..)) if j == i);
            let mut asked = 0;
            // Down the road, round a corner, and through a fight.
            for k in 0..60 * 30 {
                bot.relax(DT);
                g.cam.yaw = 0.6 + (k as f32 * 0.004).sin() * 0.8;
                bot.input.mv = Vec2::Y;
                step(&mut g, &mut bot);
                let d = g.folk[i].pos.distance(g.hero.pos);
                assert!(k < 240 || d < 46.0, "{} falls {d:.0} m behind", o.key());
                asked += asks(&g) as u32;
            }
            // Only whoever stops is asked whether he wants to talk.
            assert!(asked < 120, "{} is in the way for {asked} of 1800 frames", o.key());
            bot.relax(DT);
            assert!((0..240).any(|_| {
                step(&mut g, &mut bot);
                asks(&g)
            }), "{} cannot be spoken to", o.key());
            let p = g.hero.pos;
            let n = g.foes.len();
            for a in 0..3 {
                let q = g.on_ground(p + yaw_dir(a as f32 * 2.1) * 6.0);
                let k = g.spawn(Breed::Slime, 3, q, 0.0, usize::MAX);
                g.foes[k].begin();
            }
            assert_eq!(g.foes.len(), n + 3);
            assert!(until(&mut g, 60.0, |g| !g.foes.iter().any(|f| f.hostile())), "{} does not help", o.key());
            // It is remembered, and it ends.
            let text = g.store();
            assert!(g.restore(&text));
            assert_eq!(g.others.along, Some(o));
            until(&mut g, 2.0, |_| false);
            g.other_does("home");
            assert_eq!(g.others.along, None);
        }
    }

    #[test]
    fn what_they_know_is_kept() {
        let mut g = ready(8);
        knows(&mut g, &ALL);
        for t in KEEPSAKES {
            g.sheet.trinkets |= 1 << t as u32;
        }
        (g.others.deaths, g.others.day, g.others.watch, g.others.ordered, g.others.along) = (7, 12, 11, true, Some(Noriko));
        let text = g.store();
        let mut h = ready(1);
        assert!(h.restore(&text));
        assert_eq!((h.others.deaths, h.others.day, h.others.watch, h.others.ordered, h.others.along), (7, 12, 11, true, Some(Noriko)));
        for t in KEEPSAKES {
            assert!(h.sheet.has(t), "{} is lost", t.name());
        }
        assert!(h.sheet.max_mp() > ready(8).sheet.max_mp());
        // Somebody new has none of it.
        h.new_story("Else");
        assert_eq!((h.others.deaths, h.others.day, h.others.along), (0, 1, None));
        assert!(!h.story.has("met souta") && !h.sheet.has(Trinket::Watch));
        // And what somebody has written into a file cannot do any harm.
        for bad in ["", "x", "-1 -1 -1 -1 king", "99999999999 0 0 0 idris", "1 2 3 4 collector"] {
            h.others.restore(bad);
            assert!(h.others.day >= 1 && h.others.along.is_none());
        }
        let _ = Btn::Use;
    }
}
