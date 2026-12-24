//! Other players, where the place the game runs in can carry their words: Spawn does, a web page
//! of its own does not. Everybody plays their own story. What they see of each other is where the
//! others stand, what they are doing, and a name.

use super::data::WEAPONS;
use super::hero::Act;
use super::Game;
use crate::anim::{airborne, locomotion, stride, Loco, Move, MOVES};
use crate::beast::Kind;
use crate::cast::Who;
use crate::doll::{Human, Look, Mood};
use crate::math::*;
use crate::scene::DrawList;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// More than this are not shown at once.
const MOST: usize = 11;
/// How far away somebody still is a body, and a name, in metres.
const SEEN: f32 = 140.0;
const NAMED: f32 = 45.0;
/// The first of the keys the renderer tells them apart by.
const KEY: u32 = 9000;

/// What one says about oneself.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Word {
    pos: Vec3,
    yaw: f32,
    speed: f32,
    dir: Vec2,
    /// Up or down in the air, 0 on the ground.
    air: Option<f32>,
    /// A move, how far into it, whether it is the other way round, and whether the legs walk on.
    act: Option<(Move, f32, bool, bool)>,
    armed: bool,
    weapon: usize,
}

pub struct Guest {
    id: u32,
    name: String,
    word: Word,
    /// Seconds since the last word.
    age: f32,
    /// Seconds into the move.
    t: f32,
    pos: Vec3,
    yaw: f32,
    speed: f32,
    dir: Vec2,
    phase: f32,
    ready: f32,
    /// Comes into being, and fades again.
    here: f32,
    gone: bool,
    body: Human,
}

impl Word {
    fn text(&self) -> String {
        let (m, t, back, legs) = self.act.map_or((-1, 0.0, false, false), |a| (a.0 as i32, a.1, a.2, a.3));
        let (up, vy) = (self.air.is_some(), self.air.unwrap_or(0.0));
        format!(
            "{:.2} {:.2} {:.2} {:.2} {:.1} {:.1} {:.1} {} {:.1} {m} {t:.2} {} {} {} {}",
            self.pos.x, self.pos.y, self.pos.z, self.yaw, self.speed, self.dir.x, self.dir.y, up as u8, vy, back as u8, legs as u8, self.armed as u8, self.weapon
        )
    }
    /// It comes from somebody else's machine: whatever makes no sense is no word at all.
    fn read(v: &[&str]) -> Option<Word> {
        let n: Vec<f32> = v.iter().map(|x| x.parse::<f32>().ok().filter(|x| x.is_finite() && x.abs() < 20_000.0)).collect::<Option<_>>()?;
        let n: [f32; 15] = n.try_into().ok()?;
        let act = if n[9] < 0.0 { None } else { Some((MOVES.iter().find(|m| m.0 as usize == n[9] as usize)?.0, n[10].clamp(0.0, 20.0), n[11] > 0.5, n[12] > 0.5)) };
        Some(Word {
            pos: Vec3::new(n[0], n[1], n[2]),
            yaw: wrap_angle(n[3]),
            speed: n[4].clamp(0.0, 14.0),
            dir: Vec2::new(n[5], n[6]).clamp_length_max(1.0),
            air: (n[7] > 0.5).then_some(n[8].clamp(-1.0, 1.0)),
            act,
            armed: n[13] > 0.5,
            weapon: (n[14].max(0.0) as usize).min(WEAPONS.len() - 1),
        })
    }
}

impl Game {
    /// What the others may know of him. Nothing while a scene, the title or his old life is on.
    pub fn who(&self) -> String {
        if self.title_on || !self.story.show_hero || !self.story.sword || self.story.past.is_some() || self.story.cine.is_some() || self.reso.looking().is_some() {
            return String::new();
        }
        let h = &self.hero;
        let tempo = self.tempo();
        let plain = |m| Some((m, h.t, false, false));
        let act = match h.act {
            Act::Free | Act::Led | Act::Lie => None,
            Act::Swing(i) => Some(([Move::Slash1, Move::Slash2, Move::Slash3, Move::Finisher][i.min(3) as usize], h.t * tempo, false, false)),
            Act::Heavy => Some((Move::Heavy, h.t * tempo, false, false)),
            Act::Plunge => Some((Move::LeapSlash, if h.ground { 0.74 + h.t * 0.9 } else { 0.50 + h.t.min(0.14) }, false, false)),
            Act::Guard => Some((Move::Block, h.t, false, true)),
            Act::Drink => Some((Move::Drink, h.t, false, true)),
            Act::Dodge => {
                let (ahead, right) = h.leaps();
                if ahead > 0.70 {
                    plain(Move::Dash)
                } else if ahead < -0.70 {
                    plain(Move::Back)
                } else {
                    Some((Move::Aside, h.t, right <= 0.0, false))
                }
            }
            Act::Flinch => plain(Move::Flinch),
            Act::Down => plain(Move::Fall),
            Act::Rise => Some((Move::Rise, h.t * 1.2, false, false)),
            Act::Cast(_) => plain(Move::Cast),
            Act::Dead => plain(Move::Die),
            Act::Do(m) => plain(m),
            Act::Sever => plain(Move::Sever),
        };
        Word { pos: h.pos, yaw: wrap_angle(h.yaw), speed: h.speed, dir: h.heading(), air: (!h.ground).then(|| h.rising()), act, armed: h.body.drawn, weapon: self.sheet.weapon }.text()
    }

    /// `guest 3 <word> <name>`: somebody has moved. `guest 3`: they have left.
    pub fn guest(&mut self, line: &str) -> bool {
        let v: Vec<&str> = line.split_whitespace().collect();
        let Some(id) = v.first().and_then(|x| x.parse::<u32>().ok()).filter(|n| *n < 100_000) else { return false };
        let known = self.guests.iter().position(|g| g.id == id);
        let word = v.get(1..16).and_then(Word::read);
        let Some(w) = word else {
            if let Some(i) = known {
                self.guests[i].gone = true;
            }
            return known.is_some() && v.len() == 1;
        };
        let name: String = v[16..].join(" ").chars().filter(|c| !c.is_control()).take(24).collect();
        let i = match known {
            Some(i) => i,
            None if self.guests.len() >= MOST => return false,
            None => {
                let body = Human::new(&self.stage, Kind::Person(Who::Hero), Some(WEAPONS[w.weapon].gear), (id % 17) as f32 / 17.0);
                self.guests.push(Guest { id, name: String::new(), word: w, age: 0.0, t: 0.0, pos: w.pos, yaw: w.yaw, speed: 0.0, dir: Vec2::Y, phase: 0.0, ready: 0.0, here: 0.0, gone: false, body });
                self.guests.len() - 1
            }
        };
        let g = &mut self.guests[i];
        let was = g.word.act.map(|a| (a.0, a.2, a.3));
        match w.act {
            Some(a) if was != Some((a.0, a.2, a.3)) || (a.1 - g.t).abs() > 0.25 => {
                g.body.cross(0.08);
                g.t = a.1;
            }
            None if was.is_some() => g.body.cross(0.16),
            _ => {}
        }
        (g.word, g.name, g.age, g.gone) = (w, name, 0.0, false);
        // Travelled, or woken up elsewhere.
        if g.pos.distance(w.pos) > 9.0 {
            (g.pos, g.yaw, g.here) = (w.pos, w.yaw, 0.0);
        }
        true
    }

    pub fn step_guests(&mut self, dt: f32) {
        if self.guests.is_empty() || dt <= 0.0 {
            return;
        }
        let (wind, time) = (self.wind(), self.real);
        self.guests.retain(|g| !g.gone || g.here > 0.0);
        for g in &mut self.guests {
            let w = g.word;
            g.age += dt;
            g.t += dt;
            g.here = (g.here + if g.gone { -dt } else { dt } * 2.0).clamp(0.0, 1.0);
            // Words come ten times a second. Until the next one everybody goes on as they were.
            let on = yaw_dir(w.yaw) * w.dir.y + yaw_dir(w.yaw - PI * 0.5) * w.dir.x;
            let ahead = w.pos + on * w.speed * g.age.min(0.2);
            g.pos = damp3(g.pos, ahead, 12.0, dt);
            g.yaw = damp_angle(g.yaw, w.yaw, 14.0, dt);
            g.speed = damp(g.speed, w.speed, 12.0, dt);
            g.dir = g.dir.lerp(w.dir, 1.0 - (-12.0 * dt).exp());
            g.phase += g.speed * dt / stride(g.speed);
            g.ready = damp(g.ready, w.armed as u8 as f32, 9.0, dt);
            g.body.gear = Some(WEAPONS[w.weapon].gear);
            g.body.drawn = g.ready > 0.45;
            let loco = Loco { phase: g.phase, speed: g.speed, dir: g.dir, armed: g.ready, time, ..Loco::default() };
            let walk = match w.air {
                Some(vy) => airborne(vy, g.ready),
                None => locomotion(&loco),
            };
            let (mut pose, mut spin) = (walk, 0.0);
            if let Some((m, _, back, legs)) = w.act {
                let c = &self.stage.moves[m];
                if legs {
                    pose = pose.split(&c.at(g.t), 1.0, 1.0 - smoothstep(0.2, 0.9, g.speed));
                } else {
                    pose = if back { c.at(g.t).mirrored() } else { c.at(g.t) };
                    spin = c.turn(g.t);
                }
            }
            g.body.mood = if w.armed { Mood::KEEN } else { Mood::of(Who::Hero) };
            let feet = (w.air.is_none() && w.act.is_none_or(|a| a.3)).then_some(&self.world);
            g.body.act(&self.stage, feet, &pose, g.pos, Quat::from_rotation_y(g.yaw + spin), wind, time, dt);
        }
    }

    pub fn draw_guests(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        for g in self.guests.iter().filter(|g| g.here > 0.0 && g.pos.distance(eye) < SEEN) {
            // Everybody has a coat of their own shade.
            let hue = [0x9fd8ff, 0xffb9c8, 0xb8f0b0, 0xe0c0ff, 0xffe0a0, 0xa8f0e8][g.id as usize % 6];
            let near = smoothstep(0.5, 1.3, g.pos.distance(eye) - 0.6);
            let look = Look { dissolve: 1.0 - g.here, tint: Vec3::ONE.lerp(hex(hue) * 1.7, 0.38), ..Look::default() };
            if near > 0.05 {
                g.body.draw(&self.stage, KEY + g.id, &look, list);
                list.push.push(g.pos.extend(0.5));
            }
        }
    }

    /// Where their names go, how clearly, and what they are.
    pub fn guest_names(&self) -> impl Iterator<Item = (Vec3, f32, &str)> {
        let p = self.hero.pos;
        self.guests.iter().filter(move |g| !g.name.is_empty() && g.pos.distance(p) < NAMED).map(move |g| (g.pos + Vec3::Y * 2.12, smoothstep(NAMED, NAMED * 0.7, g.pos.distance(p)) * g.here, g.name.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::others::tests::ready;
    use super::*;

    #[test]
    fn a_word_is_understood_on_the_other_side() {
        let w = Word { pos: Vec3::new(-300.5, 12.25, 318.0), yaw: -0.8, speed: 5.5, dir: Vec2::Y, air: None, act: Some((Move::Aside, 0.25, true, false)), armed: true, weapon: 1 };
        let t = w.text();
        let back = Word::read(&t.split(' ').collect::<Vec<_>>()).unwrap();
        assert_eq!(back.text(), t);
        assert!((back.pos, back.act, back.weapon) == (w.pos, w.act, w.weapon) && (back.yaw - w.yaw).abs() < 0.01);
    }

    #[test]
    fn two_players_see_each_other_and_part() {
        let (mut a, mut b) = (ready(5), ready(5));
        b.hero.pos = a.hero.pos + Vec3::X * 3.0;
        for _ in 0..90 {
            let w = b.who();
            assert!(!w.is_empty());
            assert!(a.guest(&format!("7 {w} Mira of the Lake")));
            a.update(1.0 / 60.0, Default::default());
            b.update(1.0 / 60.0, Default::default());
        }
        let g = &a.guests[0];
        assert!(g.pos.distance(b.hero.pos) < 0.3 && g.here == 1.0);
        assert_eq!(a.guest_names().next().unwrap().2, "Mira of the Lake");
        let mut list = DrawList::default();
        a.draw(&mut list, 1.0 / 60.0);
        assert!(list.actors.iter().any(|x| x.key == KEY + 7));
        assert!(a.guest("7"));
        for _ in 0..60 {
            a.update(1.0 / 60.0, Default::default());
        }
        assert!(a.guests.is_empty());
    }

    #[test]
    fn nonsense_from_elsewhere_changes_nothing() {
        let mut a = ready(5);
        for s in ["", "x", "3", "3 1 2 3", "3 NaN 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 Eve", "3 inf 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 Eve", "3 0 0 0 0 0 0 0 0 0 999 0 0 0 0 0 Eve", "-3 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 Eve"] {
            assert!(!a.guest(s), "{s}");
        }
        assert!(a.guests.is_empty());
        for id in 0..40 {
            a.guest(&format!("{id} 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 99 {}", "long ".repeat(40)));
        }
        assert_eq!(a.guests.len(), MOST);
        assert!(a.guests.iter().all(|g| g.name.chars().count() <= 24 && g.word.weapon < WEAPONS.len()));
    }
}
