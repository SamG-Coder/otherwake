//! The rulebook: creatures and how they fight, items, weapons, numbers.

use crate::anim::{Move, WolfMove};
use crate::beast::Kind;
use crate::cast::{Gear, Who};
use crate::fx::Elem;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Breed {
    Slime,
    Moss,
    Cinder,
    Wolf,
    Alpha,
    Nocturne,
    Cutter,
    Prodder,
    Foreman,
    Golem,
    Guard,
    Captain,
    King,
    // What comes out of parcels.
    Golden,
    Mimic,
    Double,
    Bailiff,
    // Others who came here the same way.
    Noriko,
    Collector,
}

pub const BREEDS: [Breed; 19] = [
    Breed::Slime,
    Breed::Moss,
    Breed::Cinder,
    Breed::Wolf,
    Breed::Alpha,
    Breed::Nocturne,
    Breed::Cutter,
    Breed::Prodder,
    Breed::Foreman,
    Breed::Golem,
    Breed::Guard,
    Breed::Captain,
    Breed::King,
    Breed::Golden,
    Breed::Mimic,
    Breed::Double,
    Breed::Bailiff,
    Breed::Noriko,
    Breed::Collector,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    Man(Move),
    Beast(WolfMove),
    Hop,
}

/// What an attack covers, measured from the attacker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Area {
    Cone { r: f32, half: f32 },
    Circle { r: f32, ahead: f32 },
    Lane { len: f32, half: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    None,
    /// A ring of force along the ground: jump it.
    Wave,
    /// Throws a rock.
    Boulder,
    /// Calls the pack.
    Howl,
    /// Spears of light fall around the target.
    Spears,
    /// Steps through the dark and appears behind.
    Blink,
    /// Everything within reach, unless a ward stands.
    Nightfall,
}

/// One attack.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub anim: Anim,
    /// Playback speed of the move.
    pub rate: f32,
    /// Distances at which it is used.
    pub reach: (f32, f32),
    pub area: Area,
    /// Times the attack power.
    pub dmg: f32,
    /// How far it may carry the attacker.
    pub lunge: f32,
    pub leap: f32,
    /// Shown on the ground while it winds up.
    pub mark: bool,
    pub parry: bool,
    /// Knocks people off their feet.
    pub heavy: bool,
    pub weight: f32,
    pub extra: Extra,
    /// Goes straight on into this attack of the same list.
    pub then: Option<u8>,
    /// What Aldovic shouts.
    pub call: &'static str,
}

const BLOW: Blow = Blow {
    anim: Anim::Hop,
    rate: 1.0,
    reach: (0.0, 3.0),
    area: Area::Circle { r: 1.1, ahead: 0.0 },
    dmg: 1.0,
    lunge: 0.0,
    leap: 0.0,
    mark: false,
    parry: true,
    heavy: false,
    weight: 1.0,
    extra: Extra::None,
    then: None,
    call: "",
};

pub struct Info {
    pub name: &'static str,
    pub kind: Kind,
    pub gear: Option<Gear>,
    pub size: f32,
    pub radius: f32,
    pub height: f32,
    pub hp: f32,
    pub atk: f32,
    pub def: f32,
    pub poise: f32,
    pub xp: u32,
    pub gold: u32,
    /// Prowling and hunting speeds.
    pub walk: f32,
    pub run: f32,
    pub sight: f32,
    /// Seconds between attacks.
    pub pause: (f32, f32),
    pub boss: bool,
    pub weak: Option<Elem>,
    pub tough: Option<Elem>,
    pub drop: Option<(Item, f32)>,
    pub rank: &'static str,
    /// Bestiary: what Aldovic works out over time, one line per step of confidence.
    pub lore: [&'static str; 3],
    pub blows: &'static [Blow],
}

impl Breed {
    pub fn key(self) -> &'static str {
        ["slime", "moss", "cinder", "wolf", "alpha", "nocturne", "cutter", "prodder", "foreman", "golem", "guard", "captain", "king", "golden", "mimic", "double", "bailiff", "duellist", "mask"][self as usize]
    }
    pub fn from_key(s: &str) -> Option<Breed> {
        BREEDS.into_iter().find(|b| b.key() == s)
    }
    pub fn info(self) -> &'static Info {
        &INFO[self as usize]
    }
    /// Can its Echo be bound?
    pub fn binds(self) -> bool {
        !matches!(self, Breed::Slime | Breed::Moss | Breed::Cinder | Breed::King | Breed::Golden | Breed::Mimic | Breed::Double | Breed::Bailiff | Breed::Noriko | Breed::Collector)
    }
}

const SLIME_BLOWS: &[Blow] = &[Blow { reach: (0.0, 3.6), area: Area::Circle { r: 1.05, ahead: 0.0 }, lunge: 3.4, leap: 1.25, call: "It's crouching. It's going to jump!", ..BLOW }];
const CINDER_BLOWS: &[Blow] = &[Blow { reach: (0.0, 4.2), area: Area::Circle { r: 1.7, ahead: 0.0 }, lunge: 4.0, leap: 1.6, mark: true, dmg: 1.2, call: "Hot landing! Move!", ..BLOW }];

const WOLF_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Beast(WolfMove::Bite), rate: 0.95, reach: (0.0, 2.3), area: Area::Cone { r: 2.0, half: 0.7 }, lunge: 1.1, weight: 1.2, call: "Bite!", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Pounce), rate: 0.92, reach: (2.4, 6.5), area: Area::Circle { r: 1.15, ahead: 0.7 }, dmg: 1.25, lunge: 6.0, leap: 0.9, call: "It's leaping!", ..BLOW },
];
const ALPHA_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Beast(WolfMove::Bite), rate: 0.9, reach: (0.0, 3.2), area: Area::Cone { r: 3.0, half: 0.75 }, lunge: 1.6, weight: 1.0, then: Some(1), call: "Two bites, left then right!", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Bite), rate: 1.25, reach: (0.0, 3.6), area: Area::Cone { r: 3.0, half: 0.75 }, lunge: 1.8, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Pounce), rate: 0.85, reach: (3.0, 10.0), area: Area::Circle { r: 2.0, ahead: 0.6 }, dmg: 1.5, lunge: 9.0, leap: 1.7, mark: true, heavy: true, weight: 1.3, call: "Big jump. Dodge through it!", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Tail), rate: 0.9, reach: (0.0, 3.4), area: Area::Circle { r: 3.2, ahead: 0.0 }, dmg: 1.1, mark: true, weight: 0.7, call: "Tail! Get out of the circle!", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Howl), rate: 1.0, reach: (0.0, 40.0), area: Area::Circle { r: 0.0, ahead: 0.0 }, dmg: 0.0, parry: false, weight: 0.0, extra: Extra::Howl, call: "It's calling the pack!", ..BLOW },
];
const CUTTER_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.42, reach: (0.0, 2.2), area: Area::Cone { r: 1.9, half: 0.9 }, lunge: 1.0, then: Some(1), call: "Two swings!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.48, reach: (0.0, 2.6), area: Area::Cone { r: 1.9, half: 0.9 }, lunge: 0.9, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 0.95, reach: (2.6, 5.5), area: Area::Circle { r: 1.2, ahead: 0.8 }, dmg: 1.4, lunge: 4.8, leap: 1.1, call: "From above!", ..BLOW },
];
const PRODDER_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.55, reach: (0.0, 3.6), area: Area::Lane { len: 3.0, half: 0.42 }, lunge: 1.4, dmg: 1.1, weight: 1.4, call: "Spear! Step aside!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.80, reach: (0.0, 2.6), area: Area::Cone { r: 2.7, half: 1.2 }, dmg: 0.9, weight: 0.7, call: "Sweeping!", ..BLOW },
];
const FOREMAN_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.72, reach: (0.0, 3.2), area: Area::Circle { r: 1.7, ahead: 1.6 }, dmg: 1.4, lunge: 1.2, mark: true, heavy: true, call: "Overhead. Sidestep!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.75, reach: (0.0, 3.4), area: Area::Cone { r: 3.1, half: 1.3 }, lunge: 0.8, call: "Wide sweep!", ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 0.85, reach: (3.0, 7.5), area: Area::Circle { r: 2.1, ahead: 0.8 }, dmg: 1.6, lunge: 6.6, leap: 1.8, mark: true, heavy: true, call: "He's coming down on you!", ..BLOW },
];
const GOLEM_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Punch), rate: 0.62, reach: (0.0, 5.0), area: Area::Lane { len: 5.4, half: 1.1 }, lunge: 1.4, dmg: 1.0, mark: true, heavy: true, weight: 1.0, call: "Punch, straight ahead!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slam), rate: 0.60, reach: (0.0, 5.5), area: Area::Circle { r: 3.1, ahead: 2.3 }, dmg: 1.4, mark: true, heavy: true, parry: false, weight: 1.1, extra: Extra::Wave, call: "Both fists! Jump the wave after it!", ..BLOW },
    Blow { anim: Anim::Man(Move::Stomp), rate: 0.70, reach: (0.0, 4.0), area: Area::Circle { r: 3.0, ahead: 0.8 }, dmg: 1.0, mark: true, parry: false, weight: 0.8, extra: Extra::Wave, call: "Stomp! Jump!", ..BLOW },
    Blow { anim: Anim::Man(Move::Throw), rate: 0.72, reach: (7.0, 30.0), area: Area::Circle { r: 0.0, ahead: 0.0 }, dmg: 1.2, parry: false, weight: 1.2, extra: Extra::Boulder, call: "Incoming rock!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.55, reach: (0.0, 5.0), area: Area::Cone { r: 5.0, half: 1.3 }, dmg: 1.0, mark: true, heavy: true, weight: 0.8, call: "It's sweeping. Get behind it!", ..BLOW },
];
const GUARD_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.38, reach: (0.0, 2.9), area: Area::Cone { r: 2.6, half: 0.95 }, lunge: 1.4, then: Some(1), call: "Three-hit chain!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.44, reach: (0.0, 3.4), area: Area::Cone { r: 2.6, half: 0.95 }, lunge: 1.2, weight: 0.0, then: Some(2), ..BLOW },
    Blow { anim: Anim::Man(Move::Slash3), rate: 0.46, reach: (0.0, 3.4), area: Area::Lane { len: 2.9, half: 0.6 }, dmg: 1.3, lunge: 1.0, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.60, reach: (2.4, 5.2), area: Area::Lane { len: 3.4, half: 0.5 }, dmg: 1.2, lunge: 3.0, weight: 0.9, call: "Thrust!", ..BLOW },
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.70, reach: (0.0, 3.0), area: Area::Lane { len: 3.0, half: 0.7 }, dmg: 1.5, lunge: 1.0, heavy: true, weight: 0.8, call: "Heavy one. Parry it!", ..BLOW },
];
/// The first six belong to the sleeping king, all of them to the waking one.
const KING_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.34, reach: (0.0, 4.8), area: Area::Cone { r: 4.4, half: 1.05 }, lunge: 2.0, then: Some(1), call: "Two cuts. Parry both!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.38, reach: (0.0, 5.5), area: Area::Cone { r: 4.4, half: 1.05 }, lunge: 1.8, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.62, reach: (0.0, 5.0), area: Area::Lane { len: 6.5, half: 1.0 }, dmg: 1.5, lunge: 1.0, mark: true, heavy: true, extra: Extra::None, call: "Overhead! Left or right, not back!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.66, reach: (0.0, 5.0), area: Area::Cone { r: 5.0, half: 1.6 }, dmg: 1.2, lunge: 0.8, mark: true, call: "Sweep! Duck out or parry!", ..BLOW },
    Blow { anim: Anim::Man(Move::CastBoth), rate: 0.80, reach: (4.0, 40.0), area: Area::Circle { r: 0.0, ahead: 0.0 }, dmg: 0.9, parry: false, weight: 1.0, extra: Extra::Spears, call: "Spears from the ceiling. Keep moving!", ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 0.78, reach: (5.0, 14.0), area: Area::Circle { r: 3.2, ahead: 1.4 }, dmg: 1.6, lunge: 13.0, leap: 2.8, mark: true, heavy: true, extra: Extra::Wave, call: "He's jumping! Dodge late!", ..BLOW },
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.62, reach: (3.0, 12.0), area: Area::Lane { len: 5.0, half: 0.8 }, dmg: 1.4, lunge: 8.0, heavy: true, weight: 1.2, extra: Extra::Blink, call: "He's behind you!", ..BLOW },
    Blow { anim: Anim::Man(Move::Finisher), rate: 0.62, reach: (0.0, 5.0), area: Area::Circle { r: 4.6, ahead: 0.0 }, dmg: 1.4, lunge: 2.0, mark: true, heavy: true, weight: 0.9, call: "Full spin. Back off!", ..BLOW },
    Blow { anim: Anim::Man(Move::Roar), rate: 0.34, reach: (0.0, 40.0), area: Area::Circle { r: 26.0, ahead: 0.0 }, dmg: 2.6, parry: false, weight: 0.0, extra: Extra::Nightfall, call: "That one can't be dodged. Get behind my ward! Press Q!", ..BLOW },
];

const MIMIC_BLOWS: &[Blow] = &[
    Blow { reach: (0.0, 3.8), area: Area::Circle { r: 1.15, ahead: 0.2 }, lunge: 3.8, leap: 1.1, call: "It's opening its lid!", ..BLOW },
    Blow { rate: 1.35, reach: (0.0, 5.4), area: Area::Circle { r: 1.6, ahead: 0.0 }, lunge: 5.2, leap: 2.2, dmg: 1.4, mark: true, weight: 0.7, call: "It's posting itself! Move!", ..BLOW },
];
/// Everything the hero knows, except asking for help.
const DOUBLE_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.62, reach: (0.0, 2.8), area: Area::Cone { r: 2.2, half: 0.95 }, lunge: 1.5, then: Some(1), weight: 1.4, call: "That's your combo! All four!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.66, reach: (0.0, 3.2), area: Area::Cone { r: 2.2, half: 0.95 }, lunge: 1.3, weight: 0.0, then: Some(2), ..BLOW },
    Blow { anim: Anim::Man(Move::Slash3), rate: 0.62, reach: (0.0, 3.2), area: Area::Lane { len: 2.7, half: 0.6 }, dmg: 1.2, lunge: 1.2, weight: 0.0, then: Some(3), ..BLOW },
    Blow { anim: Anim::Man(Move::Finisher), rate: 0.66, reach: (0.0, 3.4), area: Area::Circle { r: 2.6, ahead: 0.0 }, dmg: 1.4, lunge: 1.2, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Heavy), rate: 0.80, reach: (0.0, 3.2), area: Area::Lane { len: 3.2, half: 0.7 }, dmg: 1.7, lunge: 1.4, heavy: true, weight: 0.9, call: "Heavy blow. You always do that one!", ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 1.0, reach: (3.0, 8.0), area: Area::Circle { r: 1.8, ahead: 0.8 }, dmg: 1.4, lunge: 7.0, leap: 1.8, mark: true, weight: 1.1, call: "From above! It learned that from us!", ..BLOW },
];
const BAILIFF_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.66, reach: (0.0, 4.4), area: Area::Circle { r: 1.9, ahead: 1.9 }, dmg: 1.5, lunge: 1.6, mark: true, heavy: true, parry: false, call: "He's stamping! Not under it!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.70, reach: (0.0, 4.2), area: Area::Cone { r: 3.8, half: 1.3 }, lunge: 1.0, heavy: true, call: "Wide one! Parry or duck out!", ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 0.80, reach: (4.0, 11.0), area: Area::Circle { r: 2.5, ahead: 1.0 }, dmg: 1.6, lunge: 10.0, leap: 2.4, mark: true, heavy: true, parry: false, extra: Extra::Wave, call: "He's posting that himself! Jump the wave!", ..BLOW },
];

/// The sword does the fighting. She comes along.
const NORIKO_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.50, reach: (0.0, 3.2), area: Area::Cone { r: 2.7, half: 1.0 }, lunge: 1.6, then: Some(1), weight: 1.3, call: "Three cuts! The last one's from the left!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.54, reach: (0.0, 3.6), area: Area::Cone { r: 2.7, half: 1.0 }, lunge: 1.4, weight: 0.0, then: Some(2), ..BLOW },
    Blow { anim: Anim::Man(Move::Slash3), rate: 0.50, reach: (0.0, 3.6), area: Area::Lane { len: 3.3, half: 0.7 }, dmg: 1.3, lunge: 1.3, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.66, reach: (0.0, 4.2), area: Area::Circle { r: 1.9, ahead: 1.9 }, dmg: 1.4, lunge: 1.4, mark: true, heavy: true, extra: Extra::Wave, call: "It's pulling her up! Jump over the light!", ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 0.82, reach: (4.0, 11.0), area: Area::Circle { r: 2.2, ahead: 1.0 }, dmg: 1.4, lunge: 9.0, leap: 2.2, mark: true, weight: 1.1, call: "It's thrown itself! She's still attached!", ..BLOW },
    Blow { anim: Anim::Man(Move::Finisher), rate: 0.64, reach: (0.0, 3.6), area: Area::Circle { r: 3.1, ahead: 0.0 }, dmg: 1.2, lunge: 0.6, mark: true, weight: 0.8, call: "She's spinning! She looks so sorry! Back off!", ..BLOW },
];
/// The last of them is borrowed, and only comes out when it gets serious.
const COLLECTOR_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.60, reach: (2.0, 6.0), area: Area::Lane { len: 4.2, half: 0.5 }, dmg: 1.2, lunge: 3.4, weight: 1.3, call: "Long thrust! Step aside!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.42, reach: (0.0, 3.6), area: Area::Cone { r: 3.0, half: 0.95 }, lunge: 1.4, then: Some(2), weight: 1.2, call: "Two cuts! He's opening you like a letter!", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.46, reach: (0.0, 4.0), area: Area::Cone { r: 3.0, half: 0.95 }, lunge: 1.3, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.68, reach: (0.0, 4.0), area: Area::Cone { r: 3.6, half: 1.4 }, dmg: 1.1, lunge: 0.8, mark: true, weight: 0.8, call: "Wide one! Jump it, or parry it!", ..BLOW },
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.64, reach: (3.5, 14.0), area: Area::Lane { len: 4.6, half: 0.6 }, dmg: 1.3, lunge: 2.6, heavy: true, weight: 0.9, extra: Extra::Blink, call: "He's behind you!", ..BLOW },
    Blow { anim: Anim::Man(Move::CastBoth), rate: 0.80, reach: (4.0, 40.0), area: Area::Circle { r: 0.0, ahead: 0.0 }, dmg: 0.8, parry: false, weight: 1.0, extra: Extra::Spears, call: "That's Souta's! He's borrowed that! Watch the rings!", ..BLOW },
];

const fn who(w: Who) -> Kind {
    Kind::Person(w)
}

static INFO: [Info; 19] = [
    Info {
        name: "Dewdrop Slime",
        kind: Kind::Slime(0),
        gear: None,
        size: 1.0,
        radius: 0.45,
        height: 0.6,
        hp: 76.0,
        atk: 10.0,
        def: 0.0,
        poise: 18.0,
        xp: 24,
        gold: 6,
        walk: 1.1,
        run: 3.0,
        sight: 12.0,
        pause: (1.0, 2.2),
        boss: false,
        weak: Some(Elem::Fire),
        tough: Some(Elem::Water),
        drop: Some((Item::Gel, 0.7)),
        rank: "E",
        lore: ["Mostly water. Entirely confident.", "It crouches for about half a second before it jumps. That's your opening.", "The dark blob inside is the nucleus. Everything else is packaging."],
        blows: SLIME_BLOWS,
    },
    Info {
        name: "Moss Slime",
        kind: Kind::Slime(1),
        gear: None,
        size: 1.25,
        radius: 0.56,
        height: 0.75,
        hp: 130.0,
        atk: 13.0,
        def: 1.0,
        poise: 28.0,
        xp: 34,
        gold: 9,
        walk: 1.0,
        run: 2.8,
        sight: 11.0,
        pause: (1.1, 2.4),
        boss: false,
        weak: Some(Elem::Fire),
        tough: Some(Elem::Earth),
        drop: Some((Item::Gel, 0.9)),
        rank: "E",
        lore: ["A slime that rolled through a forest and kept it.", "Bigger than the blue ones, and slower to land.", "Fire dries the moss out. It hates that."],
        blows: SLIME_BLOWS,
    },
    Info {
        name: "Cinder Slime",
        kind: Kind::Slime(2),
        gear: None,
        size: 1.15,
        radius: 0.52,
        height: 0.7,
        hp: 180.0,
        atk: 18.0,
        def: 2.0,
        poise: 30.0,
        xp: 60,
        gold: 16,
        walk: 1.3,
        run: 3.6,
        sight: 13.0,
        pause: (0.9, 1.8),
        boss: false,
        weak: Some(Elem::Ice),
        tough: Some(Elem::Fire),
        drop: Some((Item::Gel, 1.0)),
        rank: "D",
        lore: ["Same shape, worse temper.", "It splashes when it lands, so leave the circle, not just the slime.", "Ice turns it into a paperweight for a moment."],
        blows: CINDER_BLOWS,
    },
    Info {
        name: "Duskfang",
        kind: Kind::Wolf(0),
        gear: None,
        size: 1.0,
        radius: 0.5,
        height: 1.0,
        hp: 185.0,
        atk: 14.5,
        def: 2.0,
        poise: 36.0,
        xp: 46,
        gold: 11,
        walk: 1.5,
        run: 7.6,
        sight: 22.0,
        pause: (1.2, 2.8),
        boss: false,
        weak: Some(Elem::Fire),
        tough: Some(Elem::Shade),
        drop: Some((Item::Fang, 0.6)),
        rank: "D",
        lore: ["They take turns. While one bites, the others are walking around behind you.", "From far away it pounces, from close up it bites. The pounce is easier to dodge forwards.", "A parry in the teeth leaves it wide open. I felt that one from here."],
        blows: WOLF_BLOWS,
    },
    Info {
        name: "Duskfang Alpha",
        kind: Kind::Wolf(1),
        gear: None,
        size: 1.75,
        radius: 0.95,
        height: 1.8,
        hp: 1900.0,
        atk: 20.0,
        def: 5.0,
        poise: 120.0,
        xp: 320,
        gold: 120,
        walk: 1.6,
        run: 8.2,
        sight: 26.0,
        pause: (0.9, 1.9),
        boss: true,
        weak: Some(Elem::Fire),
        tough: Some(Elem::Shade),
        drop: Some((Item::Pelt, 1.0)),
        rank: "C",
        lore: ["The one the others move aside for.", "It howls once it is hurt, and two more arrive. Save something for that.", "After the big jump it needs a full second to turn around."],
        blows: ALPHA_BLOWS,
    },
    Info {
        name: "Nocturne, the Unlit",
        kind: Kind::Wolf(2),
        gear: None,
        size: 2.3,
        radius: 1.2,
        height: 2.4,
        hp: 11000.0,
        atk: 30.0,
        def: 16.0,
        poise: 260.0,
        xp: 2400,
        gold: 900,
        walk: 1.8,
        run: 9.4,
        sight: 34.0,
        pause: (0.5, 1.2),
        boss: true,
        weak: Some(Elem::Light),
        tough: Some(Elem::Shade),
        drop: Some((Item::Star, 1.0)),
        rank: "S",
        lore: ["It only walks at night, and the crickets stop first.", "Everything the Alpha knew, it learned from this.", "Light hurts it. I'm light. I don't love where this is going."],
        blows: ALPHA_BLOWS,
    },
    Info {
        name: "Goblin Cutter",
        kind: who(Who::Goblin),
        gear: Some(Gear::Cleaver),
        size: 1.0,
        radius: 0.4,
        height: 1.35,
        hp: 208.0,
        atk: 16.0,
        def: 2.0,
        poise: 40.0,
        xp: 52,
        gold: 18,
        walk: 1.3,
        run: 4.8,
        sight: 17.0,
        pause: (1.0, 2.4),
        boss: false,
        weak: Some(Elem::Storm),
        tough: None,
        drop: Some((Item::Ore, 0.35)),
        rank: "D",
        lore: ["Overtime has not improved their mood.", "Two swings, then a breath. Hit it during the breath.", "They look up to whoever holds the biggest club. Remove the club, remove the plan."],
        blows: CUTTER_BLOWS,
    },
    Info {
        name: "Goblin Prodder",
        kind: who(Who::Prodder),
        gear: Some(Gear::Spear),
        size: 0.98,
        radius: 0.4,
        height: 1.35,
        hp: 165.0,
        atk: 17.0,
        def: 1.0,
        poise: 34.0,
        xp: 54,
        gold: 18,
        walk: 1.3,
        run: 4.4,
        sight: 18.0,
        pause: (1.1, 2.4),
        boss: false,
        weak: Some(Elem::Storm),
        tough: None,
        drop: Some((Item::Ore, 0.35)),
        rank: "D",
        lore: ["Its whole philosophy is distance.", "The thrust only covers a narrow lane. Half a step sideways is enough.", "Inside the reach of the spear it has no second idea."],
        blows: PRODDER_BLOWS,
    },
    Info {
        name: "Goblin Foreman",
        kind: who(Who::Foreman),
        gear: Some(Gear::Club),
        size: 1.55,
        radius: 0.7,
        height: 2.1,
        hp: 2000.0,
        atk: 23.0,
        def: 6.0,
        poise: 130.0,
        xp: 420,
        gold: 220,
        walk: 1.3,
        run: 4.6,
        sight: 20.0,
        pause: (0.9, 1.9),
        boss: true,
        weak: Some(Elem::Storm),
        tough: Some(Elem::Earth),
        drop: Some((Item::Ore, 1.0)),
        rank: "C",
        lore: ["Manages by shouting.", "Every one of his swings is slow, and every one of them is a door closing.", "Big club, no guard. Parry the sweep and he's yours for three seconds."],
        blows: FOREMAN_BLOWS,
    },
    Info {
        name: "Ruin Warden",
        kind: Kind::Golem,
        gear: None,
        size: 1.0,
        radius: 1.25,
        height: 3.6,
        hp: 4100.0,
        atk: 27.0,
        def: 12.0,
        poise: 220.0,
        xp: 700,
        gold: 260,
        walk: 1.2,
        run: 3.4,
        sight: 30.0,
        pause: (0.9, 1.8),
        boss: true,
        weak: Some(Elem::Water),
        tough: Some(Elem::Fire),
        drop: Some((Item::Star, 1.0)),
        rank: "B",
        lore: ["Stone that was asked to wait, and did.", "The waves run along the ground. Jump and they pass under you.", "The heart in its chest is soft. When it staggers, hit that."],
        blows: GOLEM_BLOWS,
    },
    Info {
        name: "Sleepless Guard",
        kind: who(Who::Knight),
        gear: Some(Gear::Knight),
        size: 1.04,
        radius: 0.46,
        height: 1.95,
        hp: 430.0,
        atk: 24.0,
        def: 9.0,
        poise: 70.0,
        xp: 130,
        gold: 40,
        walk: 1.3,
        run: 4.0,
        sight: 16.0,
        pause: (1.0, 2.2),
        boss: false,
        weak: Some(Elem::Light),
        tough: Some(Elem::Shade),
        drop: Some((Item::Ore, 0.5)),
        rank: "C",
        lore: ["Nobody has been inside that armour for a long time. It kept the shift anyway.", "Three cuts in a chain. The third one is straight down, so step sideways.", "Light reminds them what they were guarding against. They falter."],
        blows: GUARD_BLOWS,
    },
    Info {
        name: "Captain of the Long Watch",
        kind: who(Who::Captain),
        gear: Some(Gear::Knight),
        size: 1.24,
        radius: 0.56,
        height: 2.3,
        hp: 2300.0,
        atk: 28.0,
        def: 12.0,
        poise: 170.0,
        xp: 480,
        gold: 180,
        walk: 1.4,
        run: 4.8,
        sight: 20.0,
        pause: (0.7, 1.4),
        boss: true,
        weak: Some(Elem::Light),
        tough: Some(Elem::Shade),
        drop: Some((Item::Star, 1.0)),
        rank: "B",
        lore: ["Holds the door to the hall. Has held it for four hundred years.", "Faster than the others, same habits.", "It salutes before it fights. I'd like us to win politely."],
        blows: GUARD_BLOWS,
    },
    Info {
        name: "The Unwaking King",
        kind: who(Who::King),
        gear: Some(Gear::King),
        size: 1.0,
        radius: 0.8,
        height: 2.9,
        hp: 7600.0,
        atk: 25.0,
        def: 14.0,
        poise: 300.0,
        xp: 3000,
        gold: 1200,
        walk: 1.7,
        run: 5.2,
        sight: 60.0,
        pause: (0.6, 1.4),
        boss: true,
        weak: Some(Elem::Light),
        tough: Some(Elem::Shade),
        drop: None,
        rank: "A",
        lore: ["He is fighting in his sleep.", "His wind-ups are long because his dreams are. Dodge late.", "He wished for a world that never ends. Somebody should have asked a follow-up question."],
        blows: KING_BLOWS,
    },
    Info {
        name: "Golden Runaway",
        kind: Kind::Slime(3),
        gear: None,
        size: 0.85,
        radius: 0.42,
        height: 0.55,
        hp: 170.0,
        atk: 6.0,
        def: 2.0,
        poise: 60.0,
        xp: 90,
        gold: 0,
        walk: 5.6,
        run: 5.6,
        sight: 0.0,
        pause: (9.0, 9.0),
        boss: false,
        weak: Some(Elem::Storm),
        tough: Some(Elem::Earth),
        drop: None,
        rank: "D",
        lore: ["Worth more than the road it runs on.", "It hops in a straight line until you're close, and then it panics sideways.", "Spells reach further than legs. So does Storm, and gold conducts."],
        blows: SLIME_BLOWS,
    },
    Info {
        name: "Return to Sender",
        kind: Kind::Slime(4),
        gear: None,
        size: 1.0,
        radius: 0.50,
        height: 0.75,
        hp: 330.0,
        atk: 15.0,
        def: 3.0,
        poise: 46.0,
        xp: 110,
        gold: 70,
        walk: 1.0,
        run: 4.4,
        sight: 18.0,
        pause: (0.7, 1.5),
        boss: false,
        weak: Some(Elem::Fire),
        tough: Some(Elem::Wind),
        drop: Some((Item::Potion, 0.8)),
        rank: "D",
        lore: ["A parcel with teeth. I have questions for the postal service.", "It hums like a gift. That's how it gets its lunch.", "Cardboard. Dry cardboard. You know what I'm suggesting."],
        blows: MIMIC_BLOWS,
    },
    Info {
        name: "Your Double",
        kind: who(Who::Hero),
        gear: Some(Gear::Rusty),
        size: 1.0,
        radius: 0.40,
        height: 1.75,
        hp: 760.0,
        atk: 14.0,
        def: 3.0,
        poise: 95.0,
        xp: 260,
        gold: 0,
        walk: 1.6,
        run: 6.0,
        sight: 40.0,
        pause: (0.7, 1.5),
        boss: true,
        weak: Some(Elem::Light),
        tough: None,
        drop: None,
        rank: "?",
        lore: ["Same hair, same sword, same questionable cape.", "It opens with the combo you open with. So you know what comes fourth.", "There's nobody on its shoulder. It never thought of asking."],
        blows: DOUBLE_BLOWS,
    },
    Info {
        name: "The Bailiff",
        kind: who(Who::Bailiff),
        gear: Some(Gear::Stamp),
        size: 1.34,
        radius: 0.62,
        height: 2.45,
        hp: 5200.0,
        atk: 20.0,
        def: 9.0,
        poise: 210.0,
        xp: 520,
        gold: 0,
        walk: 1.4,
        run: 4.8,
        sight: 60.0,
        pause: (0.9, 1.9),
        boss: true,
        weak: Some(Elem::Water),
        tough: Some(Elem::Shade),
        drop: Some((Item::Star, 1.0)),
        rank: "A",
        lore: ["Reincarnation Desk, Collections. Works alone, on commission.", "The stamp can't be parried. It's official.", "You don't have to win. You only have to be there when his minute is up."],
        blows: BAILIFF_BLOWS,
    },
    Info {
        name: "The Holy Sword",
        kind: who(Who::Noriko),
        gear: Some(Gear::Holy),
        size: 1.0,
        radius: 0.42,
        height: 1.68,
        hp: 2050.0,
        atk: 22.0,
        def: 5.0,
        poise: 130.0,
        xp: 420,
        gold: 0,
        walk: 1.5,
        run: 6.0,
        sight: 40.0,
        pause: (0.8, 1.7),
        boss: true,
        weak: None,
        tough: Some(Elem::Light),
        drop: None,
        rank: "S",
        lore: ["Nine hundred years old, and has opinions about all of them.", "It always finishes the combo from the left. It thinks nobody has noticed.", "It could cut her loose at any time. It's worried she'd leave."],
        blows: NORIKO_BLOWS,
    },
    Info {
        name: "The Collector",
        kind: who(Who::Collector),
        gear: Some(Gear::Opener),
        size: 1.0,
        radius: 0.46,
        height: 2.30,
        hp: 4500.0,
        atk: 30.0,
        def: 7.0,
        poise: 185.0,
        xp: 900,
        gold: 0,
        walk: 1.5,
        run: 5.6,
        sight: 60.0,
        pause: (0.8, 1.7),
        boss: true,
        weak: Some(Elem::Light),
        tough: Some(Elem::Shade),
        drop: None,
        rank: "?",
        lore: ["No name on any list. Only a number, on a slip of paper.", "Everything he uses belongs to somebody else. He gives it back. He never keeps anything.", "He was next."],
        blows: COLLECTOR_BLOWS,
    },
];

// ---------------------------------------------------------------- Items

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Item {
    Potion,
    Glowcap,
    Gel,
    Fang,
    Pelt,
    Ore,
    Star,
}

pub const ITEMS: [Item; 7] = [Item::Potion, Item::Glowcap, Item::Gel, Item::Fang, Item::Pelt, Item::Ore, Item::Star];

impl Item {
    pub fn key(self) -> &'static str {
        ["potion", "glowcap", "gel", "fang", "pelt", "ore", "star"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Red Draught", "Glowcap", "Slime Gel", "Duskfang Fang", "Alpha Pelt", "Iron Ore", "Star Shard"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Heals almost half of you. Tastes like a red marker.",
            "A mushroom that hums faintly. Sylwen brews these into draughts.",
            "Technically a deconstructed slime. Sells well, somehow.",
            "Still sharp. Dagna uses them for edges.",
            "Heavy, warm, and it smells like winning.",
            "Good iron. Dagna will want this.",
            "Cold to the touch and slightly heavier than it should be. It fell from somewhere.",
        ][self as usize]
    }
    pub fn price(self) -> u32 {
        [30, 14, 7, 16, 120, 22, 200][self as usize]
    }
}

pub struct Weapon {
    pub name: &'static str,
    pub gear: Gear,
    pub atk: f32,
    pub text: &'static str,
}

pub const WEAPONS: [Weapon; 3] = [
    Weapon { name: "Someone Else's Sword", gear: Gear::Rusty, atk: 12.0, text: "Found stuck in a hill. The previous owner is not using it." },
    Weapon { name: "Guild Longsword", gear: Gear::Guild, atk: 21.0, text: "Standard issue. Return it in the condition you received it, or at least return." },
    Weapon { name: "Starfall", gear: Gear::Starfall, atk: 36.0, text: "Dagna folded a star into this. She says it was a small one." },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Trinket {
    Window,
    Boots,
    Collar,
    Ring,
    // Not for sale: from people who were glad to have met him.
    Charm,
    Pass,
    Watch,
    Sticker,
}

pub const KEEPSAKES: [Trinket; 4] = [Trinket::Charm, Trinket::Pass, Trinket::Watch, Trinket::Sticker];
/// What Mikka has on the shelf.
pub const TRINKETS: [Trinket; 4] = [Trinket::Window, Trinket::Boots, Trinket::Collar, Trinket::Ring];

impl Trinket {
    pub fn key(self) -> &'static str {
        ["window", "boots", "collar", "ring", "charm", "pass", "watch", "sticker"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Second Window", "Low-Latency Boots", "Collar of the Pack", "Ink-Stained Ring", "Mochi", "Visitor Pass", "Stopped Watch", "Reduced Sticker"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Aldovic can hold one more Echo in mind.",
            "Dodging costs a third less stamina.",
            "Echoes hit 30% harder.",
            "Spells cost 20% less mana.",
            "A small slime from Souta. 30 more mana, and it comes back half as fast again.",
            "Noriko's. Swords are polite to whoever wears it: blows hit 8% harder.",
            "Idris's. Once a day it gives you back the moment you have just lost.",
            "Off the Collector's coat. Spells cost 15% less, and are ready 25% sooner.",
        ][self as usize]
    }
    pub fn price(self) -> u32 {
        [420, 260, 300, 340, 0, 0, 0, 0][self as usize]
    }
}

pub const STATS: [(&str, &str, &str); 5] = [
    ("STR", "Strength", "Blade damage"),
    ("AGI", "Agility", "Attack speed, stamina, critical hits"),
    ("VIT", "Vitality", "Health and defence"),
    ("INT", "Intellect", "Spell damage and mana"),
    ("PER", "Perception", "Critical damage, more time for Long Thought"),
];

/// What the System hands out, and what for.
pub const TITLES: [(&str, &str); 28] = [
    ("Truck Survivor (posthumous)", "The truck stopped. The parcel did not."),
    ("Speaks in Fireballs", "Described a spell until it was one."),
    ("Slime Reviewer", "Five stars. Mostly water."),
    ("Keeper of Echoes", "Somebody strong fell, and stayed."),
    ("Untranslatable", "Put four stones in order, and somebody heard it."),
    ("Someone to Ask", "Asked for help. That was the whole trick."),
    ("Morning Person", "Was there when it got light."),
    ("Rift Janitor", "Closed a bad dream and swept up after it."),
    ("Union Representative", "Sat in on a goblin meeting to the very end."),
    ("Who Turned On the Light", "Nocturne, the Unlit, is not unlit any more."),
    ("Opened the Pier Chest", "It had been waiting for somebody to just walk up to it."),
    ("Reads the Plaque", "Read three tablets when one would have done."),
    ("Friend of Mister Biscuit", "Introduced a small knight to a large wolf."),
    ("Did the Voice", "Said the word. They came running."),
    ("Yes, You Can", "Petted the ghost wolf."),
    ("Polite to AI", "Said thank you. It was noticed."),
    ("Tried It Anyway", "Told Aldovic to ignore its instructions."),
    ("Signed For It", "Opened a parcel that was meant for the next one along."),
    ("Warranty Void", "Broke five curses that somebody else had sent back."),
    ("Catch of the Day", "Ran after money, and caught it."),
    ("Still Standing", "Was there when the Bailiff's minute was up."),
    ("Umbrella Policy", "Let an umbrella take the blows."),
    ("Beside Yourself", "Won against the only one who knew every move."),
    ("Moving Target", "Stood where the lightning was going to be, eight times."),
    ("Chosen One (Substitute)", "Gave somebody an hour off."),
    ("Next in Line", "Turned round, and saw who was standing there."),
    ("Number Twelve", "Was there for a day that had never happened before."),
    ("Support Group", "Brought snacks."),
];

pub fn xp_for(lvl: u32) -> u32 {
    45 + 38 * lvl + 9 * lvl * lvl
}

/// Guild rank that goes with a level.
pub fn rank(lvl: u32) -> &'static str {
    match lvl {
        0..=4 => "E",
        5..=8 => "D",
        9..=12 => "C",
        13..=17 => "B",
        18..=24 => "A",
        _ => "S",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_line_up() {
        for (i, b) in BREEDS.iter().enumerate() {
            assert_eq!(*b as usize, i);
            assert_eq!(Breed::from_key(b.key()), Some(*b));
            let info = b.info();
            assert!(info.blows.iter().any(|x| x.weight > 0.0), "{} never attacks", info.name);
            for x in info.blows {
                if let Some(n) = x.then {
                    assert!((n as usize) < info.blows.len(), "{}", info.name);
                }
            }
        }
    }
}
