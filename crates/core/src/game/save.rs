//! The save file: short lines of `key=value`, kept by the page.

use super::data::*;
use super::hero::{Act, Hero, Sheet};
use super::spell::Spell;
use super::story::{Beat, Story};
use super::{aldovic::Aldovic, Game};
use crate::math::*;
use crate::world::in_crypt;
use glam::Vec3;
use std::collections::HashMap;

fn nums<T: ToString>(v: &[T]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() && *c != '|').collect()
}

impl Game {
    /// Hands the present state to the page.
    pub fn save(&mut self) {
        // Nothing to come back to before the first steps, and whoever stands on the hill
        // behind the title is nobody's hero.
        if self.title_on || self.story.beat <= Beat::Sword || self.story.past.is_some() {
            return;
        }
        let d = self.store();
        let at = self.place_name();
        self.emit(|j| {
            j.str("e", "save").str("d", &d).str("at", at);
        });
    }

    pub fn store(&self) -> String {
        // What was before the story is not worth keeping.
        if self.story.past.is_some() {
            return String::new();
        }
        let (s, q) = (&self.sheet, &self.story);
        let mut o = vec![
            "v=1".to_string(),
            format!("name={}", clean(&s.name)),
            format!("lvl={}", s.lvl),
            format!("xp={}", s.xp),
            format!("points={}", s.points),
            format!("stats={}", nums(&s.stats)),
            format!("gold={}", s.gold),
            format!("items={}", nums(&s.items)),
            format!("weapon={}", s.weapon),
            format!("owned={}", s.owned),
            format!("plus={}", s.plus),
            format!("trinkets={}", s.trinkets),
            format!("kills={}", nums(&s.kills)),
            format!("known={}", nums(&s.known)),
            format!("titles={}", s.titles.iter().map(|t| clean(t)).collect::<Vec<_>>().join("|")),
            format!("echoes={}", s.echoes.iter().map(|e| format!("{}:{}", e.0.key(), e.1)).collect::<Vec<_>>().join(",")),
            format!("beat={}", q.beat.key()),
            format!("count={}", q.count),
            format!("flags={}", q.flags.iter().map(|t| clean(t)).collect::<Vec<_>>().join("|")),
            format!("stones={}", q.stones),
            format!("chests={}", q.chests),
            format!("home={}", q.home),
            format!("hour={:.2}", self.hour),
            format!("mercy={:.2}", self.mercy),
            format!("harm={:.2}", self.harm),
            format!("fate={}", self.fate.store()),
            format!("others={}", self.others.store()),
            format!("pos={:.2},{:.2},{:.2},{:.2}", self.hero.pos.x, self.hero.pos.y, self.hero.pos.z, self.hero.yaw),
        ];
        for (i, x) in s.spells.iter().enumerate() {
            if let Some(x) = x {
                o.push(format!("spell{i}={}", clean(&x.store())));
            }
        }
        o.join("\n")
    }

    /// Goes on from a stored state. False if it makes no sense; then nothing has changed.
    pub fn restore(&mut self, text: &str) -> bool {
        let map: HashMap<&str, &str> = text.lines().filter_map(|l| l.split_once('=')).collect();
        if map.get("v") != Some(&"1") {
            return false;
        }
        let Some(mut beat) = map.get("beat").and_then(|b| Beat::from_key(b)) else { return false };
        let num = |k: &str, or: u32| map.get(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(or);
        let real = |k: &str, or: f32| map.get(k).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(or);
        let list = |k: &str| -> Vec<f32> { map.get(k).map_or(vec![], |v| v.split(',').filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect()) };
        let words = |k: &str| -> Vec<String> { map.get(k).map_or(vec![], |v| v.split('|').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect()) };
        let mut s = Sheet {
            name: map.get("name").map_or("Traveller".into(), |n| n.chars().take(18).collect()),
            lvl: num("lvl", 1).clamp(1, 60),
            xp: num("xp", 0),
            points: num("points", 0).min(400),
            gold: num("gold", 0),
            weapon: (num("weapon", 0) as usize).min(WEAPONS.len() - 1),
            owned: num("owned", 1) | 1,
            plus: num("plus", 0).min(5),
            trinkets: num("trinkets", 0),
            titles: words("titles"),
            ..Sheet::default()
        };
        for (a, b) in s.stats.iter_mut().zip(list("stats")) {
            *a = b.clamp(1.0, 200.0) as u32;
        }
        for (a, b) in s.items.iter_mut().zip(list("items")) {
            *a = b.clamp(0.0, 9999.0) as u32;
        }
        for (a, b) in s.kills.iter_mut().zip(list("kills")) {
            *a = b.max(0.0) as u32;
        }
        for (a, b) in s.known.iter_mut().zip(list("known")) {
            *a = saturate(b);
        }
        s.echoes = map
            .get("echoes")
            .map_or("", |v| v)
            .split(',')
            .filter_map(|e| {
                let (b, l) = e.split_once(':')?;
                let b = Breed::from_key(b).filter(|b| b.binds())?;
                Some((b, l.parse::<u32>().ok()?.clamp(1, 60)))
            })
            .take(6)
            .collect();
        for (i, x) in s.spells.iter_mut().enumerate() {
            *x = map.get(format!("spell{i}").as_str()).and_then(|v| Spell::load(v));
        }
        // Nothing has happened yet, so wake up once more.
        if beat == Beat::Wake {
            self.new_story(&s.name);
            return true;
        }
        // The last fight starts again at the top of the stairs.
        let p = list("pos");
        let mut at = (p.len() == 4).then(|| (Vec3::new(p[0], p[1], p[2]), p[3]));
        if (Beat::King..=Beat::End).contains(&beat) {
            beat = Beat::Hall;
            let q = self.world.spot("hall entry");
            at = Some((q.pos, q.yaw));
        }
        self.sheet = s;
        let mut q = Story { beat, count: num("count", 0), flags: words("flags").into_iter().collect(), ..Story::default() };
        q.stones = num("stones", 0);
        q.chests = num("chests", 0);
        q.home = (num("home", 0) as usize).min(self.world.waystones.len() - 1);
        q.unlock();
        self.story = q;
        self.hour = real("hour", 9.0).rem_euclid(24.0);
        self.mercy = real("mercy", 1.0).clamp(0.5, 2.5);
        self.harm = real("harm", 1.0).clamp(0.2, 2.0);
        self.reset();
        self.fate.forget();
        self.fate.restore(map.get("fate").unwrap_or(&""));
        self.others.forget();
        self.others.restore(map.get("others").unwrap_or(&""));
        self.settle_world();
        let start = self.world.spot("start");
        let (pos, yaw) = at.unwrap_or((start.pos, start.yaw));
        let pos = if in_crypt(pos) || self.world.terrain.height(pos.x, pos.z) > -1.0 { Vec3::new(pos.x, self.world.floor(pos + Vec3::Y * 0.6), pos.z) } else { start.pos };
        self.hero = Hero::new(&self.stage, &self.sheet, pos, yaw);
        self.hero.go(Act::Free, 0.0);
        self.hero.safe = 2.5;
        self.hero.body.settle(&self.stage);
        self.cam.jump(pos, yaw);
        self.aldovic = Aldovic::new(pos + Vec3::Y * 1.8);
        self.dead_t = 0.0;
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::game::bout::real_world as game;

    /// The page tells the core about the settings while the title is showing. That must never
    /// put the figure on the hill in the place of somebody's story.
    #[test]
    fn the_title_never_saves() {
        let mut g = game();
        let saves = |g: &mut crate::game::Game| g.events().matches("\"e\":\"save\"").count();
        saves(&mut g);
        g.command("set ease 2");
        assert_eq!(saves(&mut g), 1, "a story keeps how hard it is");
        g.command("title 1");
        for line in ["set ease 0", "set shake 1", "set hour 9", "settle", "pause 0"] {
            g.command(line);
        }
        assert_eq!(saves(&mut g), 0);
    }
}
