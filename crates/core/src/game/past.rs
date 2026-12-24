//! The evening before: rain, a phone, a crossing, and a truck that stops in time. Nothing of it is
//! saved, and all it leaves behind is a name, a voice, and what became of an umbrella.

use super::cam::Stand;
use super::aldovic::Aldovic;
use super::data::Breed;
use super::foe::{Body, State};
use super::folk::Folk;
use super::hero::{Act, Hero, Sheet};
use super::story::{cue, Beat, Cine, On, Story, Take};
use super::Game;
use crate::anim::{airborne, Move};
use crate::beast::Kind;
use crate::cast::{Gear, Who};
use crate::city::{self, city, desk, KERB, SIGNALS};
use crate::doll::{Human, Look, Mood};
use crate::fx::{Puff, EMBER, SYSTEM};
use crate::math::*;
use crate::rig::{bone, Pose, L, R};
use crate::scene::{part, DrawList, Env, Inst, Light, Particle};
use crate::world::{crypt, HALL_Y};
use glam::{Quat, Vec3};
use std::collections::VecDeque;

/// Which piece of the evening is on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Part {
    /// What all of it leads to, for a few seconds.
    Flash,
    /// Home from the shop, in the rain. This one is played.
    Street,
    /// Look up.
    Truck,
    /// The same instant as a page of a manga. The page of the browser puts it together.
    Page,
    /// Somebody gets out and wants a signature.
    Delivery,
    /// What was in it.
    Parcel,
    /// Nowhere, with music on hold.
    Between,
    Desk,
    /// The door in the floor.
    Drop,
    Sky,
}

pub const PARTS: [(Part, &str); 10] = [
    (Part::Flash, "flash"),
    (Part::Street, "street"),
    (Part::Truck, "truck"),
    (Part::Page, "page"),
    (Part::Delivery, "delivery"),
    (Part::Parcel, "parcel"),
    (Part::Between, "between"),
    (Part::Desk, "desk"),
    (Part::Drop, "drop"),
    (Part::Sky, "sky"),
];

/// When the hero opens his eyes in the flash, in seconds.
pub const EYES: f32 = 3.7;

/// What is written on the way: how far along the street it may begin, whether the hero writes it,
/// how long it takes, and the words.
const CHAT: [(f32, bool, f32, &str); 9] = [
    (99.0, true, 0.9, "is it going to stop raining"),
    (99.0, false, 1.5, "Not before midnight. You have the umbrella, though. Good call."),
    (35.5, true, 1.0, "dinner? zero effort"),
    (99.0, false, 1.4, "Noodles, on your right. The reviews say it smells open."),
    (26.5, true, 1.0, "its always noodles"),
    (99.0, false, 1.6, "It's always raining, too. I'm working with what we have."),
    (19.0, true, 1.2, "weird question. if you could pick one superpower"),
    (99.0, false, 1.7, "Being useful in a sword fight. It hasn't come up yet. You?"),
    (11.6, true, 2.3, "someone to ask"),
];

/// Where the cat sits.
fn box_at() -> Vec3 {
    city(7.42, KERB, 34.15)
}
/// The lane the truck comes along, and where its bumper stays.
const LANE: f32 = 3.0;
const GAP: f32 = 0.62;
/// From its middle to its bumper.
const NOSE: f32 = 2.49;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Brolly {
    Hand,
    Cat,
    /// Let go: from where, and how long it has been flying.
    Air(Vec3, f32),
    Road(Vec3),
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Phone {
    Hand,
    Road(Vec3),
    Gone,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Jar {
    Shelf,
    /// On the counter, and lit or not.
    Out(bool),
    Gone,
}
/// How the hero is in the air.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Air {
    No,
    Drift,
    Drop,
    Dive,
}

pub struct Past {
    pub part: Part,
    /// Seconds into it.
    pub t: f32,
    /// Seconds for which the picture stays black.
    dark: f32,
    /// Messages on their way: how long still, whether the hero writes it, the words.
    post: VecDeque<(f32, bool, &'static str)>,
    sent: usize,
    /// Seconds since the phone last did something.
    idle: f32,
    /// The little man is green.
    pub walk: bool,
    /// The cat has an umbrella now.
    pub cat: bool,
    brolly: Brolly,
    phone: Phone,
    /// Where the truck's bumper is, if there is a truck.
    truck: Option<f32>,
    /// The parcel on the road: where, how far it is open, and whether it is taped.
    parcel: Option<(Vec3, f32)>,
    /// Where it happens: along the crossing.
    at: Vec3,
    fear: f32,
    air: Air,
    size: f32,
    /// What the camera shows instead of whoever speaks, and whether it is new.
    show: Option<&'static str>,
    fresh: bool,
    /// Which drawing for the page is being made.
    pub still: Option<usize>,
    jar: Jar,
    trap: bool,
    /// Has it been written on a form what to call him?
    named: bool,
}

impl Default for Past {
    fn default() -> Past {
        Past {
            part: Part::Flash,
            t: 0.0,
            dark: 0.0,
            post: VecDeque::new(),
            sent: 0,
            idle: 9.0,
            walk: false,
            cat: false,
            brolly: Brolly::Hand,
            phone: Phone::Hand,
            truck: None,
            parcel: None,
            at: city(6.5, 0.0, LANE),
            fear: 0.0,
            air: Air::No,
            size: 1.0,
            show: None,
            fresh: false,
            still: None,
            jar: Jar::Shelf,
            trap: false,
            named: false,
        }
    }
}

/// What the evening makes of the hero's body.
#[derive(Clone, Copy)]
pub struct Then {
    pub gear: Option<Gear>,
    /// How much he looks at his phone.
    pub phone: f32,
    pub look: Option<Vec3>,
    pub mood: Option<Mood>,
    pub size: f32,
    fear: f32,
    air: Air,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Eyes wide open, and no time for a drop of sweat.
fn aghast() -> Mood {
    Mood { lids: -0.80, shrink: 0.75, gape: 0.50, ..Mood::new(0.85, -0.25) }
}

/// An arm before the face, as if that helped.
fn startled() -> Pose {
    let mut p = Pose::stand();
    p.hips = v(0.0, -0.075, 0.06);
    p.lean = v(-0.13, 0.0, 0.05);
    p.torso = v(-0.05, 0.30, -0.06);
    p.head = v(0.10, 0.22, 0.12);
    p.hand = [v(-0.52, -0.30, 0.16), v(-0.12, 0.10, -0.70)];
    p.aim = [v(-0.5, 0.2, -0.8), v(-0.35, 0.92, -0.15)];
    p.elbow = [v(-0.7, -0.5, 0.6), v(0.9, -0.3, 0.2)];
    p.foot = [v(-0.17, 0.105, -0.16), v(0.20, 0.105, 0.30)];
    p.sole = [v(0.0, 0.2, 0.0), v(0.35, 0.5, 0.2)];
    p.mouth = 0.25;
    p
}

/// Face down over a valley, everything streaming.
fn dive(time: f32) -> Pose {
    let f = |k: f32| (time * 9.0 + k).sin() * 0.025;
    let mut p = Pose::stand();
    p.lean = v(1.32, 0.0, 0.10 * (time * 0.9).sin());
    p.torso = v(-0.22, 0.0, 0.0);
    p.head = v(-0.62, 0.0, 0.0);
    p.hand = [v(-0.80, 0.36 + f(0.0), 0.10), v(0.80, 0.34 + f(1.7), 0.10)];
    p.aim = [v(-0.2, 0.5, -0.9), v(0.2, 0.5, -0.9)];
    p.elbow = [v(-0.4, -0.6, 0.7), v(0.4, -0.6, 0.7)];
    p.foot = [v(-0.24, 0.90 + f(3.0), 0.80), v(0.26, 0.74 + f(4.1), 0.84)];
    p.sole = [v(1.1, 0.1, 0.0), v(1.2, 0.1, 0.0)];
    p
}

/// On his back in the dark, as if somebody had laid him down there.
fn drift(time: f32) -> Pose {
    let s = (time * 0.8).sin() * 0.05;
    let mut p = Pose::stand();
    p.lean = v(-1.18, 0.0, 0.0);
    p.torso = v(-0.16, 0.0, 0.0);
    p.head = v(-0.22, 0.25, 0.0);
    p.hand = [v(-0.62, -0.45 + s, 0.30), v(0.60, -0.30 - s, 0.26)];
    p.elbow = [v(-0.6, 0.0, 0.8), v(0.6, 0.0, 0.8)];
    p.foot = [v(-0.16, 0.92 + s, -0.76), v(0.20, 0.70, -0.70)];
    p.sole = [v(0.6, 0.2, 0.0), v(0.7, 0.2, 0.0)];
    p.lids = 1.0;
    p
}

impl Then {
    pub fn pose(&self, p: &mut Pose, speed: f32, time: f32) {
        if self.gear == Some(Gear::Umbrella) {
            let sway = 0.012 * (time * 2.1).sin() + 0.010 * speed * (time * 6.3).sin();
            p.hand[R] = v(0.12, -0.38 + sway, -0.42);
            p.aim[R] = v(-0.20, 1.0, 0.10 + sway);
            p.elbow[R] = v(0.60, -0.7, 0.3);
        }
        if self.phone > 0.0 {
            let k = self.phone;
            p.hand[L] = p.hand[L].lerp(v(0.10, -0.33, -0.56), k);
            p.aim[L] = p.aim[L].lerp(v(0.15, 0.85, -0.50), k);
            p.elbow[L] = p.elbow[L].lerp(v(-0.55, -0.7, 0.3), k);
            p.head += v(0.30, 0.06, 0.0) * k;
            p.torso.x += 0.05 * k;
        }
        if self.fear > 0.0 {
            *p = p.lerp(&startled(), self.fear);
        }
        match self.air {
            Air::No => {}
            Air::Drift => *p = drift(time),
            Air::Dive => *p = dive(time),
            Air::Drop => {
                *p = airborne(-1.0, 0.0);
                p.hand = [v(-0.42, 0.62, -0.20), v(0.46, 0.50, -0.10)];
                p.elbow = [v(-0.8, -0.4, 0.3), v(0.8, -0.4, 0.3)];
                p.mouth = 0.8;
            }
        }
    }
}

impl Past {
    /// May the spark be seen yet?
    pub fn spark(&self) -> bool {
        matches!(self.part, Part::Flash | Part::Sky) || self.part == Part::Desk && !matches!(self.jar, Jar::Shelf | Jar::Out(false)) || self.part == Part::Drop
    }
    /// Something is to be shown with the next line. Asked once for every line.
    pub fn shows(&mut self) -> bool {
        if !self.fresh {
            self.show = None;
        }
        std::mem::take(&mut self.fresh)
    }
    /// How much of the picture is black.
    pub fn dark(&self) -> f32 {
        if self.part == Part::Between { 0.0 } else { smoothstep(0.0, 0.5, self.dark) }
    }
    pub fn manner(&self) -> Then {
        let held = self.phone == Phone::Hand && self.part >= Part::Street;
        let truck = self.truck.filter(|_| matches!(self.part, Part::Truck | Part::Page)).map(|x| Vec3::new(x + 0.5, 1.5, city::CITY.z + LANE));
        let up = held && self.part <= Part::Truck && self.fear <= 0.0;
        Then {
            gear: (self.brolly == Brolly::Hand && (Part::Street..=Part::Truck).contains(&self.part)).then_some(Gear::Umbrella),
            // The arm comes up for a message, and down again after a while.
            phone: if up { smoothstep(5.5, 4.6, self.idle) * if self.part == Part::Truck { smoothstep(0.95, 0.55, self.t) } else { 1.0 } } else { 0.0 },
            look: truck.filter(|_| self.part == Part::Page || self.t > 0.62),
            mood: match self.part {
                Part::Truck | Part::Page if self.t > 0.7 || self.part == Part::Page => Some(aghast()),
                // Reading, mostly.
                Part::Street | Part::Truck => Some(Mood { lids: if up { 0.24 } else { 0.10 }, ..Mood::new(0.12, 0.14) }),
                Part::Delivery if self.fear > 0.5 => Some(Mood { lids: 1.0, teeth: 0.8, ..Mood::new(0.8, -0.6) }),
                Part::Parcel | Part::Drop => Some(aghast()),
                Part::Sky => Some(Mood { lids: -0.3, gape: 0.35, ..Mood::new(0.6, -0.2) }),
                _ => None,
            },
            size: self.size,
            fear: self.fear,
            air: self.air,
        }
    }
    /// What it does to the light: the drawings for the page are made in ink.
    pub fn light(&self, e: &mut Env) {
        if self.still.is_some() {
            e.ink = 1.0;
            e.rain = 0.0;
        }
        if self.part == Part::Between {
            e.ambient *= 1.3;
        }
    }
    /// Seconds until the picture comes, for the words that stand on the black.
    pub fn black(&self) -> f32 {
        self.dark
    }
}

/// What the camera looks at when something on the shelf is spoken of: from where, at what, how wide.
fn shown(what: &str) -> Stand {
    let (at, off, fov) = match what {
        "mana" => (desk(-1.75, 1.36, -2.58), v(0.35, 0.18, 1.55), 0.50),
        "sword" => (desk(-0.15, 1.62, -2.56), v(0.55, 0.05, 1.70), 0.62),
        "cards" => (desk(1.45, 1.28, -2.58), v(-0.30, 0.25, 1.05), 0.50),
        "jar" => (desk(1.95, 1.30, -2.56), v(-0.42, 0.12, 0.95), 0.50),
        "out" => (desk(0.30, 1.32, 0.10), v(0.50, 0.16, 0.95), 0.52),
        "form" => (desk(0.05, 1.13, 0.14), v(0.12, 0.62, 0.42), 0.60),
        "back" => (desk(-0.9, 1.5, -2.5), v(0.8, 0.6, 2.2), 0.80),
        _ => (desk(0.0, 1.5, -1.0), v(0.0, 0.2, 2.5), 0.70),
    };
    Stand { eye: at + off, look: at, fov, ease: 0.0 }
}

impl Game {
    // ------------------------------------------------------------ From one part to the next

    /// From the very beginning.
    pub fn begin_past(&mut self) {
        self.story = Story { past: Some(Past::default()), ..Story::default() };
        self.part(Part::Flash);
    }

    fn eve(&mut self) -> &mut Past {
        self.story.past.get_or_insert_with(Past::default)
    }

    pub fn part(&mut self, p: Part) {
        let e = self.eve();
        (e.part, e.t, e.show, e.fresh, e.still, e.air, e.size) = (p, 0.0, None, false, None, Air::No, 1.0);
        self.talk = None;
        match p {
            Part::Flash => self.flash(),
            Part::Street => self.street(),
            Part::Truck => self.truck_comes(),
            Part::Page => {
                self.eve().fear = 1.0;
                self.emit(|j| {
                    j.str("e", "page");
                });
            }
            Part::Delivery => self.delivery(),
            Part::Parcel => self.unpack(),
            Part::Between => self.between(),
            Part::Desk => self.at_the_desk(),
            Part::Drop => self.trapdoor(),
            Part::Sky => self.sky(),
        }
    }

    /// The hero as he was: no sword, no coral in his hair, home before midnight.
    fn evening(&mut self, pos: Vec3, yaw: f32) {
        let past = self.story.past.take();
        let name = std::mem::take(&mut self.sheet.name);
        self.reset();
        self.folk.clear();
        self.story = Story { beat: Beat::Wake, hold_clock: true, past, ..Story::default() };
        self.story.unlock();
        self.sheet = Sheet::default();
        if self.eve().named {
            self.sheet.name = name;
        }
        self.hero = Hero::new(&self.stage, &self.sheet, pos, yaw);
        self.hero.body = Human::new(&self.stage, Kind::Person(Who::Before), None, 0.3);
        self.hero.body.settle(&self.stage);
        self.cam.jump(pos, yaw);
        self.aldovic = Aldovic::new(pos + Vec3::Y * 1.8);
        self.meter = 1.0;
    }

    fn caption(&mut self, kind: &str, title: &str, text: &str) {
        self.emit(|j| {
            j.str("e", "caption").str("k", kind).str("t", title).str("x", text);
        });
    }

    /// Skipping what has no scene of its own.
    pub fn skip_past(&mut self) {
        match self.story.past.as_ref().map(|e| e.part) {
            Some(Part::Page) => self.turned(),
            Some(Part::Between) => self.part(Part::Desk),
            _ => {}
        }
    }

    /// The page has been turned.
    pub fn turned(&mut self) {
        if self.story.past.as_ref().is_some_and(|e| e.part == Part::Page) {
            self.part(Part::Delivery);
        }
    }

    /// Asks for one of the drawings, or for none. False if there is no page to be drawn.
    pub fn draw_still(&mut self, i: usize) -> bool {
        let Some(e) = self.story.past.as_mut().filter(|e| e.part == Part::Page) else { return false };
        e.still = (i < 4).then_some(i);
        // No flash of what came before stays in the picture.
        (self.stop, self.stills) = (0.0, (0.0, 0.0));
        if i < 4 {
            let e = self.eve();
            e.truck = Some(e.at.x + [4.6, 2.2, 3.4, 1.9][i]);
            let hand = e.at + v(-0.35, 1.35, 0.55);
            if e.brolly != Brolly::Cat {
                e.brolly = Brolly::Air(hand, [0.15, 0.4, 0.42, 0.62][i]);
            }
            self.pose_still();
            self.cam.cut = true;
        }
        i < 4
    }

    /// Time stands still for a drawing, so the hero has to be told where he stands.
    fn pose_still(&mut self) {
        let at = self.eve().at;
        self.hero.place(at, -PI * 0.5);
        self.hero.body.size = 1.0;
        let mut p = Pose::stand();
        self.eve().manner().pose(&mut p, 0.0, 0.0);
        let h = &mut self.hero;
        h.body.gear = None;
        h.body.mood = aghast();
        h.body.look = None;
        h.body.cross(0.0);
        for _ in 0..3 {
            h.body.act(&self.stage, Some(&self.world), &p, at, Quat::from_rotation_y(-PI * 0.5), v(0.4, 0.0, 1.2), 100.0, 0.02);
        }
        h.body.settle(&self.stage);
        for _ in 0..12 {
            h.body.act(&self.stage, Some(&self.world), &p, at, Quat::from_rotation_y(-PI * 0.5), v(-2.4, 0.4, 0.8), 100.0, 0.02);
        }
    }

    /// Where the camera stands for them.
    fn still_stand(&self, i: usize) -> Stand {
        let e = self.story.past.as_ref().unwrap();
        let (h, eyes) = (e.at, self.hero.body.joint(bone::HEAD) + Vec3::Y * 0.12);
        let s = |eye: Vec3, look: Vec3, fov: f32| Stand { eye, look, fov, ease: 0.0 };
        match i {
            // The truck, all lights.
            0 => s(h + v(1.15, 0.34, 1.10), h + v(4.6, 1.62, -0.10), 1.02),
            // A pair of eyes.
            1 => s(eyes + v(0.86, 0.03, 0.34), eyes + v(0.0, 0.005, 0.0), 0.30),
            // What he lets go of.
            2 => s(h + v(-1.5, 0.75, 2.6), h + v(-0.30, 2.15, 0.62), 0.92),
            // Him, and it, and a hand's breadth.
            _ => s(h + v(-2.5, 0.50, 4.0), h + v(0.95, 1.55, 0.0), 0.98),
        }
    }

    /// The camera, where it is neither a scene's nor a conversation's.
    pub fn past_stand(&self) -> Option<Stand> {
        let e = self.story.past.as_ref()?;
        if let Some(i) = e.still {
            return Some(self.still_stand(i));
        }
        if let Some(what) = e.show.filter(|_| self.talk.is_some()) {
            return Some(shown(what));
        }
        (e.part == Part::Page).then(|| self.still_stand(3))
    }

    /// Is that inside the truck?
    pub fn in_truck(&self, p: Vec3) -> bool {
        let Some(x) = self.story.past.as_ref().and_then(|e| e.truck) else { return false };
        (x - 0.15..x + 8.0).contains(&p.x) && (p.z - city::CITY.z - LANE).abs() < 1.75
    }

    /// Where the spark is, when it is not at the hero's ear.
    pub fn spark_then(&self) -> Option<Vec3> {
        let e = self.story.past.as_ref()?;
        match (e.part, e.jar) {
            (Part::Flash, _) if self.last_blow().is_none() => Some(self.hero.pos + v(-0.55, 1.15, -0.35)),
            (Part::Desk, Jar::Shelf | Jar::Out(_)) => Some(desk(0.30, 1.29, 0.10)),
            (Part::Sky, _) => Some(self.hero.pos + v(-0.62, 0.95 + 0.06 * (self.real * 7.0).sin(), -0.55)),
            _ => None,
        }
    }

    /// What there is to do, in the words of the game.
    pub fn errand(&self) -> Option<(&'static str, &'static str, Option<Vec3>)> {
        let e = self.story.past.as_ref()?;
        if e.part != Part::Street {
            return Some(("", "", None));
        }
        let z = self.hero.pos.z;
        let day = "Tuesday";
        Some(if e.walk {
            (day, "Cross over", Some(city(6.5, 1.2, -7.6)))
        } else if z < city::CITY.z + 11.7 {
            (day, "Wait for the light", None)
        } else {
            (day, "Walk home", Some(city(6.5, 1.2, 10.4)))
        })
    }

    pub fn near_cat(&self) -> Option<Vec3> {
        let e = self.story.past.as_ref()?;
        (e.part == Part::Street && !e.cat).then(box_at)
    }

    // ------------------------------------------------------------ Every frame

    pub fn step_past(&mut self, dt: f32, real: f32) {
        let Some(e) = &mut self.story.past else { return };
        e.t += real;
        e.dark = (e.dark - real).max(0.0);
        e.idle += real;
        if let Brolly::Air(p, t) = &mut e.brolly {
            *t += dt;
            if *t > 2.6 {
                e.brolly = Brolly::Road(*p + v(-1.15, 0.0, 1.10));
            }
        }
        let (part, t, blow) = (e.part, e.t, self.last_blow());
        match part {
            Part::Flash => {
                // On one knee until it is time, and he waits with his blade up.
                if blow.is_none() {
                    self.hero.t = self.hero.t.min(0.9);
                }
                self.hero.armed = 9.0;
            }
            Part::Street => self.walk_home(dt, real),
            Part::Truck => {
                let e = self.eve();
                e.truck = Some(e.at.x + bumper(t));
                e.fear = smoothstep(1.9, 2.35, t);
                let hero = &mut self.hero;
                let turn = smoothstep(0.75, 1.9, t);
                hero.yaw = -PI * 0.5 * turn;
                // The last steps, and then none.
                hero.speed = 1.5 * smoothstep(0.75, 0.3, t);
                let z = city::CITY.z + LANE;
                hero.pos.z = damp(hero.pos.z, z, 3.0, real);
                hero.phase += hero.speed * dt / crate::anim::stride(hero.speed.max(0.4));
            }
            Part::Page => {
                // Nobody there who could draw it.
                if t > 7.0 && self.eve().still.is_none() {
                    self.turned();
                }
            }
            Part::Delivery => {
                let e = self.eve();
                e.fear = e.fear.min(smoothstep(4.6, 3.3, t));
                e.truck = Some(e.at.x + GAP + 0.03 * smoothstep(0.0, 0.25, t) * (-t * 3.0).exp() * (t * 16.0).sin());
            }
            Part::Parcel => self.pull_in(t, real),
            Part::Between => {
                let p = nowhere();
                self.hero.pos = p + Vec3::Y * 0.12 * (t * 0.7).sin();
                self.hero.yaw = 0.35 * t;
                if t > 6.4 {
                    self.part(Part::Desk);
                }
            }
            Part::Desk => {}
            Part::Drop => {
                let k = (t - 0.55).max(0.0);
                if k > 0.0 {
                    let e = self.eve();
                    (e.air, e.trap) = (Air::Drop, true);
                    self.hero.hang = true;
                    // A little to the side as well, so the frame does not hide him from the lens.
                    let y = 5.2 * k * k;
                    self.hero.pos = city::DESK + city::TRAP - v(0.09, 1.0, 0.20) * y;
                }
            }
            Part::Sky => {
                let s = self.world.spot("start").pos;
                self.hero.hang = true;
                self.hero.pos = s + SLANT * (1.0 - t / FALL).max(0.0) + Vec3::Y * (HIGH * (1.0 - t / FALL)).max(1.0);
                self.hero.yaw = dir_yaw(-SLANT);
                if self.rng.chance((real * 24.0).min(0.9)) {
                    let p = self.hero.pos + self.rng.unit3() * 0.4;
                    self.fx.puff(Puff::new(part::GLOW, p, EMBER * 0.8, 0.10, 0.9).vel(Vec3::Y * 6.0).grow(0.02));
                }
            }
        }
    }

    /// Along the pavement, with a phone.
    fn walk_home(&mut self, _dt: f32, real: f32) {
        // Not into the road, and not back into the shop.
        let near = self.eve().walk;
        let p = &mut self.hero.pos;
        let (x, z) = (p.x - city::CITY.x, p.z - city::CITY.z);
        let lo = if near { -9.0 } else { 9.95 };
        let out = z < 9.6;
        p.x = city::CITY.x + if out { x.clamp(5.15, 7.85) } else { x.clamp(5.12, 7.80) };
        p.z = city::CITY.z + z.clamp(lo, 42.6);
        if self.quiet() {
            return;
        }
        let head = self.hero.chest();
        self.gaze = Some(box_at() + Vec3::Y * 0.45).filter(|c| c.distance(head) < 4.5);
        self.use_key();
        if self.quiet() {
            return;
        }
        let z = self.hero.pos.z - city::CITY.z;
        let e = self.eve();
        // The next thing to write, once the last has been answered and the way is long enough.
        if e.post.is_empty() && e.sent < CHAT.len() {
            let (from, me, wait, text) = CHAT[e.sent];
            if z < from {
                e.post.push_back((wait, me, text));
                e.sent += 1;
                if !me {
                    self.emit(|j| {
                        j.str("e", "typing");
                    });
                }
            }
        }
        let e = self.eve();
        if let Some(m) = e.post.front_mut() {
            m.0 -= real;
            if m.0 < 1.2 {
                e.idle = e.idle.min(1.0);
            }
            if m.0 <= 0.0 {
                let (_, me, text) = e.post.pop_front().unwrap();
                self.message(me, text);
            }
        }
        let e = self.eve();
        // Everything has been said, and nothing is coming. Nothing one could hear.
        if !e.walk && e.sent == CHAT.len() && e.post.is_empty() && e.idle > 0.9 && z < 11.7 {
            e.walk = true;
            self.fx.ui("signal");
        }
        if self.eve().walk && z < LANE + 1.5 {
            self.part(Part::Truck);
        }
    }

    fn message(&mut self, me: bool, text: &str) {
        self.eve().idle = 0.0;
        self.emit(|j| {
            j.str("e", "phone").yes("me", me).str("t", text);
        });
        self.fx.ui(if me { "sent" } else { "buzz" });
    }

    // ------------------------------------------------------------ What it leads to

    fn flash(&mut self) {
        let past = self.story.past.take();
        self.reset();
        self.folk.clear();
        self.story = Story { beat: Beat::King, hold_clock: true, past, ..Story::default() };
        self.sheet = Sheet { weapon: 2, ..Sheet::default() };
        self.fires = 5.0;
        self.gloom = 0.25;
        let king = crypt(0.0, HALL_Y, -127.0);
        let h = king + Vec3::Z * 9.4;
        self.hero = Hero::new(&self.stage, &self.sheet, h, 0.0);
        self.hero.go(Act::Do(Move::Kneel), 0.0);
        self.hero.t = 0.9;
        self.hero.armed = 9.0;
        self.hero.ready = 1.0;
        self.hero.body.settle(&self.stage);
        self.cam.jump(h, 0.0);
        self.aldovic = Aldovic::new(h + v(-0.55, 1.15, -0.35));
        self.meter = 1.0;
        let i = self.spawn(Breed::King, 10, king, PI, usize::MAX);
        let f = &mut self.foes[i];
        f.aware = true;
        f.glow = 1.5;
        f.set(State::Show(Move::Roar));
        f.t = 0.0;
        let [eyes, leap] = Game::blow_takes(0.0);
        let up = Vec3::Y;
        self.play(
            Cine::new(
                "flash",
                0.0,
                vec![
                    // Somebody on one knee, and what has put him there.
                    Take { secs: 2.1, eye: (h + v(1.05, 0.42, 2.3), h + v(0.85, 0.50, 1.95)), look: (h + v(-0.35, 1.25, -4.0), h + v(-0.30, 1.35, -4.0)), fov: (0.78, 0.72) },
                    Take { secs: EYES - 2.1, eye: (king + v(1.5, 0.5, 4.6), king + v(1.2, 0.6, 4.0)), look: (king + v(-0.3, 2.0, 0.0), king + v(-0.3, 2.35, 0.0)), fov: (0.92, 0.86) },
                    eyes,
                    leap,
                    // The instant before it lands, and no further.
                    Take { secs: 0.42, eye: (king + v(4.7, 0.85, 2.45), king + v(4.6, 0.86, 2.42)), look: (king + up * 1.62 + Vec3::Z * 0.6, king + up * 1.62 + Vec3::Z * 0.6), fov: (0.70, 0.68) },
                ],
                vec![
                    cue(0.0, |g| {
                        g.eve().dark = 0.45;
                        g.fx.ui("rumble");
                    }),
                    cue(1.95, |g| {
                        g.wake_king();
                        g.fx.jolt(0.35);
                    }),
                    cue(2.6, |g| {
                        g.fx.jolt(0.5);
                        g.fx.ui("rumble");
                    }),
                    cue(EYES - 0.1, |g| g.say("Ready when you are.")),
                    cue(EYES, Game::take_heart),
                    cue(EYES + 0.80, |g| g.hero.go(Act::Do(Move::LeapSlash), 0.10)),
                    cue(EYES + 1.05, Game::leap),
                    cue(EYES + 1.60, |g| {
                        let c = crypt(0.0, HALL_Y + 1.7, -126.4);
                        g.fx.ui("boss_down");
                        g.fx.jolt(0.6);
                        g.freeze(c, EMBER, 0.30);
                    }),
                    cue(EYES + 2.0, |g| g.part(Part::Street)),
                ],
            )
            .with(2, On::Hero)
            .cutting(),
        );
    }

    fn wake_king(&mut self) {
        if let Some(f) = self.foes.iter_mut().find(|f| f.breed == Breed::King) {
            f.set(State::Show(Move::Roar));
            f.t = 0.0;
            f.glow = 2.2;
            if let Body::Man(h) = &mut f.body {
                h.cross(0.2);
            }
        }
    }

    // ------------------------------------------------------------ The street

    fn street(&mut self) {
        let s = self.world.spot("street");
        self.evening(s.pos, s.yaw);
        let e = self.eve();
        *e = Past { part: Part::Street, dark: 2.7, ..Past::default() };
        self.caption("black", "ONE LIFE EARLIER", "");
        self.fx.clear();
        let h = s.pos;
        self.play(Cine::new(
            "rain",
            0.0,
            vec![
                // A street in the rain, and an umbrella in it, twice.
                Take { secs: 3.4, eye: (h + v(-2.5, 0.12, 4.9), h + v(-2.3, 0.16, 3.9)), look: (h + v(-0.7, 1.05, 0.0), h + v(-0.6, 1.10, 0.0)), fov: (0.86, 0.80) },
                // Whose it is.
                Take { secs: 2.7, eye: (h + v(-0.95, 1.36, -1.75), h + v(-0.80, 1.40, -1.50)), look: (h + v(0.06, 1.45, 0.0), h + v(0.05, 1.46, 0.0)), fov: (0.60, 0.56) },
                // And all that rain.
                Take { secs: 3.1, eye: (city(2.4, 6.4, 50.0), city(5.6, 2.6, 46.0)), look: (city(3.4, 2.4, 20.0), city(6.0, 1.5, 34.0)), fov: (0.95, 1.0) },
            ],
            vec![
                cue(2.4, |g| g.caption("place", "Tuesday, 23:46", "It has been raining since lunch.")),
                cue(4.5, |g| {
                    // The first one is written before anybody walks.
                    let e = g.eve();
                    e.sent = 1;
                    g.message(true, CHAT[0].3);
                }),
                cue(9.0, move |g| {
                    let s = g.world.spot("street");
                    g.cam.jump(s.pos, s.yaw);
                    g.emit(|j| {
                        j.str("e", "walk");
                    });
                }),
            ],
        ));
    }

    /// The cat was there first.
    pub fn give_umbrella(&mut self) {
        let c = box_at();
        let to = flat(c - self.hero.pos);
        self.hero.yaw = dir_yaw(to);
        let d = to.normalize_or(Vec3::X);
        let r = v(-d.z, 0.0, d.x);
        self.play(Cine::new(
            "cat",
            0.35,
            vec![
                Take { secs: 1.9, eye: (c + d * 0.75 - r * 0.55 + Vec3::Y * 0.42, c + d * 0.70 - r * 0.45 + Vec3::Y * 0.46), look: (c - d * 0.7 + Vec3::Y * 0.85, c - d * 0.7 + Vec3::Y * 0.75), fov: (0.80, 0.74) },
                Take { secs: 2.5, eye: (c - d * 1.35 + r * 0.55 + Vec3::Y * 0.55, c - d * 1.15 + r * 0.45 + Vec3::Y * 0.52), look: (c + Vec3::Y * 0.42, c + Vec3::Y * 0.40), fov: (0.62, 0.56) },
            ],
            vec![
                cue(0.2, |g| g.hero.go(Act::Do(Move::Pick), 0.35)),
                cue(1.25, |g| {
                    let e = g.eve();
                    (e.cat, e.brolly) = (true, Brolly::Cat);
                    let p = box_at();
                    g.fx.sound("brolly", p, 0.8);
                }),
                cue(2.5, |g| {
                    let p = box_at();
                    g.fx.sound("meow", p, 0.9);
                }),
                cue(4.35, |g| {
                    let e = g.eve();
                    // Whatever was on its way can wait.
                    e.post.push_front((1.2, true, "he was here first"));
                    e.post.push_front((1.0, false, "You're getting wet."));
                }),
            ],
        ));
    }

    // ------------------------------------------------------------ The truck

    fn truck_comes(&mut self) {
        let x = (self.hero.pos.x - city::CITY.x).clamp(5.6, 7.4);
        if self.hero.body.kind != Kind::Person(Who::Before) || !city::away(self.hero.pos) {
            self.evening(city(x, 0.0, LANE + 1.5), 0.0);
            let e = self.eve();
            (e.part, e.walk) = (Part::Truck, true);
        }
        let h = city(x, 0.0, LANE);
        let e = self.eve();
        (e.at, e.walk, e.fear) = (h, true, 0.0);
        self.hero.go(Act::Led, 0.2);
        self.message(false, "Look up.");
        self.play(
            Cine::new(
                "truck",
                0.0,
                vec![
                    // A face, lit from below, and then from the side.
                    Take { secs: LOOK, eye: (v(-0.34, -0.12, -0.98), v(-0.30, -0.10, -0.90)), look: (v(0.02, -0.05, 0.0), v(0.02, -0.03, 0.0)), fov: (0.50, 0.46) },
                    Take { secs: LIGHTS, eye: (h + v(-1.7, 1.62, 0.95), h + v(-1.5, 1.60, 0.85)), look: (h + v(9.0, 1.05, -0.35), h + v(9.0, 1.15, -0.2)), fov: (0.62, 0.70) },
                    Take { secs: SLOW, eye: (h + v(-2.5, 0.42, 3.9), h + v(-2.0, 0.55, 3.4)), look: (h + v(1.7, 1.45, 0.2), h + v(1.0, 1.40, 0.1)), fov: (0.95, 0.88) },
                ],
                vec![
                    cue(0.55, |g| g.fx.ui("horn")),
                    cue(LOOK, |g| g.fx.ui("skid")),
                    cue(LOOK + LIGHTS, |g| {
                        // The rain hangs in the air.
                        g.slow(0.10, SLOW + 0.4);
                        g.fx.ui("nightfall");
                    }),
                    cue(LOOK + LIGHTS + 0.30, |g| {
                        let hand = g.hero.body.held(&g.stage, R).transform_point3(Vec3::ZERO);
                        let e = g.eve();
                        if e.brolly == Brolly::Hand {
                            e.brolly = Brolly::Air(hand, 0.0);
                        }
                        let road = e.at + v(-0.75, 0.012, 0.95);
                        e.phone = Phone::Road(road);
                    }),
                    cue(LOOK + LIGHTS + SLOW, |g| {
                        let e = g.eve();
                        let c = e.at + v(1.0, 1.3, 0.0);
                        g.fx.ui("boom");
                        g.freeze(c, v(1.0, 0.95, 0.85), 0.10);
                        g.part(Part::Page);
                    }),
                ],
            )
            .with(0, On::Hero)
            .cutting(),
        );
    }

    fn delivery(&mut self) {
        if self.hero.body.kind != Kind::Person(Who::Before) || !city::away(self.hero.pos) || city::at_desk(self.hero.pos) {
            self.evening(city(6.5, 0.0, LANE), -PI * 0.5);
        }
        self.reset();
        let e = self.eve();
        e.part = Part::Delivery;
        (e.walk, e.fear, e.still, e.dark) = (true, 1.0, None, 1.0);
        e.truck = Some(e.at.x + GAP);
        let h = e.at;
        if e.brolly != Brolly::Cat {
            e.brolly = Brolly::Air(h + v(-0.35, 1.35, 0.55), 0.9);
        }
        e.phone = Phone::Road(h + v(-0.75, 0.012, 0.95));
        self.hero.place(h, -PI * 0.5);
        self.hero.go(Act::Led, 0.0);
        self.hero.body.settle(&self.stage);
        self.stop = 0.0;
        self.folk = vec![Folk::stranger(&self.stage, Who::Temp, h + v(3.4, 0.0, -2.0), PI * 0.5)];
        self.fx.clear();
        self.play(
            Cine::new(
                "delivery",
                0.0,
                vec![
                    // Rain again, and a hand, and a windscreen.
                    Take { secs: 3.3, eye: (h + v(-3.7, 0.80, 3.9), h + v(-3.2, 0.90, 3.5)), look: (h + v(0.75, 1.25, 0.0), h + v(0.65, 1.28, 0.0)), fov: (0.78, 0.74) },
                    Take { secs: 1.7, eye: (v(0.40, -0.03, 0.98), v(0.36, -0.03, 0.90)), look: (v(0.02, -0.04, 0.0), v(0.02, -0.04, 0.0)), fov: (0.52, 0.48) },
                    Take { secs: 2.5, eye: (h + v(-2.5, 1.55, 1.2), h + v(-2.6, 1.55, 1.1)), look: (h + v(1.4, 1.30, -1.7), h + v(0.2, 1.35, -1.4)), fov: (0.70, 0.66) },
                ],
                vec![
                    cue(1.2, |g| g.fx.ui("hiss")),
                    cue(4.2, |g| {
                        let p = g.eve().at + v(1.6, 1.4, -1.2);
                        g.fx.sound("door", p, 1.0);
                    }),
                    cue(4.6, |g| {
                        let h = g.eve().at;
                        if let Some(f) = g.folk.first_mut() {
                            f.sent = Some((h + v(-0.95, 0.0, -1.55), dir_yaw(v(0.95, 0.0, 1.55)), 2.3));
                        }
                    }),
                    cue(5.0, |g| {
                        g.hero.go(Act::Free, 0.5);
                        g.hero.yaw = dir_yaw(v(-0.2, 0.0, -1.7));
                    }),
                    cue(7.4, |g| {
                        let h = g.eve().at;
                        let at = h + v(-0.95, 0.0, -1.55);
                        let (stage, folk) = (&g.stage, &mut g.folk);
                        if let Some(f) = folk.first_mut() {
                            f.settle(stage, at, dir_yaw(h - at));
                        }
                        g.hero.go(Act::Free, 0.0);
                        g.hero.yaw = dir_yaw(at - h);
                        g.eve().parcel = Some((h + v(-0.55, 0.0, -0.62), 0.0));
                        g.begin_talk("delivery", Some(0));
                    }),
                ],
            )
            .with(1, On::Hero)
            .cutting(),
        );
    }

    /// He has signed.
    pub fn sign(&mut self) {
        self.end_talk();
        self.fx.ui("sign");
        self.part(Part::Parcel);
    }

    fn unpack(&mut self) {
        if self.eve().parcel.is_none() {
            // Somebody has jumped here.
            self.part(Part::Delivery);
            self.skip();
            self.talk = None;
            self.eve().part = Part::Parcel;
            self.eve().t = 0.0;
        }
        let h = self.hero.pos;
        let (p, _) = self.eve().parcel.unwrap_or((h, 0.0));
        let d = flat(h - p).normalize_or(Vec3::Z);
        let r = v(-d.z, 0.0, d.x);
        let road = h + v(-0.75, 0.0, 0.95);
        let up = Vec3::Y;
        self.play(Cine::new(
            "parcel",
            0.0,
            vec![
                // Out of the box, at whoever looks into it.
                Take { secs: 1.7, eye: (p + up * 0.22 - d * 0.10, p + up * 0.30 - d * 0.06), look: (h + up * 1.55, h + up * 1.45), fov: (1.0, 0.92) },
                Take { secs: 1.5, eye: (p + r * 2.6 - d * 1.0 + up * 1.05, p + r * 2.35 - d * 0.9 + up * 0.95), look: (p + d * 0.30 + up * 0.90, p + d * 0.15 + up * 0.66), fov: (0.84, 0.78) },
                // What stays behind.
                Take { secs: 3.6, eye: (road + v(-0.34, 0.27, 0.40), road + v(-0.26, 0.21, 0.31)), look: (road + v(0.06, 0.03, -0.10), road + v(0.04, 0.02, -0.07)), fov: (0.66, 0.58) },
            ],
            vec![
                cue(0.35, |g| {
                    let e = g.eve();
                    if let Some(b) = &mut e.parcel {
                        b.1 = 1.0;
                        let p = b.0;
                        g.fx.pillar(p + Vec3::Y * 0.4, SYSTEM * 0.9, 0.34, 5.0, 1.9);
                        g.fx.sound("chest", p, 1.0);
                        g.fx.sound("portal", p, 0.8);
                    }
                }),
                cue(1.7, |g| {
                    g.fx.ui("vortex");
                    g.hero.go(Act::Led, 0.15);
                }),
                cue(3.1, |g| {
                    if let Some((p, open)) = &mut g.eve().parcel {
                        *open = 0.0;
                        let p = *p;
                        g.fx.sound("pop", p, 1.0);
                        g.fx.dust_ring(p, v(0.6, 0.65, 0.8), 14, 0.7, 2.6);
                    }
                    g.story.show_hero = false;
                }),
                cue(3.9, |g| {
                    g.emit(|j| {
                        j.str("e", "typing");
                    })
                }),
                cue(5.2, |g| g.message(false, "Are you still there?")),
                cue(6.7, |g| {
                    g.eve().dark = 1.5;
                    g.part(Part::Between);
                }),
            ],
        ));
    }

    /// Smaller, faster, gone.
    fn pull_in(&mut self, t: f32, real: f32) {
        let Some((p, _)) = self.eve().parcel else { return };
        let k = saturate((t - 1.75) / 1.30);
        if k <= 0.0 || self.story.cine.is_none() {
            return;
        }
        let from = p + flat(self.eve().at - p).normalize_or(Vec3::Z) * 0.80;
        let e = self.eve();
        e.size = lerp(1.0, 0.05, k.powf(1.7));
        e.air = Air::Drop;
        self.hero.hang = true;
        let a = 9.0 * k * k;
        let out = flat(from - p) * (1.0 - k).powf(0.8);
        self.hero.pos = p + Quat::from_rotation_y(a) * out + Vec3::Y * (0.45 * (k * PI).sin() + 0.35 * k);
        self.hero.yaw += (2.0 + 16.0 * k) * real;
        let q = p + self.rng.unit3() * v(1.5, 0.6, 1.5) + Vec3::Y * 0.8;
        self.fx.puff(Puff::new(part::MOTE, q, SYSTEM * 0.9, 0.05, 0.35).vel((p + Vec3::Y * 0.3 - q) * 3.0));
    }

    // ------------------------------------------------------------ Elsewhere

    fn between(&mut self) {
        let dark = self.eve().dark;
        self.evening(nowhere(), 0.0);
        let e = self.eve();
        (e.part, e.air, e.dark, e.phone, e.truck, e.parcel) = (Part::Between, Air::Drift, dark, Phone::Gone, None, None);
        self.hero.hang = true;
        self.hero.go(Act::Led, 0.0);
        let h = nowhere();
        self.emit(|j| {
            j.str("e", "queue");
        });
        self.play(Cine::new(
            "between",
            0.0,
            vec![Take { secs: 6.6, eye: (h + v(1.7, 1.0, 3.6), h + v(-1.3, 1.6, 2.5)), look: (h + v(0.0, 1.0, 0.0), h + v(0.0, 1.05, 0.0)), fov: (0.85, 0.75) }],
            vec![cue(6.5, |g| g.part(Part::Desk))],
        ));
    }

    fn at_the_desk(&mut self) {
        let s = self.world.spot("desk");
        self.evening(s.pos, s.yaw);
        let e = self.eve();
        (e.part, e.phone, e.truck, e.parcel, e.dark, e.jar) = (Part::Desk, Phone::Gone, None, None, 0.7, Jar::Shelf);
        self.folk = vec![Folk::stranger(&self.stage, Who::Temp, desk(0.0, 0.0, -0.98), PI)];
        self.play(
            Cine::new(
                "desk",
                0.0,
                vec![
                    Take { secs: 3.4, eye: (desk(4.6, 7.4, 13.0), desk(2.6, 4.2, 8.8)), look: (desk(0.0, 3.6, -5.0), desk(0.0, 2.2, -2.0)), fov: (0.85, 0.78) },
                    Take { secs: 1.9, eye: (desk(1.35, 1.75, 4.6), desk(1.15, 1.68, 4.0)), look: (desk(-0.15, 1.65, -1.2), desk(-0.10, 1.60, -1.2)), fov: (0.62, 0.58) },
                ],
                vec![
                    cue(0.0, |g| g.fx.ui("hum")),
                    cue(2.5, |g| g.fx.ui("ding")),
                    cue(5.25, |g| g.begin_talk("desk", Some(0))),
                ],
            )
            .cutting(),
        );
    }

    /// Something is held up, or put on the counter.
    pub fn show_thing(&mut self, what: &'static str) {
        let e = self.eve();
        (e.show, e.fresh) = (Some(what), true);
        match what {
            "out" => {
                e.jar = Jar::Out(true);
                self.fx.ui("jar");
                self.aldovic = Aldovic::new(desk(0.30, 1.29, 0.10));
                self.aldovic.glow = 2.0;
            }
            "jar" => e.jar = Jar::Shelf,
            _ => {}
        }
    }

    pub fn ask_name(&mut self) {
        if let Some(t) = &mut self.talk {
            t.wait = 1e9;
        }
        self.show_thing("form");
        self.eve().fresh = false;
        self.emit(|j| {
            j.str("e", "name");
        });
    }

    /// What it says on the form.
    pub fn named(&mut self, name: &str) -> bool {
        if self.story.past.as_ref().is_none_or(|e| e.part != Part::Desk) {
            return false;
        }
        self.sheet.name = super::story::clean(name);
        let e = self.eve();
        (e.named, e.show) = (true, None);
        e.jar = Jar::Gone;
        self.fx.ui("stamp");
        self.fx.jolt(0.25);
        if let Some(t) = &mut self.talk {
            t.wait = 0.55;
        }
        true
    }

    pub fn drop_out(&mut self) {
        self.end_talk();
        self.part(Part::Drop);
    }

    fn trapdoor(&mut self) {
        let s = self.world.spot("desk").pos;
        if !city::at_desk(self.hero.pos) {
            self.part(Part::Desk);
            self.skip();
            self.talk = None;
            self.eve().part = Part::Drop;
            self.eve().t = 0.0;
        }
        self.hero.place(s, 0.0);
        self.hero.go(Act::Led, 0.1);
        self.fx.ui("lever");
        self.play(
            Cine::new(
                "drop",
                0.0,
                vec![
                    Take { secs: 0.55, eye: (s + v(0.5, 1.45, -1.55), s + v(0.5, 1.45, -1.50)), look: (s + v(0.0, 1.25, 0.0), s + v(0.0, 1.25, 0.0)), fov: (0.80, 0.80) },
                    Take { secs: 1.25, eye: (s + v(0.6, 4.4, 1.2), s + v(0.35, 3.0, 0.8)), look: (s + v(0.0, 0.0, 0.0), s + v(0.0, -2.0, 0.0)), fov: (0.80, 0.70) },
                ],
                vec![
                    cue(0.55, |g| {
                        let p = g.world.spot("desk").pos;
                        g.fx.sound("trapdoor", p, 1.0);
                        g.fx.sound("fall", p, 1.0);
                    }),
                    cue(1.15, |g| g.fade(0.6, true, |g| g.part(Part::Sky))),
                ],
            )
            .cutting(),
        );
    }

    /// Over the valley, on the way down.
    fn sky(&mut self) {
        let s = self.world.spot("start").pos;
        let name = self.eve().named;
        let cat = self.eve().cat;
        self.evening(s + Vec3::Y * HIGH, 0.0);
        let e = self.eve();
        *e = Past { part: Part::Sky, air: Air::Dive, phone: Phone::Gone, jar: Jar::Gone, named: name, cat, brolly: Brolly::Cat, ..Past::default() };
        self.hero.hang = true;
        self.hero.go(Act::Led, 0.0);
        // The coral in his hair is what the light has left there.
        self.hero.body = Human::new(&self.stage, Kind::Person(Who::Hero), None, 0.3);
        self.hour = 6.75;
        let up = Vec3::Y;
        let from = s + v(16.0, 0.0, 44.0);
        let from = from.with_y(self.world.floor(from + up * 60.0) + 1.7);
        self.play(
            Cine::new(
                "sky",
                0.0,
                vec![
                    Take { secs: 3.1, eye: (v(-1.2, 3.4, 3.0), v(-0.9, 3.0, 2.5)), look: (v(0.3, -1.2, -1.6), v(0.3, -1.2, -1.6)), fov: (1.10, 1.05) },
                    Take { secs: 3.0, eye: (v(1.25, -0.35, -1.35), v(1.05, -0.25, -1.20)), look: (v(-0.10, 0.12, 0.10), v(-0.12, 0.12, 0.10)), fov: (0.70, 0.66) },
                    Take { secs: 2.5, eye: (from, from + up * 0.4), look: (s + v(-34.0, 66.0, 4.0), s + v(-6.0, 26.0, 0.0)), fov: (0.95, 0.95) },
                ],
                vec![
                    cue(0.1, |g| g.fx.ui("rush")),
                    cue(0.8, |g| g.say("So. Small thing. We're quite high up.")),
                    cue(3.6, |g| g.say("I've checked. People do survive this. Mostly in stories.")),
                    cue(4.4, |g| g.caption("title", "OTHERWAKE", "")),
                    cue(8.3, |g| {
                        g.fx.ui("boom");
                        g.fade(0.35, true, Game::land);
                    }),
                ],
            )
            .with(0, On::Hero)
            .with(1, On::Hero),
        );
        self.cam.cut = true;
    }

    /// And now the story.
    fn land(&mut self) {
        let e = self.eve();
        let (named, cat) = (e.named, e.cat);
        let name = if named { self.sheet.name.clone() } else { String::new() };
        self.new_story(&name);
        if cat {
            self.story.set("cat");
        }
        self.emit(|j| {
            j.str("e", "landed");
        });
    }

    // ------------------------------------------------------------ The picture

    pub fn draw_past(&self, list: &mut DrawList) {
        let Some(e) = &self.story.past else { return };
        let sets = &self.world.movers.sets;
        let t = self.time;
        let glow = |list: &mut DrawList, p: Vec3, color: Vec3, size: f32| {
            list.particles.push(Particle { pos: p.into(), size, color: color.into(), kind: part::GLOW, age: 0.2, seed: 0.4, ..Default::default() });
        };
        if (Part::Street..=Part::Parcel).contains(&e.part) {
            for (p, yaw) in SIGNALS {
                list.props.push((sets.signal[e.walk as usize], Inst::new(city::CITY + p, yaw, 1.0)));
            }
            let c = if e.walk { v(0.25, 1.3, 0.75) } else { v(1.5, 0.30, 0.12) };
            for (p, yaw) in SIGNALS {
                list.lights.push(Light::new(city::CITY + p + Quat::from_rotation_y(yaw) * v(0.0, -0.1, 0.55), 5.5, c * 2.6));
            }
            // A late train.
            if e.part == Part::Street && self.story.cine.is_none() || e.part == Part::Delivery {
                let x = 90.0 - 21.0 * ((e.t - 9.5).rem_euclid(26.0));
                if x > -120.0 {
                    list.props.push((sets.train, Inst::new(city(x, 7.25, -52.0), PI * 0.5, 1.0)));
                    list.lights.push(Light::new(city(x, 8.4, -48.0), 18.0, v(1.0, 0.86, 0.6) * 8.0));
                }
            }
            // The cat.
            let c = box_at();
            let to = flat(self.hero.pos - c);
            let yaw = crate::world::face(glam::Vec2::new(to.x, to.z));
            let home = PI * 1.35;
            list.props.push((sets.crate_, Inst::new(c, home, 1.0)));
            let blink = (t * 0.27).fract() > 0.965 || e.cat && (0.55..0.93).contains(&(t * 0.11).fract());
            let turn = home + wrap_angle(yaw - home).clamp(-1.1, 1.1);
            let breath = 0.003 * (t * 2.0).sin();
            list.props.push((sets.cat[0], Inst::new(c + Vec3::Y * 0.13, home, 1.0)));
            list.props.push((sets.cat[1 + blink as usize], Inst::new(c + Vec3::Y * (0.13 + breath), turn, 1.0)));
            if e.brolly == Brolly::Cat {
                list.props.push((sets.umbrella, Inst::posed(c + v(0.10, 0.22, 0.14), Quat::from_rotation_y(0.4) * Quat::from_rotation_z(0.30) * Quat::from_rotation_x(-0.16), 1.0)));
            }
        }
        match e.brolly {
            Brolly::Air(p, k) if e.part > Part::Street => {
                let at = p + v(-0.45 * k, 0.35 + 1.55 * k - 0.92 * k * k, 0.42 * k);
                let at = at.with_y(at.y.max(0.36));
                let q = Quat::from_rotation_y(1.6 * k) * Quat::from_rotation_z(0.5 + 1.15 * k.min(1.4)) * Quat::from_rotation_x(0.5 * k.min(1.4));
                list.props.push((sets.umbrella, Inst::posed(at, q, 1.0)));
            }
            Brolly::Road(p) if (Part::Page..=Part::Parcel).contains(&e.part) => {
                let q = Quat::from_rotation_y(4.16) * Quat::from_rotation_z(2.11) * Quat::from_rotation_x(0.70);
                list.props.push((sets.umbrella, Inst::posed(p.with_y(0.36), q, 1.0)));
            }
            _ => {}
        }
        if let Some(x) = e.truck.filter(|_| (Part::Truck..=Part::Parcel).contains(&e.part)) {
            let z = city::CITY.z + LANE;
            list.props.push((sets.truck, Inst::new(v(x + NOSE, 0.0, z), -PI * 0.5, 1.0)));
            let gap = x - e.at.x;
            let near = smoothstep(40.0, 2.0, gap);
            let warm = v(1.0, 0.94, 0.80);
            // Once it stands, they are dipped.
            let stands = e.part >= Part::Delivery;
            let (power, reach) = if stands { (4.2, 0.7) } else { (lerp(14.0, 27.0, near) * e.still.map_or(1.0, |i| [0.45, 0.075, 0.45, 0.45][i]), 1.6) };
            for s in [-1.0f32, 1.0] {
                let lamp = v(x + 0.02, 1.02, z + s * 0.90);
                glow(list, lamp, warm * if stands { 1.1 } else { 2.4 }, if stands { 0.42 } else { 0.55 + 0.35 * near });
                list.lights.push(Light { size: 0.5, ..Light::new(lamp + v(-reach, 0.3, 0.0), 13.0, warm * power) });
            }
            // Everything blinks once it stands.
            if e.part >= Part::Delivery && (e.t * 1.35).fract() < 0.5 {
                for s in [-1.0f32, 1.0] {
                    let p = v(x + 0.05, 0.84, z + s * 1.12);
                    glow(list, p, v(2.2, 0.95, 0.18), 0.34);
                    list.lights.push(Light::new(p + v(-0.6, 0.1, s * 0.3), 5.0, v(1.0, 0.45, 0.08) * 4.0));
                }
            }
        } else if e.part == Part::Truck && e.t < LOOK {
            // It is announced by its light.
            let k = smoothstep(0.35, 1.2, e.t);
            list.lights.push(Light { size: 0.6, ..Light::new(e.at + v(3.2, 1.5, -0.3), 9.0, v(1.0, 0.94, 0.80) * 40.0 * k) });
        }
        if let Some((p, open)) = e.parcel.filter(|_| e.part <= Part::Parcel) {
            let open = open > 0.5;
            let shake = if open { Vec3::ZERO } else { v((t * 31.0).sin(), 0.0, (t * 27.0).cos()) * 0.004 * smoothstep(0.90, 1.0, (t * 0.37).fract()) };
            list.props.push((sets.parcel[open as usize], Inst::new(p + shake, 0.6, 0.86)));
            list.lights.push(Light::new(p + Vec3::Y * if open { 0.55 } else { 0.62 }, if open { 6.0 } else { 1.6 }, SYSTEM * if open { 6.5 } else { 0.8 }));
            if open {
                // Forms, in triplicate.
                for i in 0..14 {
                    let h = |n: i32| hash01(i, n, 77);
                    let k = (t * (0.5 + 0.4 * h(0)) + h(1)).fract();
                    let a = h(2) * TAU + k * 7.0;
                    let r = 1.7 * (1.0 - k) + 0.1;
                    let at = p + v(a.cos() * r, 0.45 + 1.5 * (1.0 - k) * h(3), a.sin() * r);
                    let q = Quat::from_rotation_y(a * 1.3) * Quat::from_rotation_x(t * 5.0 + h(4) * 9.0);
                    list.props.push((sets.sheet, Inst::posed(at, q, 1.0 - 0.7 * k)));
                }
            }
        }
        // The phone, in his hand or where he dropped it.
        match e.phone {
            Phone::Hand if self.story.show_hero && (Part::Street..=Part::Truck).contains(&e.part) => {
                let m = self.hero.body.held(&self.stage, L);
                self.stage.draw_gear(Gear::Phone, 61, &m, &Look::default(), list);
                list.lights.push(Light::new(m.transform_point3(v(-0.16, 0.10, 0.0)), 0.95, v(0.62, 0.82, 1.15) * 1.1));
            }
            Phone::Road(p) if (Part::Truck..=Part::Parcel).contains(&e.part) => {
                let m = glam::Mat4::from_rotation_translation(Quat::from_rotation_y(0.6) * Quat::from_rotation_z(-PI * 0.5), p);
                self.stage.draw_gear(Gear::Phone, 61, &m, &Look::default(), list);
                list.lights.push(Light::new(p + Vec3::Y * 0.22, 1.5, v(0.62, 0.82, 1.15) * 1.5));
            }
            _ => {}
        }
        if e.part == Part::Between {
            // What else is on its way: windows, boxes, forms.
            let c = nowhere();
            for i in 0..72 {
                let h = |n: i32| hash01(i, n, 31);
                let k = (h(0) + t * (0.030 + 0.050 * h(1))).fract();
                // Round him, in a wide funnel, and all of it upwards.
                let a = h(2) * TAU + t * (0.10 + 0.08 * h(7));
                let r = 1.9 + 9.5 * h(3).powf(1.4);
                let at = c + v(a.cos() * r, lerp(-6.0, 8.0, k), a.sin() * r);
                let q = Quat::from_rotation_y(h(4) * 6.0 + t * 0.25) * Quat::from_rotation_x(h(5) * 0.6 - 0.3);
                let id = match i % 6 {
                    0 => sets.pane,
                    1 | 4 => sets.parcel[0],
                    _ => sets.sheet,
                };
                list.props.push((id, Inst::posed(at, q, 0.8 + 0.5 * h(6))));
                if i % 6 == 0 {
                    list.lights.push(Light::new(at, 5.0, SYSTEM * 2.4));
                }
            }
            // From above: where he has been. From below: a lamp on a counter.
            list.lights.push(Light { size: 0.8, ..Light::new(c + v(0.9, 3.0, 1.6), 9.0, v(0.60, 0.85, 1.2) * 12.0) });
            list.lights.push(Light { size: 0.8, ..Light::new(c + v(-0.8, -2.2, -0.6), 9.0, v(1.0, 0.52, 0.28) * 13.0) });
            glow(list, c - Vec3::Y * 34.0, v(1.0, 0.50, 0.26) * 0.55, 26.0);
            for i in 0..90 {
                let h = |n: i32| hash01(i, n, 53);
                let k = (h(0) + t * (0.05 + 0.08 * h(1))).fract();
                let (a, r) = (h(2) * TAU, 0.8 + 7.0 * h(3));
                let p = c + v(a.cos() * r, lerp(-5.0, 6.0, k), a.sin() * r);
                list.particles.push(Particle { pos: p.into(), size: 0.018 + 0.03 * h(4), color: (SYSTEM * (0.5 + 1.2 * h(5)) * (k * (1.0 - k) * 4.0)).into(), kind: part::MOTE, seed: h(6), age: 0.3, ..Default::default() });
            }
        }
        if e.part == Part::Sky && e.t > 6.0 {
            // Seen from below, he is a star that has chosen this hill.
            let back = (SLANT + Vec3::Y * HIGH).normalize();
            for i in 0..84 {
                // Never further apart than they are wide, or the tail falls into dots.
                let k = i as f32 / 84.0;
                let p = self.hero.pos + back * (k * k.sqrt() * 95.0);
                let c = EMBER.lerp(v(1.0, 0.85, 0.65), (1.0 - k).powi(4)) * 1.4 * (1.0 - k).powi(2);
                glow(list, p, c, lerp(2.6, 1.9, k));
            }
            list.lights.push(Light { size: 1.0, ..Light::new(self.hero.pos, 60.0, EMBER * 60.0) });
        }
        if matches!(e.part, Part::Desk | Part::Drop) {
            let s = self.world.spot("desk").pos;
            list.props.push((sets.trap[e.trap as usize], Inst::new(s, 0.0, 1.0)));
            if e.trap {
                list.lights.push(Light::new(s + Vec3::Y * 0.5, 8.0, v(0.75, 0.92, 1.1) * 14.0));
                list.lights.push(Light::new(s - Vec3::Y * 2.6, 9.0, v(0.85, 0.95, 1.1) * 26.0));
                // The clouds come up to meet whoever falls.
                let up = 4.2 * (e.t - 0.55).max(0.0);
                for (x, y, z, size, yaw) in [
                    (-1.75f32, -7.0f32, 0.45f32, 0.80f32, 0.4f32),
                    (1.25, -8.4, -1.50, 0.95, 2.1),
                    (-2.90, -9.8, -3.10, 1.05, 1.2),
                    (0.60, -12.5, -5.40, 1.25, 4.0),
                    (-4.60, -13.6, -1.10, 1.30, 3.1),
                    (-0.60, -14.0, -1.20, 0.50, 2.7),
                ] {
                    list.props.push((sets.cloud, Inst::new(s + v(x, y + up, z), yaw, size)));
                }
            }
            let jar = match e.jar {
                Jar::Shelf => Some(desk(1.95, 1.057, -2.56)),
                Jar::Out(_) => Some(desk(0.30, 1.125, 0.10)),
                Jar::Gone => None,
            };
            if let Some(p) = jar {
                list.props.push((sets.jar, Inst::new(p, 0.0, 1.0)));
                if e.jar == Jar::Shelf {
                    // Something in there is still typing.
                    let k = 0.5 + 0.5 * (t * 2.2).sin();
                    glow(list, p + Vec3::Y * 0.17, EMBER * (0.35 + 0.35 * k), 0.10);
                    list.lights.push(Light::new(p + v(0.0, 0.2, 0.25), 1.7, v(3.3, 1.65, 0.92) * (0.3 + 0.35 * k)));
                }
            }
            // Whoever stands at the counter gets a little light for the form.
            list.lights.push(Light { size: 0.6, ..Light::new(desk(1.3, 2.5, 1.9), 6.0, v(1.0, 0.72, 0.50) * 5.5) });
        }
    }
}

/// How long he falls, from how high, and from how far to the side.
const FALL: f32 = 8.6;
const HIGH: f32 = 520.0;
const SLANT: Vec3 = v(-150.0, 0.0, 30.0);
/// The scene on the crossing: a look, two lights, and a very long moment.
const LOOK: f32 = 1.35;
const LIGHTS: f32 = 0.85;
const SLOW: f32 = 1.75;

/// How far the bumper is from the hero, that many seconds in.
fn bumper(t: f32) -> f32 {
    if t < LOOK {
        60.0
    } else if t < LOOK + LIGHTS {
        lerp(36.0, 11.5, (t - LOOK) / LIGHTS)
    } else {
        let k = saturate((t - LOOK - LIGHTS) / SLOW);
        lerp(6.6, 1.5, 1.0 - (1.0 - k).powf(1.4))
    }
}

/// Somewhere above everything.
fn nowhere() -> Vec3 {
    desk(0.0, 90.0, 60.0)
}

#[cfg(test)]
mod tests {
    use super::super::bout::real_world;
    use super::super::{Btn, Input};
    use super::*;
    use glam::Vec2;

    /// Plays the evening the way somebody would who only knows how to walk and to press on.
    fn live(skip: bool, kind: bool) -> (Game, f32) {
        let mut g = real_world();
        g.begin_past();
        let dt = 1.0 / 60.0;
        let (mut t, mut seen) = (0.0, vec![]);
        while g.story.past.is_some() {
            assert!(t < 400.0, "stuck in {:?} at {}", g.story.past.as_ref().map(|e| e.part), g.hero.pos - city::CITY);
            let mut i = Input::default();
            let part = g.story.past.as_ref().unwrap().part;
            if seen.last() != Some(&part) {
                seen.push(part);
            }
            let beat = ((t * 60.0) as u32).is_multiple_of(20);
            if g.story.cine.is_some() || matches!(part, Part::Page | Part::Between) {
                if skip && beat {
                    g.command("skip");
                }
            } else if g.talk.is_some() {
                if beat {
                    i.press(if g.talk.as_ref().unwrap().picks.is_empty() { Btn::Use } else { Btn::Spell1 });
                }
            } else if part == Part::Street {
                g.cam.yaw = 0.0;
                i.mv = Vec2::Y;
                if let (Some(c), true) = (g.near_cat(), kind) {
                    let d = flat(c - g.hero.pos);
                    if d.length() < 1.6 && beat {
                        i.press(Btn::Use);
                    }
                    if d.length() < 3.0 {
                        g.cam.yaw = dir_yaw(d);
                    }
                }
            }
            // Attacks, spells and rolls belong to another life.
            if ((t * 60.0) as u32).is_multiple_of(37) {
                i.press(Btn::Attack);
                i.press(Btn::Dodge);
                i.press(Btn::Guard);
            }
            g.update(dt, i);
            assert!(g.hero.pos.is_finite());
            for line in g.events().split("},{") {
                if line.contains("\"e\":\"name\"") {
                    assert_eq!(g.command("named Testa"), "1");
                }
                assert!(!line.contains("\"e\":\"save\""), "nothing of this is kept");
            }
            t += dt;
        }
        assert_eq!(seen, PARTS.map(|p| p.0), "every part once, in order");
        assert_eq!(g.story.beat, Beat::Wake);
        assert_eq!(g.sheet.name, "Testa");
        assert_eq!(g.hero.act, Act::Lie);
        assert!(!g.folk.is_empty(), "the village is empty");
        assert_eq!(g.story.has("cat"), kind);
        (g, t)
    }

    #[test]
    fn the_evening_ends_on_the_hill() {
        let (_, t) = live(false, true);
        println!("watched to the end: {t:.0} s");
        assert!(t < 170.0);
    }

    #[test]
    fn whoever_is_in_a_hurry_gets_there_too() {
        let (_, t) = live(true, false);
        println!("skipped: {t:.0} s");
        assert!(t < 80.0);
    }

    #[test]
    fn nothing_of_it_is_saved() {
        let mut g = real_world();
        g.begin_past();
        for _ in 0..200 {
            g.update(0.05, Input::default());
            assert!(g.store().is_empty());
        }
    }
}
