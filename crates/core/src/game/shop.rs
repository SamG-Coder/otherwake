//! Coins, ore and points: everything that is traded for something better, and whoever stands
//! behind the counter.

use super::cam::Stand;
use super::data::*;
use super::json::{object, quote};
use super::{Act, Game};
use crate::doll::Mood;
use crate::fx::{EMBER, SYSTEM};
use crate::gesture::{Gesture, Say};
use crate::math::*;
use crate::rig::bone;
use glam::{Quat, Vec3, Vec4};

/// What something costs: glims and things.
pub type Price = (u32, &'static [(Item, u32)]);

/// Making the present blade a little better, five times.
const EDGES: [Price; 5] = [
    (40, &[(Item::Ore, 1), (Item::Fang, 1)]),
    (90, &[(Item::Ore, 2), (Item::Fang, 2)]),
    (170, &[(Item::Ore, 3), (Item::Fang, 3)]),
    (280, &[(Item::Ore, 4), (Item::Pelt, 1)]),
    (450, &[(Item::Ore, 5), (Item::Star, 1)]),
];
const CAPS: Price = (0, &[(Item::Glowcap, 3)]);
const DRAUGHT: Price = (45, &[]);
/// What Mikka takes.
const TAKES: [Item; 4] = [Item::Gel, Item::Fang, Item::Pelt, Item::Ore];

/// What is said over a counter.
struct Words {
    title: &'static str,
    hello: &'static str,
    bought: &'static [&'static str],
    sold: &'static [&'static str],
    back: &'static str,
    short: &'static str,
}

fn words(shop: &str) -> Words {
    match shop {
        "forge" => Words {
            title: "Dagna's Forge",
            hello: "Ore and coin. In that order.",
            bought: &["There. Thank the ore, not me.", "That'll cut. Mind your thumbs.", "Better. It has stopped crying.", "Nine strokes. The tenth would have been showing off."],
            sold: &[],
            back: "",
            short: "No ore, no edge. The fire is patient. I'm not.",
        },
        "brew" => Words {
            title: "Sylwen's Herbs",
            hello: "Three caps, one draught.",
            bought: &["Drink it slowly. Or don't. It tastes the same.", "The caps say you're welcome. I'm translating freely.", "Keep the bottle. I have two hundred years of bottles.", "Another one. You do fall over a lot, I hear."],
            sold: &[],
            back: "",
            short: "Three caps. The arithmetic hasn't changed in a century.",
        },
        _ => Words {
            title: "Mikka's Marvels",
            hello: "Everything's for sale!",
            bought: &["Sold! To the tall one with the glowing friend!", "It suits you! It would suit anyone, that's why I stock it!", "A bargain! For one of us!", "Excellent choice! There were four, and that was one of them!"],
            sold: &["I know somebody who needs exactly this. I don't. But I will!", "Ooh, sticky. I'll take it!", "Pleasure doing business! Mostly mine!"],
            back: "Missed it already? Same price. I'm not a monster.",
            short: "Come back when you're richer! I'll still be charming!",
        },
    }
}

/// Someone behind a counter, while we look at what they have.
pub struct Stall {
    /// An index into `folk`.
    pub with: usize,
    line: &'static str,
    /// How long ago they said it.
    pub said: f32,
    pub mood: Mood,
    /// What went over the counter since we came. It can be had back.
    sold: Vec<(Item, u32)>,
    /// How often something was bought.
    n: usize,
    /// Their eyes at rest, and from which side we look at them.
    eyes: Vec3,
    side: f32,
}

struct Offer {
    id: String,
    pic: &'static str,
    title: String,
    text: String,
    price: Price,
    /// How many of it are in the bag.
    own: u32,
    /// Already yours, or nothing left to do.
    done: bool,
}

impl Game {
    fn offers(&self, shop: &str) -> Vec<Offer> {
        let s = &self.sheet;
        let mut out = vec![];
        match shop {
            "forge" => {
                let w = &WEAPONS[s.weapon];
                let p = s.plus as usize;
                let pic = ["sword0", "sword1", "sword2"][s.weapon];
                if p < EDGES.len() {
                    let a = s.atk() as u32;
                    out.push(Offer { id: "edge".into(), pic, title: format!("{} +{}", w.name, p + 1), text: format!("Attack {a} \u{2192} {}", a + 3), price: EDGES[p], own: 0, done: false });
                } else {
                    out.push(Offer { id: "edge".into(), pic, title: format!("{} +5", w.name), text: "As sharp as it gets. Any sharper and it would cut the conversation.".into(), price: (0, &[]), own: 0, done: true });
                }
            }
            "brew" => {
                let own = s.item(Item::Potion);
                for (id, text, price) in [("caps", Item::Potion.text(), CAPS), ("draught", "The same, for people in a hurry.", DRAUGHT)] {
                    out.push(Offer { id: id.into(), pic: "potion", title: Item::Potion.name().into(), text: text.into(), price, own, done: false });
                }
            }
            "mikka" => {
                for (i, t) in TRINKETS.iter().enumerate() {
                    out.push(Offer { id: format!("trinket{i}"), pic: t.key(), title: t.name().into(), text: t.text().into(), price: (t.price(), &[]), own: 0, done: s.has(*t) });
                }
            }
            _ => {}
        }
        out
    }

    /// What Dagna wants for the next edge, or nothing if there is none left to give.
    pub fn next_edge(&self) -> Option<Price> {
        EDGES.get(self.sheet.plus as usize).copied()
    }

    fn affords(&self, p: &Price) -> bool {
        self.sheet.gold >= p.0 && p.1.iter().all(|(i, n)| self.sheet.item(*i) >= *n)
    }

    pub fn shop(&self, shop: &str) -> String {
        let w = words(shop);
        let rows: Vec<String> = self
            .offers(shop)
            .iter()
            .map(|o| {
                let mut cost = vec![];
                if o.price.0 > 0 {
                    cost.push(format!("[\"coin\",\"Glims\",{},{}]", o.price.0, self.sheet.gold));
                }
                for (i, n) in o.price.1 {
                    cost.push(format!("[{},{},{n},{}]", quote(i.key()), quote(i.name()), self.sheet.item(*i)));
                }
                object(|j| {
                    j.str("id", &o.id).str("p", o.pic).str("t", &o.title).str("x", &o.text).list("cost", &cost).int("own", o.own).yes("done", o.done).yes("ok", !o.done && self.affords(&o.price));
                })
            })
            .collect();
        let thing = |i: Item, n: u32, note: &str| {
            object(|j| {
                j.str("k", i.key()).str("t", i.name()).str("x", i.text()).int("n", n).int("pays", i.price()).str("note", note);
            })
        };
        let (mut sells, mut back) = (vec![], vec![]);
        if shop == "mikka" {
            let edge = self.next_edge();
            for i in TAKES.into_iter().filter(|i| self.sheet.item(*i) > 0) {
                let wants = edge.and_then(|e| e.1.iter().find(|x| x.0 == i)).map_or(0, |x| x.1);
                let note = if wants > 0 { format!("Dagna needs {wants} of these for the next edge.") } else { String::new() };
                sells.push(thing(i, self.sheet.item(i), &note));
            }
            back = self.stall.iter().flat_map(|s| &s.sold).filter(|x| x.1 > 0).map(|x| thing(x.0, x.1, "")).collect();
        }
        object(|j| {
            j.str("k", shop).str("t", w.title).str("x", self.stall.as_ref().map_or(w.hello, |s| s.line)).int("gold", self.sheet.gold);
            j.list("rows", &rows).yes("trades", shop == "mikka").list("sells", &sells).list("back", &back);
        })
    }

    pub fn buy(&mut self, id: &str) -> bool {
        let Some((shop, o)) = ["forge", "brew", "mikka"].iter().find_map(|s| self.offers(s).into_iter().find(|o| o.id == id).map(|o| (*s, o))) else { return false };
        if o.done || !self.affords(&o.price) {
            self.fx.ui("deny");
            self.vendor(words(shop).short, Mood::named("flat"), Gesture::Shake);
            return false;
        }
        self.sheet.gold -= o.price.0;
        for (i, n) in o.price.1 {
            self.sheet.items[*i as usize] -= n;
        }
        match id {
            "edge" => {
                self.sheet.plus += 1;
                self.fx.ui("anvil");
            }
            "caps" | "draught" => {
                self.sheet.items[Item::Potion as usize] += 1;
                self.fx.ui("brew");
            }
            _ => {
                if let Some(n) = id.strip_prefix("trinket").and_then(|n| n.parse::<u32>().ok()) {
                    self.sheet.trinkets |= 1 << n;
                }
                self.fx.ui("coin");
            }
        }
        let lines = words(shop).bought;
        let n = self.stall.as_mut().map_or(0, |s| {
            s.n += 1;
            s.n - 1
        });
        self.vendor(lines[n % lines.len()], Mood::named(["glad", "smug", "proud"][n % 3]), if n.is_multiple_of(2) { Gesture::Nod } else { Gesture::Open });
        self.save();
        true
    }

    /// Hands `n` of something over the counter.
    pub fn sell(&mut self, key: &str, n: u32) -> bool {
        let Some(i) = TAKES.into_iter().find(|i| i.key() == key) else { return false };
        let n = n.min(self.sheet.item(i));
        if n == 0 {
            self.fx.ui("deny");
            return false;
        }
        self.sheet.items[i as usize] -= n;
        self.sheet.gold += n * i.price();
        self.fx.ui("coin");
        let k = self.stall.as_mut().map_or(0, |s| {
            match s.sold.iter_mut().find(|x| x.0 == i) {
                Some(x) => x.1 += n,
                None => s.sold.push((i, n)),
            }
            s.n += 1;
            s.n
        });
        let lines = words("mikka").sold;
        self.vendor(lines[k % lines.len()], Mood::named("smug"), Gesture::Both);
        self.save();
        true
    }

    /// Takes something back for what it was sold for.
    pub fn buy_back(&mut self, key: &str, n: u32) -> bool {
        let gold = self.sheet.gold;
        let Some(x) = self.stall.as_mut().and_then(|s| s.sold.iter_mut().find(|x| x.0.key() == key)) else { return false };
        let n = n.min(x.1).min(gold / x.0.price());
        if n == 0 {
            self.fx.ui("deny");
            return false;
        }
        x.1 -= n;
        let i = x.0;
        self.sheet.items[i as usize] += n;
        self.sheet.gold -= n * i.price();
        self.fx.ui("coin");
        self.vendor(words("mikka").back, Mood::named("happy"), Gesture::Open);
        self.save();
        true
    }

    // ------------------------------------------------------------ Across the counter

    pub fn open_stall(&mut self, shop: &str, with: usize) {
        let hero = self.hero.pos;
        self.folk[with].turn_to = Some(hero);
        let mut s = Stall { with, line: words(shop).hello, said: 9.0, mood: Mood::default(), sold: vec![], n: 0, eyes: Vec3::ZERO, side: 1.0 };
        s.eyes = self.their_eyes(with);
        let room = |side: f32| {
            let (eye, _) = self.across(&Stall { sold: vec![], side, ..s });
            self.world.clear(s.eyes, eye, 0.16) + self.world.sees(s.eyes, eye) as u8 as f32
        };
        s.side = if room(-1.0) > room(1.0) + 0.05 { -1.0 } else { 1.0 };
        self.stall = Some(s);
    }
    pub fn close_stall(&mut self) {
        if let Some(f) = self.stall.take().and_then(|s| self.folk.get_mut(s.with)) {
            f.turn_to = None;
            f.say = None;
            f.body.speak = 0.0;
            self.hero.alone = self.hero.alone.max(5.0);
        }
    }

    /// They say something and mean it.
    fn vendor(&mut self, line: &'static str, mood: Option<Mood>, what: Gesture) {
        let Some(s) = &mut self.stall else { return };
        s.line = line;
        s.said = 0.0;
        s.mood = mood.unwrap_or_default();
        self.folk[s.with].gesture(Say::new(what, 1.4));
    }

    fn their_eyes(&self, i: usize) -> Vec3 {
        let b = &self.folk[i].body;
        b.joint(bone::HEAD) + Vec3::Y * 0.125 * b.scale(&self.stage) * self.stage.rig(b.kind).head
    }

    pub fn step_stall(&mut self, real: f32) {
        let Some(with) = self.stall.as_ref().map(|s| s.with) else { return };
        let eyes = self.their_eyes(with);
        let s = self.stall.as_mut().unwrap();
        s.said += real;
        s.eyes = s.eyes.lerp(eyes, 1.0 - (-2.2 * real).exp());
        let speaks = s.said < s.line.len() as f32 / 34.0;
        let b = &mut self.folk[with].body;
        b.speak = damp(b.speak, speaks as u8 as f32, 12.0, real);
    }

    /// Where we stand and which way we look, before anything gets in the way.
    fn across(&self, s: &Stall) -> (Vec3, Vec3) {
        let d = flat(s.eyes - self.hero.pos).normalize_or(Vec3::NEG_Z);
        let r = Vec3::new(-d.z, 0.0, d.x) * s.side;
        let eye = s.eyes - d * 1.85 + r * 0.62 + Vec3::Y * 0.02;
        (eye, s.eyes - Vec3::Y * 0.21 - eye)
    }

    /// Whoever sells stands on the left; what they sell is written on the right.
    pub fn stall_stand(&self) -> Option<Stand> {
        let s = self.stall.as_ref()?;
        let (eye, to) = self.across(s);
        let mut fov: f32 = 0.56;
        let free = self.world.clear(s.eyes, eye, 0.16);
        let k = if free < 1.0 { (free - 0.04).max(0.35) } else { 1.0 };
        let eye = s.eyes.lerp(eye, k);
        fov = (2.0 * ((fov * 0.5).tan() / k).atan()).min(1.0);
        let aside = (0.47 * self.aspect * (fov * 0.5).tan()).atan();
        Some(Stand { eye, look: eye + Quat::from_rotation_y(-aside) * to.normalize_or(Vec3::NEG_Z) * 4.0, fov, ease: -1.0 })
    }
    pub fn stall_lens(&self, eye: Vec3) -> Option<Vec4> {
        self.stall.as_ref().map(|s| Vec4::new(eye.distance(s.eyes), 0.0085, 0.34, 1.0))
    }

    // ------------------------------------------------------------ Points and spells

    /// One point into one stat.
    pub fn spend(&mut self, stat: usize) -> bool {
        if self.sheet.points == 0 || stat >= STATS.len() {
            return false;
        }
        let (hp, mp) = (self.sheet.max_hp(), self.sheet.max_mp());
        self.sheet.points -= 1;
        self.sheet.stats[stat] += 1;
        self.fresh[stat] += 1;
        // What was gained is there at once.
        self.hero.hp += self.sheet.max_hp() - hp;
        self.hero.mp += self.sheet.max_mp() - mp;
        self.fx.ui("point");
        if self.sheet.points == 0 {
            self.save();
        }
        true
    }
    /// Takes one back, as long as the window is still open.
    pub fn unspend(&mut self, stat: usize) -> bool {
        if self.fresh.get(stat).is_none_or(|n| *n == 0) {
            return false;
        }
        let (hp, mp) = (self.sheet.max_hp(), self.sheet.max_mp());
        self.fresh[stat] -= 1;
        self.sheet.points += 1;
        self.sheet.stats[stat] -= 1;
        self.hero.hp = (self.hero.hp + self.sheet.max_hp() - hp).max(1.0);
        self.hero.mp = (self.hero.mp + self.sheet.max_mp() - mp).max(0.0);
        self.fx.ui("dismiss");
        true
    }
    /// The window closes: what was spent is spent.
    pub fn settle(&mut self) {
        if std::mem::take(&mut self.fresh).iter().sum::<u32>() > 0 {
            let p = self.hero.pos;
            self.fx.pillar(p, SYSTEM * 0.5, 0.7, 4.0, 0.8);
            self.save();
        }
    }

    /// Puts a spell into a slot.
    pub fn learn(&mut self, slot: usize, s: super::spell::Spell) {
        let slot = slot.min(3);
        let first = self.sheet.spells.iter().all(|x| x.is_none());
        self.sheet.spells[slot] = Some(s);
        self.hero.cools[slot] = 0.0;
        let p = self.hero.pos;
        self.fx.runes(p + Vec3::Y * 0.5, EMBER, 16, 1.0);
        self.fx.ui("spell_learned");
        if first {
            self.title("Speaks in Fireballs");
        }
        if self.story.beat == super::story::Beat::Craft && !matches!(self.hero.act, Act::Dead) {
            self.next_beat();
        }
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use crate::game::data::Item;
    use crate::game::bout::real_world as game;

    #[test]
    fn a_counter_gives_back_what_it_took() {
        let mut g = game();
        g.sheet.items[Item::Ore as usize] = 5;
        g.sheet.gold = 10;
        let i = g.folk.iter().position(|f| f.key() == "mikka").unwrap();
        g.open_stall("mikka", i);
        assert!(g.quiet() && g.stand().is_some());
        assert!(g.sell("ore", 3) && !g.sell("potion", 1));
        assert_eq!((g.sheet.item(Item::Ore), g.sheet.gold), (2, 10 + 66));
        assert!(g.shop("mikka").contains("\"back\":[{\"k\":\"ore\""));
        assert!(g.buy_back("ore", 9));
        assert_eq!((g.sheet.item(Item::Ore), g.sheet.gold), (5, 10));
        g.close_stall();
        assert!(!g.quiet() && !g.buy_back("ore", 1));
    }

    #[test]
    fn points_can_be_taken_back_until_the_window_closes() {
        let mut g = game();
        g.sheet.points = 2;
        let (hp, vit) = (g.hero.hp, g.sheet.stats[2]);
        assert!(g.spend(2) && g.spend(2) && !g.spend(2));
        assert!(g.hero.hp > hp);
        assert!(g.unspend(2) && !g.unspend(0));
        assert_eq!((g.sheet.points, g.sheet.stats[2]), (1, vit + 1));
        g.settle();
        assert!(!g.unspend(2));
    }
}
