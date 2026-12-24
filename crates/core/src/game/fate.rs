//! Parcels from the Reincarnation Desk's returns counter. In each of them is something that somebody
//! else has sent back: a curse with a good side and a way out, a gift with a clock, or something that
//! simply happens as soon as the lid is off. Nobody has to open one.

use super::data::*;
use super::foe::{Body, State};
use super::hero::Act;
use super::places::Use;
use super::shots::Fall;
use super::spell::scatter;
use super::story::{Beat, Rift};
use super::Game;
use crate::anim::Move;
use crate::doll::Blob;
use crate::fx::{Elem, Puff, SYSTEM};
use crate::math::*;
use crate::scene::{mark, part, shape, DrawList, Inst, Light, Mark, Particle, Shape, ShapeMesh};
use crate::terrain::{paths, place};
use crate::world::{in_crypt, World};
use glam::{Quat, Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Curse,
    Gift,
    Event,
}

impl Sort {
    pub fn key(self) -> &'static str {
        ["curse", "gift", "event"][self as usize]
    }
    /// What one says of a parcel that has been shaken.
    pub fn word(self) -> &'static str {
        ["A parcel. It growls", "A parcel. It hums", "A parcel. It rattles"][self as usize]
    }
    /// The colour of its light.
    pub fn color(self) -> Vec3 {
        [Vec3::new(1.55, 0.30, 2.60), Vec3::new(3.00, 1.75, 0.45), SYSTEM][self as usize]
    }
}

/// What can be in a parcel.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Lot {
    Paper,
    Head,
    Lead,
    Blood,
    Loud,
    Ink,
    Tiny,
    Feather,
    Wanted,
    Hiccups,
    Midas,
    Study,
    Stars,
    Wind,
    Mana,
    Lunch,
    Refund,
    Umbrella,
    Golden,
    Gate,
    Parade,
    Double,
    Rain,
    Race,
    Mimic,
    Bailiff,
    Night,
    Survey,
}

use Lot::*;
pub const LOTS: [Lot; 28] = [
    Paper, Head, Lead, Blood, Loud, Ink, Tiny, Feather, Wanted, Hiccups, Midas, Study, Stars, Wind, Mana, Lunch, Refund, Umbrella, Golden, Gate, Parade, Double, Rain, Race, Mimic, Bailiff, Night,
    Survey,
];

/// The slip that comes with it.
pub struct Slip {
    pub key: &'static str,
    pub name: &'static str,
    pub sort: Sort,
    /// Seconds it lasts, if there is a clock.
    pub secs: f32,
    /// How often the way out has to be taken.
    pub of: f32,
    /// What it does, and what that is good for.
    pub what: &'static str,
    pub but: &'static str,
    /// How it ends early.
    pub out: &'static str,
    /// Why somebody sent it back.
    pub why: &'static str,
    /// What Aldovic says when it begins, when it ends well, and when it just ends.
    pub say: &'static str,
    pub won: &'static str,
    pub over: &'static str,
}

const SLIP: Slip = Slip { key: "", name: "", sort: Sort::Curse, secs: 0.0, of: 0.0, what: "", but: "", out: "", why: "", say: "", won: "", over: "" };

static SLIPS: [Slip; 28] = [
    Slip {
        key: "paper",
        name: "Paper Skin",
        secs: 240.0,
        of: 4.0,
        what: "Blows hurt 60% more. You are also flat.",
        but: "Your edges are extremely sharp: 33% more damage dealt.",
        out: "Dodge or parry at the last moment",
        why: "Tore on the first day.",
        say: "You're a page. I mean that literally. Turn sideways and I lose you.",
        won: "There you are, in all three dimensions. I'd missed the third one.",
        ..SLIP
    },
    Slip {
        key: "head",
        name: "Swelled Head",
        secs: 240.0,
        of: 100.0,
        what: "Your head is almost twice its size, and catches 15% more damage.",
        but: "There is room in it: 50% more experience.",
        out: "Earn experience",
        why: "Did not fit through the door.",
        say: "It suits you. ...No. I've decided to be honest about this one. Mind the doorways.",
        won: "Back to normal. The head, I mean. For the rest I can't give guarantees.",
        ..SLIP
    },
    Slip {
        key: "lead",
        name: "Leaden Feet",
        secs: 240.0,
        of: 400.0,
        what: "You run a third slower and hardly leave the ground.",
        but: "Nothing knocks you about, and when you land, everybody near you notices.",
        out: "Walk it off, in metres",
        why: "The neighbours downstairs complained.",
        say: "That's the sound of a very determined piano. Keep walking. It rubs off on the road.",
        won: "Light as a... person. Light as a person. That'll do.",
        ..SLIP
    },
    Slip {
        key: "blood",
        name: "Blood Price",
        secs: 240.0,
        of: 8.0,
        what: "Spells cost health instead of mana.",
        but: "They hit 50% harder, and the last drop is safe.",
        out: "Cast spells",
        why: "Customer read the small print afterwards.",
        say: "I've read the small print. Eight spells and you're out of the contract. Let's budget.",
        won: "Contract fulfilled. I asked them to shred it. They asked me for a form.",
        ..SLIP
    },
    Slip {
        key: "loud",
        name: "Loud Mouth",
        secs: 240.0,
        of: 20.0,
        what: "You announce every move, and everything hears you from twice as far.",
        but: "A blow with a name staggers more, and pays 50% more.",
        out: "Do nothing worth announcing, in seconds",
        why: "Buyer works at a library.",
        say: "Oh, this is terrible. It's wonderful. It's mostly terrible. Do one. Do one!",
        won: "Silence. I'd just got used to the commentary.",
        ..SLIP
    },
    Slip {
        key: "ink",
        name: "Ink Curse",
        secs: 240.0,
        of: 10.0,
        what: "The world is a page. Any colours you had have been sent back.",
        but: "In black and white every opening shows: 25% more critical hits.",
        out: "Land critical hits",
        why: "Printed on both sides.",
        say: "Everything's gone black and white. Except me. I'd like to think that's a matter of character.",
        won: "And the colours are back. I'd forgotten how much blue there was.",
        ..SLIP
    },
    Slip {
        key: "tiny",
        name: "Wrong Size",
        secs: 240.0,
        of: 1.0,
        what: "You are half as tall, and hit 20% less hard.",
        but: "You are hard to see, and dodging costs half as much.",
        out: "Drink a red draught",
        why: "Ordered M. Received S.",
        say: "Hello down there! For once I'm the big one. Nobody move, I'm enjoying this.",
        won: "Full size again. I've made a list of the shelves you can reach.",
        ..SLIP
    },
    Slip {
        key: "feather",
        name: "Featherweight",
        secs: 240.0,
        of: 5.0,
        what: "Every blow throws you a very long way.",
        but: "You jump three times as high, and come down when you feel like it.",
        out: "Land plunging blows",
        why: "Last seen over the harbour.",
        say: "You weigh about as much as a good excuse. Jump. Go on. Jump!",
        won: "And gravity's back. Good old gravity. Never misses a day.",
        ..SLIP
    },
    Slip {
        key: "wanted",
        name: "Wanted",
        secs: 240.0,
        of: 3.0,
        what: "There is a poster with your face on it, and the goblins can read.",
        but: "Everything pays double.",
        out: "Send three parties home",
        why: "Mistaken identity.",
        say: "It says you owe someone for a cart. It's quite a good likeness, honestly. They got the hair.",
        won: "Case closed. Somebody's drawn a moustache on the poster, so now it's somebody else.",
        ..SLIP
    },
    Slip {
        key: "hiccups",
        name: "Hiccups",
        secs: 240.0,
        of: 2.0,
        what: "Every few seconds. You know how it goes.",
        but: "Each one goes off, and hurts whoever is standing near.",
        out: "Get a proper fright",
        why: "Hic.",
        say: "I've read about this. You need a fright. Something at the very last moment. ...Boo? No?",
        won: "Gone! The secret is always something with teeth.",
        ..SLIP
    },
    Slip {
        key: "midas",
        name: "Midas Palm",
        sort: Sort::Gift,
        secs: 90.0,
        what: "Every blow that lands pays out in glims.",
        why: "Customer can no longer open doors.",
        say: "Please don't touch me for a minute and a half.",
        over: "And you can open doors again. I'd start with a small one.",
        ..SLIP
    },
    Slip {
        key: "study",
        name: "Quick Study",
        sort: Sort::Gift,
        secs: 150.0,
        what: "Twice the experience.",
        why: "Customer has finished school.",
        say: "Everything teaches you twice as much now. Let's do something educational. With teeth.",
        over: "Back to learning at the normal speed. Painfully, mostly.",
        ..SLIP
    },
    Slip {
        key: "stars",
        name: "Kind Stars",
        sort: Sort::Gift,
        secs: 90.0,
        what: "Every few seconds a star falls on somebody who means you harm.",
        why: "Customer misses the roof.",
        say: "Somebody up there has very good aim, and is on our side. I checked. It isn't me.",
        over: "The sky's closed. It had a good run.",
        ..SLIP
    },
    Slip {
        key: "wind",
        name: "Second Wind",
        sort: Sort::Gift,
        secs: 120.0,
        what: "Nothing takes your breath away, and you run a good deal faster.",
        why: "Customer moved closer to work.",
        say: "You could run to the lake and back. I'll float along. It's about the same effort.",
        over: "There goes the second wind. You'll have to make do with the first one.",
        ..SLIP
    },
    Slip {
        key: "mana",
        name: "Infinite Mana (Trial)",
        sort: Sort::Gift,
        secs: 60.0,
        what: "Spells cost nothing. 30-day trial, of which 29 days, 23 hours and 59 minutes are used.",
        why: "Customer has the full version now.",
        say: "Infinite mana! For one minute! Throw everything. Whatever you've got. Now!",
        over: "Trial's over. They'd like to know whether you want to subscribe.",
        ..SLIP
    },
    Slip {
        key: "lunch",
        name: "Someone's Lunch",
        sort: Sort::Gift,
        what: "You are well again, and there are three red draughts left in the bag.",
        why: "Forgotten on the counter.",
        say: "There's a note. \"Do not eat. This means you, Kevin.\" ...You're not Kevin.",
        ..SLIP
    },
    Slip {
        key: "refund",
        name: "Refund",
        sort: Sort::Gift,
        what: "For one cheat skill, ordered and never delivered.",
        why: "Customer waited eleven lives for it.",
        say: "They've refunded a cheat skill. Not yours. You've still got yours. I'm right here.",
        ..SLIP
    },
    Slip {
        key: "umbrella",
        name: "Loyal Umbrella",
        sort: Sort::Gift,
        of: 5.0,
        what: "It opens by itself, and takes the next five blows for you.",
        out: "Blows caught",
        why: "It stopped raining.",
        say: "It's hovering. It looks at everybody who comes near you. I think we've been adopted.",
        won: "It's folded itself up. Five blows, and not a drop got through.",
        ..SLIP
    },
    Slip {
        key: "golden",
        name: "Golden Runaway",
        sort: Sort::Event,
        secs: 45.0,
        what: "A slime made of money. It has seen you.",
        out: "Catch it",
        why: "Would not sit still.",
        say: "It's made of gold, and it's leaving. Those are the two most important facts about it. Run!",
        won: "Got it! I'd like to say it's about the exercise. It is not about the exercise.",
        over: "And it's gone, down a hole you couldn't post a letter through. It'll tell its children about you.",
        ..SLIP
    },
    Slip {
        key: "gate",
        name: "Torn Gate",
        sort: Sort::Event,
        of: 3.0,
        what: "Somebody else's bad dream, folded up very small.",
        out: "Close it, wave by wave",
        why: "Bigger on the inside.",
        say: "That's not a parcel. That's a rift with tape on it! Three waves. I counted the shadows.",
        won: "Closed. Next time let's look for air holes first.",
        over: "It lost interest and fell in on itself. That's the best thing a rift can do.",
        ..SLIP
    },
    Slip {
        key: "parade",
        name: "Slime Parade",
        sort: Sort::Event,
        secs: 90.0,
        what: "They are on their way to somewhere, and they have the right of way.",
        out: "Let them pass",
        why: "Too many, and all in step.",
        say: "Don't. Move. It's a parade! I've never seen one from this close. Look at the one at the back.",
        won: "They've left us something. We've been tipped. For not stabbing anybody.",
        over: "You attacked a parade. There was a tiny one at the back with a parcel on its head. I want you to think about that.",
        ..SLIP
    },
    Slip {
        key: "double",
        name: "Your Double",
        sort: Sort::Event,
        secs: 120.0,
        of: 1.0,
        what: "Exactly like you, except that it has nothing to lose.",
        out: "Win",
        why: "Customer could not tell which of them was theirs.",
        say: "That's you! Same sword, same hair. But look at its shoulder. Nobody there. That's our advantage.",
        won: "You beat yourself. I'm sure there's a lesson in that, and I'm going to let you find it.",
        over: "It looked at its wrist, waved, and left. You're very punctual, apparently.",
        ..SLIP
    },
    Slip {
        key: "rain",
        name: "Shooting Stars",
        sort: Sort::Event,
        secs: 34.0,
        what: "They come down where the rings are, and what is left of them is worth having.",
        out: "Collect splinters",
        why: "Fell off the shelf.",
        of: 10.0,
        say: "Wishing on them is optional. Standing under them isn't recommended. Watch the rings!",
        won: "All ten! That's a whole star, if you squint. They've squeezed it back together for you.",
        over: "That was the last one. The sky looks a bit emptier, but I'm sure they've got more.",
        ..SLIP
    },
    Slip {
        key: "race",
        name: "Race of Lights",
        sort: Sort::Event,
        secs: 26.0,
        of: 10.0,
        what: "Ten lights in a row, and not much time.",
        out: "Catch them in order",
        why: "Customer was late.",
        say: "They're lights. They want to be caught. Go! I'll shout. Go go go!",
        won: "Every single one! I didn't even have to shout. I shouted anyway.",
        over: "And they're out. It's about the journey, I'm told, mostly by people who lose races.",
        ..SLIP
    },
    Slip {
        key: "mimic",
        name: "Return to Sender",
        sort: Sort::Event,
        of: 1.0,
        what: "It was never a parcel.",
        out: "Don't get posted",
        why: "Bit the postman.",
        say: "It's got TEETH. The parcel has teeth! I take back everything I said about humming!",
        won: "There. It's flat now. Please put it with the paper, not with the general waste.",
        over: "It gave up on us. It's sitting in the road again, pretending to be a parcel. Don't look back.",
        ..SLIP
    },
    Slip {
        key: "bailiff",
        name: "The Bailiff",
        sort: Sort::Event,
        secs: 60.0,
        what: "An unpaid bill has been found in your name. He is here about it.",
        out: "Be there when his minute is up",
        why: "Nobody will sign for him.",
        say: "He's from Collections. That's a very large stamp. We don't have to win! We only have to still be here in a minute.",
        won: "He looked at his watch, and he nodded at you. I think that's the highest praise they're allowed.",
        ..SLIP
    },
    Slip {
        key: "night",
        name: "Short Night",
        sort: Sort::Event,
        secs: 46.0,
        what: "One whole night, in well under a minute. The dark in it bites.",
        out: "Stay with the light until morning",
        why: "Customer slept through it.",
        say: "Stay with the light! Not me. The other light. ...Fine. Stay with it anyway!",
        won: "Morning! That was the shortest night I've ever been worried in.",
        ..SLIP
    },
    Slip {
        key: "survey",
        name: "Customer Survey",
        sort: Sort::Event,
        what: "Three questions. Your answers will be read by nobody.",
        out: "Answer",
        why: "Customer closed the window.",
        ..SLIP
    },
];

impl Lot {
    pub fn slip(self) -> &'static Slip {
        &SLIPS[self as usize]
    }
    pub fn key(self) -> &'static str {
        self.slip().key
    }
    pub fn sort(self) -> Sort {
        self.slip().sort
    }
    pub fn from_key(k: &str) -> Option<Lot> {
        LOTS.into_iter().find(|l| l.key() == k)
    }
    fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// One that lies about, or is still on its way down.
pub struct Parcel {
    pub pos: Vec3,
    yaw: f32,
    pub lot: Lot,
    /// It has been shaken, so one knows what sort of thing it is.
    pub shaken: bool,
    open: bool,
    /// Seconds since it was opened, or shaken.
    t: f32,
    /// 0 up in the sky, 1 on the ground.
    pub fall: f32,
    /// It is from somebody in a cardboard box.
    pub cat: bool,
}

impl Parcel {
    /// It is on the ground, and closed.
    pub fn lies(&self) -> bool {
        self.fall >= 1.0 && !self.open
    }
}

/// Something that is in force.
pub struct Active {
    pub lot: Lot,
    /// Seconds left; without a clock, for ever.
    pub left: f32,
    pub n: f32,
    pub of: f32,
    pub t: f32,
    /// Whatever the lot counts for itself.
    x: f32,
    ids: Vec<u32>,
    pts: Vec<Vec3>,
    /// Stars on their way, and when they arrive.
    due: Vec<(Vec3, f32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    /// The way out, or whatever else counts as winning.
    Won,
    /// The clock ran out.
    Over,
    /// Nobody is there any more to have it.
    Void,
}

/// Seconds that pass between the lid and what comes out.
const SPIN: f32 = 2.3;
/// Nest numbers of whoever comes out of a parcel, and of those who are just passing.
pub const FATE: usize = usize::MAX - 2;
pub const PARADE: usize = usize::MAX - 3;
/// How many lie about at a time.
const LYING: usize = 7;

pub struct Fate {
    pub parcels: Vec<Parcel>,
    /// Where they come down, all of it not far from a road.
    spots: Vec<Vec3>,
    roads: Vec<Vec<Vec2>>,
    refill: f32,
    pub on: Vec<Active>,
    /// Which of them are in force, one bit each.
    mask: u32,
    /// What has been done towards a way out since the last step.
    tally: Vec<(Lot, f32)>,
    /// A lid has come off: how long ago, what it will be, and where.
    spin: Option<(f32, Lot, Vec3)>,
    /// The one he is bending over.
    pub at: Option<usize>,
    /// Which kinds have been met, and which curses have been broken.
    pub seen: u32,
    pub broke: u32,
    pub opened: u32,
    pub broken: u32,
    /// Seconds of peace on the way to the first one, and since the last one that was asked for.
    calm: f32,
    pub asked: f32,
    /// How far the world has turned to ink, 0 to 1.
    ink: f32,
    /// Where the umbrella floats, and which way it last leaned.
    brolly: (Vec3, Vec3, f32),
}

/// Places next to roads, none of them near another.
fn spots(w: &World, roads: &[Vec<Vec2>]) -> Vec<Vec3> {
    let mut r = Rng::new(4242);
    let start = place::START;
    let mut out: Vec<Vec3> = vec![];
    for _ in 0..6000 {
        if out.len() >= 26 {
            break;
        }
        let road = &roads[r.below(roads.len())];
        let q = road[r.below(road.len())] + r.in_disc() * 15.0;
        let near = roads.iter().flat_map(|k| k.iter()).map(|k| k.distance(q)).fold(f32::MAX, f32::min);
        let calm = q.distance(place::VILLAGE) > 72.0 && q.distance(place::CAMP) > 34.0 && q.distance(start) > 34.0 && q.distance(place::RUINS) > 30.0;
        if near > 3.4 && calm && open(w, q, 1.2) && out.iter().all(|p| xz(*p).distance(q) > 45.0) {
            out.push(w.terrain.at(q));
        }
    }
    out
}

/// Dry, level and with room.
pub(super) fn open(w: &World, q: Vec2, room: f32) -> bool {
    let p = w.terrain.at(q);
    p.y > 0.6 && w.terrain.normal(q.x, q.y).y > 0.92 && w.push_out(p, room).distance(p) < 0.05 && (w.floor(p + Vec3::Y * 1.2) - p.y).abs() < 0.15
}

/// A point so many metres along a line.
pub(super) fn along(pts: &[Vec3], d: f32) -> Vec3 {
    let mut left = d;
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        if left < l {
            return w[0].lerp(w[1], (left / l.max(1e-3)).max(0.0));
        }
        left -= l;
    }
    *pts.last().unwrap()
}
pub(super) fn length(pts: &[Vec3]) -> f32 {
    pts.windows(2).map(|w| w[0].distance(w[1])).sum()
}

impl Fate {
    pub fn new(w: &World) -> Fate {
        let roads: Vec<Vec<Vec2>> = paths().into_iter().map(|p| p.pts).collect();
        let mut f = Fate {
            parcels: vec![],
            spots: spots(w, &roads),
            roads,
            refill: 0.0,
            on: vec![],
            mask: 0,
            tally: vec![],
            spin: None,
            at: None,
            seen: 0,
            broke: 0,
            opened: 0,
            broken: 0,
            calm: 0.0,
            asked: 0.0,
            ink: 0.0,
            brolly: (Vec3::ZERO, Vec3::ZERO, 9.0),
        };
        f.forget();
        f
    }

    /// Somebody else's story begins.
    pub fn forget(&mut self) {
        self.lift();
        self.parcels.clear();
        (self.seen, self.broke, self.opened, self.broken) = (0, 0, 0, 0);
        (self.refill, self.calm, self.asked) = (0.0, 0.0, 0.0);
    }
    /// Nothing is in force any more.
    pub fn lift(&mut self) {
        self.on.clear();
        self.tally.clear();
        self.mask = 0;
        self.spin = None;
        self.at = None;
    }

    pub fn under(&self, l: Lot) -> bool {
        self.mask & l.bit() != 0
    }
    /// Something is going on that needs both hands.
    pub fn event(&self) -> Option<&Active> {
        self.on.iter().find(|a| a.lot.sort() == Sort::Event)
    }
    pub fn curses(&self) -> usize {
        self.on.iter().filter(|a| a.lot.sort() == Sort::Curse).count()
    }
    /// The one he has had for longest.
    pub fn a_curse(&self) -> Option<Lot> {
        self.on.iter().find(|a| a.lot.sort() == Sort::Curse).map(|a| a.lot)
    }
    fn begin(&mut self, a: Active) {
        self.mask |= a.lot.bit();
        self.on.push(a);
    }

    /// The hour by the sky: in a short night it runs ahead, all the way round.
    pub fn sky(&self, hour: f32) -> f32 {
        let Some(a) = self.on.iter().find(|a| a.lot == Night) else { return hour };
        let from = if hour < 5.0 { hour + 24.0 } else { hour };
        let (dusk, dawn) = (from.max(23.4), from.max(27.8));
        let (t, len) = (a.t, a.t + a.left);
        let h = if t < 2.8 {
            lerp(from, dusk, smoothstep(0.0, 2.8, t))
        } else if t < len - 5.0 {
            lerp(dusk, dawn, (t - 2.8) / (len - 7.8))
        } else {
            lerp(dawn, from + 24.0, smoothstep(len - 5.0, len, t))
        };
        h % 24.0
    }

    pub fn store(&self) -> String {
        let on: Vec<String> = self.on.iter().filter(|a| a.lot.sort() != Sort::Event).map(|a| format!("{}:{:.0}:{:.1}:{:.0}", a.lot.key(), a.left.min(9999.0), a.n, a.of)).collect();
        format!("{} {} {} {} {}", self.opened, self.broken, self.seen, self.broke, on.join(" "))
    }
    pub fn restore(&mut self, text: &str) {
        let mut it = text.split_whitespace();
        let mut n = || it.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
        (self.opened, self.broken, self.seen, self.broke) = (n(), n(), n(), n());
        for w in it.take(6) {
            let v: Vec<&str> = w.split(':').collect();
            let num = |i: usize| v.get(i).and_then(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite());
            let Some(lot) = v.first().and_then(|k| Lot::from_key(k)) else { continue };
            if lot.sort() == Sort::Event || self.under(lot) {
                continue;
            }
            let s = lot.slip();
            let left = if s.secs > 0.0 { num(1).unwrap_or(0.0).clamp(1.0, s.secs) } else { f32::INFINITY };
            self.begin(Active { n: num(2).unwrap_or(0.0).max(0.0), of: num(3).unwrap_or(s.of).max(s.of.min(1.0)), left, ..Active::of(lot) });
        }
    }
}

impl Active {
    fn of(lot: Lot) -> Active {
        let s = lot.slip();
        Active { lot, left: if s.secs > 0.0 { s.secs } else { f32::INFINITY }, n: 0.0, of: s.of, t: 0.0, x: 0.0, ids: vec![], pts: vec![], due: vec![] }
    }
    /// The light to stay with, and how far it reaches.
    fn lamp(&self) -> (Vec3, f32) {
        (self.pts.first().copied().unwrap_or(Vec3::ZERO), lerp(6.2, 4.4, saturate(self.t / 34.0)))
    }
}

// ---------------------------------------------------------------- What it does to everything else

impl Game {
    pub fn under(&self, l: Lot) -> bool {
        self.fate.under(l)
    }
    /// Something towards a way out.
    pub fn count(&mut self, l: Lot, by: f32) {
        if self.under(l) {
            self.fate.tally.push((l, by));
        }
    }
    fn times(&self, list: &[(Lot, f32)]) -> f32 {
        list.iter().filter(|x| self.under(x.0)).map(|x| x.1).product()
    }
    /// Factors on what the hero gives and takes, how he moves and what he earns.
    pub fn dealt(&self) -> f32 {
        self.times(&[(Paper, 1.33), (Tiny, 0.8)])
    }
    pub fn taken(&self) -> f32 {
        self.times(&[(Paper, 1.6), (Head, 1.15)])
    }
    pub fn pace(&self) -> f32 {
        self.times(&[(Lead, 0.68), (Wind, 1.22), (Tiny, 0.92), (Feather, 1.06)])
    }
    pub fn spring(&self) -> f32 {
        self.times(&[(Lead, 0.62), (Feather, 1.30), (Tiny, 0.86)])
    }
    pub fn weight(&self) -> f32 {
        self.times(&[(Lead, 1.25), (Feather, if self.hero.vel.y < 0.0 { 0.30 } else { 0.55 })])
    }
    pub fn insight(&self) -> f32 {
        self.times(&[(Head, 1.5), (Study, 2.0)])
    }
    pub fn payout(&self) -> f32 {
        self.times(&[(Loud, 1.5), (Wanted, 2.0)])
    }
    /// From how far away he is noticed.
    pub fn presence(&self) -> f32 {
        self.times(&[(Loud, 2.0), (Tiny, 0.45)])
    }
    pub fn effort(&self) -> f32 {
        self.times(&[(Wind, 0.0)])
    }
    pub fn fervour(&self) -> f32 {
        self.times(&[(Blood, 1.5)])
    }

    /// Whoever has a loud mouth says what he is doing.
    pub fn announce(&mut self, what: &str) {
        if !self.under(Loud) {
            return;
        }
        let p = self.hero.chest() + Vec3::Y * 0.95;
        self.fx.pop(p, what, "shout");
        self.fx.sound_at("shout", p, 0.55, self.rng.range(0.92, 1.12));
        if let Some(a) = self.fate.on.iter_mut().find(|a| a.lot == Loud) {
            a.n = 0.0;
        }
    }

    /// The umbrella steps in.
    pub fn shielded(&mut self, from: Vec3) -> bool {
        if !self.under(Umbrella) {
            return false;
        }
        let to = flat(from - self.hero.pos).normalize_or(yaw_dir(self.hero.yaw));
        self.fate.brolly.1 = to;
        self.fate.brolly.2 = 0.0;
        let at = self.hero.chest() + to * 0.9;
        self.fx.ring(at, Vec3::new(1.9, 0.55, 0.38), 0.2, 1.1, 0.3);
        self.fx.droplets(at, Vec3::new(0.55, 0.75, 0.95), 16, 4.0, 0.035, self.hero.pos.y);
        self.fx.sound("brolly", at, 0.9);
        self.hero.safe = self.hero.safe.max(0.35);
        self.count(Umbrella, 1.0);
        true
    }

    /// The hour by the sky.
    pub fn sky_hour(&self) -> f32 {
        self.fate.sky(self.hour)
    }
    pub fn ink(&self) -> f32 {
        smoothstep(0.0, 1.0, self.fate.ink).max(self.others.grey())
    }

    // ------------------------------------------------------------ Parcels

    /// Somewhere open between `a` and `b` metres away, if possible towards `yaw`.
    pub(super) fn clearing(&mut self, a: f32, b: f32, room: f32, yaw: Option<f32>) -> Option<Vec3> {
        let c = xz(self.hero.pos);
        for k in 0..60 {
            let d = match yaw {
                Some(y) if k < 34 => y + self.rng.range(-0.30, 0.30) * (1.0 + k as f32 * 0.09),
                _ => self.rng.range(-PI, PI),
            };
            let q = c + xz(yaw_dir(d)) * self.rng.range(a, b);
            if open(&self.world, q, room) && q.distance(place::VILLAGE) > 58.0 {
                return Some(self.world.terrain.at(q));
            }
        }
        None
    }

    /// One comes down there. What is in it is decided as it lands.
    fn send(&mut self, pos: Vec3, fall: f32) {
        let yaw = self.rng.range(-PI, PI);
        let cat = self.fate.opened >= 2 && self.story.has("cat") && !self.story.has("cats") && !self.fate.parcels.iter().any(|p| p.cat);
        let lot = if cat { Umbrella } else { self.draw_lot(None) };
        self.fate.parcels.push(Parcel { pos, yaw, lot, shaken: false, open: false, t: 0.0, fall, cat });
    }

    /// Picks what is in one. Things nobody has met yet come first.
    fn draw_lot(&mut self, sort: Option<Sort>) -> Lot {
        let full = self.fate.curses() >= 2;
        let sort = sort.unwrap_or_else(|| match self.rng.f() {
            x if x < 0.40 && !full => Sort::Curse,
            x if x < 0.68 => Sort::Gift,
            _ => Sort::Event,
        });
        let lying: u32 = self.fate.parcels.iter().filter(|p| !p.open).fold(0, |m, p| m | p.lot.bit());
        let pool: Vec<(Lot, f32)> = LOTS
            .into_iter()
            .filter(|l| l.sort() == sort && !self.under(*l) && !(*l == Gate && self.story.rift.is_some()))
            .map(|l| (l, if self.fate.seen & l.bit() == 0 { 5.0 } else { 1.0 } * if lying & l.bit() != 0 { 0.1 } else { 1.0 }))
            .collect();
        let mut x = self.rng.f() * pool.iter().map(|p| p.1).sum::<f32>();
        for (l, w) in &pool {
            x -= w;
            if x <= 0.0 {
                return *l;
            }
        }
        pool.last().map_or(Refund, |p| p.0)
    }

    /// Whether the Desk delivers here and now.
    fn delivers(&self) -> bool {
        self.story.beat > Beat::Guild && !matches!(self.story.beat, Beat::Ask | Beat::Strike | Beat::End | Beat::Dawn) && !in_crypt(self.hero.pos)
    }

    /// Which of them are within reach, for the key that uses things.
    pub fn parcels_near(&self) -> impl Iterator<Item = (Use, Vec3)> + '_ {
        let busy = self.fate.spin.is_some() || self.fate.event().is_some();
        self.fate.parcels.iter().enumerate().filter(move |(_, p)| !busy && p.lies()).map(|(i, p)| (Use::Parcel(i), p.pos))
    }

    pub fn look_at_parcel(&mut self, i: usize) {
        let Some(p) = self.fate.parcels.get(i) else { return };
        let (at, lot, shaken) = (p.pos, p.lot, p.shaken);
        // Whatever cannot be had twice has been swapped by the time he bends down.
        let taken = self.under(lot) || (lot.sort() == Sort::Curse && self.fate.curses() >= 2) || (lot == Gate && self.story.rift.is_some());
        if taken {
            let sort = shaken.then_some(lot.sort()).filter(|s| *s != Sort::Curse || self.fate.curses() < 2);
            self.fate.parcels[i].lot = self.draw_lot(sort);
        }
        self.hero.yaw = dir_yaw(flat(at - self.hero.pos));
        self.fate.at = Some(i);
        self.begin_talk("parcel", None);
    }

    /// The one that is being talked about.
    pub fn parcel_at(&self) -> Option<Vec3> {
        self.fate.at.and_then(|i| self.fate.parcels.get(i)).map(|p| p.pos + Vec3::Y * 0.25)
    }

    /// Both of them and the parcel, as seen from beyond it. While one of them is thinking, closer.
    pub fn parcel_stand(&self, t: &super::talk::Talk) -> Option<(Vec3, super::cam::Stand)> {
        let p = self.parcel_at()?;
        let h = self.hero.pos + Vec3::Y * 1.45 * self.hero.body.size;
        let d = flat(p - h).normalize_or(yaw_dir(self.hero.yaw));
        let r = Vec3::new(-d.z, 0.0, d.x) * t.side;
        let near = !t.cuts.is_multiple_of(2);
        let (eye, look, fov) = if near {
            (p + d * 1.70 + r * 1.25 + Vec3::Y * 0.42, h.lerp(p, 0.68), 0.92)
        } else {
            (p + d * 1.15 + r * 2.5 + Vec3::Y * 1.05, h.lerp(p, 0.68), 0.88)
        };
        let g = self.world.floor(eye + Vec3::Y);
        let eye = Vec3::new(eye.x, eye.y.max(g + 0.35), eye.z);
        Some((p + Vec3::Y * 0.4, super::cam::Stand { eye, look, fov, ease: 0.0 }))
    }

    /// What a parcel sounds like, for the script.
    pub fn parcel_is(&self, what: &str) -> bool {
        let Some(p) = self.fate.at.and_then(|i| self.fate.parcels.get(i)) else { return false };
        match what {
            "shaken" => p.shaken,
            "cat" => p.cat,
            "growls" => p.lot.sort() == Sort::Curse,
            // It would hum, wouldn't it.
            "hums" => p.lot.sort() == Sort::Gift || p.lot == Mimic,
            "rattles" => p.lot.sort() == Sort::Event && p.lot != Mimic,
            _ => false,
        }
    }

    /// What the script does with it.
    pub fn parcel(&mut self, what: &str) {
        let Some(i) = self.fate.at else { return };
        let Some(p) = self.fate.parcels.get_mut(i) else { return };
        match what {
            "shake" => {
                p.shaken = true;
                p.t = 0.0;
                let at = p.pos + Vec3::Y * 0.4;
                self.fx.sound(if self.parcel_is("growls") { "parcel_growl" } else if self.parcel_is("hums") { "parcel_hum" } else { "parcel_rattle" }, at, 1.0);
                self.hero.go(Act::Do(Move::Pick), 0.15);
                if let Some(t) = &mut self.talk {
                    t.wait = 1.25;
                }
            }
            "open" => {
                self.end_talk();
                self.open_parcel(i);
            }
            _ => {
                self.fate.at = None;
                self.end_talk();
            }
        }
    }

    pub fn open_parcel(&mut self, i: usize) {
        let Some(p) = self.fate.parcels.get_mut(i) else { return };
        (p.open, p.t, p.fall) = (true, 0.0, 1.0);
        let (at, lot, cat) = (p.pos, p.lot, p.cat);
        self.fate.at = None;
        self.fate.opened += 1;
        self.fate.spin = Some((0.0, lot, at));
        self.story.set("parcels");
        if cat {
            self.story.set("cats");
        }
        self.hero.yaw = dir_yaw(flat(at - self.hero.pos));
        if matches!(self.hero.act, Act::Free | Act::Guard) {
            self.hero.go(Act::Do(Move::Pick), 0.12);
        }
        let c = lot.sort().color();
        self.fx.sound("parcel_open", at, 1.0);
        self.fx.pillar(at, c * 0.7, 0.55, 9.0, SPIN + 0.5);
        self.fx.runes(at + Vec3::Y * 0.6, c, 18, 0.9);
        self.fx.flakes(at + Vec3::Y * 0.6, Vec3::Y, Vec3::new(1.3, 1.0, 0.7), 16, 4.0, 0.06);
        self.fx.ring(at + Vec3::Y * 0.3, c * 0.5, 0.3, 2.6, 0.6);
        // What runs past before it stops at the right one.
        let slip = |l: Lot| super::json::object(|j| { j.str("k", l.key()).str("t", l.slip().name).str("s", l.sort().key()); });
        let mut row: Vec<Lot> = vec![];
        while row.len() < 11 {
            let l = LOTS[self.rng.below(LOTS.len())];
            if l != lot && !row.iter().rev().take(5).any(|x| *x == l) {
                row.push(l);
            }
        }
        row.push(lot);
        let row: Vec<String> = row.into_iter().map(slip).collect();
        let n = self.fate.opened;
        self.emit(|j| {
            j.str("e", "fate").str("k", "spin").str("lot", lot.key()).str("t", lot.slip().name).str("s", lot.sort().key()).num("secs", SPIN).yes("cat", cat).int("n", n).list("row", &row);
        });
        if self.fate.opened == 1 {
            self.title("Signed For It");
        }
    }

    /// The first one comes by itself, a short walk out of the village. The others lie about.
    fn step_parcels(&mut self, dt: f32) {
        self.fate.asked = (self.fate.asked - dt).max(0.0);
        for i in 0..self.fate.parcels.len() {
            let p = &mut self.fate.parcels[i];
            if p.fall < 1.0 {
                p.fall += dt / 6.0;
                if p.fall >= 1.0 {
                    p.fall = 1.0;
                    let at = p.pos;
                    self.landed(at);
                }
            }
        }
        // What came out of it takes over, and the box is gone.
        if let Some((t, lot, at)) = &mut self.fate.spin {
            *t += dt;
            if *t >= SPIN {
                let (lot, at) = (*lot, *at);
                self.fate.spin = None;
                self.begin_lot(lot, at);
            }
        }
        let gone: Vec<Vec3> = self.fate.parcels.iter().filter(|p| p.open && p.t > SPIN + 1.2).map(|p| p.pos).collect();
        for p in gone {
            self.fx.motes(p + Vec3::Y * 0.3, SYSTEM * 0.6, 14, 0.4, 1.0);
        }
        let hero = self.hero.pos;
        self.fate.parcels.retain(|p| !(p.open && p.t > SPIN + 1.2));
        if !self.delivers() {
            return;
        }
        if !self.story.has("dropped") {
            if self.danger() || xz(hero).distance(place::VILLAGE) < 66.0 || self.fate.event().is_some() {
                self.fate.calm = 0.0;
                return;
            }
            self.fate.calm += dt;
            if self.fate.calm > 7.0 {
                self.fate.calm = 4.0;
                let yaw = if self.hero.speed > 1.0 { self.hero.yaw } else { self.cam.yaw };
                if let Some(p) = self.clearing(13.0, 18.0, 1.6, Some(yaw)) {
                    self.story.set("dropped");
                    self.send(p, 0.0);
                    self.say("Something's coming down. Ahead of us, on an umbrella. ...That's not a bird.");
                    self.fx.ui("incoming");
                }
            }
            return;
        }
        // The first one lies there until somebody has had a look at it.
        if !self.story.has("parcels") {
            if self.fate.parcels.is_empty() {
                self.fate.calm += dt;
                if self.fate.calm > 12.0 && !self.danger() {
                    self.fate.calm = 0.0;
                    if let Some(p) = self.clearing(13.0, 18.0, 1.6, Some(self.cam.yaw)) {
                        self.send(p, 0.0);
                    }
                }
            }
            return;
        }
        if self.fate.refill <= 0.0 {
            // After the first, and after every load, the valley is full of them already.
            self.fate.refill = 45.0;
            for _ in 0..40 {
                if self.fate.parcels.len() >= LYING - 1 {
                    break;
                }
                let p = *self.rng.pick(&self.fate.spots);
                if p.distance(hero) > 45.0 && self.free_spot(p) {
                    self.send(p, 1.0);
                }
            }
            return;
        }
        self.fate.refill -= dt;
        if self.fate.refill <= 0.0 {
            self.fate.refill = 95.0;
            if self.fate.parcels.len() < LYING {
                // Close enough to be seen coming down, if there is a place for it.
                let mut near: Vec<Vec3> = self.fate.spots.iter().copied().filter(|p| (55.0..170.0).contains(&p.distance(hero)) && self.free_spot(*p)).collect();
                if near.is_empty() {
                    near = self.fate.spots.iter().copied().filter(|p| p.distance(hero) > 55.0 && self.free_spot(*p)).collect();
                }
                if !near.is_empty() {
                    let p = *self.rng.pick(&near);
                    self.send(p, 0.0);
                }
            }
        }
    }

    fn free_spot(&self, p: Vec3) -> bool {
        self.fate.parcels.iter().all(|q| q.pos.distance(p) > 20.0) && self.nests.iter().all(|n| flat(n.pos - p).length() > n.r + 9.0)
    }

    fn landed(&mut self, at: Vec3) {
        let d = at.distance(self.hero.pos);
        self.fx.sound("thud", at, 0.8);
        self.kick_dust(at, 9, 0.30, 1.8);
        self.fx.ring(at + Vec3::Y * 0.1, SYSTEM * 0.4, 0.3, 2.2, 0.5);
        self.fx.leaves(at + Vec3::Y * 0.8, 6, 0.8);
        if d < 180.0 {
            self.toast("parcel", "A parcel has come down", "Reincarnation Desk, returns");
            self.fx.ui("parcel");
        }
    }

    /// Somebody asked for it. Says whether one is on its way.
    pub fn order_parcel(&mut self, sort: Option<Sort>) -> bool {
        let ok = self.delivers() && self.fate.asked <= 0.0 && self.fate.event().is_none() && xz(self.hero.pos).distance(place::VILLAGE) > 62.0 && !self.danger();
        if !ok {
            return false;
        }
        let Some(p) = self.clearing(5.0, 9.0, 1.4, Some(self.cam.yaw)) else { return false };
        self.story.set("dropped");
        self.fate.asked = 150.0;
        self.send(p, 0.45);
        if let Some(s) = sort {
            let lot = self.draw_lot(Some(s));
            let q = self.fate.parcels.last_mut().unwrap();
            (q.lot, q.shaken, q.cat) = (lot, true, false);
        }
        self.fx.ui("incoming");
        true
    }

    // ------------------------------------------------------------ It begins

    pub fn begin_lot(&mut self, lot: Lot, at: Vec3) {
        let s = lot.slip();
        let lvl = self.sheet.lvl;
        self.fate.seen |= lot.bit();
        let mut a = Active::of(lot);
        let hero = self.hero.pos;
        let me = self.hero.chest();
        let ahead = yaw_dir(self.hero.yaw);
        match lot {
            Head => a.of = (0.4 * xp_for(lvl) as f32).max(60.0).round(),
            Tiny | Lead | Feather => {
                self.fx.motes(me, Sort::Curse.color(), 30, 0.7, 1.0);
            }
            Wanted => a.x = 3.5,
            Hiccups => a.x = 2.0,
            Stars => a.x = 1.0,
            Lunch => {
                self.rest();
                self.fx.pillar(hero, Vec3::new(2.6, 0.7, 0.5), 0.7, 3.4, 1.0);
                self.fx.ui("heal");
                self.gain(Item::Potion, 3);
            }
            Refund => {
                self.sheet.gold += 80 + 40 * lvl;
                let n = 80 + 40 * lvl;
                self.emit(|j| {
                    j.str("e", "gold").int("n", n);
                });
                self.fx.motes(me, Vec3::new(3.0, 1.9, 0.5), 40, 0.8, 1.6);
            }
            Umbrella => self.fate.brolly = (at + Vec3::Y * 0.8, Vec3::ZERO, 9.0),
            Golden => {
                let away = flat(at - hero).normalize_or(ahead);
                let k = self.spawn(Breed::Golden, lvl, at, dir_yaw(away), FATE);
                self.foes[k].calm = true;
                self.foes[k].aware = true;
                a.ids.push(self.foes[k].id);
                self.fx.droplets(at + Vec3::Y * 0.4, Vec3::new(1.0, 0.8, 0.2), 30, 5.0, 0.05, at.y);
            }
            Gate => {
                self.story.rift = Some(Rift { pos: at, lvl: (lvl + 1).max(3), wave: 0, t: 0.0 });
                self.fx.blast(Elem::Shade, at + Vec3::Y * 1.6, 2.5);
                self.rift_wave(at, (lvl + 1).max(3), 1);
            }
            Parade => a.pts = self.parade_road(),
            Double => {
                let p = self.clearing(5.5, 7.5, 0.6, Some(self.cam.yaw)).unwrap_or(at);
                let gear = WEAPONS[self.sheet.weapon].gear;
                let k = self.spawn(Breed::Double, lvl.max(2), p, dir_yaw(flat(hero - p)), FATE);
                let f = &mut self.foes[k];
                if let Body::Man(h) = &mut f.body {
                    h.gear = Some(gear);
                }
                f.begin();
                f.wait(1.6);
                a.ids.push(f.id);
                self.fx.blast(Elem::Shade, p + Vec3::Y, 1.8);
                self.fx.whirl(p, Elem::Shade.color(), 40, 1.2, 1.2);
                self.arena = Some((p.lerp(hero, 0.5), 17.0));
                self.fx.ui("rift");
            }
            Rain => a.x = 1.2,
            Race => a.pts = self.race_track(at),
            Mimic => {
                self.fate.parcels.retain(|p| p.pos.distance(at) > 0.1);
                let k = self.spawn(Breed::Mimic, lvl.max(2), at, dir_yaw(flat(hero - at)), FATE);
                let f = &mut self.foes[k];
                f.begin();
                a.ids.push(f.id);
                self.fx.sound("mimic", at, 1.0);
                self.fx.jolt(0.2);
            }
            Bailiff => {
                let p = self.clearing(7.0, 10.0, 1.2, Some(self.cam.yaw)).unwrap_or(at);
                let k = self.spawn(Breed::Bailiff, lvl.max(3), p, dir_yaw(flat(hero - p)), FATE);
                let f = &mut self.foes[k];
                f.begin();
                f.wait(2.4);
                a.ids.push(f.id);
                self.fx.pillar(p, Vec3::new(3.0, 0.25, 0.2), 1.2, 10.0, 1.4);
                self.fx.mark(mark::CRACKS, p, 3.0, Vec3::new(1.8, 0.25, 0.2), 4.0, true);
                self.fx.sound("stamp", p, 1.0);
                self.fx.jolt(0.5);
                self.arena = Some((p.lerp(hero, 0.5), 19.0));
            }
            Night => {
                a.pts = vec![hero, hero];
                self.fx.ui("night");
            }
            _ => {}
        }
        self.fx.ui(match s.sort {
            Sort::Curse => "cursed",
            Sort::Gift => "gifted",
            Sort::Event => "eventful",
        });
        let of = a.of;
        self.emit(|j| {
            j.str("e", "fate").str("k", "on").str("lot", s.key).str("t", s.name).str("s", s.sort.key()).str("what", s.what).str("but", s.but).str("out", s.out).str("why", s.why).num("secs", s.secs).num("of", of);
        });
        let talks = lot == Survey;
        if s.secs > 0.0 || s.of > 0.0 {
            self.fate.begin(a);
        }
        if talks {
            self.begin_talk("survey", None);
        } else if !s.say.is_empty() {
            self.say(s.say);
        }
    }

    /// Whoever let them pass sees all of them: along a road if there is one, or else straight on.
    fn parade_road(&mut self) -> Vec<Vec3> {
        let me = xz(self.hero.pos);
        let near = |r: &Vec<Vec2>| r.iter().map(|p| p.distance(me)).fold(f32::MAX, f32::min);
        let road = self.fate.roads.iter().min_by(|a, b| near(a).total_cmp(&near(b))).cloned().unwrap_or_default();
        if near(&road) < 22.0 {
            let i = (0..road.len()).min_by(|a, b| road[*a].distance(me).total_cmp(&road[*b].distance(me))).unwrap();
            // Out of the corner of the eye and across the picture.
            let far = |step: isize, want: f32| {
                let (mut k, mut d) = (i as isize, 0.0);
                while d < want && (0..road.len() as isize).contains(&(k + step)) {
                    d += road[k as usize].distance(road[(k + step) as usize]);
                    k += step;
                }
                (k as usize, d)
            };
            let side = |p: Vec2| (p - me).dot(xz(yaw_dir(self.cam.yaw - PI * 0.5)));
            // From the left to the right, and out of sight only just.
            let back = if side(road[far(-1, 12.0).0]) > side(road[far(1, 12.0).0]) { 1 } else { -1 };
            let ((a, da), (b, db)) = (far(back, 13.0), far(-back, 26.0));
            if da > 8.0 && db > 14.0 {
                let mut pts: Vec<Vec3> = road[a.min(b)..=a.max(b)].iter().map(|q| self.world.terrain.at(*q)).collect();
                if a > b {
                    pts.reverse();
                }
                return pts;
            }
        }
        // Across the meadow, then.
        let f = self.cam.yaw;
        let (a, b) = (self.clearing(20.0, 26.0, 0.8, Some(f + 1.15)), self.clearing(20.0, 26.0, 0.8, Some(f - 1.15)));
        match (a, b) {
            (Some(a), Some(b)) if a.distance(b) > 14.0 => {
                let p = self.nav.path(&self.world, a, b);
                if length(&p) > 10.0 { p } else { vec![a, b] }
            }
            _ => {
                let p = self.hero.pos;
                let (d, r) = (yaw_dir(f) * 5.0, yaw_dir(f - PI * 0.5) * 16.0);
                vec![self.world.terrain.at(xz(p + d - r)), self.world.terrain.at(xz(p + d + r))]
            }
        }
    }

    /// Ten places in a row, each to be seen from the last one.
    fn race_track(&mut self, at: Vec3) -> Vec<Vec3> {
        let mut best: Vec<Vec3> = vec![];
        for _ in 0..12 {
            let mut p = at;
            let mut yaw = self.cam.yaw + self.rng.range(-0.8, 0.8);
            let mut out = vec![];
            while out.len() < 10 {
                let next = (0..14).find_map(|k| {
                    let y = yaw + self.rng.range(-0.55, 0.55) * (1.0 + 0.25 * k as f32);
                    let q = p + yaw_dir(y) * self.rng.range(8.5, 11.0);
                    let ok = open(&self.world, xz(q), 0.7) && xz(q).distance(place::VILLAGE) > 58.0;
                    let q = self.world.terrain.at(xz(q));
                    (ok && self.world.clear(p + Vec3::Y * 0.9, q + Vec3::Y * 0.9, 0.35) > 0.98).then_some((q, y))
                });
                let Some((q, y)) = next else { break };
                out.push(q);
                (p, yaw) = (q, y);
            }
            if out.len() > best.len() {
                best = out;
            }
            if best.len() == 10 {
                break;
            }
        }
        // In a corner of the world they go round in a circle.
        while best.len() < 10 {
            let k = best.len() as f32;
            let q = self.hero.pos + yaw_dir(k * 1.9) * 7.0;
            best.push(self.world.terrain.at(xz(q)));
        }
        best
    }

    // ------------------------------------------------------------ It goes on

    pub fn step_fate(&mut self, dt: f32) {
        self.fate.ink = saturate(self.fate.ink + dt * if self.under(Ink) { 1.4 } else { -1.4 });
        self.float_umbrella(dt);
        for p in &mut self.fate.parcels {
            p.t += dt;
        }
        if self.quiet() || self.hero.act == Act::Dead {
            return;
        }
        // Nobody is bending over one any more.
        self.fate.at = None;
        if in_crypt(self.hero.pos) && self.fate.event().is_some_and(|a| a.lot != Gate) {
            let lot = self.fate.event().unwrap().lot;
            self.finish(lot, End::Void);
        }
        self.step_parcels(dt);
        for (lot, by) in std::mem::take(&mut self.fate.tally) {
            if let Some(a) = self.fate.on.iter_mut().find(|a| a.lot == lot) {
                a.n += by;
            }
        }
        let mut on = std::mem::take(&mut self.fate.on);
        let mut ends = vec![];
        for a in &mut on {
            a.t += dt;
            a.left -= dt;
            let end = self.step_lot(a, dt).or((a.of > 0.0 && a.n >= a.of).then_some(End::Won)).or((a.left <= 0.0).then_some(End::Over));
            ends.extend(end.map(|e| (a.lot, e)));
        }
        on.append(&mut self.fate.on);
        self.fate.on = on;
        for (lot, e) in ends {
            self.finish(lot, e);
        }
    }

    fn foe(&self, id: u32) -> Option<usize> {
        self.foes.iter().position(|f| f.id == id && f.alive())
    }

    /// One of them, for one step. Says whether it is over.
    fn step_lot(&mut self, a: &mut Active, dt: f32) -> Option<End> {
        let hero = self.hero.pos;
        match a.lot {
            Lead if self.hero.ground && self.hero.speed > 0.4 => a.n += self.hero.speed * dt,
            Loud => a.n += dt,
            Wanted => {
                a.ids.retain(|id| self.foes.iter().any(|f| f.id == *id && f.alive()));
                if a.x > 0.0 {
                    let out = xz(hero).distance(place::VILLAGE) > 66.0 && !in_crypt(hero) && self.fate.spin.is_none();
                    a.x -= if out { dt } else { 0.0 };
                    if a.x <= 0.0 {
                        a.ids = self.search_party();
                        if a.ids.is_empty() {
                            a.x = 1.5;
                        }
                    }
                } else if a.ids.is_empty() {
                    a.n += 1.0;
                    a.x = 11.0;
                }
            }
            Hiccups => {
                a.x -= dt;
                if a.x <= 0.0 && matches!(self.hero.act, Act::Free | Act::Guard | Act::Swing(_) | Act::Heavy) {
                    a.x = self.rng.range(3.4, 6.8);
                    self.hic();
                }
            }
            Stars => {
                a.x -= dt;
                if a.x <= 0.0 {
                    a.x = 0.5;
                    let near = self.foes.iter().filter(|f| f.hostile() && f.aware && !f.calm && f.pos.distance(hero) < 22.0).min_by(|p, q| p.pos.distance(hero).total_cmp(&q.pos.distance(hero)));
                    if let Some(f) = near {
                        let (pos, r) = (f.pos, f.radius());
                        a.x = 2.4;
                        let dmg = self.sheet.magic() * 1.5;
                        self.fx.mark(mark::SPELL, pos, 1.7 + r, Vec3::new(1.4, 0.9, 0.3), 0.7, true);
                        self.falls.push(Fall { pos, r: 1.6 + r, t: 0.0, wait: 0.55, dmg, elem: Elem::Light, foe: false, leech: false, sky: true });
                    }
                }
            }
            Golden => {
                let Some(i) = self.foe(a.ids[0]) else { return Some(End::Won) };
                self.run_away(i, a, dt);
            }
            Gate => {
                let Some(r) = &self.story.rift else { return Some(if a.n >= 2.0 { End::Won } else { End::Over }) };
                a.n = r.wave.saturating_sub(1) as f32;
            }
            Parade => return self.march(a, dt),
            Double => {
                let Some(i) = self.foe(a.ids[0]) else { return Some(End::Won) };
                // It does what he does, down to getting its breath back.
                let f = &mut self.foes[i];
                f.home = f.pos;
            }
            Mimic => {
                let Some(i) = self.foe(a.ids[0]) else { return Some(End::Won) };
                if self.foes[i].pos.distance(hero) > 52.0 {
                    return Some(End::Over);
                }
            }
            Bailiff => {
                if self.foe(a.ids[0]).is_none() || a.left <= 0.0 {
                    return Some(End::Won);
                }
            }
            Rain => self.stars_fall(a, dt),
            Race => {
                let next = a.pts[(a.n as usize).min(a.pts.len() - 1)];
                if flat(next - hero).length() < 1.9 && (next.y - hero.y).abs() < 3.0 {
                    a.n += 1.0;
                    a.x = 0.0;
                    let p = next + Vec3::Y * 1.1;
                    self.fx.ring(p, Vec3::new(2.6, 1.9, 0.6), 0.2, 1.8, 0.35);
                    self.fx.motes(p, Vec3::new(3.0, 2.0, 0.6), 22, 0.5, 1.4);
                    self.fx.sound_at("light", p, 0.9, 1.0 + 0.09 * a.n);
                    self.hero.sp = self.sheet.max_sp();
                }
            }
            Night => return self.short_night(a, dt),
            _ => {}
        }
        None
    }

    /// Everybody jumps, himself most of all.
    fn hic(&mut self) {
        let p = self.hero.chest();
        self.fx.pop(p + Vec3::Y * 0.85, "HIC!", "shout");
        self.fx.sound_at("hic", p, 0.9, self.rng.range(0.9, 1.15));
        self.fx.ring(p, Vec3::new(1.2, 1.7, 0.9), 0.2, 2.4, 0.32);
        if self.hero.ground && matches!(self.hero.act, Act::Free | Act::Guard) {
            self.hero.go(Act::Free, 0.05);
            self.hero.vel.y = 2.7;
            self.hero.ground = false;
        }
        let dmg = self.sheet.magic() * 0.9;
        self.burst(p, 2.6, dmg, Elem::Wind, 24.0, 5.0, false);
        self.fx.jolt(0.12);
    }

    /// Two or three with a poster.
    fn search_party(&mut self) -> Vec<u32> {
        let Some(p) = self.clearing(15.0, 21.0, 1.6, Some(self.cam.yaw)) else { return vec![] };
        let lvl = self.sheet.lvl.max(3);
        let n = 2 + (self.sheet.lvl > 6) as usize;
        let yaw = dir_yaw(flat(self.hero.pos - p));
        let mut ids = vec![];
        for k in 0..n {
            let side = yaw_dir(yaw - PI * 0.5) * (k as f32 - 0.5 * (n - 1) as f32) * 1.7;
            let i = self.spawn(if k == 1 { Breed::Prodder } else { Breed::Cutter }, lvl.saturating_sub(1), p + side, yaw, FATE);
            let f = &mut self.foes[i];
            f.aware = true;
            f.set(State::Notice);
            ids.push(f.id);
        }
        let head = p + Vec3::Y * 2.0;
        self.fx.pop(head, *self.rng.pick(&["That's the one!", "It's the cart thief!", "Get the reward!", "Same nose!"]), "shout");
        self.fx.sound("cackle", head, 1.0);
        ids
    }

    /// Away from whoever is after it, and around whatever stands in the way.
    fn run_away(&mut self, i: usize, a: &mut Active, dt: f32) {
        a.x -= dt;
        let (p, hero) = (self.foes[i].pos, self.hero.pos);
        let d = flat(p - hero);
        // Money leaves a trail.
        if self.fx.rng.chance(dt * 9.0) {
            let r = self.fx.rng.unit3() * 0.35;
            self.fx.puff(Puff::new(part::GLINT, p + Vec3::Y * 0.4 + r, Vec3::new(3.0, 2.0, 0.5), 0.20, 0.7).grow(0.02));
        }
        if a.x > 0.0 && flat(self.foes[i].goal - p).length() > 1.5 {
            return;
        }
        a.x = 0.45;
        let away = dir_yaw(d.normalize_or(Vec3::Z));
        let mut best = (f32::MIN, p);
        for k in 0..13 {
            let y = away + (k as f32 - 6.0) * 0.26;
            let q = p + yaw_dir(y) * 7.0;
            let g = self.world.terrain.at(xz(q));
            let free = self.world.clear(p + Vec3::Y * 0.5, g + Vec3::Y * 0.5, 0.45);
            let dry = if g.y > 0.5 { 0.0 } else { -4.0 };
            let steep = -3.0 * (0.85 - self.world.terrain.normal(q.x, q.z).y).max(0.0) * 4.0;
            let town = -(1.0 - smoothstep(50.0, 72.0, xz(q).distance(place::VILLAGE))) * 3.0;
            let score = free * 3.0 + dry + steep + town - 0.35 * (y - away).abs() + self.rng.f() * 0.5;
            if score > best.0 {
                best = (score, g);
            }
        }
        let f = &mut self.foes[i];
        f.goal = best.1;
        // It gets its breath back while nobody is near.
        f.haste = if d.length() < 9.0 { 1.12 } else if d.length() < 18.0 { 0.92 } else { 0.55 };
    }

    /// Slimes in step.
    fn march(&mut self, a: &mut Active, dt: f32) -> Option<End> {
        const ROW: [(Breed, f32); 10] = [
            (Breed::Moss, 1.35),
            (Breed::Slime, 1.0),
            (Breed::Slime, 1.0),
            (Breed::Cinder, 1.1),
            (Breed::Slime, 0.95),
            (Breed::Moss, 1.2),
            (Breed::Slime, 1.0),
            (Breed::Cinder, 1.05),
            (Breed::Slime, 0.9),
            (Breed::Slime, 0.52),
        ];
        const GAP: f32 = 1.75;
        const SPEED: f32 = 2.0;
        let len = length(&a.pts);
        let way = a.t * SPEED;
        // One after the other they come round the corner.
        while a.ids.len() < ROW.len() && way > a.ids.len() as f32 * GAP {
            let (breed, size) = ROW[a.ids.len()];
            let (p, q) = (along(&a.pts, 0.0), along(&a.pts, 1.0));
            let i = self.spawn(breed, self.sheet.lvl.max(2) / 2 + 1, p, dir_yaw(flat(q - p)), PARADE);
            let f = &mut self.foes[i];
            f.calm = true;
            f.haste = SPEED / f.info().walk * 1.35;
            if let (crate::beast::Kind::Slime(g), true) = (f.info().kind, size != 1.0) {
                f.body = Body::Gel(Blob::new(g, size));
            }
            a.ids.push(f.id);
            self.fx.motes(p + Vec3::Y * 0.4, SYSTEM * 0.5, 12, 0.5, 1.0);
        }
        let mut left = 0;
        let mut angry = false;
        let step = a.ids.first().and_then(|id| self.foes.iter().find(|f| f.id == *id)).map_or(0.0, |f| f.phase);
        for (k, id) in a.ids.iter().enumerate() {
            let Some(i) = self.foes.iter().position(|f| f.id == *id) else { continue };
            let f = &mut self.foes[i];
            angry |= !f.calm || !f.alive();
            let at = way - k as f32 * GAP;
            if at > len + 1.0 {
                // Round the next corner, and gone.
                f.gone = 1.0;
                let p = f.pos;
                self.fx.motes(p + Vec3::Y * 0.4, SYSTEM * 0.5, 12, 0.5, 1.0);
                continue;
            }
            left += 1;
            f.goal = along(&a.pts, at + 0.9);
            // All of them hop when the first one hops.
            if f.phase < 0.40 && step < 0.42 {
                f.phase = damp(f.phase, step, 6.0, dt);
            }
        }
        if angry {
            for f in self.foes.iter_mut().filter(|f| f.nest == PARADE && f.alive()) {
                f.calm = false;
                f.aware = true;
                if f.state != State::Flinch {
                    f.set(State::Notice);
                }
            }
            return Some(End::Over);
        }
        // Somebody at the front throws confetti.
        if let Some(i) = a.ids.first().and_then(|id| self.foe(*id)) {
            if self.fx.rng.chance(0.06) {
                let p = self.foes[i].head() + Vec3::Y * 0.3;
                let c = [Vec3::new(2.4, 0.5, 0.4), Vec3::new(0.4, 1.3, 2.6), Vec3::new(2.4, 1.8, 0.4), Vec3::new(0.6, 2.0, 0.6)][self.fx.rng.below(4)];
                self.fx.flakes(p, Vec3::Y, c * 0.6, 3, 2.4, 0.05);
            }
        }
        if a.x <= 0.0 {
            a.x = 2.0;
            if let Some(i) = a.ids.get(a.ids.len() / 2).and_then(|id| self.foe(*id)) {
                let p = self.foes[i].pos;
                self.fx.sound("parade", p + Vec3::Y, 1.0);
            }
        }
        a.x -= dt;
        (a.ids.len() == ROW.len() && left == 0).then_some(End::Won)
    }

    fn stars_fall(&mut self, a: &mut Active, dt: f32) {
        let hero = self.hero.pos;
        a.x -= dt;
        if a.x <= 0.0 && a.left > 2.5 {
            a.x = self.rng.range(0.42, 0.72);
            let lead = flat(self.hero.vel) * 0.8;
            let o = if self.rng.chance(0.3) { lead } else { scatter(&mut self.rng, 8.5) + lead * 0.5 };
            let q = hero + o;
            let q = Vec3::new(q.x, self.world.floor(q + Vec3::Y * 2.0), q.z);
            let wait = 1.35;
            let dmg = self.sheet.max_hp() * 0.13;
            self.falls.push(Fall { pos: q, r: 1.6, t: 0.0, wait, dmg, elem: Elem::Light, foe: true, leech: false, sky: true });
            a.due.push((q, wait));
        }
        for d in &mut a.due {
            d.1 -= dt;
        }
        let down: Vec<Vec3> = a.due.iter().filter(|d| d.1 <= 0.0).map(|d| d.0).collect();
        a.due.retain(|d| d.1 > 0.0);
        for p in down {
            if self.rng.chance(0.62) && open(&self.world, xz(p), 0.3) {
                a.pts.push(p);
            }
        }
        let pay = 6 + 2 * self.sheet.lvl;
        let mut got = 0;
        a.pts.retain(|p| {
            let near = flat(*p - hero).length() < 1.35 && (p.y - hero.y).abs() < 2.0;
            got += near as u32;
            !near
        });
        for _ in 0..got {
            a.n += 1.0;
            let p = hero + Vec3::Y * 0.9;
            self.fx.glint(p, Vec3::new(3.0, 2.4, 1.2), 0.9, 0.3);
            self.fx.sound_at("light", p, 0.8, 1.0 + 0.07 * a.n);
            self.gain_gold(pay);
        }
    }

    /// Dark all round, and one light that does not wait for anybody.
    fn short_night(&mut self, a: &mut Active, dt: f32) -> Option<End> {
        let hero = self.hero.pos;
        let (at, r) = a.lamp();
        if flat(a.pts[1] - at).length() < 0.6 {
            // On to the next place that is not in the way of anything.
            let y = self.rng.range(-PI, PI);
            let next = (0..12).map(|k| at + yaw_dir(y + k as f32 * 0.9) * self.rng.range(6.0, 10.0)).find(|q| open(&self.world, xz(*q), 0.8));
            a.pts[1] = next.map_or(at, |q| self.world.terrain.at(xz(q)));
        }
        let d = flat(a.pts[1] - at);
        let v = 1.75 * smoothstep(2.5, 5.0, a.t);
        let q = at + d.normalize_or_zero() * (v * dt).min(d.length());
        a.pts[0] = Vec3::new(q.x, damp(at.y, self.world.floor(q + Vec3::Y), 6.0, dt), q.z);
        let deep = a.t > 3.4 && a.left > 4.4;
        if deep && flat(hero - at).length() > r + 0.3 {
            a.x += dt;
            if a.x > 0.55 {
                a.x = 0.0;
                let bite = self.sheet.max_hp() * 0.055;
                self.bite(bite);
                let p = self.hero.chest();
                self.fx.flakes(p, Vec3::Y, Elem::Shade.color(), 12, 3.0, 0.07);
                self.fx.sound("snap", p, 0.6);
                self.say_once("dark bites", 20.0, "The dark's biting! Back into the circle!");
            }
        }
        // Something comes to look at the light.
        a.due.retain_mut(|x| {
            x.1 -= dt;
            x.1 > 0.0
        });
        a.ids.retain(|id| self.foes.iter().any(|f| f.id == *id && f.alive()));
        if deep && a.due.is_empty() && a.ids.len() < 3 && a.left > 11.0 {
            a.due.push((hero, 7.5));
            if let Some(p) = self.clearing(12.0, 17.0, 0.9, None) {
                let i = self.spawn(Breed::Wolf, self.sheet.lvl.saturating_sub(1).max(1), p, dir_yaw(flat(hero - p)), FATE);
                let f = &mut self.foes[i];
                f.begin();
                a.ids.push(f.id);
                self.fx.sound("growl", p, 1.0);
            }
        }
        (a.left <= 0.0).then_some(End::Won)
    }

    fn float_umbrella(&mut self, dt: f32) {
        if !self.under(Umbrella) {
            return;
        }
        let h = &self.hero;
        let b = &mut self.fate.brolly;
        b.2 += dt;
        let (f, r) = (yaw_dir(h.yaw), yaw_dir(h.yaw - PI * 0.5));
        let rest = h.pos - f * 0.42 + r * 0.62 + Vec3::Y * (1.30 + 0.06 * (self.time * 1.7).sin());
        let guard = h.pos + b.1 * 0.62 + Vec3::Y * 1.05;
        let k = smoothstep(0.55, 0.25, b.2);
        b.0 = damp3(b.0, rest.lerp(guard, k), lerp(7.0, 30.0, k), dt);
    }

    // ------------------------------------------------------------ It is over

    fn finish(&mut self, lot: Lot, end: End) {
        let Some(k) = self.fate.on.iter().position(|a| a.lot == lot) else { return };
        let a = self.fate.on.remove(k);
        self.fate.mask &= !lot.bit();
        let s = lot.slip();
        let lvl = self.sheet.lvl;
        let me = self.hero.chest();
        // Whoever came out of it goes back into it.
        let goes = |f: &super::foe::Foe| a.ids.contains(&f.id) && f.alive() && (end == End::Void || (f.nest == FATE && lot != Wanted));
        for p in self.foes.iter().filter(|f| goes(f)).map(|f| f.center()).collect::<Vec<_>>() {
            self.fx.motes(p, SYSTEM, 40, 0.9, 1.4);
            self.fx.ring(p, SYSTEM * 0.5, 0.3, 2.0, 0.5);
        }
        self.foes.retain(|f| !goes(f));
        if matches!(lot, Double | Bailiff) {
            self.arena = None;
        }
        self.emit(|j| {
            j.str("e", "fate").str("k", "off").str("lot", s.key).str("t", s.name).str("s", s.sort.key()).yes("won", end == End::Won);
        });
        if end == End::Void {
            return;
        }
        let won = end == End::Won;
        match (s.sort, won) {
            (Sort::Curse, true) => {
                self.fate.broken += 1;
                let first = self.fate.broke & lot.bit() == 0;
                self.fate.broke |= lot.bit();
                self.fx.shards(me, Sort::Curse.color() * 0.5, 46, 5.5, 0.11);
                self.fx.ring(me, Sort::Curse.color() * 0.6, 0.3, 3.0, 0.55);
                self.fx.ui("uncursed");
                self.push_back(self.hero.pos, 3.0, 5.0);
                self.gain_gold(40 + 12 * lvl);
                self.gain_xp(30 + 16 * lvl);
                if first {
                    self.sheet.points += 1;
                    self.toast("lore", "Curse broken: +1 stat point", s.name);
                } else {
                    self.toast("lore", "Curse broken", s.name);
                }
                if self.fate.broken == 5 {
                    self.title("Warranty Void");
                }
            }
            (_, true) => self.fx.ui("quest"),
            _ => self.fx.ui("expired"),
        }
        if won {
            let (gold, xp) = match lot {
                Golden => (90 + 45 * lvl, 40 + 15 * lvl),
                Parade => (30 + 8 * lvl, 40 + 10 * lvl),
                Double => (120 + 30 * lvl, 60 + 20 * lvl),
                Race => (60 + 25 * lvl, 60 + 20 * lvl),
                Bailiff => (100 + 30 * lvl, 150 + 40 * lvl),
                Night => (50 + 15 * lvl, 90 + 30 * lvl),
                _ => (0, 0),
            };
            self.gain_gold(gold);
            match lot {
                Golden => {
                    self.title("Catch of the Day");
                    if self.rng.chance(0.5) {
                        self.gain(Item::Star, 1);
                    }
                }
                Parade => {
                    self.gain(Item::Gel, 3);
                    self.gain(Item::Potion, 1);
                }
                Double => self.title("Beside Yourself"),
                Rain => self.gain(Item::Star, 1),
                Race => self.gain(Item::Potion, 1),
                Bailiff => {
                    self.title("Still Standing");
                    self.gain(Item::Star, 1);
                }
                Night => {
                    if self.rng.chance(0.4) {
                        self.gain(Item::Star, 1);
                    }
                }
                Umbrella => {
                    self.title("Umbrella Policy");
                    let p = self.fate.brolly.0 + Vec3::Y * 0.5;
                    self.fx.leaves(p, 14, 0.7);
                    self.fx.motes(p, Vec3::new(1.9, 0.6, 0.4), 26, 0.6, 1.8);
                }
                _ => {}
            }
            self.gain_xp(xp);
        }
        let line = match (won, s.sort) {
            (true, _) => s.won,
            (false, Sort::Curse) => *self.rng.pick(&["That one wore off by itself. No bonus, but no paperwork either.", "And that one's expired. Curses have a best-before date. Who knew."]),
            _ => s.over,
        };
        if !line.is_empty() {
            self.say(line);
        }
        self.save();
    }

    /// One of them goes back to where it came from, and nobody is paid for it.
    pub fn gives_back(&mut self, lot: Lot) {
        self.finish(lot, End::Void);
    }

    /// He falls, and everything that was on him falls off.
    pub fn void_fate(&mut self) {
        let had = !self.fate.on.is_empty();
        for lot in self.fate.on.iter().map(|a| a.lot).collect::<Vec<_>>() {
            self.finish(lot, End::Void);
        }
        self.fate.lift();
        if had {
            self.toast("note", "Curses and gifts cancelled", "Void where deceased");
        }
    }

    /// The survey has been filled in.
    pub fn surveyed(&mut self, what: &str) {
        if what == "done" {
            let lvl = self.sheet.lvl;
            self.gain(Item::Potion, 1);
            self.gain_gold(20 + 10 * lvl);
            self.gain_xp(40 + 10 * lvl);
            self.fx.ui("quest");
            self.emit(|j| {
                j.str("e", "fate").str("k", "off").str("lot", "survey").str("t", "Customer Survey").str("s", "event").yes("won", true);
            });
        }
    }

    // ------------------------------------------------------------ Pictures

    pub fn draw_fate(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        if in_crypt(eye) || self.story.past.is_some() {
            return;
        }
        let sets = &self.world.movers.sets;
        let glow = |list: &mut DrawList, p: Vec3, c: Vec3, size: f32, kind: f32| list.particles.push(Particle { pos: p.into(), size, color: c.into(), kind, age: 0.4, rot: self.time * 0.5, ..Default::default() });
        for (i, p) in self.fate.parcels.iter().enumerate() {
            let d = p.pos.distance(eye);
            if d > 420.0 {
                continue;
            }
            let c = if p.shaken || p.open { p.lot.sort().color() } else { SYSTEM };
            let k = 1.0 - p.fall;
            // Down under a small umbrella, from side to side.
            let sway = (self.time * 1.5 + i as f32).sin() * k.min(0.25) * 4.0;
            let at = p.pos + Vec3::new(sway, 46.0 * k * (0.55 + 0.45 * k), sway * 0.4);
            let shake = if p.shaken && p.t < 1.2 { Vec3::new((p.t * 63.0).sin(), (p.t * 47.0).sin().abs(), (p.t * 71.0).cos()) * 0.028 } else { Vec3::ZERO };
            let gone = if p.open { smoothstep(SPIN + 0.6, SPIN + 1.2, p.t) } else { 0.0 };
            // Once it is down it lies on the slope, not above it.
            let lie = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Y, self.world.terrain.normal(p.pos.x, p.pos.z)), smoothstep(0.94, 1.0, p.fall));
            let lean = lie * Quat::from_rotation_y(p.yaw) * Quat::from_rotation_z(-sway * 0.13);
            list.props.push((sets.parcel[p.open as usize], Inst::posed(at + shake, lean, 0.92 * (1.0 - gone))));
            if p.fall < 1.0 {
                list.props.push((sets.umbrella, Inst::posed(at + lean * Vec3::Y * 0.62, lean, 1.55)));
            }
            if p.open {
                list.lights.push(Light::new(at + Vec3::Y * 0.9, 7.0, c * 5.0 * (1.0 - gone)));
                glow(list, at + Vec3::Y * 0.55, c * (1.0 - gone), 0.9, part::GLOW);
                continue;
            }
            // A thread of light, to be seen from the road.
            let mut s = Shape::new(shape::COLUMN, at, 1.0, c * 0.16 * smoothstep(2.0, 9.0, d));
            s.size = [0.10 + 0.0016 * d, 38.0, 0.10 + 0.0016 * d, 1.0];
            list.shapes.push((ShapeMesh::Column, s));
            if d < 60.0 {
                let t = self.time * 1.1 + i as f32;
                glow(list, at + Vec3::Y * (0.72 + 0.04 * t.sin()), c * 0.8, 0.24 + 0.05 * (t * 2.0).sin(), part::GLINT);
                list.lights.push(Light::new(at + Vec3::Y * 0.8, 3.4, c * 1.2));
            }
        }
        for a in &self.fate.on {
            match a.lot {
                Umbrella => {
                    let (at, to, since) = self.fate.brolly;
                    let k = smoothstep(0.55, 0.2, since);
                    let r = Quat::from_rotation_y(self.hero.yaw);
                    let rest = r * Quat::from_rotation_z(0.30) * Quat::from_rotation_x(0.22 + 0.05 * (self.time * 1.3).sin());
                    let guard = Quat::from_rotation_arc(Vec3::Y, (to + Vec3::Y * 0.25).normalize_or(Vec3::Y));
                    list.props.push((sets.umbrella, Inst::posed(at, rest.slerp(guard, k), 0.92)));
                }
                Parade => {
                    // The first one leads with an umbrella, the last one carries the luggage.
                    for (k, id) in a.ids.iter().enumerate() {
                        let Some(f) = self.foes.iter().find(|f| f.id == *id && f.calm && f.gone <= 0.0) else { continue };
                        let Body::Gel(b) = &f.body else { continue };
                        let top = f.pos + Vec3::Y * (f.lift + 0.60 * b.tall());
                        let q = Quat::from_rotation_y(f.yaw) * Quat::from_rotation_z(0.10 * (self.time * 6.0 + k as f32).sin());
                        if k == 0 {
                            list.props.push((sets.umbrella, Inst::posed(top - Vec3::Y * 0.12, q, 0.62)));
                        } else if k == 9 {
                            list.props.push((sets.parcel[0], Inst::posed(top - Vec3::Y * 0.02, q, 0.42)));
                        }
                    }
                }
                Rain => {
                    for (i, p) in a.pts.iter().enumerate() {
                        let t = self.time * 2.2 + i as f32 * 1.9;
                        let at = *p + Vec3::Y * (0.42 + 0.10 * t.sin());
                        glow(list, at, Vec3::new(3.0, 2.2, 1.0), 0.34, part::GLINT);
                        glow(list, at, Vec3::new(1.4, 0.9, 0.35) * 0.5, 0.7, part::GLOW);
                        if i < 12 {
                            list.lights.push(Light::new(at, 4.0, Vec3::new(1.6, 1.1, 0.5) * 1.6));
                        }
                    }
                }
                Race => {
                    for (i, p) in a.pts.iter().enumerate().skip(a.n as usize) {
                        let next = i == a.n as usize;
                        let at = *p + Vec3::Y * (1.1 + 0.10 * (self.time * 2.4 + i as f32).sin());
                        let c = if next { Vec3::new(3.2, 2.2, 0.7) } else { Vec3::new(0.35, 1.2, 2.4) };
                        glow(list, at, c * if next { 1.0 } else { 0.55 }, if next { 0.95 } else { 0.55 }, part::GLOW);
                        glow(list, at, c, if next { 0.42 } else { 0.24 }, part::GLINT);
                        list.lights.push(Light::new(at, if next { 7.0 } else { 3.0 }, c * if next { 3.0 } else { 0.8 }));
                        if next {
                            let mut s = Shape::new(shape::COLUMN, *p, 1.0, c * 0.4);
                            s.size = [0.4, 26.0, 0.4, 1.0];
                            list.shapes.push((ShapeMesh::Column, s));
                            list.marks.push(Mark { pos: (*p).into(), radius: 1.9, kind: mark::SPELL, progress: 0.5, yaw: self.time, color: (c * 0.6).into(), strength: 0.8, ..Default::default() });
                        }
                    }
                }
                Night => {
                    let (at, r) = a.lamp();
                    let k = smoothstep(0.5, 3.0, a.t) * smoothstep(0.0, 3.5, a.left);
                    let c = Vec3::new(3.0, 2.0, 0.85);
                    let p = at + Vec3::Y * (1.95 + 0.12 * (self.time * 1.9).sin());
                    glow(list, p, c * 0.8 * k, 1.1, part::GLOW);
                    glow(list, p, c * k, 0.5, part::GLINT);
                    list.lights.push(Light { size: 0.4, ..Light::new(p, r * 1.75, c * 7.0 * k) });
                    list.marks.push(Mark { pos: at.into(), radius: r, kind: mark::SPELL, progress: 0.5, yaw: self.time * 0.2, color: (c * 0.34 * k).into(), strength: 0.9 * k, ..Default::default() });
                }
                _ => {}
            }
        }
    }

    /// Everything that has been in a parcel so far, for the System. What is missing is only counted.
    pub fn fate_book(&self) -> Vec<String> {
        LOTS.into_iter()
            .filter(|l| self.fate.seen & l.bit() != 0)
            .map(|l| {
                let s = l.slip();
                super::json::object(|j| {
                    j.str("k", s.key).str("t", s.name).str("s", s.sort.key()).str("what", s.what).str("but", s.but).str("out", s.out).str("why", s.why).yes("broke", self.fate.broke & l.bit() != 0);
                })
            })
            .collect()
    }

    /// What of it the page shows beside the hero's face.
    pub fn fate_list(&self) -> Vec<String> {
        self.fate
            .on
            .iter()
            .map(|a| {
                let s = a.lot.slip();
                super::json::object(|j| {
                    j.str("k", s.key).str("t", s.name).str("s", s.sort.key());
                    if a.left.is_finite() {
                        j.int("sec", a.left.max(0.0).ceil() as u32).num("l", saturate(a.left / s.secs.max(1.0)));
                    }
                    if a.of > 0.0 {
                        j.int("n", a.n.min(a.of) as u32).int("of", a.of as u32);
                    }
                    if !s.out.is_empty() {
                        j.str("o", s.out);
                    }
                })
            })
            .collect()
    }

    /// Where an event wants him to go next.
    pub fn fate_goal(&self) -> Option<Vec3> {
        let a = self.fate.event()?;
        match a.lot {
            Race => a.pts.get(a.n as usize).copied(),
            Golden => self.foe(a.ids[0]).map(|i| self.foes[i].pos),
            Night => Some(a.lamp().0),
            _ => None,
        }
    }

    /// For pictures and films: one in front of him, or on its way down.
    pub fn film_parcel(&mut self, lot: Lot, falls: bool) {
        for f in ["dropped", "parcels"] {
            self.story.set(f);
        }
        let d = yaw_dir(self.hero.yaw) * if falls { 6.0 } else { 1.7 };
        let p = self.world.terrain.at(xz(self.hero.pos + d));
        self.fate.refill = 1e9;
        self.fate.parcels.push(Parcel { pos: p, yaw: self.hero.yaw + 0.5, lot, shaken: false, open: false, t: 9.0, fall: if falls { 0.0 } else { 1.0 }, cat: false });
    }
}

#[cfg(test)]
mod tests {
    use super::super::bout::real_world;
    use super::*;
    use crate::game::Input;

    fn ready() -> Game {
        let mut g = real_world();
        g.new_story("Test");
        g.settle_world();
        g.nests.clear();
        g.hero.go(Act::Free, 0.0);
        g.story.beat = Beat::Free;
        g.story.sword = true;
        g.story.rift_wait = 1e9;
        g.sheet.lvl = 6;
        for f in ["dropped", "parcels"] {
            g.story.set(f);
        }
        let p = g.fate.spots[0];
        g.hero.place(p, 0.0);
        g.rest();
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 50.0) as usize {
            g.update(0.02, Input::default());
        }
    }

    #[test]
    fn slips_are_filled_in() {
        for (i, l) in LOTS.into_iter().enumerate() {
            assert_eq!(l as usize, i);
            let s = l.slip();
            assert_eq!(Lot::from_key(s.key), Some(l));
            assert!(!s.name.is_empty() && !s.what.is_empty() && !s.why.is_empty(), "{}", s.key);
            assert!(s.what.len() < 100 && s.but.len() < 90 && s.why.len() < 60, "{} is too long for its slip", s.key);
            for t in [s.say, s.won, s.over] {
                assert!(t.len() < 175, "{} talks too much", s.key);
            }
            if s.sort == Sort::Curse {
                assert!(s.secs > 0.0 && s.of > 0.0 && !s.out.is_empty() && !s.but.is_empty() && !s.won.is_empty(), "{} has no way out", s.key);
            }
        }
        assert_eq!(LOTS.iter().filter(|l| l.sort() == Sort::Curse).count(), 10);
    }

    #[test]
    fn there_is_room_for_parcels() {
        let g = real_world();
        println!("{} places", g.fate.spots.len());
        assert!(g.fate.spots.len() >= 20);
    }

    /// Opens every one of them, saves in between, and waits until it is over.
    fn everything_ends(which: impl Fn(usize, Lot) -> bool) {
        for (_, lot) in LOTS.into_iter().enumerate().filter(|(i, l)| which(*i, *l)) {
            let mut g = ready();
            g.harm = 0.0;
            let at = g.hero.pos + yaw_dir(g.hero.yaw) * 1.6;
            g.fate.parcels.clear();
            g.fate.parcels.push(Parcel { pos: at, yaw: 0.0, lot, shaken: false, open: false, t: 0.0, fall: 1.0, cat: false });
            g.look_at_parcel(0);
            assert!(g.talk.is_some());
            g.parcel("open");
            run(&mut g, SPIN + 0.6);
            let s = lot.slip();
            let lasts = s.secs > 0.0 || s.of > 0.0;
            assert_eq!(g.under(lot), lasts, "{}", s.key);
            if lot.sort() != Sort::Event && lasts {
                // It survives being put down for the night.
                let text = g.store();
                g.restore(&text);
                assert!(g.under(lot), "{} is lost in the save", s.key);
                g.hero.go(Act::Free, 0.0);
            }
            // The way out, or the clock, or the sword.
            for k in 0..3200 {
                if !g.under(lot) {
                    break;
                }
                g.hero.hp = g.sheet.max_hp();
                if let Some(a) = g.fate.on.iter_mut().find(|a| a.lot == lot) {
                    if a.lot.sort() == Sort::Curse && k == 100 {
                        a.n = a.of;
                    }
                    if k % 2 == 0 {
                        a.left -= 0.04;
                    }
                }
                if lot == Umbrella && k % 40 == 0 {
                    let p = g.hero.pos + Vec3::X * 2.0;
                    g.hero.safe = 0.0;
                    g.hurt_hero(10.0, p, None, false, false);
                }
                if matches!(lot, Gate | Mimic) && k > 100 {
                    for i in 0..g.foes.len() {
                        if g.foes[i].hostile() {
                            let at = g.foes[i].center();
                            g.hurt_foe(i, crate::game::Hit { dmg: 9999.0, poise: 0.0, from: at + Vec3::X, at, push: 0.0, elem: None, weight: 0.0, by: crate::game::By::Hero, magic: true });
                            break;
                        }
                    }
                }
                run(&mut g, 0.06);
            }
            assert!(!g.under(lot), "{} never ends", s.key);
            assert!(g.fate.mask == 0 || g.fate.on.iter().all(|a| a.lot != lot));
            assert!(g.foes.iter().all(|f| f.nest != FATE || !f.alive() || lot == Wanted), "{} left somebody behind", s.key);
        }
    }

    #[test]
    fn curses_end() {
        everything_ends(|i, l| l.sort() == Sort::Curse && i % 2 == 0);
    }
    #[test]
    fn the_other_curses_end() {
        everything_ends(|i, l| l.sort() == Sort::Curse && i % 2 == 1);
    }
    #[test]
    fn gifts_end() {
        everything_ends(|_, l| l.sort() == Sort::Gift);
    }
    #[test]
    fn events_end() {
        everything_ends(|i, l| l.sort() == Sort::Event && i % 2 == 0);
    }
    #[test]
    fn the_other_events_end() {
        everything_ends(|i, l| l.sort() == Sort::Event && i % 2 == 1);
    }

    #[test]
    fn a_short_night_comes_round() {
        for hour in [2.0f32, 8.5, 13.0, 19.0, 23.8] {
            let w = real_world();
            let mut f = w.fate;
            let mut a = Active::of(Night);
            a.pts = vec![Vec3::ZERO; 2];
            f.begin(a);
            let len = Night.slip().secs;
            let mut last = f.sky(hour);
            assert!((last - hour).abs() < 0.01, "{hour} jumps to {last}");
            for _ in 0..(len / 0.02) as usize {
                f.on[0].t += 0.02;
                f.on[0].left -= 0.02;
                let now = f.sky(hour);
                let step = (now - last).rem_euclid(24.0);
                assert!(step < 0.4, "at {hour} the sky jumps by {step}");
                last = now;
            }
            assert!((last - hour).rem_euclid(24.0).min((hour - last).rem_euclid(24.0)) < 0.3, "{hour} ends at {last}");
        }
    }

    #[test]
    fn asking_brings_one() {
        let mut g = ready();
        g.fate.parcels.clear();
        assert!(g.order_parcel(Some(Sort::Curse)));
        assert!(!g.order_parcel(None), "one at a time");
        assert_eq!(g.fate.parcels[0].lot.sort(), Sort::Curse);
        run(&mut g, 7.0);
        assert!(g.fate.parcels[0].fall >= 1.0);
    }
}
