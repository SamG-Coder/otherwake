//! What the page draws over the picture: one small JSON object per frame.

use super::aldovic::lore::REGIONS;
use super::data::*;
use super::foe::State;
use super::hero::Act;
use super::json::{object, quote};
use super::story::Beat;
use super::Game;
use crate::city;
use crate::math::*;
use crate::terrain::place;
use crate::world::{in_crypt, LampKind};
use glam::{Vec2, Vec3};

/// Where the hero of the title stands and looks at the valley.
pub const LOOKOUT: Vec2 = Vec2::new(-292.0, 320.0);

/// Loudness of the world: wind, birds, crickets, water, fire, crypt, leaves, rain on a street.
pub type Hum = [f32; 8];

impl Game {
    /// `w` and `h`: the size of the page's picture, in its own units.
    pub fn hud(&self, w: f32, h: f32) -> String {
        let (q, s, hero) = (&self.story, &self.sheet, &self.hero);
        let on = |p: Vec3| -> Option<(f32, f32, f32)> { self.project(p).map(|(x, y, d)| ((x * 0.5 + 0.5) * w, (0.5 - y * 0.5) * h, d)) };
        let seen = |p: Vec3| -> Option<(f32, f32, f32)> { on(p).filter(|a| a.0 > -40.0 && a.0 < w + 40.0 && a.1 > -40.0 && a.1 < h + 40.0) };
        let mode = if self.title_on {
            "title"
        } else if q.cine.is_some() {
            "scene"
        } else if self.talk.is_some() {
            "talk"
        } else if self.stall.is_some() {
            "shop"
        } else if let Some(p) = &q.past {
            // Somebody else's evening: nothing to see but where to go.
            if p.part == super::past::Part::Street { "walk" } else { "scene" }
        } else if hero.act == Act::Lie {
            "lie"
        } else if hero.act == Act::Dead {
            "dead"
        } else {
            "play"
        };
        let play = mode == "play";
        object(|j| {
            j.str("m", mode).str("mood", self.mood());
            if let Some(f) = &q.fade {
                j.num("fade", f.cover()).yes("white", f.white);
            } else if let Some(k) = q.past.as_ref().map(|p| p.dark()).filter(|k| *k > 0.0) {
                j.num("fade", k);
            }
            if let Some(p) = &q.past {
                j.str("past", super::past::PARTS[p.part as usize].1);
            }
            j.list("hum", &self.hum.map(|v| format!("{v:.2}")));
            if mode == "title" {
                return;
            }
            // The hero.
            j.num("hp", hero.hp.max(0.0)).num("hpm", s.max_hp()).num("mp", hero.mp).num("mpm", s.max_mp()).num("sp", hero.sp / s.max_sp());
            if hero.ward > 0.0 {
                j.num("ward", hero.ward / hero.ward_max.max(1.0)).str("wel", hero.ward_elem.name());
            }
            j.int("lvl", s.lvl).str("rank", rank(s.lvl)).num("xp", s.xp as f32 / xp_for(s.lvl) as f32).int("gold", s.gold).int("points", s.points).str("name", &s.name);
            j.num("hour", self.hour).num("night", self.night());
            // What it can do.
            let slots: Vec<String> = s
                .spells
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    x.as_ref().map_or("null".into(), |x| {
                        object(|j| {
                            j.str("n", &x.name).str("el", x.elem.name()).str("f", x.form.key()).num("c", self.cost(i)).num("cd", hero.cools[i] / x.cooldown().max(0.1)).yes("ok", hero.mp >= self.cost(i) || self.under(super::fate::Lot::Blood));
                        })
                    })
                })
                .collect();
            j.list("slots", &slots);
            j.num("assist", hero.assist).int("potions", s.item(Item::Potion)).num("pcd", hero.potion);
            if q.thinking {
                j.num("focus", hero.focus).yes("think", hero.thinking).num("thought", self.thought);
            }
            if self.attuned() {
                let on = self.resonating();
                j.num("sync", if on { self.reso.left / super::resonance::LAST } else { self.reso.sync }).yes("reso", on);
            }
            j.yes("ink", (0.0..0.36).contains(&(self.real - self.black.1)));
            if let Some((k, name, foe)) = self.close_name() {
                j.num("close", k).str("cn", name).int("cf", foe);
            }
            if q.binding {
                let near = self.remnant.is_some_and(|r| r.0.distance(hero.pos) < 5.5);
                j.int("echo", if near { 3 } else if !self.echoes.is_empty() { 2 } else { !s.echoes.is_empty() as u32 });
            }
            if let Some((e, left, _)) = hero.edge {
                j.num("edge", left).str("eel", e.name());
            }
            let mut slips = self.fate_list();
            slips.extend(self.others_list());
            if !slips.is_empty() {
                j.list("fate", &slips);
            }
            j.yes("lost", self.others.taken);
            j.yes("met", q.met).yes("chat", self.chat).yes("danger", self.danger());
            // Where to.
            let (quest, task, goal) = self.objective();
            j.str("q", quest).str("task", &task).str("b", q.beat.key()).str("place", self.place_name()).num("sh", self.fx.shake.min(1.0));
            j.num("head", wrap_angle(-self.cam.yaw));
            if mode == "walk" {
                if let Some((p, d)) = goal.map(|p| (p, p.distance(hero.pos))) {
                    if let Some(a) = seen(p) {
                        j.raw("goal", &format!("[{:.1},{:.1},{:.0},{:.1},{:.1}]", a.0, a.1, d, a.0, a.1));
                    }
                }
                if let Some((_, p, verb, what)) = self.reach() {
                    if let Some(a) = seen(p) {
                        j.raw("use", &format!("[{:.1},{:.1},{},{}]", a.0, a.1, quote(verb), quote(&what)));
                    }
                }
            }
            if play {
                let eye = self.cam.view.pos;
                let bearing = |p: Vec3| wrap_angle(self.cam.yaw - dir_yaw(flat(p - hero.pos)));
                let mut dial = vec![];
                let mut mark = |k: &str, p: Vec3| dial.push(format!("[{},{:.3},{:.0}]", quote(k), bearing(p), flat(p - hero.pos).length()));
                if let Some(p) = goal.map(|p| super::nav::first_turn(&self.world, hero.pos, p)) {
                    mark("goal", p);
                    let d = p.distance(hero.pos);
                    if d > 5.0 {
                        // Above a head, or a little above a thing, and where that is on the ground.
                        let up = if self.folk.iter().any(|f| f.pos.distance(p) < 0.6) { 2.65 } else { 1.9 };
                        if let (Some(a), Some(b)) = (seen(p + Vec3::Y * up), on(p)) {
                            j.raw("goal", &format!("[{:.1},{:.1},{:.0},{:.1},{:.1}]", a.0, a.1, d, b.0, b.1));
                        }
                    }
                }
                for (i, (_, st)) in self.world.waystones.iter().enumerate() {
                    if q.stones & (1 << i) != 0 && st.pos.distance(hero.pos) < 420.0 {
                        mark("stone", st.pos);
                    }
                }
                if let Some(r) = &q.rift {
                    mark("rift", r.pos);
                }
                for p in self.fate.parcels.iter().filter(|p| p.lies() && p.pos.distance(hero.pos) < 130.0) {
                    mark("parcel", p.pos);
                }
                if let Some(p) = self.fate_goal() {
                    mark("event", p);
                }
                for (p, _, _) in self.people_about().filter(|p| p.0.distance(hero.pos) < 150.0) {
                    mark("person", p);
                }
                for f in &self.foes {
                    if f.hostile() && f.aware && f.pos.distance(hero.pos) < 45.0 {
                        mark("foe", f.pos);
                    }
                }
                j.list("dial", &dial);
                // Blows on their way from somewhere that is not in the picture, and how soon they land.
                let shown = |p: Vec3| on(p).is_some_and(|a| a.0 > w * 0.015 && a.0 < w * 0.985 && a.1 > 0.0 && a.1 < h);
                let behind: Vec<String> = self
                    .foes
                    .iter()
                    .filter(|f| f.hostile() && f.target.is_none() && !f.struck && f.current().is_some() && f.pos.distance(hero.pos) < 26.0 && !shown(f.center()))
                    .map(|f| format!("[{:.2},{:.2}]", bearing(f.pos), saturate(f.t / f.times(&self.stage).0.max(0.1))))
                    .collect();
                if !behind.is_empty() {
                    j.list("behind", &behind);
                }
                // For whoever is still learning: who is near, and what is about to land on them.
                let near = self.foes.iter().filter(|f| f.after_hero() && f.pos.distance(hero.pos) < 15.0).count();
                j.int("near", near as u32);
                if let Some(d) = self.foes.iter().filter(|f| f.hostile()).map(|f| f.pos.distance(hero.pos)).filter(|d| *d < 40.0).min_by(f32::total_cmp) {
                    j.num("first", d);
                }
                if let Some(t) = self.coming() {
                    j.num("coming", t.0).yes("wards", t.1);
                }
                if let Some((_, p, verb, what)) = self.reach() {
                    if let Some(a) = seen(p) {
                        j.raw("use", &format!("[{:.1},{:.1},{},{}]", a.0, a.1, quote(verb), quote(&what)));
                    }
                }
                // Names over people's heads.
                let tags: Vec<String> = self
                    .folk
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !f.hidden && f.pos.distance(hero.pos) < 11.0)
                    .filter_map(|(i, f)| {
                        let a = seen(self.folk_head(i) + Vec3::Y * 0.36)?;
                        Some(format!("[{:.1},{:.1},{:.2},{}]", a.0, a.1, smoothstep(11.0, 7.0, f.pos.distance(hero.pos)), quote(self.name_here(i))))
                    })
                    .chain(self.guest_names().filter_map(|(p, k, name)| seen(p).map(|a| format!("[{:.1},{:.1},{k:.2},{}]", a.0, a.1, quote(name)))))
                    .collect();
                if !tags.is_empty() {
                    j.list("tags", &tags);
                }
                // Health over the others.
                let boss = self.boss();
                let foes: Vec<String> = self
                    .foes
                    .iter()
                    .enumerate()
                    .filter(|(i, f)| Some(*i) != boss && f.alive() && f.state != State::Sleep && f.pos.distance(hero.pos) < 38.0 && (f.echo || f.aware || f.hp < f.max || hero.lock == Some(f.id)))
                    .filter_map(|(_, f)| {
                        let p = f.head();
                        let a = seen(p)?;
                        if self.world.clear(eye, p, 0.05) < 0.96 {
                            return None;
                        }
                        let warn = !f.echo && f.current().is_some() && !f.struck;
                        Some(object(|j| {
                            j.int("i", f.id).num("x", a.0).num("y", a.1).num("d", a.2).num("hp", saturate(f.hp / f.max)).num("lag", saturate((f.hp + f.lag) / f.max)).int("l", f.lvl).str("n", f.info().name);
                            j.yes("e", f.echo).yes("w", warn).yes("s", f.state == State::Stagger).yes("t", hero.lock == Some(f.id));
                        }))
                    })
                    .collect();
                if !foes.is_empty() {
                    j.list("foes", &foes);
                }
                if let Some(f) = hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id)) {
                    if let Some(a) = seen(f.center()) {
                        j.raw("lock", &format!("[{:.1},{:.1}]", a.0, a.1));
                    }
                }
                j.yes("strike", q.beat == Beat::Strike).yes("plea", q.beat == Beat::Ask && q.t > 8.0);
            }
            if let (Some(i), true) = (self.boss(), mode != "talk" && self.story.beat != Beat::End) {
                let f = &self.foes[i];
                let i = f.info();
                j.obj("boss", |j| {
                    j.str("n", i.name).str("r", i.rank).num("hp", saturate(f.hp / f.max)).num("lag", saturate((f.hp + f.lag) / f.max)).num("po", saturate(f.poise / i.poise.max(1.0))).yes("st", f.state == State::Stagger).int("lvl", f.lvl).yes("w", f.current().is_some() && !f.struck);
                });
            }
            // Numbers and words that pop out of hits.
            let pops: Vec<String> = self.fx.pops.iter().filter_map(|p| seen(p.pos).map(|a| format!("[{:.1},{:.1},{:.1},{},{},{:.2},{:.2}]", a.0, a.1, a.2, quote(&p.text), quote(p.kind), p.age, p.seed))).collect();
            if !pops.is_empty() {
                j.list("pops", &pops);
            }
            // Voices.
            if let (Some(l), true) = (&self.aldovic.line, self.talk.is_none()) {
                j.obj("say", |j| {
                    j.int("n", self.aldovic.n).str("t", &l.text).yes("c", l.call);
                });
            }
            if let Some(t) = &self.talk {
                let picks: Vec<&str> = t.picks.iter().map(|p| p.0.as_str()).collect();
                j.obj("talk", |j| {
                    j.int("n", t.n).str("k", t.who).str("w", if t.who == "hero" { &self.sheet.name } else { super::talk::name_of(t.who) }).str("t", &t.text).int("c", t.shown() as u32).yes("d", t.done()).strs("p", &picks).yes("wait", t.wait > 0.0);
                });
            }
        })
    }

    /// The next blow that will land on the hero if nobody does anything: in how many seconds, and
    /// whether a blade can meet it.
    fn coming(&self) -> Option<(f32, bool)> {
        let hits = self.foes.iter().filter(|f| f.after_hero() && !f.struck).filter_map(|f| {
            let b = f.current()?;
            let r = match b.area {
                Area::Circle { r, ahead } => r + ahead,
                Area::Cone { r, .. } => r,
                Area::Lane { len, .. } => len,
            } + b.lunge.max(b.leap)
                + f.radius();
            (flat(f.pos - self.hero.pos).length() < r + 0.4).then(|| (f.times(&self.stage).0 - f.t, b.parry))
        });
        hits.filter(|h| h.0 > 0.0).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Where we are, in words.
    pub fn place_name(&self) -> &'static str {
        let k = self.region();
        let k = if k.is_empty() { self.region } else { k };
        REGIONS.iter().find(|r| r.0 == k).map_or("The valley", |r| r.1)
    }

    /// Which music fits.
    fn mood(&self) -> &'static str {
        let q = &self.story;
        if self.title_on {
            return "title";
        }
        if let Some(p) = &q.past {
            use super::past::Part::*;
            return match p.part {
                Flash => "king",
                Street => "rain",
                Truck | Page | Delivery | Parcel => "none",
                Between | Desk => "desk",
                Drop | Sky => "wake",
            };
        }
        match q.beat {
            Beat::Wake => return "wake",
            Beat::Ask => return "ask",
            Beat::Strike | Beat::End | Beat::Dawn => return "dawn",
            _ => {}
        }
        if let Some(i) = self.boss() {
            return if self.foes[i].breed == Breed::King { "king" } else { "boss" };
        }
        if self.danger() {
            return "battle";
        }
        if in_crypt(self.hero.pos) {
            return "crypt";
        }
        match self.region {
            _ if self.night() > 0.6 => "night",
            "village" => "village",
            "wood" | "ruins" | "camp" => "wood",
            _ => "wild",
        }
    }

    /// Notices where the hero is: a banner, a remark, and what there is to hear.
    pub fn step_region(&mut self, real: f32) {
        self.region_t += real;
        if self.region_t < 0.35 {
            return;
        }
        self.region_t = 0.0;
        self.hum = self.listen();
        if self.story.past.is_some() || self.quiet() || self.title_on || self.story.beat <= Beat::Wake || self.hero.act == Act::Dead {
            return;
        }
        let k = self.region();
        if k.is_empty() || k == self.region {
            return;
        }
        // Not while hopping back and forth over a border.
        if self.region_next != k {
            self.region_next = k;
            return;
        }
        self.region = k;
        let Some((_, name, sub, words)) = REGIONS.iter().find(|r| r.0 == k) else { return };
        let key = format!("been {k}");
        let new = !self.story.has(&key);
        if new {
            self.story.set(&key);
        }
        let now = self.real;
        let every = format!("region {k}");
        if new || self.said.get(&every).is_none_or(|t| now - t > 150.0) {
            self.said.insert(every, now);
            self.emit(|j| {
                j.str("e", "region").str("k", k).str("t", name).str("x", sub).yes("new", new);
            });
        }
        if new && !self.danger() && self.real >= self.aldovic.hushed {
            self.say(words);
        }
    }

    fn listen(&self) -> Hum {
        let p = self.cam.view.pos;
        if in_crypt(p) {
            let fire = self.fire_near(p);
            return [0.0, 0.0, 0.0, 0.0, fire, 1.0, 0.0, 0.0];
        }
        if city::away(p) {
            // The rain stops for a moment when everything does.
            let still = self.slow.1 > 0.0 || self.story.past.as_ref().is_some_and(|e| e.part == super::past::Part::Page);
            return [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, if city::at_desk(p) || still { 0.0 } else { 1.0 }];
        }
        let t = &self.world.terrain;
        let q = xz(p);
        let night = self.night();
        let mut wet = 0.0f32;
        for i in 0..12 {
            let a = yaw_dir(i as f32 / 12.0 * TAU);
            for (r, k) in [(5.0, 1.0), (13.0, 0.6), (28.0, 0.28)] {
                if t.height(p.x + a.x * r, p.z + a.z * r) < -0.05 {
                    wet += k;
                }
            }
        }
        let falls = smoothstep(210.0, 25.0, q.distance(place::FALLS));
        let river = smoothstep(60.0, 8.0, q.distance(place::BRIDGE)) * 0.5;
        let woods = t.forest_at(q);
        // The birds stop halfway into the Whisperwood, the crickets near something black.
        let hush = smoothstep(260.0, 120.0, q.distance(place::FOREST));
        let black = self.foes.iter().filter(|f| f.breed == Breed::Nocturne && f.alive() && !f.echo).map(|f| f.pos.distance(p)).fold(1e9, f32::min);
        [
            0.35 + 0.35 * smoothstep(12.0, 70.0, p.y) + 0.1 * self.wind().length(),
            (1.0 - night) * (0.45 + 0.55 * woods) * (1.0 - hush),
            night * smoothstep(60.0, 130.0, black),
            saturate(wet / 9.0 + falls + river),
            self.fire_near(p),
            0.0,
            woods,
            0.0,
        ]
    }
    fn fire_near(&self, p: Vec3) -> f32 {
        let lit = |k: LampKind| matches!(k, LampKind::Fire) || matches!(k, LampKind::Hall(n) if self.fires > n as f32);
        let d = self.world.lamps.iter().filter(|l| lit(l.kind)).map(|l| l.pos.distance(p)).fold(1e9, f32::min);
        1.0 / (1.0 + (d * 0.35).powi(2))
    }

    /// The camera's slow flight behind the title.
    pub fn title_stand(&self) -> super::cam::Stand {
        self.title_shot().1
    }

    /// Which shot of the flight is on, its camera and its time of day.
    pub fn title_shot(&self) -> (usize, super::cam::Stand, f32) {
        let up = |x: f32, z: f32, h: f32| Vec3::new(x, self.world.terrain.height(x, z).max(0.0) + h, z);
        let lake = Vec3::new(place::LAKE.x, 0.0, place::LAKE.y);
        let v = |p: Vec2, h: f32| up(p.x, p.y, h);
        let hero = v(LOOKOUT, 0.0);
        let to = (place::VILLAGE - LOOKOUT).normalize();
        let (to, right) = (Vec3::new(to.x, 0.0, to.y), Vec3::new(-to.y, 0.0, to.x));
        // Eye from and to, look from and to, field of view, seconds, hour from and to.
        let shots: [(Vec3, Vec3, Vec3, Vec3, f32, f32, f32, f32); 4] = [
            // Behind somebody who sees the valley for the first time. The title is written left of them.
            (hero - to * 4.6 + Vec3::Y * 1.7, hero - to * 6.2 + right * 0.8 + Vec3::Y * 2.9, v(place::VILLAGE, 34.0) - right * 74.0, v(place::VILLAGE, 18.0) - right * 64.0, 0.85, 26.0, 16.7, 17.0),
            (up(118.0, 62.0, 2.2), up(124.0, 48.0, 2.8), lake + Vec3::new(20.0, 8.0, -60.0), lake + Vec3::new(60.0, 14.0, -130.0), 0.80, 20.0, 17.3, 17.5),
            (up(26.0, 62.0, 7.0), up(-14.0, 66.0, 8.0), v(place::VILLAGE, 4.0), v(place::VILLAGE, 5.0), 0.80, 20.0, 20.4, 20.7),
            (up(96.0, -418.0, 3.0), up(112.0, -430.0, 4.0), self.world.spot("gate ring").pos + Vec3::Y * 4.0, self.world.spot("gate ring").pos + Vec3::Y * 5.0, 0.80, 20.0, 6.6, 6.9),
        ];
        let all: f32 = shots.iter().map(|s| s.5).sum();
        let mut t = self.title_t % all;
        for (i, s) in shots.iter().enumerate() {
            if t < s.5 {
                let k = t / s.5;
                return (i, super::cam::Stand { eye: s.0.lerp(s.1, k), look: s.2.lerp(s.3, k), fov: s.4, ease: 0.0 }, lerp(s.6, s.7, k));
            }
            t -= s.5;
        }
        unreachable!("time is shorter than all of them together")
    }
}
