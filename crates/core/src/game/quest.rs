//! A bot that plays the whole story, so that nobody ever gets stuck in it.

use super::bout::{real_world, Bot};
use super::hero::Act;
use super::places::Use;
use super::story::Beat;
use super::{spell, Btn, Game};
use crate::cast::Who;
use crate::math::*;
use glam::{Vec2, Vec3};

struct Walker {
    path: Vec<Vec3>,
    to: Vec3,
    wait: f32,
    /// Where we were a while ago, to notice being stuck.
    was: (Vec3, f32),
    stuck: u32,
}

impl Walker {
    fn new() -> Walker {
        Walker { path: vec![], to: Vec3::ZERO, wait: 0.0, was: (Vec3::ZERO, 0.0), stuck: 0 }
    }
    /// Walks on towards `to`. True when there.
    fn go(&mut self, g: &mut Game, bot: &mut Bot, to: Vec3, near: f32, dt: f32) -> bool {
        let p = g.hero.pos;
        if flat(to - p).length() < near && (to.y - p.y).abs() < 3.0 {
            return true;
        }
        self.wait -= dt;
        if self.wait <= 0.0 || self.to.distance(to) > 3.0 {
            self.path = g.nav.path(&g.world, p, to);
            self.to = to;
            self.wait = 3.0;
        }
        while self.path.len() > 1 && flat(self.path[0] - p).length() < 1.7 {
            self.path.remove(0);
        }
        let next = self.path.first().copied().unwrap_or(to);
        g.cam.yaw = dir_yaw(flat(next - p));
        bot.input.mv = Vec2::Y;
        if !g.hero.sprint {
            bot.input.press(Btn::Dodge);
        }
        self.was.1 += dt;
        if self.was.1 > 3.0 {
            if self.was.0.distance(p) < 2.0 {
                self.stuck += 1;
                println!("   stuck at {p:.1} on the way to {to:.1} ({:?})", g.story.beat);
                g.hero.pos += Vec3::new(0.0, 0.3, 0.0) + yaw_dir(g.cam.yaw + 1.0) * 1.5;
                self.wait = 0.0;
            }
            self.was = (p, 0.0);
        }
        false
    }
}

/// What else goes wrong on the way.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Luck {
    Fair,
    /// Falls once in every chapter that has something to fall to.
    Bad,
    /// Closes the page at the start of every chapter and comes back later.
    Busy,
    /// Opens parcels, and gets to know everybody who comes along.
    Company,
}

/// Plays until the story ends. Returns seconds, falls and how often it got stuck.
fn play_story(g: &mut Game, skill: f32, seed: u64, skip: bool, luck: Luck) -> (f32, u32, u32) {
    g.new_story("Test");
    g.settle_world();
    let mut bot = Bot::new(skill, seed);
    let mut w = Walker::new();
    let dt = 1.0 / 60.0;
    let (mut beat, mut since, mut falls, mut dead) = (Beat::Wake, 0.0, 0, false);
    let mut lines = 0;
    let (mut doom, mut left, mut seen) = (0.0, false, vec![Beat::Wake]);
    while g.story.beat != Beat::Free && bot.t < 60.0 * 60.0 {
        bot.relax(dt);
        if g.story.beat != beat {
            println!("{:>7.1}s  {:<8} took {:>5.1}s   level {} hp {:.0}/{:.0} gold {} potions {}", bot.t, beat.key(), bot.t - since, g.sheet.lvl, g.hero.hp, g.sheet.max_hp(), g.sheet.gold, g.sheet.items[0]);
            beat = g.story.beat;
            since = bot.t;
            (doom, left) = (0.0, seen.contains(&beat));
            seen.push(beat);
        }
        assert!(bot.t - since < 600.0, "stuck in {beat:?} at {} talk {:?} cine {:?} act {:?} foes {:?}", g.hero.pos, g.talk.as_ref().map(|t| t.text.clone()), g.story.cine.as_ref().map(|c| c.name), g.hero.act, g.foes.iter().map(|f| (f.breed, f.state, f.hp)).collect::<Vec<_>>());
        if g.hero.act == Act::Dead {
            if !dead {
                falls += 1;
                println!("   fell in {beat:?}");
            }
            dead = true;
        } else {
            dead = false;
        }
        let calm = !g.quiet() && !dead;
        if luck == Luck::Bad && calm && doom < 5.0 && g.foes.iter().any(|f| f.hostile() && f.aware && f.pos.distance(g.hero.pos) < 14.0) {
            doom += dt;
            if doom >= 5.0 {
                println!("   bad luck in {beat:?}");
                g.hero.hp = 0.0;
                g.hero.go(Act::Dead, 0.1);
                g.dead_t = 0.0;
            }
        }
        if luck == Luck::Busy && !left && bot.t - since > 1.5 && (calm || beat == Beat::Wake) {
            left = true;
            let text = g.store();
            assert!(g.restore(&text), "cannot load in {beat:?}");
            // Nobody comes back into the middle of the last fight.
            let want = if (Beat::King..=Beat::End).contains(&beat) { Beat::Hall } else { beat };
            assert_eq!(g.story.beat, want, "loading changed the chapter");
            w = Walker::new();
        }
        if luck == Luck::Company && calm {
            // The first one that one signs for brings the others along.
            g.fate.opened = g.fate.opened.max((beat >= Beat::Moss) as u32);
            if let Some(i) = g.folk.iter().position(|f| matches!(f.who, Who::Souta | Who::Noriko | Who::Idris) && !f.hidden && f.pos.distance(g.hero.pos) < 4.0) {
                if !g.story.has("met souta") || !g.story.has("met noriko") && g.folk[i].who == Who::Noriko || !g.story.has("met idris") && g.folk[i].who == Who::Idris {
                    g.begin_talk(["souta", "noriko", "idris"][[Who::Souta, Who::Noriko, Who::Idris].iter().position(|w| *w == g.folk[i].who).unwrap()], Some(i));
                }
            }
        }
        while g.sheet.points > 0 && beat >= Beat::Points {
            let n = [0, 2, 0, 1, 0, 3][g.sheet.points as usize % 6];
            g.spend(n);
        }
        if let Some(t) = &g.talk {
            if t.picks.is_empty() {
                bot.tap(Btn::Use, 0.12);
            } else {
                bot.tap(if lines % 2 == 0 { Btn::Spell1 } else { Btn::Spell2 }, 0.3);
                lines += 1;
            }
        } else if g.story.cine.is_some() {
            if skip {
                bot.tap(Btn::Jump, 0.5);
            }
        } else if g.stall.is_some() {
            // Not a customer.
            g.close_stall();
        } else if g.quiet() || dead {
            // Just watch.
        } else if g.foes.iter().any(|f| f.hostile() && f.aware && f.pos.distance(g.hero.pos) < 14.0) && !matches!(beat, Beat::Ask | Beat::Strike) {
            bot.fight(g, 30.0);
        } else {
            quest_step(g, &mut bot, &mut w, dt);
        }
        bot.play(g, dt);
        g.events();
    }
    assert_eq!(g.story.beat, Beat::Free, "ran out of time in {beat:?}");
    (bot.t, falls, w.stuck)
}

fn quest_step(g: &mut Game, bot: &mut Bot, w: &mut Walker, dt: f32) {
    let (_, _, at) = g.objective();
    match g.story.beat {
        Beat::Craft => {
            let s = spell::read("three homing fire bolts", g.sheet.lvl).unwrap().0;
            g.learn(0, s);
        }
        Beat::Cast => bot.tap(Btn::Spell1, 0.6),
        Beat::Slimes | Beat::Wolves | Beat::Crypt => {
            // Go to them, and finish what is there.
            let near = g.foes.iter().filter(|f| f.hostile() && f.pos.distance(g.hero.pos) < 45.0).map(|f| f.pos).min_by(|a, b| a.distance(g.hero.pos).total_cmp(&b.distance(g.hero.pos)));
            let door = g.world.spot("gate front").pos;
            let to = near.or(at).unwrap_or(door);
            let there = w.go(g, bot, to, 2.5, dt);
            if let (true, Some((Use::Gate, ..))) = (there, g.reach()) {
                bot.tap(Btn::Use, 0.5);
            }
        }
        Beat::Bind => {
            let to = at.unwrap();
            if w.go(g, bot, to, 3.0, dt) {
                bot.tap(Btn::Echo, 0.5);
            }
        }
        Beat::Runes if g.story.has("plate") => {
            let to = g.world.spot(["rune dawn", "rune river", "rune flame", "rune night"][g.story.count.min(3) as usize]).pos;
            if w.go(g, bot, to, 1.6, dt) {
                bot.tap(Btn::Use, 0.5);
            }
        }
        Beat::Ask => {
            if g.story.t > 9.0 {
                g.asked();
            }
        }
        Beat::Strike => {
            if g.story.t > 1.0 {
                bot.tap(Btn::Attack, 0.4);
            }
        }
        _ => {
            if let Some(to) = at {
                if w.go(g, bot, to, 2.0, dt) {
                    bot.tap(Btn::Use, 0.5);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints a diary; run with `cargo test -p otherwake-core story_can -- --nocapture`.
    #[test]
    fn the_story_can_be_finished() {
        let mut g = real_world();
        // Someone decent who watches everything, and a beginner who skips the scenes.
        for (skill, seed, skip) in [(0.65, 5, false), (0.35, 11, true)] {
            let (t, falls, stuck) = play_story(&mut g, skill, seed, skip, Luck::Fair);
            println!("finished in {:.1} minutes, {falls} falls, stuck {stuck} times, level {}, titles {:?}", t / 60.0, g.sheet.lvl, g.sheet.titles);
            assert!(falls < 12 && stuck < 6);
            assert!((10..17).contains(&g.sheet.lvl), "level {} at the end", g.sheet.lvl);
        }
    }

    #[test]
    fn falling_never_ends_the_story() {
        let mut g = real_world();
        let (t, falls, stuck) = play_story(&mut g, 0.6, 21, true, Luck::Bad);
        println!("finished in {:.1} minutes, {falls} falls, stuck {stuck} times", t / 60.0);
        assert!(falls >= 6, "only {falls} falls");
    }

    #[test]
    fn company_never_ends_the_story() {
        let mut g = real_world();
        let (t, falls, stuck) = play_story(&mut g, 0.6, 23, true, Luck::Company);
        let met: Vec<_> = ["met souta", "met noriko", "met idris"].into_iter().filter(|f| g.story.has(f)).collect();
        println!("finished in {:.1} minutes, {falls} falls, stuck {stuck} times, {met:?}", t / 60.0);
        assert!(!met.is_empty(), "nobody came along");
    }

    #[test]
    fn leaving_never_ends_the_story() {
        let mut g = real_world();
        let (t, falls, stuck) = play_story(&mut g, 0.6, 22, true, Luck::Busy);
        println!("finished in {:.1} minutes, {falls} falls, stuck {stuck} times", t / 60.0);
    }
}
