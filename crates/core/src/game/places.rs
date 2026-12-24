//! Things to use: people, waystones, chests, herbs, old writing, the Gate.

use super::data::*;
use super::hero::Act;
use super::story::{Beat, Cine};
use super::{Btn, Game};
use crate::anim::Move;
use crate::cast::Gear;
use crate::doll::Look;
use crate::fx::{Elem, EMBER, SYSTEM};
use crate::math::*;
use crate::scene::{mark, part, shape, DrawList, Inst, Light, Mark, Particle, Shape, ShapeMesh};
use crate::terrain::{paths, place};
use crate::world::{crypt, in_crypt, Clock, Spot, World, HALL_Y, THRONE_Y};
use glam::{Mat4, Quat, Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    Talk(usize),
    Stone(usize),
    Chest(usize),
    Herb(usize),
    Sword,
    Rune(usize),
    Plate(usize),
    Gate,
    Return,
    Throne,
    Board,
    Rift,
    /// Somebody in a cardboard box.
    Cat,
    /// Something in a cardboard box.
    Parcel(usize),
}

const RUNES: [&str; 4] = ["rune dawn", "rune river", "rune flame", "rune night"];
const PLATES: [&str; 4] = ["plate", "tablet one", "tablet two", "tablet three"];
const PLATE_TALK: [&str; 4] = ["plate", "tablet1", "tablet2", "tablet3"];

/// Where glowcaps grow: in the woods, near enough to a path to be found.
pub fn herb_spots(w: &World) -> Vec<Vec3> {
    let mut r = Rng::new(777);
    let roads = paths();
    let mut out: Vec<Vec3> = vec![];
    let free = |out: &Vec<Vec3>, p: Vec3| out.iter().all(|q| q.distance(p) > 9.0);
    for _ in 0..4000 {
        if out.len() >= 52 {
            break;
        }
        let road = &roads[r.below(3)];
        let a = road.pts[r.below(road.pts.len())];
        let o = r.in_disc() * 46.0;
        let q = a + o;
        let near = roads.iter().flat_map(|k| k.pts.iter()).map(|k| k.distance(q)).fold(f32::MAX, f32::min);
        let p = w.terrain.at(q);
        let woods = w.terrain.forest_at(q) > 0.35 || q.distance(Vec2::new(-168.0, 226.0)) < 40.0;
        let calm = q.distance(place::CAMP) > 26.0 && q.distance(place::VILLAGE) > 60.0;
        if near > 5.0 && woods && calm && p.y > 0.5 && w.terrain.normal(q.x, q.y).y > 0.88 && w.push_out(p, 0.5).distance(p) < 0.01 && free(&out, p) {
            out.push(p);
        }
    }
    out
}

impl Game {
    /// The sword someone left in the hill.
    pub fn sword_spot(&self) -> Vec3 {
        let s = self.world.spot("start");
        let p = s.pos + yaw_dir(s.yaw) * 15.0 + yaw_dir(s.yaw - PI * 0.5) * 2.5;
        Vec3::new(p.x, self.world.terrain.height(p.x, p.z), p.z)
    }
    pub fn plate_spot(&self) -> Spot {
        self.world.spot("plate")
    }
    fn gate_centre(&self) -> Vec3 {
        self.world.spot("gate ring").pos + Vec3::Y * 3.0
    }

    /// The best thing to press E for, where it is and what to call it.
    pub fn reach(&self) -> Option<(Use, Vec3, &'static str, String)> {
        if self.quiet() || matches!(self.hero.act, Act::Dead | Act::Lie | Act::Down | Act::Rise) || !self.hero.ground {
            return None;
        }
        let p = self.hero.pos;
        let beat = self.story.beat;
        let look = yaw_dir(self.hero.yaw);
        let mut best: Option<(f32, (Use, Vec3, &'static str, String))> = None;
        let mut offer = |r: f32, u: Use, at: Vec3, up: f32, verb: &'static str, what: String| {
            let d = flat(at - p);
            let l = d.length();
            if l > r || (at.y - p.y).abs() > 2.6 {
                return;
            }
            let score = l - 0.6 * d.normalize_or(look).dot(look);
            if best.as_ref().is_none_or(|b| score < b.0) {
                best = Some((score, (u, at + Vec3::Y * up, verb, what)));
            }
        };
        if self.story.past.is_some() {
            if let Some(c) = self.near_cat() {
                offer(1.9, Use::Cat, c, 0.75, "Leave the umbrella", "with the cat".into());
            }
            return best.map(|b| b.1);
        }
        let fight = self.foes.iter().any(|f| f.hostile() && f.aware && f.pos.distance(p) < 16.0);
        let mate = self.others.along.and_then(|o| self.other(o));
        if in_crypt(p) {
            if !fight {
                offer(2.6, Use::Return, self.world.spot("crypt return").pos, 1.6, "Go back", "Sunken Ruins".into());
                if beat == Beat::Free {
                    offer(3.4, Use::Throne, self.world.spot("throne").pos, 1.8, "Look at", "the empty throne".into());
                }
            }
        } else if !fight {
            for (i, f) in self.folk.iter().enumerate().filter(|(i, f)| !f.hidden && mate != Some(*i)) {
                offer(2.5, Use::Talk(i), f.pos, 1.95 * f.tall(), "Talk to", self.name_here(i).into());
            }
            for (i, (name, s)) in self.world.waystones.iter().enumerate() {
                let known = self.story.stones & (1 << i) != 0;
                if i == 0 || beat > Beat::Stone {
                    offer(2.6, Use::Stone(i), s.pos, 1.9, if known { "Rest at" } else { "Touch" }, format!("Waystone: {name}"));
                }
            }
            if beat == Beat::Sword {
                offer(2.5, Use::Sword, self.sword_spot(), 1.1, "Take", "the sword".into());
            }
            if beat > Beat::Guild {
                offer(2.6, Use::Board, self.world.spot("board").pos, 1.8, "Read", "the notice board".into());
            }
            if beat >= Beat::Runes {
                for (i, n) in RUNES.iter().enumerate() {
                    if beat == Beat::Runes && i >= self.story.count as usize {
                        offer(2.5, Use::Rune(i), self.world.spot(n).pos, 1.9, "Touch", "the standing stone".into());
                    }
                }
            }
            if beat == Beat::Ring {
                offer(3.4, Use::Gate, self.world.spot("gate front").pos, 1.8, "Raise", "Starfall".into());
            } else if beat > Beat::Ring {
                offer(3.4, Use::Gate, self.world.spot("gate front").pos, 1.8, "Step through", "the Gate".into());
            }
            for (i, h) in self.herbs.iter().enumerate() {
                if self.herb_up(i) && beat > Beat::Sword {
                    offer(1.8, Use::Herb(i), *h, 0.6, "Pick", "glowcaps".into());
                }
            }
            if let Some(r) = &self.story.rift {
                if r.wave == 0 {
                    offer(3.2, Use::Rift, r.pos, 1.9, "Open", format!("the rank {} rift", rank(r.lvl)));
                }
            }
            for (u, at) in self.parcels_near() {
                offer(2.1, u, at, 1.15, "Look at", "the parcel".into());
            }
        }
        if !fight || in_crypt(p) {
            for (i, c) in self.world.chests.iter().enumerate() {
                if self.story.chests & (1 << i) == 0 {
                    offer(2.2, Use::Chest(i), c.pos, 0.9, "Open", "the chest".into());
                }
            }
            for (i, n) in PLATES.iter().enumerate() {
                // The verse waits for the quest; the rest can be read by anyone passing.
                if i > 0 || beat >= Beat::Ruins {
                    offer(2.5, Use::Plate(i), self.world.spot(n).pos, 1.7, "Read", "the inscription".into());
                }
            }
        }
        // Whoever walks along is always near: only when there is nothing else, and he stands still or turns to them.
        if let (None, Some(i), false, false) = (&best, mate, fight, in_crypt(p)) {
            let f = &self.folk[i];
            let d = flat(f.pos - p);
            if !f.hidden && d.length() < 2.9 && (self.hero.speed < 0.5 || d.normalize_or(look).dot(look) > 0.75) {
                return Some((Use::Talk(i), f.pos + Vec3::Y * 1.95 * f.tall(), "Talk to", self.name_here(i).into()));
            }
        }
        best.map(|b| b.1)
    }

    pub fn herb_up(&self, i: usize) -> bool {
        self.story.herbs.get(&i).is_none_or(|t| self.real > *t)
    }

    pub fn use_it(&mut self, u: Use) {
        self.hero.sprint = false;
        let turn = |g: &mut Game, p: Vec3| g.hero.yaw = dir_yaw(flat(p - g.hero.pos));
        match u {
            Use::Talk(i) => {
                let who = self.folk[i].key();
                self.begin_talk(who, Some(i));
            }
            Use::Cat => self.give_umbrella(),
            Use::Parcel(i) => self.look_at_parcel(i),
            Use::Stone(i) => self.touch_stone(i),
            Use::Sword => self.take_sword(),
            Use::Chest(i) => {
                let p = self.world.chests[i].pos;
                turn(self, p);
                self.hero.go(Act::Do(Move::Pick), 0.15);
                self.story.chests |= 1 << i;
                self.fx.sound("chest", p, 0.9);
                self.fx.motes(p + Vec3::Y * 0.5, Vec3::new(2.6, 1.6, 0.5), 30, 0.5, 1.5);
                match i {
                    0 => {
                        self.gain_gold(180);
                        self.gain(Item::Ore, 3);
                    }
                    1 => {
                        self.gain_gold(120);
                        self.gain(Item::Potion, 2);
                        self.gain(Item::Fang, 3);
                    }
                    2 => {
                        self.gain(Item::Star, 1);
                        self.gain(Item::Potion, 2);
                    }
                    3 => {
                        self.gain_gold(90);
                        self.gain(Item::Potion, 1);
                        self.title("Opened the Pier Chest");
                        self.say("There's a note in it. \"Oh good, somebody finally did.\"");
                    }
                    4 => {
                        self.gain(Item::Ore, 2);
                        self.gain(Item::Glowcap, 3);
                    }
                    5 => {
                        self.gain_gold(25);
                        self.gain(Item::Potion, 1);
                    }
                    _ => {
                        self.gain(Item::Star, 1);
                        self.gain_gold(150);
                    }
                }
                self.save();
            }
            Use::Herb(i) => {
                let p = self.herbs[i];
                turn(self, p);
                self.hero.go(Act::Do(Move::Pick), 0.15);
                self.story.herbs.insert(i, self.real + 420.0);
                self.fx.sound("pick", p, 0.6);
                self.fx.motes(p + Vec3::Y * 0.2, Vec3::new(0.3, 1.8, 2.2), 16, 0.35, 1.2);
                self.gain(Item::Glowcap, 1);
                if self.sheet.item(Item::Glowcap) == 3 {
                    self.say_once("caps", 1e9, "That's three. Sylwen turns three of those into one red draught. She lives by the square, look for the elf.");
                }
            }
            Use::Rune(i) => self.touch_rune(i),
            Use::Plate(i) => {
                let s = self.world.spot(PLATES[i]);
                turn(self, s.pos);
                self.begin_talk(PLATE_TALK[i], None);
                if i > 0 {
                    let key = ["", "read1", "read2", "read3"][i];
                    if !self.story.has(key) {
                        self.story.set(key);
                        self.gain_xp(45);
                        if (1..4).all(|k| self.story.has(["", "read1", "read2", "read3"][k])) {
                            self.title("Reads the Plaque");
                        }
                    }
                }
            }
            Use::Gate if self.story.beat == Beat::Ring => self.open_gate(),
            Use::Gate => {
                self.fx.ui("gate");
                self.fade(0.5, true, |g| g.go_to("crypt entry"));
            }
            Use::Return => {
                self.fx.ui("gate");
                self.fade(0.5, true, |g| {
                    let s = g.world.spot("gate front");
                    let p = s.pos + Vec3::Z * 6.6;
                    let y = g.world.floor(p + Vec3::Y * 1.5);
                    g.arrive(p.with_y(y), PI);
                });
            }
            Use::Throne => self.say("He left it tidy. The crown's on the seat, and there's a note. \"Gone out. Back tomorrow.\" I don't think he's coming back. I think he just liked writing it."),
            Use::Board => {
                let done = self.story.has("campdone");
                let l = [
                    if done { "PAID: Goblin Foreman. Thank you, whoever you are. The road is quiet.".into() } else { format!("BOUNTY: Goblin Foreman. Camp off the north road, behind the pointy fence. {} glims.", 260) },
                    "NIGHT: Do not. (Something black, by the lake. Rank S. We mean it.)".into(),
                    "WANTED: someone to talk to the slime in the cellar. Not fight. Talk. Ask Bram.".into(),
                    "LOST: one carpet's dignity. Guild hall.".into(),
                    "FOR SALE: blanket, slightly used as a cape. NOT FOR SALE. Pip.".into(),
                ];
                self.window("Notice board", &l);
                if !self.story.has("camp") && !done && self.story.beat > Beat::Report {
                    self.effect("flag camp");
                }
            }
            Use::Rift => {
                if let Some(r) = &self.story.rift {
                    let (p, lvl) = (r.pos, r.lvl);
                    self.hero.go(Act::Do(Move::Cast), 0.12);
                    self.fx.blast(Elem::Shade, p + Vec3::Y * 1.6, 2.5);
                    self.rift_wave(p, lvl, 1);
                }
            }
        }
    }

    /// Puts the hero down somewhere, with everything that has to follow.
    pub fn arrive(&mut self, pos: Vec3, yaw: f32) {
        self.dismiss();
        self.foes.retain(|f| f.gone < 1.0);
        self.arena = None;
        self.hero.place(pos, yaw);
        self.hero.go(Act::Free, 0.0);
        self.hero.body.settle(&self.stage);
        self.hero.safe = 1.0;
        self.cam.jump(pos, yaw);
        self.aldovic.jump(pos + Vec3::Y * 1.8);
    }
    pub fn go_to(&mut self, spot: &str) {
        let s = self.world.spot(spot);
        self.arrive(s.pos, s.yaw);
        if self.story.beat == Beat::Crypt && spot == "crypt entry" {
            self.say_once("crypt", 1e9, "It's quiet in here. Not empty, though. Something's still doing its rounds.");
        }
    }

    // ------------------------------------------------------------ Waystones

    fn touch_stone(&mut self, i: usize) {
        let (name, s) = self.world.waystones[i];
        self.hero.yaw = dir_yaw(flat(s.pos - self.hero.pos));
        self.hero.go(Act::Do(Move::Cast), 0.15);
        let known = self.story.stones & (1 << i) != 0;
        self.story.stones |= 1 << i;
        self.story.home = i;
        self.rest();
        self.fx.pillar(s.pos, EMBER * 0.8, 0.8, 6.0, 1.3);
        self.fx.runes(s.pos + Vec3::Y * 0.4, EMBER, 14, 1.0);
        self.fx.ui("waystone");
        // Whoever is not a boss goes home while you rest.
        if !self.danger() {
            for k in 0..self.nests.len() {
                if self.nests[k].again > 0.0 && self.nests[k].pos.distance(s.pos) > 55.0 {
                    self.nests[k].live = false;
                    self.foes.retain(|f| f.nest != k);
                }
            }
        }
        if !known {
            self.toast("stone", "Waystone awakened", name);
            if i == 0 && self.story.beat == Beat::Stone {
                self.next_beat();
                self.say("It says... \"here\". Just \"here\". It remembers people, so if anything goes wrong, this is where I'll bring you back.");
                self.emit(|j| {
                    j.str("e", "learn").str("k", "T").str("t", "Ask Aldovic").str("x", "Type anything: a question, a wish, a spell. \"Three fire bolts that home in\" is a good first one.");
                });
            }
        } else {
            self.emit(|j| {
                j.str("e", "travel").int("at", i as u32);
            });
        }
        self.save();
    }

    /// Where one stands after arriving at a waystone: in front of it, looking past it, with room
    /// for the camera.
    pub fn beside(&self, i: usize) -> (Vec3, f32) {
        let s = self.world.waystones[i].1;
        let front = s.front();
        let pos = s.pos + front * 2.0;
        let pos = Vec3::new(pos.x, self.world.floor(pos + Vec3::Y), pos.z);
        let head = pos + Vec3::Y * 1.5;
        let yaw = dir_yaw(front);
        let room = |a: f32| {
            let d = yaw_dir(yaw + a);
            let back = self.world.clear(head, head - d * 5.0 + Vec3::Y * 0.7, 0.3);
            let ahead = self.world.clear(head, head + d * 30.0 + Vec3::Y * 3.0, 0.3);
            back + ahead * 0.5 - a.abs() * 0.05
        };
        let best = [0.95, -0.95, 1.25, -1.25, 1.6, -1.6].into_iter().max_by(|a, b| room(*a).total_cmp(&room(*b)));
        (pos, yaw + best.unwrap_or(0.0))
    }

    /// Fast travel. Only between stones, and not away from a fight.
    pub fn travel(&mut self, i: usize) -> bool {
        if i >= self.world.waystones.len() || self.story.stones & (1 << i) == 0 || self.danger() || self.quiet() || self.arena.is_some() || in_crypt(self.hero.pos) {
            return false;
        }
        self.story.home = i;
        self.fx.ui("travel");
        self.fade(0.55, true, |g| {
            let (pos, yaw) = g.beside(g.story.home);
            g.arrive(pos, yaw);
            g.rest();
            g.save();
        });
        true
    }

    // ------------------------------------------------------------ Moments

    fn take_sword(&mut self) {
        let s = self.sword_spot();
        let d = flat(s - self.hero.pos).normalize_or(Vec3::NEG_Z);
        let at = s - d * 0.75;
        self.hero.pos = Vec3::new(at.x, self.world.floor(at + Vec3::Y * 0.5), at.z);
        self.hero.yaw = dir_yaw(d);
        let r = Vec3::new(-d.z, 0.0, d.x);
        let h = self.hero.pos;
        self.hero.go(Act::Do(Move::Pick), 0.2);
        self.play(Cine::one(
            "sword",
            0.5,
            &[
                (0.95, h + d * 1.5 + r * 1.5 + Vec3::Y * 0.6, h + d * 1.4 + r * 1.3 + Vec3::Y * 0.65, h + d * 0.4 + Vec3::Y * 0.8, h + d * 0.4 + Vec3::Y * 0.9, 0.75),
                (2.0, h + d * 2.6 - r * 1.3 + Vec3::Y * 0.5, h + d * 2.9 - r * 0.9 + Vec3::Y * 0.6, h + Vec3::Y * 1.3, h + Vec3::Y * 1.5, 0.8),
            ],
            &[
                (0.55, |g| {
                    let p = g.sword_spot();
                    g.fx.sound("draw", p + Vec3::Y, 1.0);
                    g.fx.dust(p, Vec3::new(0.35, 0.28, 0.18), 8, 0.2, 1.0);
                }),
                (0.75, |g| {
                    g.next_beat();
                    g.hero.armed = 6.0;
                }),
                (1.0, |g| {
                    g.hero.go(Act::Do(Move::Cheer), 0.25);
                    let p = g.hero.pos;
                    g.fx.pillar(p, SYSTEM * 0.5, 0.7, 5.0, 1.0);
                    g.window("Obtained: Someone Else's Sword", &["Attack 12".into(), WEAPONS[0].text.into()]);
                }),
                (2.8, |g| {
                    g.say("It came out on the first try. I was preparing a speech about being worthy. We'll save it.");
                    g.emit(|j| {
                        j.str("e", "learn").str("k", "LMB").str("t", "Strike").str("x", "Click for a combo, hold for a heavy blow. RMB guards, Shift dodges.");
                    });
                }),
            ],
        ));
    }

    fn touch_rune(&mut self, i: usize) {
        let p = self.world.spot(RUNES[i]).pos;
        self.hero.yaw = dir_yaw(flat(p - self.hero.pos));
        self.hero.go(Act::Do(Move::Cast), 0.15);
        if !self.story.has("plate") {
            self.fx.ui("deny");
            self.say_once("read first", 12.0, "It hummed at us. I think it wants a password. There's an inscription back by the entrance. We could read the instructions. I know. But still.");
            return;
        }
        let word = [
            "\"Dawn.\" Literally \"the light that comes back\".",
            "\"River.\" Literally \"the one who doesn't wait\".",
            "\"Flame.\" Literally \"the mouth\". They weren't fond of fire.",
            "\"Night.\" Literally just... \"again\".",
        ][i];
        if i as u32 == self.story.count {
            self.story.count += 1;
            self.fx.pillar(p, EMBER, 0.8, 9.0, 1.6);
            self.fx.ring(p + Vec3::Y * 1.6, EMBER * 0.7, 0.4, 5.0, 0.9);
            self.fx.ui(["rune1", "rune2", "rune3", "rune4"][i]);
            self.say(word);
            if self.story.count == 4 {
                self.title("Untranslatable");
                self.next_beat();
                self.golem_scene();
            }
        } else {
            self.story.count = 0;
            self.fx.ui("rune_bad");
            self.fx.blast(Elem::Water, p + Vec3::Y * 1.4, 1.6);
            let line = format!("{word} Too early, though. All the stones went dark. I think one of them sighed.");
            self.say(&line);
        }
    }

    fn open_gate(&mut self) {
        let s = self.world.spot("gate front");
        self.hero.pos = s.pos;
        self.hero.yaw = 0.0;
        let c = self.gate_centre();
        let h = s.pos;
        self.play(Cine::one(
            "gate",
            0.9,
            &[
                (3.4, h + Vec3::new(1.7, 1.0, 3.6), h + Vec3::new(1.1, 0.7, 4.6), h + Vec3::new(0.0, 1.9, -1.0), c, 0.8),
                (3.0, h + Vec3::new(-2.6, 0.8, 6.0), h + Vec3::new(-1.6, 0.9, 7.6), c, c, 0.95),
            ],
            &[
                (0.3, |g| {
                    g.hero.armed = 20.0;
                    g.hero.go(Act::Do(Move::Cheer), 0.3);
                    g.fx.ui("charge");
                }),
                (1.1, |g| {
                    let (a, b) = (g.hero.body.joint(crate::rig::bone::HAND[1]) + Vec3::Y * 0.9, g.gate_centre());
                    g.fx.arc(a, b + Vec3::Y * 3.2, SYSTEM * 1.5, 0.09, 0.9);
                    g.fx.arc(a, b - Vec3::Y * 1.0 + Vec3::X * 3.0, SYSTEM * 1.5, 0.07, 0.9);
                    g.fx.jolt(0.3);
                    g.fx.ui("gate");
                }),
                (1.6, |g| g.story.gate = 0.02),
                (3.6, |g| g.say("It's open. That's one note resolved. The rest of the chord's on the other side.")),
                (6.3, |g| {
                    g.next_beat();
                    g.fade(0.9, true, |g| g.go_to("crypt entry"));
                }),
            ],
        ));
    }

    // ------------------------------------------------------------ Every frame

    pub fn step_places(&mut self, dt: f32) {
        if self.story.gate > 0.0 && self.story.gate < 1.0 {
            self.story.gate = (self.story.gate + dt * 0.45).min(1.0);
        }
        // Eyes on whatever is interesting.
        let head = self.hero.chest();
        self.gaze = self
            .folk
            .iter()
            .map(|f| f.pos + Vec3::Y * 1.5 * f.tall())
            .filter(|p| p.distance(head) < 5.0)
            .min_by(|a, b| a.distance(head).total_cmp(&b.distance(head)))
            .or(Some(self.aldovic.pos).filter(|_| self.aldovic.speaking()));
        self.use_key();
    }

    /// Whatever is within reach.
    pub fn use_key(&mut self) {
        if self.input.take(Btn::Use) {
            if let Some((u, ..)) = self.reach() {
                if matches!(self.hero.act, Act::Free | Act::Guard) {
                    self.use_it(u);
                }
            }
        }
    }

    // ------------------------------------------------------------ Pictures

    pub fn draw_places(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        let near = |p: Vec3, r: f32| p.distance(eye) < r;
        let glow = |list: &mut DrawList, p: Vec3, c: Vec3, size: f32| {
            list.particles.push(Particle { pos: p.into(), size, color: c.into(), kind: part::GLOW, ..Default::default() });
        };
        for (i, c) in self.world.chests.iter().enumerate() {
            if near(c.pos, 140.0) {
                let open = self.story.chests & (1 << i) != 0;
                list.props.push((if open { self.world.movers.chest_open } else { self.world.movers.chest }, Inst::new(c.pos, c.yaw, 1.0)));
                if !open && near(c.pos, 45.0) {
                    let t = self.time * 0.9 + i as f32;
                    list.particles.push(Particle { pos: (c.pos + Vec3::Y * 0.62).into(), size: 0.20 + 0.05 * (t * 2.0).sin(), color: [1.6, 1.0, 0.35], kind: part::GLINT, rot: t * 0.6, age: 0.4, ..Default::default() });
                }
            }
        }
        for (i, h) in self.herbs.iter().enumerate() {
            if near(*h, 90.0) && self.herb_up(i) {
                list.props.push((self.world.movers.herb, Inst::new(*h, i as f32, 1.15)));
                if near(*h, 45.0) {
                    let t = self.time * 0.7 + i as f32 * 1.7;
                    glow(list, *h + Vec3::Y * (0.30 + 0.05 * t.sin()), Vec3::new(0.05, 0.42, 0.50) * (0.5 + 0.2 * (t * 1.3).sin()), 0.42);
                    list.lights.push(Light::new(*h + Vec3::Y * 0.35, 2.6, Vec3::new(0.10, 0.62, 0.75) * 0.9));
                }
            }
        }
        self.draw_assayer(list);
        let beat = self.story.beat;
        if beat <= Beat::Sword {
            let s = self.sword_spot();
            if near(s, 160.0) {
                let m = Mat4::from_rotation_translation(Quat::from_rotation_y(0.5) * Quat::from_rotation_x(PI - 0.13), s + Vec3::Y * 0.62);
                self.stage.draw_gear(Gear::Rusty, 60, &m, &Look::default(), list);
                glow(list, s + Vec3::Y * 0.75, SYSTEM * 0.25, 0.55 + 0.05 * (self.time * 2.0).sin());
                list.lights.push(Light::new(s + Vec3::Y * 0.8, 3.0, SYSTEM * 1.2));
            }
        }
        if in_crypt(eye) {
            // The door sinks into the floor.
            let k = self.story.door;
            if k < 1.0 {
                let shake = if k > 0.0 { Vec3::X * (self.time * 60.0).sin() * 0.012 } else { Vec3::ZERO };
                list.props.push((self.world.movers.door, Inst::new(crypt(0.0, -5.25 * smoothstep(0.0, 1.0, k), -72.2) + shake, 0.0, 1.0)));
            }
            self.world.draw_clock(list, &self.clock());
            self.draw_dust(list);
            // Whoever is being shown gets a light of their own.
            if self.story.cine.is_some() {
                let v = list.view.rot * Vec3::NEG_Z;
                let r = v.cross(Vec3::Y).normalize_or(Vec3::X);
                list.lights.push(Light { size: 0.8, ..Light::new(eye + r * 1.9 + Vec3::Y * 1.1 + v * 0.6, 17.0, Vec3::new(0.85, 0.92, 1.1) * 12.0 * (1.0 - self.gloom)) });
            }
            let c = crypt(0.0, 3.0, 2.55);
            self.draw_gate(list, c, 0.0, 2.95, Vec3::new(0.95, 0.75, 0.55), 1.0);
            if beat == Beat::Free {
                // What he left behind.
                let p = crypt(0.0, HALL_Y + THRONE_Y + 1.15, -145.8);
                glow(list, p, Vec3::new(1.4, 1.0, 0.4) * 0.5, 0.35);
            }
        } else if self.story.gate > 0.0 && near(self.gate_centre(), 400.0) {
            self.draw_gate(list, self.gate_centre(), 0.0, 3.15, Vec3::new(0.22, 0.55, 1.25), self.story.gate);
        }
        if (Beat::Runes..=Beat::Golem).contains(&beat) {
            let n = if beat == Beat::Runes { self.story.count as usize } else { 4 };
            for name in RUNES.iter().take(n) {
                let p = self.world.spot(name).pos + Vec3::Y * 2.3;
                glow(list, p, EMBER * 0.7, 0.9);
                list.lights.push(Light::new(p, 8.0, EMBER * 5.0));
            }
        }
        if let Some(r) = &self.story.rift {
            if near(r.pos, 320.0) {
                let k = 0.85 + 0.15 * (self.time * 2.3).sin();
                let yaw = face_to(r.pos, self.hero.pos);
                let c = Vec3::new(0.75, 0.18, 1.35);
                self.draw_gate(list, r.pos + Vec3::Y * 1.9, yaw, 1.55 * k, c, 1.0);
                // Seen from afar as a thread of light.
                let mut s = Shape::new(shape::COLUMN, r.pos, 1.0, c * 0.5);
                s.size = [0.5, 60.0, 0.5, 1.0];
                list.shapes.push((ShapeMesh::Column, s));
                list.marks.push(Mark { pos: r.pos.into(), radius: 3.6, kind: mark::SPELL, progress: 0.5, color: (c * 0.7).into(), strength: 0.8, ..Default::default() });
            }
        }
    }

    /// The great clock behind the throne. It stopped with the King, and it
    /// starts again without him.
    pub fn clock(&self) -> Clock {
        let s = &self.story;
        if s.beat < Beat::End {
            return Clock { light: 1.0 - self.gloom, ..Clock::default() };
        }
        let minutes = -5.0 + if s.beat == Beat::End { s.t * 1.9 } else { 400.0 + self.time * 0.2 };
        Clock { day: minutes > -1.0, light: smoothstep(-2.0, 6.0, minutes), minutes }
    }

    /// Dust, wherever light falls in from outside.
    fn draw_dust(&self, list: &mut DrawList) {
        let e = &list.env;
        let (centre, r, to) = (e.window.truncate(), e.window.w, e.key.normalize_or(Vec3::Y));
        let across = if e.dial.z > 0.5 { Vec3::Y } else { Vec3::Z };
        let color = e.key_color * 0.30;
        let floor = self.world.floor(self.hero.pos);
        for i in 0..90 {
            let h = |k: i32| hash01(i, k, 91);
            let t = self.time * (0.5 + h(5));
            let a = h(1) * TAU + t * 0.03;
            let q = centre + (Vec3::X * a.cos() + across * a.sin()) * h(0).sqrt() * r * 0.9;
            let far = (q.y - floor) / to.y.max(0.1);
            let p = q - to * far * (h(2) + t * 0.004).fract() + Vec3::new((t * 0.31 + h(3) * 9.0).sin(), (t * 0.23 + h(4) * 9.0).sin(), (t * 0.27).cos()) * 0.35;
            let k = 0.35 + 0.65 * (t * 1.7 + h(3) * 40.0).sin().max(0.0);
            list.particles.push(Particle { pos: p.into(), size: 0.010 + 0.014 * h(4), color: (color * k).into(), age: 0.3, seed: h(3), ..Default::default() });
        }
    }

    fn draw_gate(&self, list: &mut DrawList, c: Vec3, yaw: f32, r: f32, color: Vec3, open: f32) {
        let k = ease_out(saturate(open));
        let mut s = Shape::new(shape::GATE, c, r * k, color);
        s.rot = Quat::from_rotation_y(yaw).into();
        s.seed = 0.3;
        // With the camera behind it and the hero before it there would be nothing else to see.
        let n = Quat::from_rotation_y(yaw) * Vec3::Z;
        let (eye, him) = (list.view.pos, self.hero.pos + Vec3::Y * 1.2);
        let (a, b) = ((eye - c).dot(n), (him - c).dot(n));
        let through = if a * b < 0.0 { smoothstep(r * 1.5, r * 1.15, eye.lerp(him, a / (a - b)).distance(c)) * smoothstep(0.0, 0.7, a.abs()) } else { 0.0 };
        s.opacity = saturate(open * 3.0) * (1.0 - through);
        if s.opacity > 0.01 {
            list.shapes.push((ShapeMesh::Disc, s));
        }
        list.lights.push(Light::new(c, 13.0 * k + 1.0, color * 9.0 * k));
        for i in 0..14 {
            let h = hash01(i, 3, 9);
            let t = (self.time * (0.22 + 0.2 * h) + h).fract();
            let a = h * 47.0 + self.time * (0.5 + h);
            let d = Quat::from_rotation_y(yaw) * Vec3::new(a.cos(), a.sin(), 0.0);
            let p = c + d * r * k * lerp(1.15, 0.2, t * t);
            list.particles.push(Particle { pos: p.into(), size: 0.035 * (1.0 - 0.5 * t), color: (color * 3.0 * smoothstep(0.0, 0.2, t) * (1.0 - t)).into(), age: t, seed: h, ..Default::default() });
        }
    }
}

/// Turns a +Z front at `a` towards `b`.
fn face_to(a: Vec3, b: Vec3) -> f32 {
    crate::world::face(Vec2::new(b.x - a.x, b.z - a.z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use crate::terrain::Terrain;

    #[test]
    fn glowcaps_grow_in_reach() {
        let mut lib = Library::default();
        let w = World::build(Terrain::generate(), &mut lib);
        let h = herb_spots(&w);
        println!("{} glowcaps", h.len());
        assert!(h.len() >= 40, "only {}", h.len());
    }
}
