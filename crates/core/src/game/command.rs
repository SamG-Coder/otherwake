//! What the page can ask for: one line of text each, answered in JSON.

use super::aldovic::{lore::REGIONS, Aldovic};
use super::data::*;
use super::hero::{Act, Hero, Sheet};
use super::hud::LOOKOUT;
use super::json::{object, quote};
use super::story::{Beat, Story};
use super::Game;
use crate::math::{dir_yaw, flat};
use crate::terrain::place;
use crate::world::in_crypt;
use glam::{Vec2, Vec3};

/// The square of the valley shown on the map: its north-west corner and its side.
pub const SHEET: (Vec2, f32) = (Vec2::new(-640.0, -800.0), 1280.0);

fn yes(b: bool) -> String {
    if b { "1" } else { "0" }.into()
}

impl Game {
    pub fn command(&mut self, line: &str) -> String {
        let (k, arg) = line.split_once(' ').unwrap_or((line, ""));
        let arg = arg.trim();
        let n = arg.parse::<usize>().unwrap_or(usize::MAX);
        match k {
            // Talking to Aldovic.
            "chat" => self.open_chat(arg == "1"),
            "ask" => self.ask(arg),
            "place" => yes(self.place_draft(n)),
            "options" => object(|j| {
                for (name, list) in self.options() {
                    j.strs(name, &list);
                }
            }),
            // Conversations and scenes.
            "choose" => {
                self.talk_pick(n);
                yes(true)
            }
            "next" => {
                self.talk_next();
                yes(true)
            }
            "skip" => {
                self.skip();
                yes(true)
            }
            // The System.
            "stat" => yes(self.spend(n)),
            "unstat" => yes(self.unspend(n)),
            // The window has been closed.
            "settle" => {
                self.settle();
                yes(true)
            }
            "forget" => {
                let had = n < 4 && self.sheet.spells[n].take().is_some();
                if had {
                    self.fx.ui("dismiss");
                    self.save();
                }
                yes(had)
            }
            "swap" => {
                let v: Vec<usize> = arg.split(' ').filter_map(|x| x.parse().ok()).filter(|x| *x < 4).collect();
                if let [a, b] = v[..] {
                    self.sheet.spells.swap(a, b);
                    self.hero.cools.swap(a, b);
                    self.fx.ui("pick");
                    self.save();
                }
                yes(v.len() == 2)
            }
            // Which Echo comes first when called.
            "first" => {
                let ok = n < self.sheet.echoes.len();
                if ok {
                    let e = self.sheet.echoes.remove(n);
                    self.sheet.echoes.insert(0, e);
                    self.dismiss();
                    self.fx.ui("pick");
                    self.save();
                }
                yes(ok)
            }
            // Other players: what they may know of him, and what is known of them.
            "who" => self.who(),
            "guest" => yes(self.guest(arg)),
            "sheet" => self.sheet_json(),
            "map" => self.map_json(),
            "travel" => yes(self.travel(n)),
            "shop" => self.shop(arg),
            "buy" => yes(self.buy(arg)),
            "sell" | "back" => {
                let (what, n) = arg.split_once(' ').unwrap_or((arg, "1"));
                let n = n.parse().unwrap_or(1);
                yes(if k == "sell" { self.sell(what, n) } else { self.buy_back(what, n) })
            }
            // Out of the shop.
            "leave" => {
                self.close_stall();
                yes(true)
            }
            // Somebody is being shown a key.
            "lull" => {
                self.lull = if arg == "1" { 5.0 } else { 0.0 };
                yes(true)
            }
            "set" => {
                let (what, v) = arg.split_once(' ').unwrap_or((arg, ""));
                let v = v.parse::<f32>().unwrap_or(1.0);
                match what {
                    // 0 gentle, 1 as intended, 2 sharp.
                    "ease" => (self.harm, self.mercy) = [(0.5, 1.5), (1.0, 1.0), (1.4, 0.8)][(v as usize).min(2)],
                    "hour" => self.hour = v.rem_euclid(24.0),
                    "flash" => self.flashes = v > 0.5,
                    "eyes" => self.keep_eyes = v > 0.5,
                    "shake" => self.cam.sway = v.clamp(0.0, 1.0),
                    "fov" => self.cam.wide = v.clamp(0.7, 1.4),
                    "peril" => self.peril = (v as usize).min(2),
                    "patience" => self.patience = v.clamp(0.5, 4.0),
                    "light" => self.light = v.clamp(0.6, 1.6),
                    _ => return yes(false),
                }
                if what == "ease" {
                    self.save();
                }
                yes(true)
            }
            // The page itself.
            "pause" => {
                self.paused = arg == "1";
                yes(true)
            }
            "title" => {
                self.show_title(arg == "1");
                yes(true)
            }
            "new" => {
                self.show_title(false);
                self.new_story(arg);
                yes(true)
            }
            // What was before that: from the beginning, and what the page answers on the way.
            "past" => {
                self.show_title(false);
                self.begin_past();
                // Whoever builds it does not want to watch all of it every time.
                if let Some((p, _)) = super::past::PARTS.iter().find(|p| p.1 == arg) {
                    self.part(*p);
                }
                yes(true)
            }
            "still" => yes(self.draw_still(n)),
            "turned" => {
                self.turned();
                yes(true)
            }
            "named" => yes(self.named(arg)),
            "load" => {
                self.show_title(false);
                yes(self.restore(arg))
            }
            "store" => quote(&self.store()),
            _ => "null".into(),
        }
    }

    fn open_chat(&mut self, on: bool) -> String {
        if !on {
            self.chat = false;
            return yes(true);
        }
        if self.quiet() || !self.story.met || self.others.taken || self.title_on || matches!(self.hero.act, Act::Dead | Act::Lie) {
            return yes(false);
        }
        self.chat = true;
        self.stop_thinking();
        self.input.clear();
        self.aldovic.glow = 1.3;
        let hints = self.hints();
        let (craft, ask, fight) = (self.story.beat == Beat::Craft, self.story.beat == Beat::Ask, self.danger());
        object(|j| {
            j.strs("s", &hints).yes("craft", craft).yes("ask", ask).yes("fight", fight);
        })
    }

    /// The world as a backdrop for the title.
    pub fn show_title(&mut self, on: bool) {
        self.title_on = on;
        self.title_t = 0.0;
        self.cam.cut = true;
        if on {
            self.reset();
            self.paused = false;
            self.chat = false;
            // Whoever this is stands on the hill where it all begins. Every story, new or
            // loaded, brings its own hero, so nothing of this one is ever kept.
            self.sheet = Sheet { weapon: 1, ..Default::default() };
            self.story = Story { hold_clock: true, ..Default::default() };
            let p = self.world.terrain.at(LOOKOUT);
            let to = flat(self.world.terrain.at(place::VILLAGE) - p).normalize();
            let yaw = dir_yaw(to);
            self.hero = Hero::new(&self.stage, &self.sheet, p, yaw);
            self.hero.body.settle(&self.stage);
            self.cam.jump(p, yaw);
            self.aldovic = Aldovic::new(p + Vec3::Y * 1.76 - to.cross(Vec3::Y) * 0.62);
        }
    }

    // ------------------------------------------------------------ Everything about the hero

    fn sheet_json(&self) -> String {
        let (s, q) = (&self.sheet, &self.story);
        let stats: Vec<String> = STATS
            .iter()
            .enumerate()
            .map(|(i, t)| {
                object(|j| {
                    j.str("k", t.0).str("t", t.1).str("x", t.2).int("n", s.stats[i]);
                })
            })
            .collect();
        let bag: Vec<String> = ITEMS
            .iter()
            .filter(|i| s.item(**i) > 0)
            .map(|i| {
                object(|j| {
                    j.str("k", i.key()).str("t", i.name()).str("x", i.text()).int("n", s.item(*i));
                })
            })
            .collect();
        let trinkets: Vec<String> = TRINKETS
            .iter()
            .chain(&KEEPSAKES)
            .filter(|t| s.has(**t))
            .map(|t| {
                object(|j| {
                    j.str("k", t.key()).str("t", t.name()).str("x", t.text());
                })
            })
            .collect();
        let spells: Vec<String> = s.spells.iter().map(|x| x.as_ref().map_or("null".into(), |x| self.spell_json(x))).collect();
        let echoes: Vec<String> = s
            .echoes
            .iter()
            .map(|(b, l)| {
                object(|j| {
                    j.str("k", b.key()).str("t", b.info().name).int("n", *l).str("rank", b.info().rank);
                })
            })
            .collect();
        let notes: Vec<String> = BREEDS
            .iter()
            .filter(|b| s.known[**b as usize] > 0.0 || s.kills[**b as usize] > 0)
            .map(|b| {
                let (i, k) = (b.info(), s.known[*b as usize]);
                // As much as Aldovic has worked out.
                let lore = 1 + (k >= 0.3) as usize + (k >= 0.6) as usize;
                object(|j| {
                    j.str("k", b.key()).str("t", i.name).str("rank", i.rank).num("known", k).int("kills", s.kills[*b as usize]).strs("x", &i.lore[..lore]);
                    if let (Some(e), true) = (i.weak, k >= 0.15) {
                        j.str("weak", e.name());
                    }
                    if let (Some(e), true) = (i.tough, k >= 0.15) {
                        j.str("tough", e.name());
                    }
                })
            })
            .collect();
        let (quest, task, _) = self.objective();
        let why: Vec<&str> = s.titles.iter().map(|t| TITLES.iter().find(|x| x.0 == t).map_or("", |x| x.1)).collect();
        // What one more point would make of it.
        let sums = |s: &Sheet| {
            object(|j| {
                j.num("hpm", s.max_hp()).num("mpm", s.max_mp()).num("spm", s.max_sp()).num("atk", s.atk()).num("mag", s.magic()).num("def", s.def()).num("crit", s.crit() * 100.0).num("cd", s.crit_dmg() * 100.0).num("think", s.focus_time()).num("tempo", s.tempo() * 100.0);
            })
        };
        let next: Vec<String> = (0..STATS.len())
            .map(|i| {
                let mut s = s.clone();
                s.stats[i] += 1;
                sums(&s)
            })
            .collect();
        let w = &WEAPONS[s.weapon];
        let ease = if self.harm < 0.85 { 0 } else if self.harm > 1.2 { 2 } else { 1 };
        object(|j| {
            j.str("name", &s.name).int("lvl", s.lvl).str("rank", rank(s.lvl)).int("xp", s.xp).int("need", xp_for(s.lvl)).int("points", s.points).int("gold", s.gold);
            j.num("hp", self.hero.hp).num("hpm", s.max_hp()).num("mp", self.hero.mp).num("mpm", s.max_mp()).num("spm", s.max_sp());
            j.num("atk", s.atk()).num("mag", s.magic()).num("def", s.def()).num("crit", s.crit() * 100.0).num("cd", s.crit_dmg() * 100.0).num("think", s.focus_time());
            j.raw("now", &sums(s)).list("next", &next).list("fresh", &self.fresh.map(|n| n.to_string())).list("quests", &self.diary()).str("place", self.place_name());
            j.list("stats", &stats).list("bag", &bag).list("trinkets", &trinkets).list("spells", &spells).list("echoes", &echoes).int("window", s.window() as u32);
            j.list("lots", &self.fate_book()).int("lotn", super::fate::LOTS.len() as u32).int("opened", self.fate.opened).int("broken", self.fate.broken);
            j.list("notes", &notes).int("creatures", BREEDS.len() as u32).strs("titles", &s.titles).strs("why", &why).str("quest", quest).str("task", &task).yes("thinking", q.thinking).yes("binding", q.binding);
            j.obj("weapon", |j| {
                j.str("k", ["sword0", "sword1", "sword2"][s.weapon]).str("t", w.name).int("plus", s.plus).int("atk", (w.atk + 3.0 * s.plus as f32) as u32).str("x", w.text);
            });
            j.int("ease", ease);
        })
    }

    // ------------------------------------------------------------ The map

    fn map_json(&self) -> String {
        let q = &self.story;
        let p = self.hero.pos;
        let inside = in_crypt(p);
        // From inside the crypt, the way back is the Gate.
        let here = if inside { self.world.spot("gate front").pos } else { p };
        let mut marks = vec![];
        let mut add = |k: &str, at: Vec3, t: &str, i: usize, on: bool| {
            marks.push(object(|j| {
                j.str("k", k).num("x", at.x).num("z", at.z).str("t", t).int("i", i as u32).yes("on", on);
            }));
        };
        for (i, (name, s)) in self.world.waystones.iter().enumerate() {
            add("stone", s.pos, name, i, q.stones & (1 << i) != 0);
        }
        if let (_, text, Some(at)) = self.objective() {
            let at = if in_crypt(at) { self.world.spot("gate front").pos } else { at };
            add("goal", at, &text, 0, true);
        }
        if let Some(r) = &q.rift {
            add("rift", r.pos, &format!("Rift, rank {}", rank(r.lvl)), 0, true);
        }
        for (i, p) in self.fate.parcels.iter().enumerate().filter(|(_, p)| p.lies()) {
            add("parcel", p.pos, if p.shaken { p.lot.sort().word() } else { "A parcel" }, i, true);
        }
        for (i, (p, name, known)) in self.people_about().enumerate() {
            add("person", p, name, i, known);
        }
        if q.has("camp") && !q.has("campdone") {
            add("camp", self.world.spot("camp").pos, "Goblin camp", 0, true);
        }
        for (i, c) in self.world.chests.iter().enumerate() {
            if q.chests & (1 << i) != 0 && !in_crypt(c.pos) {
                add("chest", c.pos, "Opened", i, false);
            }
        }
        // Names appear once the hero has been there.
        for (key, name, at) in [
            ("hill", "Awakening Hill", place::START),
            ("meadow", "Slime Meadow", place::MEADOW),
            ("village", "Lanternrest", place::VILLAGE),
            ("bridge", "North Bridge", Vec2::new(-8.0, -124.0)),
            ("wood", "Whisperwood", place::FOREST),
            ("lake", "Stillmere", place::LAKE),
            ("camp", "Goblin Camp", place::CAMP),
            ("ruins", "Sunken Ruins", place::RUINS),
        ] {
            add("name", Vec3::new(at.x, 0.0, at.y), name, 0, q.has(&format!("been {key}")));
        }
        let trail: Vec<String> = if inside { vec![] } else { self.aldovic.lead.iter().map(|p| format!("[{:.0},{:.0}]", p.x, p.z)).collect() };
        let (quest, task, _) = self.objective();
        let (region, sub) = REGIONS.iter().find(|r| r.0 == self.region).map_or(("The valley", ""), |r| (r.1, r.2));
        object(|j| {
            j.num("x", here.x).num("z", here.z).num("yaw", if inside { 0.0 } else { self.hero.yaw }).yes("inside", inside);
            j.num("x0", SHEET.0.x).num("z0", SHEET.0.y).num("side", SHEET.1).list("marks", &marks).list("trail", &trail).str("t", region).str("sub", sub);
            j.yes("travel", !self.danger() && !inside && self.arena.is_none()).int("hour", self.hour as u32).str("quest", quest).str("task", &task);
        })
    }
}
