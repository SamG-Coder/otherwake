//! The quest: a chain of beats, each knowing what to say, where to go and what
//! has to happen before the next one.

use super::cam::Stand;
use super::data::*;
use super::foe::{Body, State};
use super::hero::Act;
use super::{Btn, Game, Note};
use crate::anim::Move;
use crate::cast::Who;
use crate::doll::Mood;
use crate::fx::{Elem, EMBER, SYSTEM};
use crate::math::*;
use crate::rig::bone;
use crate::world::{crypt, in_crypt, CRYPT, HALL_Y};
use glam::Vec3;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[repr(u8)]
pub enum Beat {
    Wake,
    Sword,
    Stone,
    Craft,
    Cast,
    Slimes,
    Moss,
    Points,
    Gate,
    Guild,
    Wolves,
    Alpha,
    Bind,
    Report,
    Ruins,
    Runes,
    Golem,
    Dagna,
    Ring,
    Crypt,
    Captain,
    Hall,
    King,
    Ask,
    Strike,
    End,
    Dawn,
    Free,
}

use Beat as B;

/// Key, quest, what to do, experience for finishing it.
pub const BEATS: [(Beat, &str, &str, &str, u32); 28] = [
    (B::Wake, "wake", "Cold Start", "Wake up", 0),
    (B::Sword, "sword", "Cold Start", "Take the sword from the hill", 10),
    (B::Stone, "stone", "Cold Start", "Touch the glowing stone", 10),
    (B::Craft, "craft", "Cold Start", "Tell Aldovic what kind of magic you want", 25),
    (B::Cast, "cast", "Cold Start", "Cast your spell", 25),
    (B::Slimes, "slimes", "Slime Review", "Defeat slimes in the meadow", 40),
    (B::Moss, "moss", "Slime Review", "Use Long Thought on the Moss Slime", 60),
    (B::Points, "points", "Slime Review", "Spend your points in the System", 20),
    (B::Gate, "gate", "Lanternrest", "Follow the road to the village", 30),
    (B::Guild, "guild", "Lanternrest", "Register with Maren at the guild hall", 40),
    (B::Wolves, "wolves", "Teeth in the Whisperwood", "Hunt Duskfangs in the Whisperwood", 80),
    (B::Alpha, "alpha", "Teeth in the Whisperwood", "Find what the pack is afraid of", 0),
    (B::Bind, "bind", "Teeth in the Whisperwood", "Bind the Alpha's Echo", 60),
    (B::Report, "report", "Teeth in the Whisperwood", "Report to Maren", 160),
    (B::Ruins, "ruins", "Untranslated", "Cross the bridge to the Sunken Ruins", 80),
    (B::Runes, "runes", "Untranslated", "Touch the runes in the order of the verse", 220),
    (B::Golem, "golem", "Untranslated", "Survive the Ruin Warden", 0),
    (B::Dagna, "dagna", "Untranslated", "Bring the Star Shard to Dagna", 200),
    (B::Ring, "ring", "The Gate", "Open the ring with Starfall", 80),
    (B::Crypt, "crypt", "The Gate", "Relieve the Sleepless Guards", 200),
    (B::Captain, "captain", "The Gate", "Face the Captain of the Long Watch", 0),
    (B::Hall, "hall", "The Unwaking King", "Go down to the hall", 0),
    (B::King, "king", "The Unwaking King", "End the king's dream", 0),
    (B::Ask, "ask", "The Unwaking King", "Ask for help", 0),
    (B::Strike, "strike", "The Unwaking King", "Together", 0),
    (B::End, "end", "The Unwaking King", "Listen", 0),
    (B::Dawn, "dawn", "Tomorrow", "Breathe", 0),
    (B::Free, "free", "Tomorrow", "Whatever you like", 0),
];

impl Beat {
    pub fn key(self) -> &'static str {
        BEATS[self as usize].1
    }
    pub fn quest(self) -> &'static str {
        BEATS[self as usize].2
    }
    pub fn from_key(k: &str) -> Option<Beat> {
        BEATS.iter().find(|b| b.1 == k).map(|b| b.0)
    }
}

/// How many slimes and wolves it takes.
const SLIMES: u32 = 5;
const WOLVES: u32 = 4;
const GUARDS: u32 = 4;

/// What a take is measured from: the world, or somebody's eyes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    World,
    Hero,
    King,
}

/// The king's face when the fire has gone out of him.
pub const FREED: Mood = Mood { lids: 0.26, ..Mood::new(0.80, -0.20) };

/// From how far away he leaps at the end, and where he lands.
const LEAP: (f32, f32) = (6.4, 1.85);

/// One camera move of a scene.
pub struct Take {
    pub secs: f32,
    pub eye: (Vec3, Vec3),
    pub look: (Vec3, Vec3),
    pub fov: (f32, f32),
}

/// When the king begins to get up, in his scene.
const KING_UP: f32 = 9.35;

pub type Cue = (f32, fn(&mut Game));

pub(super) fn cue(t: f32, f: fn(&mut Game)) -> Cue {
    (t, f)
}

pub struct Cine {
    pub name: &'static str,
    takes: Vec<Take>,
    cues: Vec<Cue>,
    next: usize,
    pub t: f32,
    /// Seconds to glide into the first take.
    ease: f32,
    /// Ends with a cut instead of gliding back to the hero.
    cuts: bool,
    /// Takes that stay with a face.
    on: Vec<(usize, On)>,
}

impl Cine {
    pub(super) fn new(name: &'static str, ease: f32, takes: Vec<Take>, cues: Vec<Cue>) -> Cine {
        Cine { name, takes, cues, next: 0, t: 0.0, ease, cuts: false, on: vec![] }
    }
    /// Takes as (seconds, eye from, eye to, look from, look to, field of view).
    #[allow(clippy::type_complexity)]
    pub fn one(name: &'static str, ease: f32, takes: &[(f32, Vec3, Vec3, Vec3, Vec3, f32)], cues: &[Cue]) -> Cine {
        let takes = takes.iter().map(|t| Take { secs: t.0, eye: (t.1, t.2), look: (t.3, t.4), fov: (t.5, t.5) }).collect();
        Cine::new(name, ease, takes, cues.to_vec())
    }
    /// Ends on the last picture, and the next one is the game again.
    pub(super) fn cutting(mut self) -> Cine {
        self.cuts = true;
        self
    }
    /// Take `i` stays with a face: its places are measured from the eyes.
    pub(super) fn with(mut self, i: usize, on: On) -> Cine {
        self.on.push((i, on));
        self
    }
    fn len(&self) -> f32 {
        self.takes.iter().map(|t| t.secs).sum()
    }
    /// What the present take is measured from.
    pub fn on(&self) -> On {
        let mut t = self.t;
        let i = self.takes.iter().position(|k| {
            t -= k.secs;
            t < 0.0
        });
        let i = i.unwrap_or(self.takes.len() - 1);
        self.on.iter().find(|o| o.0 == i).map_or(On::World, |o| o.1)
    }
    fn stand(&self) -> Stand {
        let mut t = self.t;
        for (i, k) in self.takes.iter().enumerate() {
            if t < k.secs || i + 1 == self.takes.len() {
                let s = smoothstep(0.0, 1.0, saturate(t / k.secs)) * 0.6 + 0.4 * saturate(t / k.secs);
                let ease = if self.cuts && i + 1 == self.takes.len() { -1.0 } else if i == 0 { self.ease } else { 0.0 };
                return Stand { eye: k.eye.0.lerp(k.eye.1, s), look: k.look.0.lerp(k.look.1, s), fov: lerp(k.fov.0, k.fov.1, s), ease };
            }
            t -= k.secs;
        }
        unreachable!("a scene has at least one take")
    }
}

pub struct Fade {
    pub t: f32,
    pub secs: f32,
    pub white: bool,
    then: Option<fn(&mut Game)>,
}

impl Fade {
    /// How much of the picture is covered.
    pub fn cover(&self) -> f32 {
        if self.then.is_some() { smoothstep(0.0, self.secs, self.t) } else { smoothstep(self.secs, 0.0, self.t) }
    }
}

/// A tear in the air with bad dreams on the other side.
pub struct Rift {
    pub pos: Vec3,
    pub lvl: u32,
    /// 0: closed; then the number of the wave.
    pub wave: u32,
    pub t: f32,
}

pub struct Story {
    pub beat: Beat,
    pub count: u32,
    /// Seconds into this beat.
    pub t: f32,
    /// Aldovic has introduced itself.
    pub met: bool,
    pub sword: bool,
    pub binding: bool,
    pub thinking: bool,
    pub hold_clock: bool,
    pub show_hero: bool,
    pub flags: BTreeSet<String>,
    /// Which of several remarks someone made last.
    pub last: HashMap<&'static str, usize>,
    pub cine: Option<Cine>,
    pub fade: Option<Fade>,
    /// Waystone to come back to.
    pub home: usize,
    pub stones: u32,
    pub chests: u32,
    /// Herbs already picked and when they are back.
    pub herbs: HashMap<usize, f32>,
    /// How far the crypt door has sunk.
    pub door: f32,
    pub gate: f32,
    pub rift: Option<Rift>,
    pub rift_wait: f32,
    pub fall: f32,
    /// The hour a sleeper asked to be woken at.
    pub until: f32,
    /// Seconds since a hand was put on the measuring stone; 0 when there is none.
    pub assay: f32,
    /// The evening before all of this, as long as it lasts.
    pub past: Option<super::past::Past>,
}

impl Default for Story {
    fn default() -> Self {
        let mut s = Story {
            beat: Beat::Free,
            count: 0,
            t: 0.0,
            met: true,
            sword: true,
            binding: true,
            thinking: true,
            hold_clock: false,
            show_hero: true,
            flags: BTreeSet::new(),
            last: HashMap::new(),
            cine: None,
            fade: None,
            home: 0,
            stones: 0,
            chests: 0,
            herbs: HashMap::new(),
            door: 0.0,
            gate: 0.0,
            rift: None,
            rift_wait: 90.0,
            fall: 0.0,
            until: 7.0,
            assay: 0.0,
            past: None,
        };
        s.unlock();
        s
    }
}

impl Story {
    pub fn has(&self, f: &str) -> bool {
        self.flags.contains(f)
    }
    pub fn set(&mut self, f: &str) {
        self.flags.insert(f.to_string());
    }
    /// What the present beat already allows.
    pub fn unlock(&mut self) {
        let b = self.beat;
        self.met = b > Beat::Wake;
        self.sword = b > Beat::Sword;
        self.thinking = b >= Beat::Moss;
        self.binding = b >= Beat::Bind;
        self.gate = if b > Beat::Ring { 1.0 } else { 0.0 };
        self.door = if b > Beat::Captain { 1.0 } else { 0.0 };
    }
}

pub fn known_effect(e: &str) -> bool {
    let k = e.split(' ').next().unwrap_or("");
    ["met", "beat", "flag", "register", "give", "gold", "weapon", "shop", "forge", "sleep", "title", "xp", "end", "free", "measure", "sign", "show", "name", "drop", "parcel", "survey", "trinket"].contains(&k) || (k == "other" && super::others::DOES.contains(&e.split(' ').nth(1).unwrap_or("")))
}

/// A name as it may be written down.
pub fn clean(name: &str) -> String {
    let name: String = name.chars().filter(|c| c.is_alphanumeric() || " '-".contains(*c)).take(18).collect();
    let name = name.trim();
    if name.is_empty() { "Traveller".into() } else { name.into() }
}

impl Game {
    /// A fresh life.
    pub fn new_story(&mut self, name: &str) {
        self.sheet = super::hero::Sheet { name: clean(name), ..Default::default() };
        self.story = Story { beat: Beat::Wake, ..Story::default() };
        self.story.unlock();
        self.reset();
        self.fate.forget();
        self.others.forget();
        self.fill_village();
        self.hour = 7.5;
        self.meter = 0.42;
        let s = self.world.spot("start");
        self.hero = super::hero::Hero::new(&self.stage, &self.sheet, s.pos, s.yaw);
        self.hero.go(Act::Lie, 0.0);
        self.cam.jump(s.pos, s.yaw);
        self.aldovic = super::aldovic::Aldovic::new(s.pos + Vec3::Y * 2.2);
    }

    /// Clears the board: creatures, spells, scenes. Places fill up again by themselves.
    pub fn reset(&mut self) {
        self.foes.clear();
        self.shots.clear();
        self.falls.clear();
        self.waves.clear();
        self.echoes.clear();
        self.remnant = None;
        self.arena = None;
        self.talk = None;
        self.stall = None;
        self.fresh = [0; 5];
        self.lull = 0.0;
        self.story.assay = 0.0;
        self.story.cine = None;
        self.story.fade = None;
        self.story.rift = None;
        self.fires = 0.0;
        self.gloom = 0.0;
        self.hero.thinking = false;
        self.slow = (1.0, 0.0);
        self.reso = Default::default();
        self.fate.lift();
        self.others.lift();
        self.others_whole();
        for n in &mut self.nests {
            n.live = false;
            n.wait = 0.0;
        }
        self.fx.clear();
    }

    pub fn settle_world(&mut self) {
        use super::foe::Nest;
        let at = |g: &Game, x: f32, z: f32| g.world.terrain.at(glam::Vec2::new(x, z));
        let spot = |g: &Game, n: &str| g.world.spot(n).pos;
        let mut v = vec![
            Nest::new(Breed::Slime, 1, spot(self, "slimes"), 15.0, 6, 70.0),
            Nest::new(Breed::Slime, 2, at(self, -205.0, 205.0), 9.0, 3, 90.0),
            Nest::new(Breed::Moss, 2, at(self, -96.0, 196.0), 9.0, 2, 120.0),
            Nest::new(Breed::Slime, 3, at(self, 92.0, 118.0), 12.0, 4, 120.0),
            // Over the bridge.
            Nest::new(Breed::Moss, 4, at(self, 34.0, -168.0), 9.0, 2, 150.0),
            Nest::new(Breed::Wolf, 3, at(self, -196.0, -204.0), 10.0, 2, 150.0),
            Nest::new(Breed::Wolf, 4, at(self, -276.0, -240.0), 11.0, 3, 180.0),
            Nest::new(Breed::Wolf, 4, at(self, -350.0, -252.0), 12.0, 3, 180.0),
            // The north road.
            Nest::new(Breed::Cutter, 5, at(self, 8.0, -286.0), 6.0, 2, 200.0),
            Nest::new(Breed::Cinder, 6, at(self, 74.0, -356.0), 11.0, 4, 200.0),
            Nest::new(Breed::Wolf, 6, at(self, 28.0, -420.0), 12.0, 3, 220.0),
            Nest::new(Breed::Prodder, 7, at(self, 172.0, -400.0), 9.0, 3, 240.0),
            // The camp.
            Nest::new(Breed::Cutter, 6, spot(self, "camp"), 7.0, 3, 260.0),
            Nest::new(Breed::Prodder, 6, at(self, 66.0, -272.0), 5.0, 2, 260.0),
        ];
        let mut foreman = Nest::new(Breed::Foreman, 7, at(self, 68.0, -258.0), 2.0, 1, 0.0);
        foreman.on = true;
        v.push(foreman);
        let mut night = Nest::new(Breed::Nocturne, 18, at(self, 128.0, -14.0), 10.0, 1, 600.0);
        night.night = true;
        v.push(night);
        self.nests = v;
        self.fill_village();
    }

    /// Nobody is in charge of the hero right now.
    pub fn quiet(&self) -> bool {
        self.title_on || self.talk.is_some() || self.stall.is_some() || self.story.cine.is_some() || self.story.fade.as_ref().is_some_and(|f| f.then.is_some()) || self.story.past.as_ref().is_some_and(|p| p.part != super::past::Part::Street)
    }

    // ------------------------------------------------------------ From beat to beat

    pub fn next_beat(&mut self) {
        let now = self.story.beat;
        let xp = BEATS[now as usize].4;
        let next = BEATS[(now as usize + 1).min(BEATS.len() - 1)].0;
        self.enter(next);
        if now.quest() != next.quest() && now > Beat::Wake {
            let t = format!("Quest complete: {}", now.quest());
            self.toast("quest", &t, "");
            self.fx.ui("quest");
        }
        self.gain_xp(xp);
        self.save();
    }

    /// Starts a beat. Also used by the save file, so it must not hand out anything.
    pub fn enter(&mut self, b: Beat) {
        self.story.beat = b;
        self.story.count = 0;
        self.story.t = 0.0;
        self.story.unlock();
        if b == Beat::Points && self.sheet.points == 0 {
            self.enter(Beat::Gate);
        }
    }

    /// Quest, task and place, as the player should see them.
    pub fn objective(&self) -> (&'static str, String, Option<Vec3>) {
        let s = &self.story;
        if let Some((quest, task, at)) = self.errand() {
            return (quest, task.into(), at);
        }
        let (_, _, quest, task, _) = BEATS[s.beat as usize];
        let spot = |n: &str| Some(self.world.spot(n).pos);
        let folk = |w: Who| self.folk.iter().find(|f| f.who == w).map(|f| f.pos);
        let mut text = task.to_string();
        let mut at = None;
        match s.beat {
            B::Sword => at = Some(self.sword_spot()),
            B::Stone => at = Some(self.world.waystones[0].1.pos),
            B::Craft => text = "Press T and tell Aldovic what kind of magic you want".into(),
            B::Cast => text = "Cast your spell with 1".into(),
            B::Slimes => {
                text = format!("{task} ({}/{SLIMES})", s.count);
                at = spot("slimes");
            }
            B::Moss => at = self.foes.iter().find(|f| f.breed == Breed::Moss && f.hostile() && f.nest == usize::MAX).map(|f| f.pos),
            B::Points => text = format!("Spend your {} points: open the System with Tab", self.sheet.points),
            B::Gate => at = folk(Who::Tobb),
            B::Guild | B::Report => at = folk(Who::Maren),
            B::Wolves => {
                text = format!("{task} ({}/{WOLVES})", s.count);
                let hero = self.hero.pos;
                // The nearest pack that has anyone left in it.
                let full = |i: usize| !self.nests[i].live || self.foes.iter().any(|f| f.nest == i && f.alive());
                let packs = (0..self.nests.len()).filter(|i| self.nests[*i].breed == Breed::Wolf && self.nests[*i].pos.x < -150.0 && full(*i));
                at = packs.map(|i| self.nests[i].pos).min_by(|a, b| a.distance(hero).total_cmp(&b.distance(hero))).or(spot("den"));
            }
            B::Alpha => at = spot("den"),
            B::Bind => at = self.remnant.map(|r| r.0).or(spot("den")),
            B::Ruins => at = spot("ruins"),
            B::Runes => {
                if !s.has("plate") {
                    text = "Look at the inscription".into();
                    at = Some(self.plate_spot().pos);
                } else {
                    text = format!("{task} ({}/4)", s.count);
                    at = spot("golem").map(|_| self.world.spot("ruins").pos.lerp(self.world.spot("gate front").pos, 0.55));
                }
            }
            B::Golem => at = self.boss().map(|i| self.foes[i].pos).or(spot("gate front")),
            B::Dagna => at = folk(Who::Dagna),
            B::Ring => at = spot("gate front"),
            B::Crypt | B::Captain | B::Hall => {
                if !in_crypt(self.hero.pos) {
                    text = "Step through the Gate".into();
                    at = spot("gate front");
                } else if s.beat == B::Crypt {
                    text = format!("{task} ({}/{GUARDS})", s.count.min(GUARDS));
                    let near = self.foes.iter().filter(|f| f.breed == Breed::Guard && f.hostile()).map(|f| f.pos);
                    let hero = self.hero.pos;
                    at = near.min_by(|a, b| a.distance(hero).total_cmp(&b.distance(hero))).or(spot("crypt door"));
                } else if s.beat == B::Captain {
                    at = spot("crypt door");
                } else {
                    at = spot("throne");
                }
            }
            B::King => {
                if !in_crypt(self.hero.pos) {
                    at = spot("gate front");
                }
            }
            B::Free => {
                if let Some(r) = &s.rift {
                    text = if r.wave == 0 { format!("A rank {} rift has opened", rank(r.lvl)) } else { format!("Close the rift, wave {} of 3", r.wave) };
                    at = Some(r.pos);
                } else if s.has("camp") && !s.has("campdone") {
                    text = "Bounty: retire the Goblin Foreman".into();
                    at = spot("camp");
                }
            }
            _ => {}
        }
        (quest, text, at)
    }

    /// What was said or done moves the story on.
    pub fn effect(&mut self, e: &'static str) {
        let (k, arg) = e.split_once(' ').unwrap_or((e, ""));
        let n = || arg.split(' ').next_back().and_then(|x| x.parse::<u32>().ok()).unwrap_or(1);
        match k {
            "met" => {
                self.end_talk();
                self.next_beat();
                self.hero.go(Act::Do(Move::Rise), 0.0);
                self.hero.net = true;
                self.fx.ui("system");
            }
            "beat" => self.next_beat(),
            "flag" => {
                self.story.set(arg);
                if arg == "camp" {
                    self.toast("quest", "New bounty: Goblin Foreman", "Goblin camp, off the north road");
                } else if arg == "nocturne" {
                    self.toast("note", "Rumour noted", "Something black walks by the lake at night");
                }
            }
            "register" => {
                let l = [format!("Name: {}", self.sheet.name), "Class: Prompter".into(), "Rank: E".into(), "Special skill: other".into()];
                self.window("Adventurer registered", &l);
                self.title("Truck Survivor (posthumous)");
            }
            "give" => self.gain(Item::Potion, n()),
            "gold" => self.gain_gold(n()),
            "xp" => self.gain_xp(n()),
            "title" => {
                let t = arg.trim_matches('"').to_string();
                self.title(&t);
            }
            "weapon" => {
                let i = n() as usize;
                self.sheet.owned |= 1 << i;
                self.sheet.weapon = i;
                let w = &WEAPONS[i];
                self.window(&format!("Obtained: {}", w.name), &[format!("Attack {}", (w.atk + 3.0 * self.sheet.plus as f32) as u32), w.text.to_string()]);
                if i == 2 {
                    self.sheet.items[Item::Star as usize] = self.sheet.items[Item::Star as usize].saturating_sub(1);
                }
            }
            "shop" => {
                let with = self.talk.as_ref().and_then(|t| t.with);
                self.emit(|j| {
                    j.str("e", "shop").str("k", arg);
                });
                self.end_talk();
                if let Some(i) = with {
                    self.open_stall(arg, i);
                }
            }
            "forge" => {
                if let Some(t) = &mut self.talk {
                    t.wait = 4.4;
                }
                if let Some(f) = self.folk.iter_mut().find(|f| f.who == Who::Dagna) {
                    f.play = Some((Move::Hammer, 4.2));
                }
            }
            "measure" => self.begin_assay(),
            "sign" => self.sign(),
            "show" => self.show_thing(arg),
            "name" => self.ask_name(),
            "drop" => self.drop_out(),
            "parcel" => self.parcel(arg),
            "survey" => self.surveyed(arg),
            "other" => self.other_does(arg),
            "trinket" => {
                if let Some(t) = KEEPSAKES.into_iter().find(|t| t.key() == arg) {
                    self.gives(t);
                }
            }
            "sleep" => {
                self.story.until = arg.parse().unwrap_or(7.0);
                self.end_talk();
                self.fade(0.9, false, |g| {
                    g.hour = g.story.until;
                    g.rest();
                    g.say("Good morning. Well, good something. I kept watch. Nothing happened, very attentively.");
                });
            }
            "end" => {
                self.end_talk();
                self.king_rises();
            }
            "free" => {
                self.end_talk();
                self.enter(Beat::Free);
                self.story.rift_wait = 40.0;
                self.title("Morning Person");
                self.emit(|j| {
                    j.str("e", "credits");
                });
                self.save();
            }
            _ => unreachable!("the script test knows every effect: {e}"),
        }
    }

    pub fn title(&mut self, t: &str) {
        debug_assert!(TITLES.iter().any(|x| x.0 == t), "nobody knows what {t} is for");
        if !self.sheet.titles.iter().any(|x| x == t) {
            self.sheet.titles.push(t.to_string());
            self.toast("title", "New title", t);
        }
    }

    /// Everything is well again: beds, waystones, new mornings.
    pub fn rest(&mut self) {
        self.hero.hp = self.sheet.max_hp();
        self.hero.mp = self.sheet.max_mp();
        self.hero.sp = self.sheet.max_sp();
        self.hero.focus = 1.0;
        self.hero.assist = 0.0;
        self.hero.net = true;
        self.hero.cools = [0.0; 4];
    }

    /// Covers the picture, does something unseen, and shows it again.
    pub fn fade(&mut self, secs: f32, white: bool, then: fn(&mut Game)) {
        self.story.fade = Some(Fade { t: 0.0, secs, white, then: Some(then) });
    }

    // ------------------------------------------------------------ Every frame

    pub fn step_story(&mut self, dt: f32, real: f32) {
        self.story.t += real;
        if let Some(f) = &mut self.story.fade {
            f.t += real;
            if f.t >= f.secs {
                if let Some(then) = f.then.take() {
                    f.t = 0.0;
                    f.secs *= 1.2;
                    then(self);
                } else {
                    self.story.fade = None;
                }
            }
        }
        self.step_cine(real);
        if self.story.past.is_some() {
            self.last_leap();
            return self.step_past(dt, real);
        }
        self.step_assay(real);
        self.hold_king();
        self.last_leap();
        self.step_places(dt);
        if self.hero.act == Act::Dead {
            self.dead_t += real;
            if self.dead_t > 3.4 && self.story.fade.is_none() {
                self.fade(0.7, false, |g| g.respawn());
            }
            return;
        }
        if self.hero.act == Act::Lie {
            if self.story.t > 3.2 && self.talk.is_none() {
                self.begin_talk("wake", None);
            }
            return;
        }
        if !self.quiet() {
            self.step_beat(dt, real);
            self.step_king(dt);
            self.step_arena();
        }
        if self.story.beat > Beat::Points {
            self.step_rift(dt);
        }
    }

    fn step_beat(&mut self, _dt: f32, _real: f32) {
        let p = self.hero.pos;
        let t = self.story.t;
        let near = |g: &Game, n: &str, r: f32| g.world.spot(n).pos.distance(p) < r;
        match self.story.beat {
            B::Craft if t > 14.0 => self.say_once("craft", 45.0, "Try something like \"three fire bolts that home in\", or \"a ring of ice around me\". Or anything else. I like surprises."),
            B::Points => {
                if self.sheet.points == 0 {
                    self.next_beat();
                }
            }
            B::Moss => {
                if !self.foes.iter().any(|f| f.breed == Breed::Moss && f.nest == usize::MAX) {
                    if t > 1.6 {
                        self.moss_arrives();
                    }
                } else if t > 3.0 && !self.hero.thinking && !self.story.has("thought") {
                    self.say_once("think", 14.0, "The moss soaks up everything. Press R and let me think. The world slows down, and I'll show you where it's thin.");
                }
                if self.hero.thinking {
                    self.story.set("thought");
                }
            }
            B::Alpha => {
                if near(self, "den", 90.0) {
                    let s = self.world.spot("den");
                    let away = -yaw_dir(s.yaw);
                    let i = self.boss_here(Breed::Alpha, 5, s.pos + away * 6.0, s.yaw);
                    if flat(self.foes[i].pos - p).length() < 17.0 {
                        self.alpha_scene(i);
                    }
                }
            }
            B::Bind => {
                if self.remnant.is_none() && t > 1.0 {
                    let s = self.world.spot("den").pos;
                    self.remnant = Some((s, Breed::Alpha, 5, 1e9));
                }
                if t > 2.5 {
                    self.say_once("bind", 40.0, "There's something left of it. It isn't angry any more. Stand next to it and press F. I'll hold the door.");
                }
            }
            B::Ruins | B::Runes | B::Golem => {
                if near(self, "ruins", 110.0) {
                    let s = self.world.spot("golem");
                    let i = self.boss_here(Breed::Golem, 7, s.pos, s.yaw);
                    // Back after a fall: it lay down again.
                    let f = &self.foes[i];
                    if self.story.beat == B::Golem && f.state == State::Sleep && flat(f.pos - p).length() < 24.0 {
                        self.golem_scene();
                        return;
                    }
                }
                if self.story.beat == B::Ruins && near(self, "ruins", 34.0) {
                    self.next_beat();
                    self.say("Look at this place. Four hundred years of nobody dusting. There's writing over there, on the slab.");
                }
            }
            B::Crypt if in_crypt(p) => {
                if self.story.count >= GUARDS {
                    if p.z < CRYPT.z - 40.0 {
                        self.next_beat();
                    }
                    return;
                }
                // Whoever has not been relieved yet is at their post.
                let up = self.foes.iter().filter(|f| f.breed == Breed::Guard && f.alive() && !f.echo).count() as u32;
                for k in self.story.count + up..GUARDS {
                    let (x, z) = [(-1.8, -27.0), (1.8, -34.0), (-6.0, -50.0), (6.5, -53.0)][k as usize];
                    let i = self.spawn(Breed::Guard, 8, crypt(x, 0.0, z), PI, usize::MAX);
                    self.foes[i].still = true;
                }
            }
            B::Captain if in_crypt(p) => {
                let s = self.world.spot("crypt door");
                let i = self.boss_here(Breed::Captain, 9, s.pos + Vec3::Z * 4.0, PI);
                if self.foes[i].state == State::Sleep && flat(self.foes[i].pos - p).length() < 13.0 {
                    self.captain_scene(i);
                }
            }
            B::Hall if in_crypt(p) => {
                let s = self.world.spot("throne");
                if p.z < CRYPT.z - 78.0 {
                    self.boss_here(Breed::King, 10, s.pos + Vec3::new(0.0, 0.0, -0.9), PI);
                    self.fires = damp(self.fires, 0.0, 1.0, 0.02);
                }
                if p.z < CRYPT.z - 107.0 {
                    self.king_scene();
                }
            }
            B::King if in_crypt(p) => {
                // Back after a fall: he is waiting, the fires are lit.
                self.fires = 5.0;
                if !self.foes.iter().any(|f| f.breed == Breed::King && f.alive()) {
                    let s = self.world.spot("hall centre");
                    let i = self.spawn(Breed::King, 10, s.pos + Vec3::Z * -12.0, PI, usize::MAX);
                    self.foes[i].aware = true;
                    self.foes[i].set(State::Chase);
                }
                self.arena = Some((self.world.spot("hall centre").pos, 22.5));
            }
            // Left in the middle of the last scene: back to the question.
            B::Strike | B::End if self.king_face().is_none() && self.story.fade.is_none() => {
                self.story.flags.remove("asked");
                self.story.flags.remove("struck");
                self.enter(Beat::Ask);
            }
            B::Ask => self.step_ask(),
            B::Strike => {
                self.gloom = damp(self.gloom, 0.0, 1.5, 0.02);
                self.hero.safe = 1.0;
                if let Some(f) = self.foes.iter_mut().find(|f| f.breed == Breed::King) {
                    f.t = f.t.min(1.2);
                }
                if self.input.take(Btn::Attack) || self.hero.act == Act::Swing(0) {
                    self.last_strike();
                }
            }
            B::Dawn if t > 3.0 => self.begin_talk("after", None),
            // Midnight, after four hundred years.
            B::End if t > 2.63 && !self.story.has("struck") => {
                self.story.set("struck");
                self.fx.ui("bell");
                self.fx.jolt(0.12);
            }
            _ => {}
        }
        // The door holds until the Captain lets go.
        if in_crypt(p) && self.story.beat <= B::Captain {
            let z = CRYPT.z - 71.2;
            self.hero.pos.z = self.hero.pos.z.max(z);
        }
        if self.story.beat > B::Captain && self.story.door < 1.0 {
            self.story.door = (self.story.door + 0.004).min(1.0);
        }
    }

    // ------------------------------------------------------------ Bosses

    /// The living boss that has noticed the hero.
    pub fn boss(&self) -> Option<usize> {
        self.foes.iter().position(|f| f.info().boss && f.alive() && !f.echo && f.aware)
    }
    /// Makes sure that one stands there, asleep, and tells which.
    fn boss_here(&mut self, b: Breed, lvl: u32, at: Vec3, yaw: f32) -> usize {
        if let Some(i) = self.foes.iter().position(|f| f.breed == b && !f.echo) {
            return i;
        }
        let i = self.spawn(b, lvl, at, yaw, usize::MAX);
        self.foes[i].set(State::Sleep);
        i
    }
    /// Uses one attack of a creature's list at once, whatever it was doing.
    pub fn force(&mut self, i: usize, blow: usize) {
        let mut v = std::mem::take(&mut self.foes);
        if let Some(f) = v.get_mut(i) {
            f.blow = blow;
            f.set(State::Strike);
            self.begin_blow(f);
        }
        v.append(&mut self.foes);
        self.foes = v;
    }
    /// The name of a great one across the picture, for so many seconds.
    fn card(&mut self, b: Breed, secs: f32) {
        let i = b.info();
        let sub = match b {
            Breed::Alpha => "First among teeth",
            Breed::Golem => "Told to wait, and did",
            Breed::Captain => "Four hundred years on shift",
            Breed::King => "He wished for a world without an end",
            Breed::Foreman => "Middle management",
            Breed::Nocturne => "The crickets have stopped",
            Breed::Bailiff => "Here about the shelf",
            Breed::Double => "Knows every move",
            Breed::Noriko => "And the woman it will not let go of",
            Breed::Collector => "Number 4,022,000",
            _ => "",
        };
        self.emit(|j| {
            j.str("e", "boss").str("n", i.name).str("s", sub).str("r", i.rank).num("d", secs);
        });
        self.fx.ui("boss");
    }
    fn wake(&mut self, b: Breed, m: Move, blend: f32) {
        if let Some(f) = self.foes.iter_mut().find(|f| f.breed == b && !f.echo) {
            f.set(State::Show(m));
            f.aware = true;
            match &mut f.body {
                Body::Man(h) => h.cross(blend),
                Body::Dog(d) => d.cross(blend),
                Body::Gel(_) => {}
            }
        }
    }

    /// The scene is over, the fight begins: he does not take his eyes off it, and gets a moment to
    /// find his feet.
    fn face_off(&mut self, b: Breed) {
        let Some(f) = self.foes.iter_mut().find(|f| f.breed == b && !f.echo) else { return };
        f.begin();
        f.wait(1.9);
        let (id, p) = (f.id, f.pos);
        self.cam.yaw = dir_yaw(flat(p - self.hero.pos));
        if self.keep_eyes {
            self.hero.lock = Some(id);
        }
    }

    /// The end of a great one gets pictures of its own: the last blow from the side, the fall from
    /// below.
    pub fn great_fall(&mut self, id: u32) {
        let me = self.hero.pos;
        if self.quiet() || self.hero.act == Act::Dead || self.foes.iter().any(|f| f.after_hero() && f.pos.distance(me) < 18.0) {
            return;
        }
        let Some(f) = self.foes.iter().find(|f| f.id == id) else { return };
        let (c, size, tall) = (f.pos, f.radius(), f.height());
        let d = flat(c - me).normalize_or(yaw_dir(self.hero.yaw));
        let r = Vec3::new(-d.z, 0.0, d.x);
        let mid = me.lerp(c, 0.55) + Vec3::Y * (0.54 * tall).min(1.9);
        let from = |s: f32| mid + r * s * (3.3 + 1.4 * size + 1.05 * (tall - 1.8).max(0.0)) + Vec3::Y * 0.10;
        let s = if self.world.clear(mid, from(-1.0), 0.3) > self.world.clear(mid, from(1.0), 0.3) { -1.0 } else { 1.0 };
        if self.world.clear(mid, from(s), 0.3) < 0.8 {
            return;
        }
        let low = c + (r * s * 0.75 + d * 0.65).normalize() * (2.5 + 1.6 * size) + Vec3::Y * 0.45;
        let low = Vec3::new(low.x, low.y.max(self.world.floor(low + Vec3::Y) + 0.30), low.z);
        let up = Vec3::Y;
        self.hero.lock = None;
        self.slow(0.16, 0.95);
        self.story.cine = Some(Cine::new(
            "fall",
            0.0,
            vec![
                Take { secs: 0.95, eye: (from(s) + up * 0.1, from(s) - r * s * 0.35), look: (mid, mid + d * 0.15), fov: (0.66, 0.60) },
                Take { secs: 1.55, eye: (low, low + up * 0.06 - d * 0.15), look: (c + up * 0.60 * tall, c + up * 0.24 * tall), fov: (0.78, 0.72) },
            ],
            vec![],
        ));
    }

    /// Fights with the great ones stay inside a circle until one side is done.
    fn step_arena(&mut self) {
        if matches!(self.story.beat, B::King | B::Ask | B::Strike) {
            return;
        }
        let Some(i) = self.boss() else {
            self.arena = None;
            return;
        };
        let f = &self.foes[i];
        if self.arena.is_none() && f.pos.distance(self.hero.pos) < 16.0 && !matches!(f.state, State::Show(_)) {
            let (c, r) = match f.breed {
                Breed::Alpha => (self.world.spot("den").pos, 18.0),
                Breed::Golem => (self.world.spot("ruins").pos.lerp(self.world.spot("gate front").pos, 0.55), 21.0),
                Breed::Captain => (crypt(0.0, 0.0, -56.0), 15.4),
                // The others can be run away from.
                _ => {
                    if !self.story.has(f.breed.key()) {
                        let b = f.breed;
                        self.story.set(b.key());
                        self.card(b, 3.4);
                    }
                    return;
                }
            };
            self.arena = Some((c, r));
        }
    }

    /// Bosses change their minds when it gets serious.
    pub fn milestones(&mut self, i: usize) {
        let f = &self.foes[i];
        if f.echo || !f.info().boss {
            return;
        }
        let k = f.hp / f.max;
        let id = f.id;
        let story = self.story.beat;
        match (f.breed, f.stage) {
            (Breed::Alpha, 0) if k < 0.55 => {
                self.foes[i].stage = 1;
                self.force(i, 4);
                self.look_at(Some(id), 0.75, |_| {});
            }
            (Breed::Nocturne, s) if (s == 0 && k < 0.7) || (s == 1 && k < 0.35) => {
                self.foes[i].stage = s + 1;
                self.force(i, 4);
                self.look_at(Some(id), 0.75, |_| {});
            }
            (Breed::Foreman, 0) if k < 0.5 => {
                self.foes[i].stage = 1;
                self.foes[i].glow = 1.6;
                self.say("He's angry now. He was angry before, but now it's organised.");
                self.look_at(Some(id), 0.85, |_| {});
            }
            (Breed::Golem, 0) if k < 0.5 => {
                self.foes[i].stage = 1;
                self.foes[i].glow = 2.4;
                let c = self.foes[i].center();
                self.fx.blast(Elem::Fire, c, 2.6);
                self.fx.ui("boss");
                self.say("The heart's running hot. It's going to be quicker now, and it'll break more easily.");
            }
            (Breed::Captain, 0) if k < 0.5 => {
                self.foes[i].stage = 1;
                self.foes[i].glow = 2.0;
                self.say("It's stopped being formal. Watch the third cut.");
                self.look_at(Some(id), 0.85, |_| {});
            }
            (Breed::King, 0) if k <= 0.505 => {
                self.foes[i].stage = 1;
                if story == B::King {
                    // For the first time in the fight his eyes are open.
                    self.look_at(Some(id), 1.15, |g| {
                        if let Some(i) = g.foes.iter().position(|f| f.breed == Breed::King && !f.echo) {
                            g.king_stirs(i);
                        }
                    });
                } else {
                    self.foes[i].glow = 2.2;
                    self.look_at(Some(id), 0.85, |_| {});
                }
            }
            (Breed::King, 1) if k <= 0.155 && story == B::King => {
                self.lights_out(i);
            }
            _ => {}
        }
    }

    /// Below this, a blow cannot take a creature yet: scenes come first.
    pub fn floor_hp(&self, i: usize) -> f32 {
        let f = &self.foes[i];
        match f.breed {
            // They only want to know, and whoever only wants to know stops in time.
            Breed::Noriko => return super::others::YIELDS * f.max,
            Breed::Collector => return if f.stage < 2 { 0.33 } else if self.others.taken { 0.14 } else { super::others::YIELDS } * f.max,
            _ => {}
        }
        if f.breed != Breed::King || f.echo {
            return 0.0;
        }
        match self.story.beat {
            B::King if f.stage == 0 => 0.5 * f.max,
            B::King => 0.15 * f.max,
            B::Ask | B::Strike | B::End => 0.1 * f.max,
            _ => 0.0,
        }
    }

    // ------------------------------------------------------------ Scenes

    pub fn play(&mut self, c: Cine) {
        self.hero.speed = 0.0;
        self.hero.vel = Vec3::ZERO;
        self.hero.sprint = false;
        self.hero.lock = None;
        if matches!(self.hero.act, Act::Swing(_) | Act::Heavy | Act::Guard | Act::Dodge | Act::Cast(_) | Act::Sever) {
            self.hero.go(Act::Free, 0.25);
        }
        self.stop_thinking();
        self.reso.stop_looking();
        self.shots.clear();
        self.falls.clear();
        self.waves.clear();
        self.aldovic.hush();
        self.story.cine = Some(c);
    }

    fn step_cine(&mut self, real: f32) {
        let Some(c) = &mut self.story.cine else { return };
        c.t += real;
        let (t, end) = (c.t, c.t >= c.len());
        let mut due = vec![];
        while c.next < c.cues.len() && (c.cues[c.next].0 <= t || end) {
            due.push(c.cues[c.next].1);
            c.next += 1;
        }
        let name = c.name;
        for f in due {
            f(self);
        }
        // He gets up over his own feet, and those stay where they are.
        if let Some(k) = self.king_up() {
            let s = self.world.spot("throne").pos;
            if let Some(f) = self.foes.iter_mut().find(|f| f.breed == Breed::King && !f.echo) {
                f.pos = s + Vec3::Z * lerp(-0.9, -0.12, smoothstep(0.0, 1.0, k));
            }
        }
        // A cue may have started another scene.
        if end && self.story.cine.as_ref().is_some_and(|c| c.name == name) {
            self.story.cine = None;
        }
    }

    /// Jumps to the end of a scene; everything it would have done still happens.
    pub fn skip(&mut self) {
        if let Some(c) = &mut self.story.cine {
            c.t = 1e6;
            self.step_cine(0.0);
            self.cam.cut = true;
        } else {
            self.skip_past();
        }
    }

    /// The ground under the hero, also in the middle of a jump.
    fn footing(&self) -> Vec3 {
        let p = self.hero.pos;
        Vec3::new(p.x, self.world.floor(p + Vec3::Y * 0.05), p.z)
    }

    /// The head of the great one whose scene this is.
    pub fn great_one(&self) -> Option<Vec3> {
        let b = match self.story.cine.as_ref()?.name {
            "alpha" => Breed::Alpha,
            "golem" => Breed::Golem,
            "captain" => Breed::Captain,
            "king" | "stirs" | "strike" | "rise" | "flash" => Breed::King,
            _ => return None,
        };
        self.foes.iter().find(|f| f.breed == b && !f.echo).map(|f| f.pos + Vec3::Y * f.height() * 0.85)
    }

    fn moss_arrives(&mut self) {
        let d = yaw_dir(self.cam.yaw);
        let p = self.hero.pos + d * 9.0;
        let p = self.world.push_out(Vec3::new(p.x, self.world.floor(p + Vec3::Y * 2.0), p.z), 1.0);
        let i = self.spawn(Breed::Moss, 3, p, dir_yaw(-d), usize::MAX);
        let f = &mut self.foes[i];
        f.max *= 2.3;
        f.hp = f.max;
        f.aware = true;
        f.set(State::Chase);
        self.fx.dust(p, Vec3::new(0.3, 0.4, 0.2), 14, 0.5, 2.0);
        self.fx.sound("splat", p, 1.0);
        self.aldovic.hush();
        self.say("Oh. That one's been eating the others. Press R and let me think. I'll show you where it's open.");
        self.emit(|j| {
            j.str("e", "learn").str("k", "R").str("t", "Long Thought").str("x", "Time slows. Strike from inside the golden cone for heavy damage.");
        });
    }

    fn alpha_scene(&mut self, i: usize) {
        if self.foes[i].state != State::Sleep || self.story.cine.is_some() {
            return;
        }
        let w = self.foes[i].pos;
        let h = self.footing();
        let d = flat(w - h).normalize_or(Vec3::Z);
        let r = Vec3::new(-d.z, 0.0, d.x);
        self.hero.yaw = dir_yaw(d);
        self.foes[i].yaw = dir_yaw(-d);
        let head = w + Vec3::Y * 1.5 - d * 1.3;
        let again = self.story.has("saw alpha");
        self.story.set("saw alpha");
        let mut takes = vec![];
        if !again {
            takes.push(Take { secs: 1.5, eye: (h - d * 2.6 + r * 0.95 + Vec3::Y * 1.25, h - d * 2.4 + r * 0.85 + Vec3::Y * 1.35), look: (w + Vec3::Y * 0.9, w + Vec3::Y * 1.0), fov: (0.48, 0.42) });
        }
        takes.push(Take { secs: 2.4, eye: (head - d * 3.4 + r * 1.6 - Vec3::Y * 0.9, head - d * 2.9 + r * 1.2 - Vec3::Y * 0.8), look: (head - Vec3::Y * 0.2, head + Vec3::Y * 0.5), fov: (0.72, 0.64) });
        // And then it looks at us, with the eye that has the scar.
        takes.push(Take { secs: 1.7, eye: (head - d * 2.3 + r * 0.95 - Vec3::Y * 0.15, head - d * 1.8 + r * 0.75 - Vec3::Y * 0.10), look: (head - Vec3::Y * 0.12, head - Vec3::Y * 0.08), fov: (0.62, 0.56) });
        let t0 = if again { 0.0 } else { 1.5 };
        self.play(Cine::new(
            "alpha",
            1.0,
            takes,
            vec![
                cue(t0 + 0.05, |g| g.wake(Breed::Alpha, Move::Roar, 0.9)),
                cue(t0 + 0.9, |g| {
                    let p = g.world.spot("den").pos;
                    g.fx.sound("howl", p + Vec3::Y, 1.0);
                    g.fx.jolt(0.35);
                    g.card(Breed::Alpha, 3.1);
                }),
                cue(t0 + 4.1, |g| {
                    g.face_off(Breed::Alpha);
                    g.say("Okay. That's the one they're afraid of. I'd like it noted that I'm a little afraid of it too.");
                }),
            ],
        ));
    }

    /// Where a great one from `w` stands when it is done showing itself to someone at `h`.
    fn nearer(&self, w: Vec3, h: Vec3) -> Vec3 {
        let d = flat(w - h);
        if d.length() < 13.0 {
            return w;
        }
        let p = h + d.normalize() * 12.5;
        let p = self.world.push_out(Vec3::new(p.x, self.world.floor(p + Vec3::Y * 2.0), p.z), 1.5);
        Vec3::new(p.x, self.world.floor(p + Vec3::Y * 2.0), p.z)
    }

    pub fn golem_scene(&mut self) {
        let Some(i) = self.foes.iter().position(|f| f.breed == Breed::Golem && !f.echo) else { return };
        let w = self.foes[i].pos;
        let h = self.footing();
        let d = flat(w - h).normalize_or(Vec3::Z);
        let r = Vec3::new(-d.z, 0.0, d.x);
        self.hero.yaw = dir_yaw(d);
        self.foes[i].yaw = dir_yaw(-d);
        let n = self.nearer(w, h);
        // The ruins are full of pillars with ivy on them: from whichever side none of them stands in the picture.
        let open = |at: Vec3, back: f32, side: f32| {
            let free = |k: f32| {
                let eye = at - d * back + r * side * k + Vec3::Y * 0.9;
                [0.0, -2.6, 2.6].map(|x| self.world.clear(eye, at - d * 1.2 + r * x + Vec3::Y * 1.6, 0.5)).iter().sum::<f32>()
            };
            r * [1.0, -1.0, 1.7, -1.7, 0.2, 2.4, -2.4].into_iter().min_by(|a, b| free(*b).total_cmp(&free(*a))).unwrap_or(1.0)
        };
        let (r1, r2, r4) = (open(w, 4.6, 2.0), open(w, 5.0, -2.2), open(n, 5.0, 0.9));
        self.play(Cine::new(
            "golem",
            0.0,
            vec![
                Take { secs: 2.6, eye: (w - d * 4.6 + r1 * 2.0 + Vec3::Y * 0.7, w - d * 4.0 + r1 * 1.6 + Vec3::Y * 0.9), look: (w + Vec3::Y * 1.2, w + Vec3::Y * 1.5), fov: (0.75, 0.72) },
                // From down there it does not stop growing.
                Take { secs: 2.1, eye: (w - d * 5.0 - r2 * 2.2 + Vec3::Y * 0.35, w - d * 4.6 - r2 * 1.9 + Vec3::Y * 0.35), look: (w + Vec3::Y * 1.9, w + Vec3::Y * 2.9), fov: (0.86, 0.80) },
                Take { secs: 1.4, eye: (h + d * 1.40 + r * 0.62 + Vec3::Y * 1.46, h + d * 1.22 + r * 0.54 + Vec3::Y * 1.50), look: (h + Vec3::Y * 1.47, h + Vec3::Y * 1.51), fov: (0.65, 0.60) },
                Take { secs: 1.8, eye: (n - d * 5.0 + r4 * 0.9 + Vec3::Y * 0.6, n - d * 4.6 + r4 * 0.8 + Vec3::Y * 0.6), look: (n + Vec3::Y * 2.0, n + Vec3::Y * 2.1), fov: (0.94, 0.90) },
            ],
            vec![
                cue(0.3, |g| {
                    g.fx.ui("rumble");
                    g.fx.jolt(0.4);
                }),
                cue(1.7, |g| {
                    g.wake(Breed::Golem, Move::Roar, 1.6);
                    if let Some(f) = g.foes.iter().find(|f| f.breed == Breed::Golem) {
                        let c = f.pos;
                        g.fx.dust(c, Vec3::new(0.60, 0.47, 0.32), 24, 0.8, 3.0);
                        g.fx.shards(c + Vec3::Y, Vec3::new(0.3, 0.29, 0.26), 40, 6.0, 0.13);
                        g.fx.sound("crumble", c, 1.0);
                    }
                }),
                cue(2.75, |g| g.wake(Breed::Golem, Move::Roar, 0.35)),
                cue(3.25, |g| {
                    g.fx.jolt(0.7);
                    g.fx.ui("rumble");
                    if let Some(p) = g.foes.iter().find(|f| f.breed == Breed::Golem).map(|f| f.pos) {
                        g.fx.dust_ring(p, Vec3::new(0.60, 0.47, 0.32), 22, 3.0, 6.0);
                    }
                }),
                // While nobody looks it has come closer.
                cue(4.75, |g| {
                    let h = g.hero.pos;
                    if let Some(i) = g.foes.iter().position(|f| f.breed == Breed::Golem && !f.echo) {
                        g.foes[i].pos = g.nearer(g.foes[i].pos, h);
                    }
                }),
                cue(4.8, |g| g.say("So the very large pile of rocks was the Warden. In hindsight, she did say.")),
                cue(6.15, |g| g.card(Breed::Golem, 2.6)),
                cue(7.85, |g| g.face_off(Breed::Golem)),
            ],
        ));
    }

    fn captain_scene(&mut self, i: usize) {
        let w = self.foes[i].pos;
        let h = self.footing();
        let d = flat(w - h).normalize_or(Vec3::NEG_Z);
        let r = Vec3::new(-d.z, 0.0, d.x);
        self.hero.yaw = dir_yaw(d);
        self.foes[i].yaw = dir_yaw(-d);
        self.play(Cine::new(
            "captain",
            0.8,
            vec![
                Take { secs: 3.0, eye: (w - d * 4.0 + r * 1.3 + Vec3::Y * 1.0, w - d * 3.4 + r * 1.0 + Vec3::Y * 1.2), look: (w + Vec3::Y * 1.7, w + Vec3::Y * 1.75), fov: (0.75, 0.65) },
                // Past the helmet, closer and closer, until there is only the answer.
                Take { secs: 2.3, eye: (w + d * 1.6 - r * 1.2 + Vec3::Y * 2.2, w + d * 1.5 - r * 1.1 + Vec3::Y * 2.0), look: (h + Vec3::Y * 1.1, h + Vec3::Y * 1.1), fov: (0.66, 0.26) },
                Take { secs: 1.8, eye: (w - d * 2.9 + r * 1.0 + Vec3::Y * 0.8, w - d * 2.7 + r * 0.9 + Vec3::Y * 0.8), look: (w + Vec3::Y * 1.45, w + Vec3::Y * 1.45), fov: (0.70, 0.66) },
            ],
            vec![
                cue(0.9, |g| {
                    g.wake(Breed::Captain, Move::Bow, 0.3);
                    let p = g.world.spot("crypt door").pos;
                    g.fx.sound("armour", p, 0.9);
                }),
                cue(3.1, |g| {
                    g.hero.go(Act::Do(Move::Bow), 0.2);
                    g.say("It saluted. I'd like us to win politely.");
                }),
                cue(5.4, |g| g.card(Breed::Captain, 2.6)),
                cue(7.05, |g| g.face_off(Breed::Captain)),
            ],
        ));
    }

    /// One stone of the king's crown lights up, so far round to the side.
    fn jewel(&mut self, a: f32) {
        let Some((_, e, k)) = self.king_face() else { return };
        let p = e + Vec3::new(a.sin() * 0.112, 0.092, a.cos() * 0.112) * k;
        self.fx.glint(p, SYSTEM * 1.6, 0.075, 0.55);
        self.fx.light(p, 1.6, SYSTEM * 0.9, 0.5);
        self.fx.sound("ready", p, 0.35);
    }

    fn king_scene(&mut self) {
        let s = self.world.spot("throne").pos;
        let h = self.footing();
        self.hero.yaw = 0.0;
        let c = |x: f32, y: f32, z: f32| crypt(x, HALL_Y + y, z);
        self.play(Cine::new(
            "king",
            0.0,
            vec![
                // Down the length of the hall while the fires light.
                Take { secs: 5.2, eye: (c(2.0, 4.6, -100.0), c(0.6, 3.0, -126.0)), look: (c(0.0, 2.6, -140.0), c(0.0, 2.9, -146.0)), fov: (1.05, 0.8) },
                // Up to the face. Its eyes are shut, and stay shut: it is the crown that wakes.
                Take { secs: 4.15, eye: (Vec3::new(1.5, -0.10, 4.2), Vec3::new(0.52, -0.34, 1.55)), look: (Vec3::new(0.0, -0.30, 0.0), Vec3::new(0.0, -0.06, 0.0)), fov: (0.66, 0.46) },
                // And he gets up, and up.
                Take { secs: 2.3, eye: (s + Vec3::new(1.15, 0.45, 3.6), s + Vec3::new(1.25, 0.45, 3.7)), look: (s + Vec3::new(-0.10, 1.25, -0.3), s + Vec3::new(-0.15, 2.05, 0.0)), fov: (0.92, 0.98) },
                Take { secs: 1.2, eye: (h + Vec3::new(0.62, 1.46, -1.40), h + Vec3::new(0.54, 1.50, -1.20)), look: (h + Vec3::Y * 1.47, h + Vec3::Y * 1.51), fov: (0.65, 0.60) },
                Take { secs: 3.6, eye: (s + Vec3::new(1.5, 0.5, 6.5), s + Vec3::new(1.2, 0.6, 5.7)), look: (s + Vec3::new(-0.5, 1.6, 1.6), s + Vec3::new(-0.5, 1.75, 1.6)), fov: (0.80, 0.76) },
            ],
            vec![
                cue(0.5, |g| g.light_fires(1.0)),
                cue(1.5, |g| g.light_fires(2.0)),
                cue(2.4, |g| g.light_fires(3.0)),
                cue(3.2, |g| g.light_fires(4.0)),
                cue(3.9, |g| g.light_fires(5.0)),
                cue(5.6, |g| g.say("He's asleep. He's been asleep the whole time. He's going to fight us in his sleep.")),
                cue(7.90, |g| g.jewel(-0.95)),
                cue(8.04, |g| g.jewel(-0.32)),
                cue(8.18, |g| g.jewel(0.32)),
                cue(8.32, |g| g.jewel(0.95)),
                cue(8.70, |g| {
                    if let Some(p) = g.gaze_of(On::King) {
                        g.fx.sound("armour", p, 1.0);
                        g.fx.sound("ready", p, 0.7);
                    }
                }),
                cue(KING_UP, |g| {
                    if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King && !f.echo) {
                        f.set(State::Circle);
                        f.aware = true;
                        if let Body::Man(h) = &mut f.body {
                            h.cross(1.7);
                        }
                    }
                    g.fx.ui("rumble");
                    g.fx.jolt(0.2);
                }),
                cue(KING_UP + 1.6, |g| g.fx.jolt(0.35)),
                // Unseen, so that his cloak hangs still when the picture comes back to him. And the
                // hero has walked on meanwhile.
                cue(KING_UP + 2.4, |g| {
                    let s = g.world.spot("throne").pos;
                    if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King && !f.echo) {
                        f.pos = s + Vec3::Z * 1.6;
                    }
                }),
                cue(KING_UP + 3.6, |g| {
                    let p = crypt(0.0, HALL_Y, -121.5);
                    g.hero.place(p, 0.0);
                    g.wake(Breed::King, Move::Roar, 0.2);
                    if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King && !f.echo) {
                        f.glow = 1.7;
                    }
                }),
                cue(KING_UP + 4.1, |g| {
                    g.fx.jolt(0.45);
                    g.fx.ui("rumble");
                }),
                cue(KING_UP + 4.9, |g| g.card(Breed::King, 3.0)),
                cue(KING_UP + 7.0, |g| {
                    g.next_beat();
                    if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King && !f.echo) {
                        f.pos = crypt(0.0, HALL_Y, -134.0);
                        f.glow = 1.0;
                    }
                    g.face_off(Breed::King);
                }),
            ],
        ).with(1, On::King).cutting());
    }

    fn light_fires(&mut self, n: f32) {
        self.fires = n;
        let z = -102.0 - (n - 1.0) * 9.5 - 4.75;
        for s in [-1.0f32, 1.0] {
            let p = crypt(s * 13.4, HALL_Y + 2.0, z);
            self.fx.sound("cast_fire", p, 0.9);
            self.fx.motes(p, SYSTEM * 0.8, 24, 0.7, 2.4);
        }
        self.fx.jolt(0.08);
    }

    fn king_stirs(&mut self, i: usize) {
        let f = &mut self.foes[i];
        f.glow = 2.6;
        let w = f.pos;
        let d = flat(w - self.hero.pos).normalize_or(Vec3::NEG_Z);
        f.yaw = dir_yaw(-d);
        self.hero.yaw = dir_yaw(d);
        let r = Vec3::new(-d.z, 0.0, d.x);
        self.play(Cine::new(
            "stirs",
            0.35,
            vec![Take { secs: 3.0, eye: (w - d * 3.6 + r * 0.9 + Vec3::Y * 2.2, w - d * 2.4 + r * 0.6 + Vec3::Y * 2.5), look: (w + Vec3::Y * 2.5, w + Vec3::Y * 2.65), fov: (0.7, 0.55) }],
            vec![
                cue(0.1, |g| g.wake(Breed::King, Move::Roar, 0.4)),
                cue(0.8, |g| {
                    if let Some(f) = g.foes.iter().find(|f| f.breed == Breed::King) {
                        let c = f.center();
                        g.fx.blast(Elem::Shade, c, 3.0);
                        g.fx.dust_ring(f.pos, Vec3::new(0.2, 0.2, 0.3), 26, 3.0, 9.0);
                    }
                    g.fx.jolt(0.7);
                    g.fx.ui("nightfall");
                }),
                cue(2.9, |g| {
                    if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King) {
                        f.set(State::Chase);
                        f.aware = true;
                    }
                    g.hero.safe = 1.5;
                    g.say("His eyes are open. He isn't awake, though. He's just dreaming harder.");
                }),
            ],
        ));
    }

    /// Every half minute he lets the night in.
    fn step_king(&mut self, dt: f32) {
        if self.story.beat != B::King {
            return;
        }
        let Some(i) = self.foes.iter().position(|f| f.breed == Breed::King && f.hostile()) else { return };
        let f = &self.foes[i];
        if f.stage == 0 || f.hp / f.max > 0.42 {
            return;
        }
        self.story.fall -= dt;
        if self.story.fall <= 0.0 && matches!(f.state, State::Circle | State::Chase) {
            self.story.fall = 34.0;
            // Aldovic can always answer this one.
            self.hero.assist = 0.0;
            self.force(i, 8);
        }
    }

    /// The fires go out. This is the point of the whole story.
    fn lights_out(&mut self, i: usize) {
        let f = &mut self.foes[i];
        f.stage = 2;
        f.set(State::Show(Move::CastBoth));
        f.glow = 3.0;
        let k = f.pos;
        self.shots.clear();
        self.falls.clear();
        self.waves.clear();
        self.end_resonance();
        self.dismiss();
        self.stop_thinking();
        self.hero.lock = None;
        // Room to breathe.
        let d = flat(self.hero.pos - k).normalize_or(Vec3::Z);
        let (p, _) = super::hero::walk(&self.world, k, d * 6.5, 0.4);
        self.hero.pos = Vec3::new(p.x, self.hero.pos.y, p.z);
        self.hero.yaw = dir_yaw(-d);
        self.hero.go(Act::Free, 0.3);
        self.hero.speed = 0.0;
        self.fx.ui("nightfall");
        self.fx.jolt(0.8);
        self.slow(0.2, 1.2);
        self.enter(Beat::Ask);
        self.save();
    }

    fn step_ask(&mut self) {
        self.fires = damp(self.fires, 0.0, 3.0, 0.02);
        self.gloom = damp(self.gloom, 0.97, 2.0, 0.02);
        self.hero.safe = 1.0;
        let k = self.foes.iter().position(|f| f.breed == Breed::King && f.alive());
        let Some(k) = k else {
            // Loaded into the middle of it.
            let s = self.world.spot("hall centre").pos;
            let i = self.spawn(Breed::King, 10, s + Vec3::Z * -4.0, PI, usize::MAX);
            let f = &mut self.foes[i];
            f.hp = f.max * 0.15;
            f.stage = 2;
            f.glow = 3.0;
            f.aware = true;
            f.set(State::Show(Move::CastBoth));
            return;
        };
        // He stands there, gathering all of it.
        let f = &mut self.foes[k];
        if f.t > 0.62 || !matches!(f.state, State::Show(_)) {
            if !matches!(f.state, State::Show(_)) {
                f.set(State::Show(Move::CastBoth));
            }
            f.t = 0.62;
        }
        let c = f.center();
        if self.rng.chance(0.5) {
            self.fx.motes(c, Elem::Shade.color() * 0.8, 2, 2.6, 2.0);
        }
        self.arena = Some((c, 8.0));
        let t = self.story.t;
        if self.story.has("asked") {
            // The answer has been given.
            self.gather_light();
            return;
        }
        if t > 1.6 {
            self.say_once("dark", 60.0, "I can't see the walls any more. Swinging at him won't do it. He has all the mana there is.");
        }
        if t > 8.0 {
            self.say_once("ask me", 14.0, "You could ask, you know. That's the whole trick. It always was.");
        }
    }

    /// The player asked. Called by the console, the assist key and the prompt.
    pub fn asked(&mut self) {
        if self.story.beat == Beat::Ask && !self.story.has("asked") {
            self.story.set("asked");
            self.begin_talk("ask", None);
        }
    }

    fn gather_light(&mut self) {
        self.enter(Beat::Strike);
        self.fx.ui("dawn");
        let h = self.hero.pos;
        self.fx.pillar(h, EMBER, 1.4, 14.0, 2.4);
        self.fx.runes(h, EMBER, 40, 2.6);
        self.fires = 5.0;
        if let Some(f) = self.foes.iter_mut().find(|f| f.breed == Breed::King) {
            f.set(State::Stagger);
        }
        self.hero.edge = Some((Elem::Light, 99.0, 1.0));
        self.say("There. That's everything I've got, and it's yours. On three. Actually, just go. I'm right here.");
    }

    /// All of it in one blow: his eyes, the leap, the blow, and what it leaves behind.
    /// One breath, eyes shut.
    pub(super) fn take_heart(&mut self) {
        let p = self.hero.chest();
        self.fx.sound("charge", p, 1.0);
        self.hero.go(Act::Guard, 0.25);
    }
    /// And off the ground.
    pub(super) fn leap(&mut self) {
        let w = crypt(0.0, HALL_Y, -127.0);
        self.hero.place(w + Vec3::Z * LEAP.0, 0.0);
        self.hero.go(Act::Do(Move::LeapSlash), 0.0);
        self.hero.t = 0.27;
        self.hero.armed = 9.0;
        self.hero.body.settle(&self.stage);
        if let Some(f) = self.foes.iter_mut().find(|f| f.breed == Breed::King) {
            f.pos = w;
            f.yaw = PI;
        }
        let p = self.hero.chest();
        self.fx.sound("whoosh", p, 1.0);
    }
    /// The eyes and the leap, as they are seen before the blow lands.
    pub(super) fn blow_takes(yaw: f32) -> [Take; 2] {
        let w = crypt(0.0, HALL_Y, -127.0);
        let (d, r, up) = (Vec3::NEG_Z, Vec3::X, Vec3::Y);
        let h = w - d * LEAP.0;
        let (f, s) = (yaw_dir(yaw), yaw_dir(yaw - PI * 0.5));
        [
            Take { secs: 1.05, eye: (f * 0.86 + s * 0.40 + up * 0.02, f * 0.74 + s * 0.34 + up * 0.01), look: (s * 0.035 - up * 0.015, s * 0.03 - up * 0.01), fov: (0.40, 0.36) },
            Take { secs: 0.55, eye: (h + d * 1.2 + r * 3.0 + up * 0.55, w - d * 2.6 + r * 3.1 + up * 0.75), look: (h + d * 0.6 + up * 1.25, w - d * 1.5 + up * 2.0), fov: (0.88, 0.88) },
        ]
    }

    fn last_strike(&mut self) {
        if !self.foes.iter().any(|f| f.breed == Breed::King) {
            return;
        }
        // From the first cut on all of it happens before the window.
        let w = crypt(0.0, HALL_Y, -127.0);
        let (d, r, up) = (Vec3::NEG_Z, Vec3::X, Vec3::Y);
        let mid = w - d * 0.95;
        let [eyes, leap] = Game::blow_takes(self.hero.yaw);
        self.play(
            Cine::new(
                "strike",
                0.0,
                vec![
                    eyes,
                    leap,
                    Take { secs: 1.65, eye: (mid + r * 4.7 - d * 1.5 + up * 0.85, mid + r * 4.2 - d * 1.4 + up * 0.95), look: (mid + d * 0.35 + up * 1.62, mid + d * 0.35 + up * 1.58), fov: (0.74, 0.70) },
                    Take { secs: 1.60, eye: (-d * 1.70 - r * 0.42 - up * 0.02, -d * 1.50 - r * 0.36 - up * 0.0), look: (up * 0.05, up * 0.02), fov: (0.50, 0.46) },
                    Take { secs: 2.40, eye: (w - d * 5.3 + r * 0.75 + up * 0.50, w - d * 4.9 + r * 0.65 + up * 0.55), look: (w - r * 0.5 + up * 2.65, w - r * 0.45 + up * 2.95), fov: (0.92, 0.92) },
                ],
                vec![
                    cue(0.0, Game::take_heart),
                    cue(0.80, |g| g.hero.go(Act::Do(Move::LeapSlash), 0.10)),
                    cue(1.05, Game::leap),
                    cue(1.60, |g| {
                        let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King) else { return };
                        f.set(State::Show(Move::Parried));
                        f.t = 0.06;
                        f.glow = 0.5;
                        f.stage = 3;
                        if let Body::Man(h) = &mut f.body {
                            h.cross(0.05);
                        }
                        let (w, c) = (f.pos, f.center());
                        g.fx.strike(c + Vec3::Z * 0.3, Vec3::NEG_Z, EMBER * 2.0, 1.1);
                        // The light stands behind them, not between them and us.
                        g.fx.pillar(w - Vec3::X * 3.6 - Vec3::Z * 0.4, EMBER * 0.8, 1.5, 18.0, 2.2);
                        g.fx.flakes(c, Vec3::NEG_Z, EMBER, 60, 7.0, 0.08);
                        g.fx.jolt(0.8);
                        g.fx.ui("boss_down");
                        g.freeze(c, EMBER, 0.26);
                        g.slow(0.10, 1.45);
                    }),
                    cue(3.25, |g| {
                        if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King) {
                            f.t = 0.45;
                            if let Body::Man(h) = &mut f.body {
                                h.cross(0.0);
                                h.feel(FREED);
                            }
                        }
                    }),
                    cue(4.70, |g| {
                        if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King) {
                            f.set(State::Show(Move::Kneel));
                            if let Body::Man(h) = &mut f.body {
                                h.cross(0.8);
                            }
                        }
                        // A step aside, while nobody was looking.
                        let w = crypt(0.0, HALL_Y, -127.0);
                        g.hero.place(w + Vec3::new(-1.75, 0.0, 1.45), dir_yaw(Vec3::new(1.75, 0.0, -1.45)));
                        g.hero.go(Act::Free, 0.0);
                        g.hero.armed = 0.0;
                        g.hero.body.settle(&g.stage);
                    }),
                    cue(6.0, |g| {
                        g.fade(0.9, true, |g| {
                            g.story.cine = None;
                            g.enter(Beat::End);
                            g.hero.edge = None;
                            g.hero.armed = 0.0;
                            // Under the clock, which is about to strike.
                            let at = crypt(0.0, HALL_Y, -127.0);
                            g.hero.place(at + Vec3::Z * 2.5, 0.0);
                            g.cam.jump(at + Vec3::Z * 2.5, 0.0);
                            g.aldovic.jump(at + Vec3::new(-1.2, 2.0, 2.0));
                            if let Some(f) = g.foes.iter_mut().find(|f| f.breed == Breed::King) {
                                f.pos = at;
                                f.yaw = PI;
                                f.stage = 3;
                            }
                            g.begin_talk("king_end", None);
                        });
                    }),
                ],
            )
            .with(0, On::Hero)
            .with(3, On::King),
        );
    }

    /// Seconds into the last blow, also when it is only remembered beforehand.
    pub fn last_blow(&self) -> Option<f32> {
        let c = self.story.cine.as_ref()?;
        match c.name {
            "strike" => Some(c.t),
            "flash" => Some(c.t - super::past::EYES).filter(|t| *t >= 0.0),
            _ => None,
        }
    }

    /// While the hero is in the air of the last blow. Real seconds, like the scene.
    fn last_leap(&mut self) {
        let Some(t) = self.last_blow() else { return };
        if (1.05..1.75).contains(&t) {
            let k = saturate((t - 1.07) / 0.51);
            let w = crypt(0.0, HALL_Y, -127.0);
            self.hero.pos = w + Vec3::new(0.0, 1.35 * 4.0 * k * (1.0 - k), lerp(LEAP.0, LEAP.1, k));
            self.hero.vel = Vec3::ZERO;
            self.hero.ground = true;
        }
    }

    /// He said he would get up. He does, and it is morning.
    fn king_rises(&mut self) {
        let Some((at, _, _)) = self.king_face() else { return self.morning() };
        let h = self.hero.pos;
        let d = flat(at - h).normalize_or(Vec3::NEG_Z);
        let r = Vec3::new(-d.z, 0.0, d.x);
        let up = Vec3::Y;
        self.fx.ui("dawn");
        self.play(
            Cine::new(
                "rise",
                0.0,
                vec![
                    Take { secs: 2.7, eye: (h - d * 1.25 + r * 0.95 + up * 0.62, h - d * 1.10 + r * 0.90 + up * 0.55), look: (at + up * 1.45, at + up * 2.05), fov: (0.80, 0.80) },
                    Take { secs: 6.0, eye: (-d * 1.75 + r * 0.60 - up * 0.02, -d * 1.40 + r * 0.45), look: (up * -0.02, up * 0.02), fov: (0.46, 0.42) },
                ],
                vec![
                    cue(0.5, |g| {
                        if let Some((at, _, _)) = g.king_face() {
                            g.fx.sound("armour", at, 0.7);
                        }
                    }),
                    cue(3.9, |g| g.fade(2.6, true, |g| g.morning())),
                ],
            )
            .with(1, On::King),
        );
    }

    fn morning(&mut self) {
        self.reset();
        self.story.cine = None;
        self.hour = 6.05;
        self.enter(Beat::Dawn);
        let s = self.world.spot("square");
        let yaw = -PI * 0.5;
        self.hero.place(s.pos, yaw);
        self.hero.go(Act::Free, 0.0);
        self.hero.armed = 0.0;
        self.hero.body.settle(&self.stage);
        self.cam.jump(s.pos, yaw);
        // What is owed can wait until everything has been said.
        self.sheet.kills[Breed::King as usize] += 1;
        self.gain_xp(Breed::King.info().xp);
        self.gain_gold(Breed::King.info().gold);
        self.title("Someone to Ask");
        self.rest();
        self.story.home = 1;
        self.save();
    }

    /// The king stays on his knees for as long as he talks.
    pub fn hold_king(&mut self) {
        if self.story.beat == Beat::Strike {
            // Once down he stays down until the picture has faded.
            for f in self.foes.iter_mut().filter(|f| f.breed == Breed::King && f.state == State::Show(Move::Kneel)) {
                f.t = f.t.min(0.9);
            }
        }
        if self.story.beat == Beat::End {
            if let Some(f) = self.foes.iter_mut().find(|f| f.breed == Breed::King) {
                if !matches!(f.state, State::Show(Move::Kneel)) {
                    f.set(State::Show(Move::Kneel));
                }
                f.t = match &self.story.cine {
                    // Up again the way he went down, only slower.
                    Some(c) if c.name == "rise" => 0.55 * (1.0 - smoothstep(0.35, 2.5, c.t)),
                    _ => f.t.min(0.9),
                };
                let d = flat(self.hero.pos - f.pos);
                f.yaw = dir_yaw(d);
                self.hero.yaw = dir_yaw(-d);
                if let (Body::Man(h), Some(t)) = (&mut f.body, &self.talk) {
                    h.speak = if t.who == "king" && !t.done() { 1.0 } else { 0.0 };
                    h.look = Some(self.hero.pos + Vec3::Y * 1.75);
                }
            }
        }
    }

    // ------------------------------------------------------------ The camera in scenes

    pub fn stand(&self) -> Option<Stand> {
        if self.title_on {
            return Some(self.title_stand());
        }
        if let Some(s) = self.past_stand() {
            return Some(s);
        }
        if let Some(c) = &self.story.cine {
            let mut s = c.stand();
            if let Some(e) = self.gaze_of(c.on()) {
                s.eye += e;
                s.look += e;
            }
            return Some(s);
        }
        if let Some(t) = &self.talk {
            return Some(match self.assay_stand() {
                Some(s) => s,
                None if self.hero.act == Act::Lie => self.lie_stand(),
                None => self.talk_stand(t),
            });
        }
        if self.hero.act == Act::Lie {
            return Some(self.lie_stand());
        }
        self.stall_stand().or_else(|| self.close_stand())
    }

    /// How far the king has got up from his throne, while we watch.
    pub fn king_up(&self) -> Option<f32> {
        let c = self.story.cine.as_ref().filter(|c| c.name == "king")?;
        (KING_UP..KING_UP + 2.3).contains(&c.t).then(|| saturate((c.t - KING_UP - 0.15) / 1.55))
    }

    /// Between the eyes of whoever a take is about.
    pub fn gaze_of(&self, on: On) -> Option<Vec3> {
        match on {
            On::World => None,
            On::Hero => Some(self.hero.body.joint(bone::HEAD) + Vec3::Y * 0.125),
            On::King => self.king_face().map(|f| f.1),
        }
    }

    fn lie_stand(&self) -> Stand {
        // Looking down at someone who is looking up.
        let t = self.story.t;
        let head = self.hero.body.joint(bone::HEAD);
        let f = yaw_dir(self.hero.yaw);
        let r = yaw_dir(self.hero.yaw - PI * 0.5);
        let k = smoothstep(0.0, 9.0, t);
        let eye = head + Vec3::Y * lerp(1.75, 0.78, k) + r * lerp(0.75, 0.62, k) + f * lerp(0.1, 0.42, k);
        Stand { eye, look: head + Vec3::Y * 0.10 + f * 0.05, fov: 0.72, ease: 0.0 }
    }

    // ------------------------------------------------------------ After a fall

    pub fn respawn(&mut self) {
        let b = self.story.beat;
        self.void_fate();
        self.void_others();
        self.reset();
        let (pos, yaw) = if in_crypt(self.hero.pos) || matches!(b, B::King | B::Ask | B::Strike) {
            let s = match b {
                B::Hall | B::King | B::Ask | B::Strike | B::End => self.world.spot("hall entry"),
                B::Captain => super::Spot { pos: crypt(0.0, 0.0, -36.0), yaw: 0.0 },
                _ => self.world.spot("crypt entry"),
            };
            (s.pos, s.yaw)
        } else {
            self.beside(self.story.home)
        };
        self.dead_t = 0.0;
        self.hero.place(pos, yaw);
        self.hero.go(Act::Free, 0.0);
        self.hero.armed = 0.0;
        self.rest();
        self.hero.safe = 2.0;
        self.hero.body.settle(&self.stage);
        self.cam.jump(pos, yaw);
        self.aldovic.jump(pos + Vec3::Y * 1.8);
        // Guards already relieved stay relieved.
        let line = *self.rng.pick(&[
            "Nope. Not today.",
            "I put you back where we had a good moment. Same enemy, new information.",
            "That's one approach we can cross off. Shall we compare notes?",
            "You dropped your health. I picked it up.",
        ]);
        self.say(line);
    }

    // ------------------------------------------------------------ Rifts

    fn step_rift(&mut self, dt: f32) {
        let free = self.story.beat == Beat::Free;
        if self.story.rift.is_none() {
            if !free || in_crypt(self.hero.pos) || self.quiet() || self.danger() {
                return;
            }
            self.story.rift_wait -= dt;
            if self.story.rift_wait > 0.0 {
                return;
            }
            // Somewhere open, a short walk away.
            for _ in 0..30 {
                let a = self.rng.range(-PI, PI);
                let p = self.hero.pos + yaw_dir(a) * self.rng.range(55.0, 95.0);
                let p = Vec3::new(p.x, self.world.terrain.height(p.x, p.z), p.z);
                let open = p.y > 0.6 && self.world.terrain.normal(p.x, p.z).y > 0.94 && self.world.push_out(p, 5.0).distance(p) < 0.1;
                if open && xz(p).distance(crate::terrain::place::VILLAGE) > 85.0 {
                    let lvl = (self.sheet.lvl as i32 + self.rng.below(5) as i32 - 1).max(3) as u32;
                    self.story.rift = Some(Rift { pos: p, lvl, wave: 0, t: 0.0 });
                    self.toast("rift", &format!("Rift, rank {}", rank(lvl)), "Leftovers of a very long dream");
                    self.fx.ui("rift");
                    self.say_once("rift", 200.0, "A rift. Somebody's old nightmare, looking for a way out. We could be the welcoming committee.");
                    return;
                }
            }
            self.story.rift_wait = 5.0;
            return;
        }
        let hero = self.hero.pos;
        let r = self.story.rift.as_mut().unwrap();
        r.t += dt;
        let (pos, wave, lvl) = (r.pos, r.wave, r.lvl);
        if pos.distance(hero) > 260.0 {
            self.story.rift = None;
            self.story.rift_wait = 60.0;
            return;
        }
        if wave == 0 {
            return;
        }
        let left = self.foes.iter().any(|f| f.hostile() && f.nest == RIFT);
        if !left && r.t > 1.2 {
            if wave == 3 {
                self.story.rift = None;
                self.story.rift_wait = 110.0;
                self.arena = None;
                self.fx.blast(Elem::Light, pos + Vec3::Y * 1.6, 3.0);
                self.fx.ui("quest");
                let xp = 60 + 34 * lvl;
                self.toast("quest", "Rift closed", &format!("Rank {}", rank(lvl)));
                self.gain_xp(xp);
                self.gain_gold(40 + 22 * lvl);
                if self.rng.chance(0.35) {
                    self.gain(Item::Star, 1);
                } else {
                    self.gain(Item::Ore, 2);
                }
                self.title("Rift Janitor");
                self.save();
            } else {
                self.rift_wave(pos, lvl, wave + 1);
            }
        }
    }

    pub fn rift_wave(&mut self, pos: Vec3, lvl: u32, wave: u32) {
        let kinds: &[(Breed, usize)] = match (lvl, wave) {
            (0..=8, 1) => &[(Breed::Slime, 4)],
            (0..=8, 2) => &[(Breed::Wolf, 3)],
            (0..=8, _) => &[(Breed::Wolf, 2), (Breed::Cinder, 2)],
            (9..=13, 1) => &[(Breed::Wolf, 4)],
            (9..=13, 2) => &[(Breed::Cutter, 3), (Breed::Prodder, 1)],
            (9..=13, _) => &[(Breed::Alpha, 1)],
            (_, 1) => &[(Breed::Guard, 3)],
            (_, 2) => &[(Breed::Captain, 1), (Breed::Cinder, 2)],
            _ => &[(Breed::Golem, 1)],
        };
        let n: usize = kinds.iter().map(|k| k.1).sum();
        let mut i = 0;
        for (b, c) in kinds {
            for _ in 0..*c {
                let a = i as f32 / n as f32 * TAU + wave as f32;
                let p = self.world.push_out(pos + yaw_dir(a) * 4.5, b.info().radius);
                let k = self.spawn(*b, lvl, p, a + PI, RIFT);
                self.foes[k].aware = true;
                self.foes[k].set(State::Notice);
                let q = self.foes[k].pos;
                self.fx.pillar(q, SYSTEM * 0.6, 0.7, 4.0, 0.9);
                i += 1;
            }
        }
        self.fx.ui("rift");
        if let Some(r) = &mut self.story.rift {
            r.wave = wave;
            r.t = 0.0;
        }
        self.arena = Some((pos, 24.0));
    }

    // ------------------------------------------------------------ News

    pub fn note(&mut self, n: Note) {
        let b = self.story.beat;
        match n {
            Note::Kill(x) => {
                match (b, x) {
                    (B::Slimes, Breed::Slime | Breed::Moss) => {
                        self.story.count += 1;
                        if self.story.count >= SLIMES {
                            self.next_beat();
                        }
                    }
                    (B::Moss, Breed::Moss) if self.story.t > 1.6 => {
                        self.title("Slime Reviewer");
                        self.next_beat();
                        if self.sheet.points > 0 {
                            self.say("You've got points to spend. Press Tab for the System. Ask me if you're unsure, I have opinions and a spreadsheet.");
                        }
                    }
                    (B::Wolves, Breed::Wolf) => {
                        self.story.count += 1;
                        if self.story.count >= WOLVES {
                            self.next_beat();
                            self.say("That's four. And something further in just stopped moving. I think it was listening.");
                        }
                    }
                    (B::Alpha, Breed::Alpha) => {
                        if let Some(r) = &mut self.remnant {
                            r.3 = 1e9;
                        } else if let Some(f) = self.foes.iter().find(|f| f.breed == Breed::Alpha) {
                            self.remnant = Some((f.pos, Breed::Alpha, f.lvl, 1e9));
                        }
                        self.arena = None;
                        self.next_beat();
                        self.emit(|j| {
                            j.str("e", "learn").str("k", "F").str("t", "Echo Bind").str("x", "Stand by what remains of a strong enemy and press F. F again calls or dismisses.");
                        });
                    }
                    (B::Golem, Breed::Golem) => {
                        self.arena = None;
                        self.next_beat();
                        self.say("It dropped something. Cold, and heavier than it should be. Dagna will know. Dagna will also shout, probably.");
                    }
                    (B::Crypt, Breed::Guard) => {
                        self.story.count += 1;
                        if self.story.count == GUARDS {
                            self.say("That's all of them. Shift's over, everybody. There's a door past the pillars.");
                        }
                    }
                    (B::Captain, Breed::Captain) => {
                        self.arena = None;
                        self.next_beat();
                        self.fx.ui("door");
                        self.say("It held that door for four hundred years, and now it's holding it open. Down we go.");
                    }
                    _ => {}
                }
                if x == Breed::Foreman && !self.story.has("campdone") {
                    self.story.set("campdone");
                    self.title("Union Representative");
                    self.gain_gold(260);
                    self.gain_xp(300);
                    self.toast("quest", "Bounty complete", "Goblin Foreman");
                    self.fx.ui("quest");
                }
                if x == Breed::Nocturne {
                    self.title("Who Turned On the Light");
                    self.toast("quest", "The crickets are back", "Nocturne, the Unlit");
                }
            }
            Note::Bound(x, _) => {
                if b == B::Bind && x == Breed::Alpha {
                    self.next_beat();
                }
            }
            Note::Cast(_) if b == B::Cast => {
                self.next_beat();
                self.toast("quest", "Slimes in the meadow", "Follow the marker");
            }
            Note::Weak if b == B::Moss => self.story.set("thought"),
            _ => {}
        }
        self.remark(n);
    }
}

/// Nest number of whatever came out of a rift.
pub const RIFT: usize = usize::MAX - 1;
