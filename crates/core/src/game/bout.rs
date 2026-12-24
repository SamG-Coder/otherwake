//! A bot that fights, so that balance is measured rather than guessed.

use super::data::*;
use super::hero::Act;
use super::{spell, Btn, Game, Input};
use crate::doll::Stage;
use crate::math::*;
use crate::scene::Library;
use crate::terrain::Terrain;
use crate::world::World;
use glam::Vec2;

pub fn real_world() -> Game {
    let mut lib = Library::default();
    let world = World::build(Terrain::generate(), &mut lib);
    let mut g = Game::new(world, Stage::bare());
    g.nests.clear();
    g
}

pub struct Outcome {
    pub won: bool,
    pub time: f32,
    /// Damage taken, in units of full health.
    pub harm: f32,
    pub hits: u32,
}

/// Equips someone who got to this level the usual way.
pub fn equip(g: &mut Game, lvl: u32) {
    let s = &mut g.sheet;
    *s = super::hero::Sheet::default();
    s.lvl = lvl;
    // Three points a level: half of them into strength.
    let pts = 3 * (lvl - 1);
    for i in 0..pts {
        s.stats[[0, 2, 0, 1, 0, 3][i as usize % 6]] += 1;
    }
    s.weapon = if lvl >= 11 { 2 } else if lvl >= 6 { 1 } else { 0 };
    s.plus = if lvl >= 11 { 1 } else if lvl >= 8 { 2 } else if lvl >= 4 { 1 } else { 0 };
    s.spells[0] = Some(spell::read("two fire bolts", lvl).unwrap().0);
    s.spells[1] = Some(spell::read("chain lightning", lvl).unwrap().0);
    s.items[0] = 3;
}

/// Plays with a certain skill: the chance to answer an attack properly, 0..1.
pub struct Bot {
    pub input: Input,
    pub skill: f32,
    pub t: f32,
    rng: Rng,
    /// Which attack was already thought about, and what was decided.
    seen: Option<(u32, f32, bool)>,
    tap: f32,
}

impl Bot {
    pub fn new(skill: f32, seed: u64) -> Bot {
        Bot { input: Input::default(), skill, t: 0.0, rng: Rng::new(seed ^ 99), seen: None, tap: 0.0 }
    }
    /// Lets go of everything, before deciding anew.
    pub fn relax(&mut self, dt: f32) {
        self.t += dt;
        self.tap -= dt;
        self.input.mv = Vec2::ZERO;
        for b in [Btn::Attack, Btn::Guard, Btn::Dodge, Btn::Jump, Btn::Spell1, Btn::Spell2, Btn::Potion, Btn::Focus, Btn::Assist, Btn::Use, Btn::Echo, Btn::Resonate] {
            self.input.release(b);
        }
    }
    /// Presses a button now and then rather than every frame.
    pub fn tap(&mut self, b: Btn, every: f32) {
        if self.tap <= 0.0 {
            self.input.press(b);
            self.tap = every;
        }
    }

    /// Does something sensible about the nearest enemy. False if there is none within `range`.
    pub fn fight(&mut self, g: &mut Game, range: f32) -> bool {
        let near = g.foes.iter().filter(|f| f.hostile() && f.pos.distance(g.hero.pos) < range).min_by(|a, b| a.pos.distance(g.hero.pos).total_cmp(&b.pos.distance(g.hero.pos)));
        let Some(f) = near else { return false };
        let (skill, t) = (self.skill, self.t);
        let d = flat(f.pos - g.hero.pos);
        let gap = d.length() - f.radius();
        // The view follows the fight, so forward means towards the enemy.
        g.cam.yaw = dir_yaw(d);
        // Is anything about to land?
        let danger = g
            .foes
            .iter()
            .filter(|f| f.hostile() && !f.struck)
            .filter_map(|f| f.current().map(|b| (f, b)))
            .map(|(f, b)| (f.id, f.times(&g.stage).0 - f.t, b, flat(f.pos - g.hero.pos).length() - f.radius()))
            .filter(|x| x.1 < 0.30 && x.3 < 9.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        // The king's night can only be outlasted behind a ward.
        let doom = g.foes.iter().any(|f| f.hostile() && !f.struck && f.current().is_some_and(|b| b.extra == Extra::Nightfall));
        let mut busy = false;
        if doom && g.hero.assist <= 0.0 && self.rng.chance(0.05) {
            self.input.press(Btn::Assist);
        } else if let Some((id, eta, b, _)) = danger {
            let new = self.seen.is_none_or(|s| s.0 != id || t - s.1 > 0.8);
            if new {
                self.seen = Some((id, t, self.rng.chance(skill)));
            }
            if self.seen.unwrap().2 {
                busy = true;
                if b.parry && !b.heavy && !b.mark {
                    if eta < 0.10 {
                        self.input.press(Btn::Guard);
                    }
                } else if eta < 0.16 && self.tap <= 0.0 {
                    self.input.mv = Vec2::new(0.6, 0.8);
                    self.input.press(Btn::Dodge);
                    self.tap = 0.5;
                }
            }
        }
        // Waves are jumped.
        for w in &g.waves {
            let away = flat(g.hero.pos - w.pos).length() - w.r;
            if away > 0.0 && away < 2.4 && !w.done && self.rng.chance(skill) {
                self.input.press(Btn::Jump);
            }
        }
        if !busy && self.tap <= 0.0 {
            if gap < 5.0 && self.rng.chance(0.03) && (g.reso.ready() || g.resonating() && g.reso.left < 4.0) {
                self.input.press(Btn::Resonate);
                self.tap = 0.3;
            } else if g.hero.hp < g.sheet.max_hp() * 0.48 && g.hero.assist <= 0.0 {
                // Everyone forgets about Aldovic in the heat of the moment, sometimes.
                if self.rng.chance(0.05) {
                    self.input.press(Btn::Assist);
                }
            } else if g.hero.hp < g.sheet.max_hp() * 0.35 && g.sheet.item(Item::Potion) > 0 {
                self.input.press(Btn::Potion);
                self.tap = 0.3;
            } else if gap > 1.9 {
                self.input.mv = Vec2::Y;
                if gap > 3.5 && g.sheet.spells[0].is_some() && g.hero.cools[0] <= 0.0 && g.hero.mp > g.cost(0) && self.rng.chance(0.03) {
                    self.input.press(Btn::Spell1);
                    self.tap = 0.2;
                }
            } else {
                self.input.press(Btn::Attack);
                self.tap = 0.22;
            }
        }
        true
    }

    /// Lets time pass with the buttons as they are.
    pub fn play(&mut self, g: &mut Game, dt: f32) {
        g.update(dt, self.input);
        self.input.after();
    }
}

pub fn bout(g: &mut Game, breed: Breed, n: usize, lvl: u32, foe_lvl: u32, skill: f32, seed: u64) -> Outcome {
    equip(g, lvl);
    g.reset();
    g.said.clear();
    g.rng = Rng::new(seed);
    let p = g.world.terrain.at(Vec2::new(-150.0, 185.0));
    g.hero = super::hero::Hero::new(&g.stage, &g.sheet, p, 0.6);
    g.cam.jump(p, 0.6);
    for i in 0..n {
        let a = 0.6 + (i as f32 - (n - 1) as f32 * 0.5) * 0.5;
        let k = g.spawn(breed, foe_lvl, p + yaw_dir(a) * 7.0, a + PI, usize::MAX);
        g.foes[k].aware = true;
        g.foes[k].set(super::foe::State::Circle);
    }
    let mut bot = Bot::new(skill, seed);
    let dt = 1.0 / 60.0;
    let (mut hits, mut harm, mut hp) = (0, 0.0, g.hero.hp);
    while bot.t < 240.0 {
        bot.relax(dt);
        bot.fight(g, 1e9);
        bot.play(g, dt);
        g.events();
        if g.hero.hp < hp - 0.5 {
            hits += 1;
            harm += (hp - g.hero.hp) / g.sheet.max_hp();
        }
        hp = g.hero.hp;
        if g.hero.act == Act::Dead || !g.foes.iter().any(|f| f.hostile()) {
            break;
        }
    }
    Outcome { won: g.hero.act != Act::Dead && bot.t < 239.0, time: bot.t, harm, hits }
}

/// Who, how many, hero's level, their level, seconds it may take, for middling players.
pub const LADDER: [(Breed, usize, u32, u32, (f32, f32)); 13] = [
    (Breed::Slime, 1, 1, 1, (1.0, 12.0)),
    (Breed::Slime, 3, 1, 1, (3.0, 30.0)),
    (Breed::Moss, 1, 2, 2, (2.0, 15.0)),
    (Breed::Wolf, 2, 3, 3, (4.5, 35.0)),
    (Breed::Wolf, 3, 4, 4, (5.5, 45.0)),
    (Breed::Alpha, 1, 5, 5, (22.0, 80.0)),
    (Breed::Cutter, 3, 6, 6, (6.0, 45.0)),
    (Breed::Foreman, 1, 7, 7, (18.0, 75.0)),
    (Breed::Golem, 1, 8, 8, (35.0, 110.0)),
    (Breed::Guard, 2, 9, 9, (9.0, 60.0)),
    (Breed::Captain, 1, 10, 10, (25.0, 90.0)),
    (Breed::King, 1, 12, 12, (60.0, 170.0)),
    (Breed::Nocturne, 1, 18, 18, (60.0, 200.0)),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints a table; run with `cargo test -p otherwake-core ladder -- --nocapture`.
    #[test]
    fn the_ladder_is_climbable() {
        let mut g = real_world();
        let mut bad = vec![];
        println!("{:<10} n  lvl | skill 0.35            | skill 0.65            | skill 0.90", "foe");
        for (breed, n, lvl, foe, span) in LADDER {
            let mut row = format!("{:<10} {n}  {lvl:>2}  |", breed.key());
            let mut mid = (0, 0.0);
            for (s, skill) in [0.35, 0.65, 0.90].into_iter().enumerate() {
                let (mut won, mut time, mut harm, mut hits) = (0, 0.0, 0.0, 0);
                for k in 0..6 {
                    let o = bout(&mut g, breed, n, lvl, foe, skill, 7 + k * 31);
                    won += o.won as u32;
                    time += o.time / 6.0;
                    harm += o.harm / 6.0;
                    hits += o.hits;
                }
                if s == 1 {
                    mid = (won, time);
                }
                row += &format!(" {won}/6 {time:5.1}s harm {harm:4.2} {:4.1} |", hits as f32 / 6.0);
            }
            println!("{row}");
            // The night wolf is allowed to be unfair.
            let need = if breed == Breed::Nocturne { 1 } else { 5 };
            if mid.0 < need || mid.1 < span.0 || mid.1 > span.1 {
                bad.push(breed.key());
            }
        }
        assert!(bad.is_empty(), "out of balance: {bad:?}");
    }
}
