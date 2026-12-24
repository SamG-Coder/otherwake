//! The game: one struct that owns everything and moves it forward.

#[cfg(test)]
mod bout;
#[cfg(test)]
mod quest;
pub mod assay;
pub mod cam;
pub mod chart;
pub mod aldovic;
pub mod command;
pub mod data;
pub mod diary;
pub mod fate;
pub mod film;
pub mod foe;
pub mod folk;
pub mod guests;
pub mod hero;
pub mod hud;
pub mod input;
pub mod json;
pub mod nav;
pub mod others;
pub mod past;
pub mod places;
pub mod resonance;
pub mod save;
pub mod shop;
pub mod shots;
pub mod spell;
pub mod story;
pub mod talk;

use crate::doll::Stage;
use crate::fx::{Elem, Fx, SYSTEM};
use crate::math::*;
use crate::scene::{DrawList, Env, Inst, View};
use crate::city;
use crate::world::{crypt_env, in_crypt, LampKind, World};
pub use crate::world::Spot;
use cam::Cam;
use aldovic::Aldovic;
use data::*;
use foe::{Foe, Nest};
use folk::Folk;
use glam::{Vec2, Vec3, Vec4};
use hero::{Act, Hero, Sheet};
pub use input::{Btn, Input, BTNS};
use shots::{Fall, Shot, Wave};
use std::collections::HashMap;
use story::Story;
use talk::Talk;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Hero,
    Echo,
    Aldovic,
    Foe,
}

/// Damage on its way to a creature.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub dmg: f32,
    pub poise: f32,
    pub from: Vec3,
    pub at: Vec3,
    pub push: f32,
    pub elem: Option<Elem>,
    /// How hard it feels; 0 for damage over time.
    pub weight: f32,
    pub by: By,
    pub magic: bool,
}

/// Things worth a remark, or that a quest may be waiting for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note {
    Water,
    Edge,
    Dodge,
    Parry,
    Hurt,
    Caught,
    Died,
    Weak,
    Warded,
    Seen(Breed),
    Kill(Breed),
    WindUp { id: u32, breed: Breed, call: &'static str, parry: bool, mark: bool, eta: f32 },
    Remnant(Breed),
    EchoLost(Breed),
    Bound(Breed, bool),
    Cast(usize),
    Level(u32),
}

pub struct Game {
    pub world: World,
    pub stage: Stage,
    pub hero: Hero,
    pub sheet: Sheet,
    pub foes: Vec<Foe>,
    pub nests: Vec<Nest>,
    pub folk: Vec<Folk>,
    pub shots: Vec<Shot>,
    pub falls: Vec<Fall>,
    pub waves: Vec<Wave>,
    pub echoes: Vec<u32>,
    /// What is left of someone strong: where, who, level, seconds left.
    pub remnant: Option<(Vec3, Breed, u32, f32)>,
    pub fx: Fx,
    pub cam: Cam,
    pub aldovic: Aldovic,
    pub story: Story,
    /// The conversation going on.
    pub talk: Option<Talk>,
    /// Somebody's counter, and what goes over it.
    pub stall: Option<shop::Stall>,
    pub nav: nav::Nav,
    /// Where glowcaps grow.
    pub herbs: Vec<Vec3>,
    /// Parcels, and what came out of them.
    pub fate: fate::Fate,
    /// Those who came here before him, and the one behind him.
    pub others: others::Others,
    /// Other players, as far as somebody tells of them.
    pub guests: Vec<guests::Guest>,
    pub input: Input,
    pub rng: Rng,
    /// Time in the world, which can run slow, and outside of it.
    pub time: f32,
    pub real: f32,
    pub hour: f32,
    pub aspect: f32,
    /// Menus stop the world.
    pub paused: bool,
    /// The player is typing to Aldovic.
    pub chat: bool,
    /// Fights stay inside this circle.
    pub arena: Option<(Vec3, f32)>,
    /// He keeps his eyes on the great ones without being told to.
    pub keep_eyes: bool,
    /// What the hero looks at when idle.
    pub gaze: Option<Vec3>,
    /// Pause between attacks, stretched on easier settings.
    pub mercy: f32,
    /// Damage taken, for the difficulty setting.
    pub harm: f32,
    charge: f32,
    dodged: bool,
    thought: f32,
    dead_t: f32,
    next_id: u32,
    slow: (f32, f32),
    stop: f32,
    /// The last blow heavy enough for two drawings of its own: where, its colour, and when.
    burst: (Vec3, Vec3, f32),
    /// How long its first and its second drawing stay.
    stills: (f32, f32),
    /// Whether the player wants to see those.
    pub flashes: bool,
    /// The colour of danger: red, blue or yellow.
    pub peril: usize,
    /// How long Aldovic's lines stay, and how bright the picture is, both 1 as they are meant.
    pub patience: f32,
    pub light: f32,
    /// Seconds for which the world holds back, so that somebody can find the right key.
    pub lull: f32,
    /// Points spent since the System was opened. They can be taken back.
    pub fresh: [u32; 5],
    /// The same for the one cut that turns the whole picture black: where, and when.
    black: (Vec3, f32),
    /// The hero and Aldovic in step.
    pub reso: resonance::Resonance,
    said: HashMap<String, f32>,
    events: Vec<String>,
    /// A ring of light running over the ground: from where, how old, colour.
    pub scan: Option<(Vec3, f32, Vec3)>,
    focus: f32,
    clouds: f32,
    /// How many of the hall's fires burn, and how bright the rest of it is.
    pub fires: f32,
    pub gloom: f32,
    /// How far the Echoes have withdrawn, because a scene is on.
    pub aside: f32,
    /// Nobody is playing yet; the camera flies about by itself.
    pub title_on: bool,
    title_t: f32,
    /// Part of the world the hero is in, and the one that may be next.
    pub region: &'static str,
    region_next: &'static str,
    region_t: f32,
    hum: hud::Hum,
    /// Brightness of the picture, for scenes with a face in dark grass.
    meter: f32,
}

impl Game {
    pub fn new(world: World, stage: Stage) -> Game {
        let sheet = Sheet::default();
        let start = world.spot("start");
        let hero = Hero::new(&stage, &sheet, start.pos, start.yaw);
        let mut g = Game {
            cam: Cam::new(start.pos + Vec3::Y * 1.5, start.yaw),
            aldovic: Aldovic::new(start.pos + Vec3::Y * 1.8),
            story: Story::default(),
            talk: None,
            stall: None,
            nav: nav::Nav::new(&world),
            herbs: places::herb_spots(&world),
            fate: fate::Fate::new(&world),
            others: others::Others::new(&world),
            guests: vec![],
            folk: vec![],
            nests: vec![],
            hero,
            sheet,
            world,
            stage,
            foes: vec![],
            shots: vec![],
            falls: vec![],
            waves: vec![],
            echoes: vec![],
            remnant: None,
            fx: Fx::default(),
            input: Input::default(),
            rng: Rng::new(4242),
            time: 0.0,
            real: 0.0,
            hour: 8.5,
            aspect: 16.0 / 9.0,
            paused: false,
            chat: false,
            arena: None,
            keep_eyes: true,
            gaze: None,
            mercy: 1.0,
            harm: 1.0,
            charge: 0.0,
            dodged: false,
            thought: 0.0,
            dead_t: 0.0,
            next_id: 0,
            slow: (1.0, 0.0),
            stop: 0.0,
            burst: (Vec3::ZERO, Vec3::ONE, -9.0),
            stills: (0.042, 0.042),
            flashes: true,
            peril: 0,
            patience: 1.0,
            light: 1.0,
            lull: 0.0,
            fresh: [0; 5],
            black: (Vec3::ZERO, -9.0),
            reso: resonance::Resonance::default(),
            said: HashMap::new(),
            events: vec![],
            scan: None,
            focus: 0.0,
            clouds: 0.45,
            fires: 0.0,
            gloom: 0.0,
            aside: 0.0,
            title_on: false,
            title_t: 0.0,
            region: "",
            region_next: "",
            region_t: 0.0,
            hum: [0.0; 8],
            meter: 1.0,
        };
        g.settle_world();
        g
    }

    // ------------------------------------------------------------ Talking to the page

    /// Queues something for the page: a sound, a window, a line.
    pub fn emit(&mut self, f: impl FnOnce(&mut json::J)) {
        self.events.push(json::object(f));
    }
    /// Everything queued since the last call, as a JSON array.
    pub fn events(&mut self) -> String {
        for s in std::mem::take(&mut self.fx.sounds) {
            // Direction and distance become stereo position and volume.
            let (mut gain, mut pan) = (s.gain, 0.0);
            if let Some(p) = s.pos {
                let v = &self.cam.view;
                let d = p - v.pos;
                let l = d.length();
                gain *= (1.0 / (1.0 + (l * 0.10).powi(2))) * smoothstep(90.0, 40.0, l);
                pan = (v.rot * Vec3::X).dot(d) / l.max(1.5) * smoothstep(0.5, 4.0, l);
            }
            if gain > 0.012 {
                self.events.push(json::object(|j| {
                    j.str("e", "sfx").str("n", s.name).num("g", gain).num("p", pan * 0.8).num("r", s.rate);
                }));
            }
        }
        let e = std::mem::take(&mut self.events);
        format!("[{}]", e.join(","))
    }
    /// A small notice at the edge of the screen.
    pub fn toast(&mut self, kind: &str, title: &str, text: &str) {
        self.emit(|j| {
            j.str("e", "toast").str("k", kind).str("t", title).str("x", text);
        });
    }
    /// One of the System's blue windows.
    pub fn window(&mut self, title: &str, lines: &[String]) {
        self.emit(|j| {
            j.str("e", "window").str("t", title).strs("l", lines);
        });
        self.fx.ui("system");
    }

    /// Aldovic says this, but not again before `every` seconds have passed.
    pub fn say_once(&mut self, key: &str, every: f32, text: &str) {
        let now = self.real;
        if self.said.get(key).is_some_and(|t| now - t < every) {
            return;
        }
        self.said.insert(key.to_string(), now);
        self.say(text);
    }

    // ------------------------------------------------------------ Time

    /// The world slows down for a while; the hero less so.
    pub fn slow(&mut self, scale: f32, secs: f32) {
        self.slow = (scale, secs);
    }
    /// Everything holds its breath.
    pub fn stop(&mut self, secs: f32) {
        self.stop = self.stop.max(secs);
    }
    /// The instant a heavy blow lands gets two drawings in black, white and its own colour,
    /// but never more than one a second.
    pub fn impact(&mut self, at: Vec3, color: Vec3) {
        if self.flashes && self.real - self.burst.2.max(self.black.1) > 1.0 {
            self.burst = (at, color, self.real);
            self.stills = (0.042, 0.042);
            self.stop(0.10);
        }
    }
    /// The same for the one blow that everything led to: long enough to be looked at.
    pub fn freeze(&mut self, at: Vec3, color: Vec3, secs: f32) {
        if self.flashes {
            self.burst = (at, color, self.real);
            self.stills = (0.07, secs);
        }
        self.stop(secs + 0.10);
    }
    fn rates(&self) -> (f32, f32) {
        if let Some(r) = self.held() {
            return r;
        }
        // A drawing keeps still.
        if self.story.past.as_ref().is_some_and(|p| p.still.is_some()) {
            return (0.0, 0.0);
        }
        if self.stop > 0.0 {
            return (0.03, 0.03);
        }
        let (mut w, mut h) = (1.0, 1.0);
        if self.lull > 0.0 {
            let k = lerp(1.0, 0.14, smoothstep(0.0, 0.3, self.lull));
            w *= k;
            h *= k;
        }
        if self.slow.1 > 0.0 {
            let k = lerp(1.0, self.slow.0, smoothstep(0.0, 0.25, self.slow.1));
            w *= k;
            h *= k.sqrt();
        }
        if self.hero.thinking {
            w *= 0.10;
            h *= 0.45;
        }
        if self.chat && self.danger() {
            w *= 0.06;
            h *= 0.06;
        }
        (w, h)
    }
    /// Someone nearby means harm.
    pub fn danger(&self) -> bool {
        self.foes.iter().any(|f| f.hostile() && f.aware && f.pos.distance(self.hero.pos) < 30.0)
    }

    pub fn update(&mut self, real: f32, input: Input) {
        let real = real.clamp(0.0, 0.1);
        self.input = input;
        self.real += real;
        if self.paused {
            self.input.clear();
            return;
        }
        let n = (real / 0.02).ceil().max(1.0);
        for _ in 0..n as i32 {
            self.step(real / n);
            let look = (self.input.look, self.input.zoom);
            self.input.after();
            (self.input.look, self.input.zoom) = look;
        }
        self.camera(real);
        self.input.after();
        self.fx.step_pops(real);
    }

    fn step(&mut self, real: f32) {
        let (w, h) = self.rates();
        self.stop = (self.stop - real).max(0.0);
        self.slow.1 = (self.slow.1 - real).max(0.0);
        self.lull = (self.lull - real).max(0.0);
        let (dw, dh) = (real * w, real * h);
        self.time += dw;
        if !self.story.hold_clock {
            self.hour = (self.hour + dw / 60.0) % 24.0;
        }
        if self.hero.thinking {
            self.thought += dw * 10.0;
        }
        self.focus = damp(self.focus, self.hero.thinking as u8 as f32, 9.0, real);
        if let Some(s) = &mut self.scan {
            s.1 += real;
            if s.1 > 3.0 {
                self.scan = None;
            }
        }
        if let Some(r) = &mut self.remnant {
            r.3 -= dw;
            if r.3 <= 0.0 {
                self.remnant = None;
            }
        }
        if self.chat {
            self.input.clear();
        }
        if self.story.past.is_some() && self.talk.is_none() {
            // Nobody carries a sword home from the shop.
            self.input.only(&[Btn::Use, Btn::Jump], &[Btn::Dodge, Btn::Run]);
        }
        if self.quiet() {
            self.step_talk(real);
            self.step_stall(real);
            if self.story.cine.is_some() && (self.input.take(Btn::Jump) || self.input.take(Btn::Use)) {
                self.skip();
            }
            self.input.clear();
        }
        self.keys();
        self.step_hero(dh, real);
        self.step_resonance(dh, real);
        self.step_foes(dw);
        self.step_shots(dw);
        self.step_folk(dw);
        self.step_story(dw, real);
        self.step_fate(dw);
        self.step_others(dw);
        self.step_guests(real);
        self.step_aldovic(real);
        self.step_region(real);
        if self.title_on {
            let before = self.title_shot().0;
            self.title_t += real;
            let (shot, _, hour) = self.title_shot();
            self.hour = hour;
            self.cam.cut |= shot != before;
        }
        self.aside = if self.story.cine.is_some() { 1.0 } else { damp(self.aside, if self.quiet() { 1.0 } else { 0.0 }, 4.0, real) };
        self.meter = damp(self.meter, if self.hero.act == Act::Lie { 0.42 } else { 1.0 }, 1.4, real);
        let wind = self.wind();
        self.fx.step(lerp(dw, dh, 0.5), wind);
    }

    /// Keys that work at any time.
    fn keys(&mut self) {
        if self.quiet() || self.story.past.is_some() || self.reso.looking().is_some() || matches!(self.hero.act, Act::Dead | Act::Lie | Act::Led) {
            return;
        }
        self.resonance_key();
        if self.input.take(Btn::Assist) {
            self.assist();
        }
        if self.input.take(Btn::Echo) {
            self.echo_key();
        }
        if self.input.take(Btn::Focus) && self.story.thinking {
            if self.others.taken {
                self.fx.ui("deny");
            } else if self.hero.thinking {
                self.stop_thinking();
            } else if self.hero.focus > 0.12 {
                self.hero.thinking = true;
                self.thought = 0.0;
                self.fx.ui("focus_on");
                for f in &mut self.foes {
                    // Never where the hero already stands.
                    let to = wrap_angle(dir_yaw(flat(self.hero.pos - f.pos)) - f.yaw);
                    f.weak = wrap_angle(to + self.rng.range(0.9, 2.2) * if self.rng.chance(0.5) { 1.0 } else { -1.0 });
                }
            } else {
                self.fx.ui("deny");
                self.say_once("no budget", 15.0, "I'm out of thinking budget. Give me a moment, or land a few hits, that helps.");
            }
        }
    }

    // ------------------------------------------------------------ Rewards

    pub fn gain_xp(&mut self, n: u32) {
        if n == 0 {
            return;
        }
        let n = (n as f32 * self.insight()).round() as u32;
        self.count(fate::Lot::Head, n as f32);
        self.sheet.xp += n;
        self.emit(|j| {
            j.str("e", "xp").int("n", n);
        });
        while self.sheet.xp >= xp_for(self.sheet.lvl) {
            self.sheet.xp -= xp_for(self.sheet.lvl);
            let before = rank(self.sheet.lvl);
            self.sheet.lvl += 1;
            self.sheet.points += 3;
            self.hero.hp = self.sheet.max_hp();
            self.hero.mp = self.sheet.max_mp();
            self.hero.focus = 1.0;
            self.hero.glee = 3.0;
            let p = self.hero.pos;
            self.fx.pillar(p, SYSTEM * 0.8, 0.9, 7.0, 1.6);
            self.fx.ring(p + Vec3::Y * 0.3, SYSTEM * 0.5, 0.5, 3.0, 0.6);
            self.push_back(p, 3.5, 6.0);
            let (lvl, now) = (self.sheet.lvl, rank(self.sheet.lvl));
            self.emit(|j| {
                j.str("e", "level").int("n", lvl).str("rank", now).yes("up", now != before);
            });
            self.fx.ui("level");
            self.note(Note::Level(lvl));
        }
    }
    pub fn gain_gold(&mut self, n: u32) {
        if n > 0 {
            let n = (n as f32 * self.payout()).round() as u32;
            self.sheet.gold += n;
            self.emit(|j| {
                j.str("e", "gold").int("n", n);
            });
        }
    }
    pub fn gain(&mut self, i: Item, n: u32) {
        self.sheet.items[i as usize] += n;
        let count = if n > 1 { format!("{} x{n}", i.name()) } else { i.name().to_string() };
        self.emit(|j| {
            j.str("e", "item").str("k", i.key()).str("t", &count);
        });
    }

    // ------------------------------------------------------------ Light and weather

    /// Towards the sun, for the hour of the day.
    pub fn sun(&self) -> Vec3 {
        sun_at(self.sky_hour())
    }
    pub fn night(&self) -> f32 {
        smoothstep(0.12, -0.05, self.sun().y)
    }
    pub fn wind(&self) -> Vec3 {
        if in_crypt(self.hero.pos) {
            return Vec3::new(0.0, 0.0, 0.25);
        }
        if city::away(self.hero.pos) {
            // Between the houses it comes in gusts, along the street; in the office there is none.
            let k = if city::at_desk(self.hero.pos) { 0.12 } else { 0.8 + 0.5 * noise2(self.time * 0.4, 1.0, 64) };
            return Vec3::new(0.35, 0.0, 0.94) * k;
        }
        let g = 0.75 + 0.45 * noise2(self.time * 0.23, 0.0, 61) + 0.25 * noise2(self.time * 0.9, 3.0, 62);
        let a = 0.42 + 0.35 * noise2(self.time * 0.05, 9.0, 63);
        let k = if self.title_on { 2.4 } else { 1.0 };
        Vec3::new(a.cos(), 0.0, a.sin()) * (1.35 * g).max(0.1) * k
    }
    /// Is the camera in the throne hall?
    pub fn hall(&self) -> bool {
        let p = self.cam.view.pos - crate::world::CRYPT;
        in_crypt(self.cam.view.pos) && p.z < -90.0
    }
    fn env(&self) -> Env {
        let inside = in_crypt(self.cam.view.pos);
        let mut e = if inside {
            let mut e = crypt_env(self.cam.view.pos, &self.clock());
            let dark = 1.0 - self.gloom;
            e.ambient *= dark;
            e.fog_color *= dark;
            e
        } else if city::away(self.cam.view.pos) {
            city::env(self.cam.view.pos)
        } else {
            let sun = self.sun();
            Env { sun, moon: Vec3::new(-sun.x, (-sun.y).max(0.25), 0.55).normalize(), clouds: self.clouds, ..Env::default() }
        };
        let w = self.wind();
        e.wind = Vec2::new(w.x, w.z) * 0.8;
        e.exposure *= self.meter;
        e.light = self.light;
        e.focus = self.focus;
        e.hurt = self.hero.hurt;
        e.lens = self.cam.lens;
        if let Some(p) = &self.story.past {
            p.light(&mut e);
        }
        e.ink = e.ink.max(self.ink());
        e.hero = (self.hero.pos + Vec3::Y * 1.05).extend(self.cam.window());
        let age = self.real - self.burst.2;
        e.impact = self.burst.0.extend(if age < self.stills.0 { 1.0 } else if age < self.stills.0 + self.stills.1 { 2.0 } else { 0.0 });
        e.impact_color = self.burst.1;
        let age = (self.real - self.black.1) / 0.36;
        if (0.0..1.0).contains(&age) {
            e.impact = self.black.0.extend(3.0 + 0.999 * age);
            e.impact_color = crate::fx::EMBER;
        }
        let hp = self.hero.hp / self.sheet.max_hp();
        e.low_health = smoothstep(0.34, 0.12, hp) * if self.hero.act == Act::Dead { 1.6 } else { 1.0 };
        if let Some((p, t, c)) = self.scan {
            e.scan = Vec4::new(p.x, p.y, p.z, t * 34.0);
            e.scan_color = c.extend(smoothstep(0.0, 0.1, t) * smoothstep(3.0, 1.6, t));
        }
        e
    }

    // ------------------------------------------------------------ The picture

    /// Fills the list with everything that is not part of the fixed world.
    pub fn draw(&mut self, list: &mut DrawList, dt: f32) {
        list.clear();
        list.view = self.cam.view;
        list.env = self.env();
        list.time = self.time;
        list.dt = dt;
        list.cut = std::mem::take(&mut self.cam.cut);
        if self.reso.looking().is_some() && !self.quiet() {
            return self.draw_close(list);
        }
        self.draw_lamps(list);
        self.draw_things(list);
        // Across a counter we look through his eyes.
        if self.story.show_hero && self.stall.is_none() {
            self.hero.body.draw(&self.stage, 1, &self.hero.look, list);
            list.push.push(self.hero.pos.extend(0.55));
            self.draw_ghosts(list);
        }
        self.draw_foes(list);
        self.draw_folk(list);
        self.draw_others(list);
        self.draw_guests(list);
        self.draw_shots(list);
        self.draw_aldovic(list);
        self.draw_past(list);
        self.draw_fate(list);
        self.fx.draw(list);
        // A bracket under whoever is locked on.
        if let Some(f) = self.hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id)) {
            list.marks.push(crate::scene::Mark {
                pos: f.pos.into(),
                radius: f.radius() + 0.75,
                kind: crate::scene::mark::TARGET,
                progress: 0.5,
                yaw: self.real * 0.7,
                color: [1.5, 0.9, 0.6],
                strength: 0.9,
                ..Default::default()
            });
        }
    }

    fn draw_lamps(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        let night = self.night();
        let mut near: Vec<(f32, &crate::world::Lamp)> = self
            .world
            .lamps
            .iter()
            .filter(|l| night > 0.02 || l.kind != LampKind::Night)
            .map(|l| (l.pos.distance(eye) - l.radius, l))
            .filter(|l| l.0 < 150.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, (d, l)) in near.iter().take(40).enumerate() {
            let s = l.pos.x * 3.1 + l.pos.z * 1.7;
            let flick = 0.86 + 0.14 * noise2(self.time * 7.0, s, 41) + 0.08 * noise2(self.time * 17.0, s, 42);
            let k = match l.kind {
                LampKind::Night => night,
                LampKind::Always => 1.0,
                LampKind::Fire => flick,
                LampKind::Ghost => (0.7 + 0.3 * flick) * (1.0 - self.gloom),
                LampKind::Hall(n) => saturate(self.fires - n as f32) * flick,
            };
            if k <= 0.01 {
                continue;
            }
            let fade = smoothstep(150.0, 90.0, *d);
            list.lights.push(l.light(k * fade));
            list.props.extend(self.world.flame(l, if l.kind == LampKind::Ghost { 1.0 - self.gloom } else { k }, eye, self.time));
            // Sparks over open fires.
            let Some((base, high)) = l.flame else { continue };
            let ember = if l.kind == LampKind::Fire { Vec3::new(4.5, 1.5, 0.3) } else { Vec3::new(0.5, 1.6, 4.5) };
            if i < 12 && *d < 45.0 {
                for n in 0..9 {
                    let h = hash01(n, (s * 10.0) as i32, 7);
                    let t = (self.time * (0.35 + 0.3 * h) + h * 7.0).fract();
                    let a = h * 40.0 + self.time * 0.8;
                    let p = base + Vec3::new(a.cos() * 0.24 * (0.4 + t), 0.4 + t * (1.0 + h) * 1.6, a.sin() * 0.24 * (0.4 + t)) * high;
                    let c = ember * k * (1.0 - t);
                    list.particles.push(crate::scene::Particle { pos: p.into(), size: 0.022 * (1.2 - t), color: c.into(), age: t, seed: h, ..Default::default() });
                }
            }
        }
    }

    /// Smoke, windmill, chests and whatever else moves without thinking.
    fn draw_things(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        let s = self.world.sails_at;
        let turn = glam::Quat::from_rotation_y(s.yaw) * glam::Quat::from_rotation_z(self.time * 0.42);
        list.props.push((self.world.movers.sails, Inst::posed(s.pos, turn, 1.0)));
        let w = self.wind();
        for (i, p) in self.world.smoke.iter().enumerate() {
            if p.distance(eye) > 260.0 {
                continue;
            }
            // One ribbon that curls, widens and is gone.
            let h = hash01(i as i32, 0, 3);
            let across = Vec3::Y.cross(p.with_y(0.0) - eye.with_y(0.0)).normalize_or(Vec3::X);
            let pts: Vec<Vec3> = (0..=18)
                .map(|k| {
                    let t = k as f32 / 18.0;
                    let curl = (t * 8.5 - self.time * 0.55 + h * 9.0).sin() * 0.42 + (t * 15.0 - self.time * 0.9 + h * 5.0).sin() * 0.14;
                    *p + Vec3::Y * (7.4 * t.powf(0.9)) + w * t * t * 3.6 + across * curl * smoothstep(0.0, 0.5, t)
                })
                .collect();
            list.streak(&pts, 0.34, 2.5, Vec3::new(0.84, 0.86, 0.92), crate::scene::ribbon::SMOKE, h, 0.52);
        }
        for (i, &(p, wide)) in self.world.mist.iter().enumerate() {
            if p.distance(eye) > 420.0 {
                continue;
            }
            // A haze one can look through, and drops that fly in arcs.
            for k in 0..9 {
                let h = hash01(i as i32, k, 7);
                let t = (self.time * (0.10 + 0.03 * h) + h * 3.0 + k as f32 / 9.0).fract();
                let x = (hash01(i as i32, k, 8) * 2.0 - 1.0) * wide;
                list.particles.push(crate::scene::Particle {
                    pos: (p + Vec3::new(x, (0.10 + t * 0.50) * wide, t * wide * 0.50) + w * t * 0.9).into(),
                    size: wide * (0.34 + 0.34 * t),
                    color: [0.92, 0.97, 1.0],
                    opacity: 0.34 * smoothstep(0.0, 0.25, t) * smoothstep(1.0, 0.45, t),
                    kind: crate::scene::part::SMOKE,
                    rot: h * 6.0 + t * 0.4,
                    age: t,
                    seed: h,
                    ..Default::default()
                });
            }
            for k in 0..40 {
                let h = |n: i32| hash01(i as i32 * 64 + k, n, 9);
                let t = (self.time * (0.75 + 0.35 * h(0)) + h(1) * 5.0).fract();
                let speed = wide * (0.55 + 0.50 * h(2));
                list.particles.push(crate::scene::Particle {
                    pos: (p + Vec3::new((h(3) * 2.0 - 1.0) * wide * (1.0 + 0.25 * t), speed * t * (1.0 - t) * 1.9, (0.05 + (0.25 + 0.40 * h(4)) * t) * wide)).into(),
                    size: 0.050 + 0.060 * h(5) * (1.0 - t),
                    color: [0.92, 0.98, 1.0],
                    kind: crate::scene::part::DROP,
                    age: t,
                    seed: h(6),
                    ..Default::default()
                });
            }
        }
        self.draw_places(list);
    }

    pub fn view(&self) -> View {
        self.cam.view
    }
}

/// Direction of the sun at an hour of the day.
pub fn sun_at(hour: f32) -> Vec3 {
    // The best light of the day is when the sun stands low, so it takes its time there, and hurries
    // where nobody looks: the hour on the clock, and the hour by the sun.
    const BY: [(f32, f32); 12] = [(0.0, 0.0), (4.4, 4.4), (6.0, 6.0), (7.7, 7.0), (9.2, 9.2), (12.0, 12.0), (15.4, 15.4), (16.3, 16.75), (18.2, 17.82), (19.2, 18.7), (20.4, 20.4), (24.0, 24.0)];
    let h = hour.rem_euclid(24.0);
    let i = BY.iter().rposition(|x| x.0 <= h).unwrap_or(0).min(BY.len() - 2);
    let ((a, x), (b, y)) = (BY[i], BY[i + 1]);
    let hour = lerp(x, y, (h - a) / (b - a));
    let a = (hour - 6.0) / 12.0 * PI;
    Vec3::new(a.cos() * 0.92, a.sin(), 0.42 * a.sin().abs() + 0.12).normalize()
}
