//! Spells are sentences: an element, a form and some adjectives. Aldovic turns
//! what the player types into one of these; the game knows how to cast them.

use super::aldovic::words::{alike, alike_in, everyday, number, split};
use crate::fx::Elem;
use crate::math::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Form {
    /// Flies at the enemy.
    Bolt,
    /// Fast, straight, goes through.
    Lance,
    /// Explodes at the target.
    Burst,
    /// Explodes around the caster.
    Nova,
    /// Falls from the sky for a while.
    Rain,
    /// Runs along the ground in a line.
    Rift,
    /// Takes hits for you.
    Ward,
    Mend,
    /// Sets the sword alight.
    Edge,
    /// Circles the caster.
    Orbit,
    /// Leaps from enemy to enemy.
    Chain,
    /// Carries the caster through the enemy.
    Step,
}

pub const FORMS: [Form; 12] = [Form::Bolt, Form::Lance, Form::Burst, Form::Nova, Form::Rain, Form::Rift, Form::Ward, Form::Mend, Form::Edge, Form::Orbit, Form::Chain, Form::Step];

impl Form {
    pub fn key(self) -> &'static str {
        ["bolt", "lance", "burst", "nova", "rain", "rift", "ward", "mend", "edge", "orbit", "chain", "step"][self as usize]
    }
    fn noun(self) -> &'static str {
        ["Bolt", "Lance", "Burst", "Nova", "Rain", "Rift", "Ward", "Mending", "Edge", "Orbit", "Chain", "Step"][self as usize]
    }
    /// Mana for a plain one, seconds to recover, damage in units of spell power.
    fn base(self) -> (f32, f32, f32) {
        match self {
            Form::Bolt => (12.0, 1.4, 1.5),
            Form::Lance => (18.0, 3.2, 2.2),
            Form::Burst => (24.0, 5.0, 2.4),
            Form::Nova => (26.0, 6.5, 2.2),
            Form::Rain => (34.0, 11.0, 0.85),
            Form::Rift => (24.0, 6.0, 1.9),
            Form::Ward => (26.0, 14.0, 2.6),
            Form::Mend => (30.0, 13.0, 2.4),
            Form::Edge => (24.0, 20.0, 0.32),
            Form::Orbit => (28.0, 15.0, 0.55),
            Form::Chain => (22.0, 4.5, 1.5),
            Form::Step => (18.0, 5.0, 2.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spell {
    pub elem: Elem,
    pub form: Form,
    pub count: u8,
    /// 0.6 small .. 1.8 huge.
    pub size: f32,
    pub homing: bool,
    pub fast: bool,
    pub leech: bool,
    pub gentle: bool,
    pub name: String,
}

/// What went into a spell, for Aldovic to talk about.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    /// The player named no element and got a guess.
    pub guessed_elem: bool,
    pub guessed_form: bool,
    /// They asked for more than fits.
    pub clipped: bool,
}

const ELEM_WORDS: [(Elem, &[&str]); 8] = [
    (Elem::Fire, &["fire", "flame", "burn", "burning", "ember", "inferno", "hot", "heat", "magma", "lava", "fireball", "blaze", "scorch", "torch", "ignite", "pyro", "fiery", "flaming", "phoenix", "napalm", "meteor"]),
    (Elem::Ice, &["ice", "frost", "freeze", "freezing", "frozen", "cold", "snow", "icicle", "glacier", "blizzard", "chill", "icy", "winter", "hail", "cryo", "iceball", "slow", "slows"]),
    (Elem::Storm, &["lightning", "thunder", "electric", "electricity", "shock", "storm", "zap", "spark", "volt", "tesla", "thunderbolt", "plasma", "stun", "stuns", "paralyze", "paralyse"]),
    (Elem::Wind, &["wind", "air", "gust", "tornado", "gale", "breeze", "hurricane", "cyclone", "whirlwind", "leaf", "leaves", "feather", "vacuum"]),
    (Elem::Earth, &["earth", "stone", "rock", "boulder", "ground", "sand", "crystal", "mountain", "quake", "earthquake", "dirt", "metal", "iron", "geo", "gravel", "mud"]),
    (Elem::Water, &["water", "tide", "wave", "ocean", "sea", "river", "aqua", "splash", "bubble", "tsunami", "hydro", "wet", "drown"]),
    (Elem::Light, &["light", "holy", "sun", "radiant", "divine", "star", "sunlight", "beam", "laser", "solar", "glow", "moon", "moonlight", "angel", "white", "golden", "bright"]),
    (Elem::Shade, &["shadow", "dark", "darkness", "void", "shade", "night", "black", "curse", "necro", "nightmare", "abyss", "gravity", "evil", "demon", "ghost", "poison"]),
];

const FORM_WORDS: [(Form, &[&str]); 12] = [
    (Form::Bolt, &["bolt", "ball", "missile", "orb", "shot", "projectile", "bullet", "dart", "throw", "shoot", "fireball", "iceball", "launch", "sphere", "gun", "kamehameha", "homing", "magic", "ranged"]),
    (Form::Lance, &["lance", "spear", "arrow", "beam", "laser", "javelin", "pierce", "ray", "needle", "icicle", "railgun", "harpoon", "sniper", "rocket"]),
    (Form::Burst, &["burst", "explosion", "explode", "blast", "bomb", "boom", "detonate", "eruption", "meteor", "nuke", "grenade", "crush", "smash", "blow", "hole", "implosion"]),
    (Form::Nova, &["nova", "around", "aoe", "shockwave", "ring", "everywhere", "everyone", "surround", "circle", "pulse", "area", "whirlwind", "tornado", "vortex", "maelstrom", "group", "groups", "crowd", "crowds", "knockback"]),
    (Form::Rain, &["rain", "storm", "fall", "falling", "hail", "shower", "sky", "above", "barrage", "blizzard", "meteors", "heavens", "bombard", "volley", "sword"]),
    (Form::Rift, &["rift", "line", "wall", "spikes", "spike", "fissure", "crack", "wave", "path", "row", "crawl", "split", "quake", "earthquake", "tsunami"]),
    (Form::Ward, &["ward", "shield", "barrier", "protect", "protection", "armor", "armour", "block", "bubble", "defend", "defense", "defence", "guard", "dome", "safe"]),
    (Form::Mend, &["heal", "healing", "mend", "cure", "restore", "health", "recover", "regenerate", "regen", "medicine", "bandage", "hp", "patch", "revive"]),
    (Form::Edge, &["enchant", "imbue", "coat", "blade", "weapon", "edge", "infuse", "sharpen", "buff", "empower"]),
    (Form::Orbit, &["orbit", "orbiting", "circling", "spinning", "satellite", "rotate", "rotating", "familiar", "swirl", "swirling", "halo", "moons"]),
    (Form::Chain, &["chain", "bounce", "bouncing", "jump", "arc", "ricochet", "spread", "link", "hop"]),
    (Form::Step, &["teleport", "blink", "dash", "step", "warp", "flash", "charge", "rush", "lunge", "zoom"]),
];

/// How many different elements a wish names outright.
pub fn elements(text: &str) -> usize {
    let words = split(&text.to_lowercase());
    ELEM_WORDS.iter().filter(|t| words.iter().any(|w| t.1[..3.min(t.1.len())].contains(&w.as_str()))).count()
}

/// Is this word in any of the tables as it stands?
fn familiar(w: &str) -> bool {
    let hit = |l: &[&str]| l.iter().any(|k| alike(w, k) > 0.9);
    everyday(w) || ELEM_WORDS.iter().any(|t| hit(t.1)) || FORM_WORDS.iter().any(|t| hit(t.1))
}

fn best<T: Copy>(words: &[String], table: &[(T, &[&str])]) -> Option<(T, f32)> {
    let known: Vec<bool> = words.iter().map(|w| familiar(w)).collect();
    let mut top: Option<(T, f32)> = None;
    for (t, list) in table {
        let mut s = 0.0f32;
        for (w, known) in words.iter().zip(&known) {
            s += list.iter().enumerate().map(|(i, k)| alike_in(w, k, *known) * if i < 6 { 1.0 } else { 0.8 }).fold(0.0, f32::max);
        }
        if s > 0.6 && top.is_none_or(|b| s > b.1) {
            top = Some((*t, s));
        }
    }
    top
}

fn any(words: &[String], list: &[&str]) -> bool {
    words.iter().any(|w| list.iter().any(|k| alike(w, k) > 0.8))
}

/// A name after "call it" or "named", tidied up, and the text without it.
fn given_name(text: &str) -> (Option<String>, String) {
    let low = text.to_lowercase();
    let none = (None, low.clone());
    // Lower-casing can change byte lengths outside ASCII; then there is no safe cut.
    if low.len() != text.len() {
        return none;
    }
    let Some((key, at)) = ["call it ", "called ", "named ", "name it "].iter().filter_map(|k| low.find(k).map(|i| (i, i + k.len()))).min() else { return none };
    // "... called Bob that explodes": the name is Bob.
    let end = [" that ", " which ", " with ", " and ", ",", "."].iter().filter_map(|k| low[at..].find(k).map(|i| at + i)).min().unwrap_or(low.len());
    if !text.is_char_boundary(at) || !text.is_char_boundary(end) {
        return none;
    }
    let s: String = text[at..end].chars().filter(|c| c.is_alphanumeric() || " '-!".contains(*c)).take(28).collect();
    let s = s.trim().trim_matches('\'').to_string();
    if s.is_empty() {
        return none;
    }
    let name = s
        .split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ");
    (Some(name), format!("{} {}", &low[..key], &low[end..]))
}

/// Reads a wish. `None`: nothing in it sounds like magic.
pub fn read(text: &str, lvl: u32) -> Option<(Spell, Notes)> {
    // The name itself must not steer the spell.
    let (named, low) = given_name(text);
    let words = split(&low);
    let homing = homes(&words);
    // Otherwise "home" is where one goes, not something a bolt does.
    let words: Vec<String> = words.into_iter().filter(|w| w != "home").collect();
    let e = best(&words, &ELEM_WORDS);
    let mut f = best(&words, &FORM_WORDS);
    if e.is_none() && f.is_none() {
        return None;
    }
    let mut notes = Notes { guessed_elem: e.is_none(), guessed_form: f.is_none(), clipped: false };
    // "Sword" alone means the blade; "rain of swords" means rain.
    if any(&words, &["sword"]) && !any(&words, &["rain", "fall", "sky", "shower", "above"]) {
        f = Some((Form::Edge, 1.0));
    }
    let form = f.map_or(Form::Bolt, |x| x.0);
    let elem = e.map_or(
        match form {
            Form::Mend | Form::Ward | Form::Lance => Elem::Light,
            Form::Step => Elem::Shade,
            Form::Chain => Elem::Storm,
            Form::Rift => Elem::Earth,
            Form::Rain => Elem::Water,
            _ => Elem::Fire,
        },
        |x| x.0,
    );
    let mut count = words.iter().filter_map(|w| number(w)).next().unwrap_or(1).clamp(1, 99);
    if any(&words, &["many", "lots", "bunch", "swarm", "several", "army", "infinite"]) {
        count = count.max(5);
    }
    let max = 2 + (lvl / 3) as i64;
    let max = max.min(7);
    if count > max {
        notes.clipped = true;
        count = max;
    }
    let mut size = 1.0f32;
    if any(&words, &["small", "tiny", "little", "mini", "cheap", "weak", "light", "modest"]) && elem != Elem::Light {
        size = 0.7;
    }
    if any(&words, &["big", "huge", "giant", "massive", "large", "enormous", "powerful", "strong", "mega", "ultimate", "strongest", "biggest", "gigantic", "overpowered", "op", "destroy", "infinite"]) {
        size = 1.45;
    }
    let cap = (1.05 + 0.05 * lvl as f32).min(1.8);
    if size > cap {
        notes.clipped = true;
        size = cap;
    }
    if any(&words, &["infinite", "infinity", "unlimited", "instakill", "everything"]) {
        notes.clipped = true;
    }
    let mut s = Spell {
        elem,
        form,
        count: count as u8,
        size,
        homing: homing || any(&words, &["homing", "seek", "seeking", "follow", "chase", "tracking", "smart", "guided", "auto"]),
        fast: any(&words, &["fast", "quick", "swift", "rapid", "speedy", "instant"]),
        leech: any(&words, &["leech", "drain", "vampire", "vampiric", "lifesteal", "siphon"]) || (form != Form::Mend && any(&words, &["heals"])),
        gentle: any(&words, &["gentle", "harmless", "pretty", "beautiful", "cute"]),
        name: String::new(),
    };
    s.name = named.unwrap_or_else(|| s.title());
    Some((s, notes))
}

/// Bolts "that home in": the verb, not the place.
pub fn homes(w: &[String]) -> bool {
    (0..w.len()).filter(|i| w[*i] == "home" || w[*i] == "homes").any(|i| {
        let near = |k: Option<&String>, l: &[&str]| k.is_some_and(|x| l.contains(&x.as_str()));
        near(w.get(i + 1), &["in", "on", "onto"]) || (i > 0 && near(w.get(i - 1), &["that", "which", "they", "auto"]))
    })
}

impl Spell {
    /// The same spell under the name it would have been given.
    pub fn fresh(&self) -> Spell {
        Spell { name: self.title(), ..self.clone() }
    }
    fn title(&self) -> String {
        let adj = match self.elem {
            Elem::Fire => ["Ember", "Cinder", "Blazing"],
            Elem::Ice => ["Frost", "Rime", "Glacial"],
            Elem::Storm => ["Spark", "Thunder", "Tempest"],
            Elem::Wind => ["Gale", "Zephyr", "Howling"],
            Elem::Earth => ["Stone", "Granite", "Titan"],
            Elem::Water => ["Tide", "Rain", "Deluge"],
            Elem::Light => ["Dawn", "Radiant", "Solar"],
            Elem::Shade => ["Dusk", "Umbral", "Abyssal"],
        };
        let a = adj[if self.size < 0.9 { 0 } else if self.size > 1.2 { 2 } else { 1 }];
        let n = match self.count {
            0 | 1 => "",
            2 => "Twin ",
            3 => "Triple ",
            4 => "Fourfold ",
            5 => "Fivefold ",
            6 => "Sixfold ",
            _ => "Sevenfold ",
        };
        let pre = if self.homing {
            "Seeking "
        } else if self.leech {
            "Thirsting "
        } else if self.fast {
            "Swift "
        } else {
            ""
        };
        let many = matches!(self.form, Form::Bolt | Form::Lance | Form::Orbit | Form::Chain | Form::Burst);
        format!("{pre}{}{a} {}", if many { n } else { "" }, self.form.noun())
    }

    /// One plain sentence about what it does.
    pub fn text(&self) -> String {
        let e = self.elem.name();
        let n = self.count;
        let how = match self.form {
            Form::Bolt if n > 1 => format!("{n} bolts of {e}"),
            Form::Bolt => format!("a bolt of {e}"),
            Form::Lance if n > 1 => format!("{n} lances of {e} that pass through everything"),
            Form::Lance => format!("a lance of {e} that passes through everything"),
            Form::Burst if n > 1 => format!("{n} explosions of {e} at the target"),
            Form::Burst => format!("an explosion of {e} at the target"),
            Form::Nova => format!("a ring of {e} around you"),
            Form::Rain => format!("{e} falling from the sky for a while"),
            Form::Rift => format!("{e} racing along the ground ahead"),
            Form::Ward => format!("a shield of {e} that answers back when struck"),
            Form::Mend => format!("healing, by way of {e}"),
            Form::Edge => format!("{e} along your blade"),
            Form::Orbit => format!("{} orbs of {e} circling you", n.max(2)),
            Form::Chain => format!("{e} that leaps between enemies"),
            Form::Step => format!("a step through {e}, and through whoever is in the way"),
        };
        let mut extra = vec![];
        if self.homing {
            extra.push("it seeks its target");
        }
        if self.fast {
            extra.push("it is quick to cast again");
        }
        if self.leech {
            extra.push("it gives part of the damage back as health");
        }
        if self.size > 1.2 {
            extra.push("it is large");
        }
        if extra.is_empty() {
            how
        } else {
            format!("{how}; {}", extra.join(", "))
        }
    }

    pub fn cost(&self) -> f32 {
        let many = 1.0 + 0.32 * (self.count as f32 - 1.0);
        let extra = 1.0 + 0.15 * self.homing as u8 as f32 + 0.15 * self.fast as u8 as f32 + 0.25 * self.leech as u8 as f32;
        (self.form.base().0 * many * self.size.powf(1.3) * extra * if self.gentle { 0.5 } else { 1.0 }).round()
    }
    pub fn cooldown(&self) -> f32 {
        self.form.base().1 * (0.75 + 0.25 * self.size) * if self.fast { 0.6 } else { 1.0 }
    }
    /// Damage (or healing, or shielding) of one part, in units of spell power.
    pub fn force(&self) -> f32 {
        let many = matches!(self.form, Form::Bolt | Form::Lance | Form::Burst | Form::Chain);
        let share = if many { (1.0 + 0.45 * (self.count as f32 - 1.0)) / self.count as f32 } else { 1.0 };
        self.form.base().2 * share * (0.45 + 0.55 * self.size) * if self.gentle { 0.4 } else { 1.0 }
    }

    /// One line for the save file.
    pub fn store(&self) -> String {
        format!(
            "{} {} {} {} {}{}{}{} {}",
            self.elem.name(),
            self.form.key(),
            self.count,
            self.size,
            self.homing as u8,
            self.fast as u8,
            self.leech as u8,
            self.gentle as u8,
            self.name
        )
    }
    pub fn load(s: &str) -> Option<Spell> {
        let mut p = s.splitn(6, ' ');
        let elem = Elem::from_name(p.next()?)?;
        let key = p.next()?;
        let form = FORMS.into_iter().find(|f| f.key() == key)?;
        let count = p.next()?.parse::<u8>().ok()?.clamp(1, 7);
        let size = p.next()?.parse::<f32>().ok().filter(|s| s.is_finite())?.clamp(0.5, 1.8);
        let flags = p.next()?.as_bytes().to_vec();
        let on = |i: usize| flags.get(i) == Some(&b'1');
        let name: String = p.next()?.chars().take(32).collect();
        Some(Spell { elem, form, count, size, homing: on(0), fast: on(1), leech: on(2), gentle: on(3), name })
    }
}

/// Where the parts of a rain come down: spread over `r`, different every time.
pub fn scatter(rng: &mut Rng, r: f32) -> glam::Vec3 {
    let d = rng.in_disc() * r;
    glam::Vec3::new(d.x, 0.0, d.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> Spell {
        read(s, 12).unwrap_or_else(|| panic!("{s}")).0
    }

    #[test]
    fn wishes_are_understood() {
        let t = [
            ("a fireball please", Elem::Fire, Form::Bolt),
            ("throw three ice spears", Elem::Ice, Form::Lance),
            ("I want lightning that jumps between enemies", Elem::Storm, Form::Chain),
            ("heal me", Elem::Light, Form::Mend),
            ("make my sword burn", Elem::Fire, Form::Edge),
            ("a shield of water", Elem::Water, Form::Ward),
            ("rain of swords made of light", Elem::Light, Form::Rain),
            ("stone spikes in a line", Elem::Earth, Form::Rift),
            ("teleport behind them in shadow", Elem::Shade, Form::Step),
            ("huge explosion", Elem::Fire, Form::Burst),
            ("orbs of wind orbiting me", Elem::Wind, Form::Orbit),
            ("push everyone around me away with wind", Elem::Wind, Form::Nova),
            ("a giant laser", Elem::Light, Form::Lance),
            ("lightnign bolt", Elem::Storm, Form::Bolt),
            ("blizzard", Elem::Ice, Form::Rain),
        ];
        for (s, e, f) in t {
            let x = r(s);
            assert_eq!((x.elem, x.form), (e, f), "{s} became {x:?}");
        }
        assert_eq!(r("throw three ice spears").count, 3);
        assert!(r("huge explosion").size > 1.2);
        assert!(read("what a nice day", 5).is_none());
    }

    #[test]
    fn some_seek_their_target() {
        for s in ["Three fire bolts that home in", "a light lance that homes in on them", "two ice spears that home", "a homing fireball", "make me a fire spell that chases enemies"] {
            assert!(r(s).homing, "{s}");
        }
        for s in ["three fire bolts", "a fireball to take home", "a warm light for my home"] {
            assert!(!r(s).homing, "{s}");
        }
    }

    #[test]
    fn names_and_storage() {
        assert_eq!(r("throw three ice spears").name, "Triple Rime Lance");
        assert_eq!(r("a fireball called uncle bob").name, "Uncle Bob");
        assert_eq!(r("a fireball called ice cream").elem, Elem::Fire);
        for s in ["seven homing fire bolts", "small fast heal", "a vampiric shadow lance named Bite Me"] {
            let a = r(s);
            assert_eq!(Spell::load(&a.store()), Some(a));
        }
        assert!(Spell::load("fire bolt x").is_none());
    }

    #[test]
    fn more_costs_more() {
        assert!(r("three fire bolts").cost() > r("a fire bolt").cost());
        assert!(r("huge fire bolt").cost() > r("small fire bolt").cost());
        // Early on there is a limit, and Aldovic knows it was reached.
        let (s, n) = read("a hundred giant fireballs", 1).unwrap();
        assert!(n.clipped && s.count == 2);
    }
}
