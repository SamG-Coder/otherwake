//! Stage directions: puts everybody, the weather and the camera where a picture or a film needs
//! them. The picture tool and the film build of the page speak this; the game itself never does.

use super::cam::Stand;
use super::data::Breed;
use super::story::Beat;
use super::{foe, spell, Game};
use crate::fx::{Elem, EMBER};
use crate::math::*;
use crate::world::crypt;
use glam::Vec3;
use std::f32::consts::PI;

fn nums(s: &str) -> Vec<f32> {
    s.split(',').map(|v| v.trim().parse().expect("number")).collect()
}

impl Game {
    /// Stands the hero somewhere, with the camera behind him.
    fn put(&mut self, p: Vec3, yaw: f32) {
        self.hero.place(p, yaw);
        self.cam.jump(p, yaw);
    }

    /// One direction, like `at=12,-40,0` or `spawn=wolf,3,6`. False if there is no such word.
    pub fn direct(&mut self, word: &str) -> bool {
        let (cmd, val) = word.split_once('=').unwrap_or((word, ""));
        let real = || val.parse::<f32>().expect("number");
        match cmd {
            "at" => {
                let v = nums(val);
                let y = self.world.floor(Vec3::new(v[0], 500.0, v[1]));
                self.put(Vec3::new(v[0], y, v[1]), v[2]);
            }
            "spot" => {
                let s = self.world.spot(&val.replace('_', " "));
                self.put(s.pos, s.yaw);
            }
            // A place under the mountain, in its own coordinates.
            "crypt" => {
                let v = nums(val);
                self.put(crypt(v[0], v[1], v[2]), v.get(3).copied().unwrap_or(0.0));
            }
            "cam" => {
                let v = nums(val);
                (self.cam.yaw, self.cam.pitch, self.cam.dist) = (v[0], v[1], v[2]);
            }
            // film=eye x,y,z, look x,y,z, fov: a camera of its own. Without numbers it goes back to the hero.
            "film" if val.is_empty() => self.cam.film = None,
            "film" => {
                let v = nums(val);
                self.cam.film = Some(Stand { eye: Vec3::new(v[0], v[1], v[2]), look: Vec3::new(v[3], v[4], v[5]), fov: v.get(6).copied().unwrap_or(0.8), ease: 0.0 });
            }
            // The same as seen from the hero: around him, how far, how high, how high it looks, fov.
            "orbit" => {
                let v = nums(val);
                let p = self.hero.pos;
                self.cam.film = Some(Stand { eye: p + yaw_dir(v[0]) * v[1] + Vec3::Y * v[2], look: p + Vec3::Y * v[3], fov: v.get(4).copied().unwrap_or(0.8), ease: 0.0 });
            }
            // One of the others: other=souta,2.4
            "other" => {
                let (who, d) = val.split_once(',').unwrap_or((val, "2.4"));
                self.film_other(who, d.parse().expect("metres"));
            }
            // does=duel, knows=met_souta
            "does" => self.film_does(val),
            "knows" => self.film_knows(val),
            // What is left of the one he is fighting with: theirs=0.3
            "theirs" => self.film_theirs(real()),
            "hour" => self.hour = real(),
            // A parcel in front of him, one on its way down, or none of all that any more.
            "parcel" | "send" => {
                let lot = super::fate::Lot::from_key(val).expect("lot");
                self.film_parcel(lot, cmd == "send");
            }
            "fate" => {
                self.void_fate();
                self.fate.parcels.clear();
            }
            // A longer or a shorter lens for the camera behind the hero.
            "lens" => self.cam.wide = real(),
            // The same dice again: what is filmed twice happens twice.
            "seed" => {
                self.rng = Rng::new(val.parse().unwrap());
                self.fx.rng = Rng::new(val.parse().unwrap());
                (self.time, self.fx.time) = (100.0, 100.0);
            }
            "title" => self.show_title(val == "1"),
            "lvl" => {
                self.sheet.lvl = val.parse().unwrap();
                self.hero.hp = self.sheet.max_hp();
                self.hero.mp = self.sheet.max_mp();
            }
            "stats" => {
                self.sheet.stats = [val.parse().unwrap(); 5];
                self.hero.hp = self.sheet.max_hp();
                self.hero.mp = self.sheet.max_mp();
            }
            "weapon" => self.sheet.weapon = val.parse().unwrap(),
            "draughts" => self.sheet.items[super::data::Item::Potion as usize] = val.parse().unwrap(),
            // How far the hero and Aldovic are in step, 0 to 1.
            "sync" => self.reso.sync = real(),
            "spell" => {
                let (slot, text) = val.split_once(':').unwrap();
                let s = spell::read(&text.replace('_', " "), self.sheet.lvl).expect("spell").0;
                self.sheet.spells[slot.parse::<usize>().unwrap() - 1] = Some(s);
            }
            // echo=alpha: someone who answers when called.
            "echo" => {
                let lvl = self.sheet.lvl;
                self.sheet.echoes.push((Breed::from_key(val).expect("breed"), lvl));
            }
            // spawn=breed,how many,how far ahead[,how wide].
            "spawn" => {
                let v: Vec<&str> = val.split(',').collect();
                let n: usize = v[1].parse().unwrap();
                let d: f32 = v[2].parse().unwrap();
                let wide: f32 = v.get(3).map_or(0.45, |s| s.parse().unwrap());
                let lvl = self.sheet.lvl;
                for i in 0..n {
                    let a = self.hero.yaw + (i as f32 - (n - 1) as f32 * 0.5) * wide;
                    let p = self.hero.pos + yaw_dir(a) * d;
                    self.spawn(Breed::from_key(v[0]).expect("breed"), lvl, p, a + PI, usize::MAX);
                }
            }
            // foe=index,blow: starts an attack at once.
            "foe" => {
                let v = nums(val);
                let mut foes = std::mem::take(&mut self.foes);
                if let Some(f) = foes.get_mut(v[0] as usize) {
                    f.aware = true;
                    f.blow = v[1] as usize;
                    f.set(foe::State::Strike);
                    self.begin_blow(f);
                }
                self.foes = foes;
            }
            // Someone has just struck at the hero and hit nothing: slip=index
            "slip" => {
                let id = self.foes[val.parse::<usize>().unwrap()].id;
                self.missed(Some(id));
            }
            // hurt=index,share: this much of its health is left, and it takes offence.
            "hurt" => {
                let v = nums(val);
                let i = v[0] as usize;
                self.foes[i].hp = self.foes[i].max * v[1];
                self.foes[i].aware = true;
                self.milestones(i);
            }
            // fx=fire,4,1.2[,side]: an effect so far ahead, so big.
            "fx" => {
                let v: Vec<&str> = val.split(',').collect();
                let n = |i: usize| v.get(i).map_or(0.0, |s| s.parse::<f32>().unwrap());
                let yaw = self.hero.yaw;
                let q = self.hero.pos + yaw_dir(yaw) * n(1) + yaw_dir(yaw - PI * 0.5) * n(3);
                let q = Vec3::new(q.x, self.world.floor(q + Vec3::Y), q.z);
                let c = Vec3::new(4.0, 2.5, 0.9);
                let dust = Vec3::new(0.62, 0.50, 0.36);
                match v[0] {
                    "strike" => self.fx.strike(q + Vec3::Y * 1.1, yaw_dir(yaw), c, n(2)),
                    "dust" => self.fx.dust(q, dust, 14, n(2), 2.0),
                    "ring" => self.fx.dust_ring(q, dust, 16, n(2), 5.0),
                    "pillar" => self.fx.pillar(q, EMBER, n(2), 5.0, 1.2),
                    "arc" => self.fx.arc(q + Vec3::Y, self.hero.pos + Vec3::Y * 1.2, Elem::Storm.color(), n(2), 0.3),
                    e => self.fx.blast(Elem::from_name(e).expect("element"), q + Vec3::Y * 0.4, n(2)),
                }
            }
            // past=street: a piece of the evening before. still=0: a drawing of it.
            "past" => {
                let p = super::past::PARTS.iter().find(|p| p.1 == val).expect("part").0;
                self.story.past.get_or_insert_default();
                self.part(p);
            }
            "still" => {
                self.draw_still(val.parse().unwrap());
            }
            "beat" => {
                let b = Beat::from_key(val).expect("beat");
                self.reset();
                self.enter(b);
            }
            // talk=label,who
            "talk" => {
                let (label, who) = val.split_once(',').expect("label,who");
                let i = self.folk.iter().position(|f| f.key() == who);
                self.begin_talk(Box::leak(label.to_string().into_boxed_str()), i);
            }
            // stall=forge,dagna: across the counter.
            "stall" => {
                let (shop, who) = val.split_once(',').expect("shop,who");
                let i = self.folk.iter().position(|f| f.key() == who).expect("who");
                self.open_stall(shop, i);
            }
            "goto" => {
                let i = self.folk.iter().position(|f| f.key() == val).expect("who");
                let (p, yaw) = (self.folk[i].pos, self.folk[i].yaw);
                let q = p + yaw_dir(yaw) * 1.7;
                self.put(Vec3::new(q.x, self.world.floor(q + Vec3::Y), q.z), yaw + PI);
            }
            // Stands so many metres before wherever the story wants us.
            "goal" => {
                let d: f32 = val.parse().unwrap_or(1.5);
                let at = self.objective().2.expect("nowhere to go");
                let q = at + flat(self.hero.pos - at).normalize_or(Vec3::Z) * d;
                let y = self.world.floor(Vec3::new(q.x, at.y + 1.0, q.z));
                self.put(Vec3::new(q.x, y, q.z), dir_yaw(flat(at - q)));
            }
            // The same for a chest, a patch of herbs or an inscription: near=chest,1
            "near" => {
                let (what, i) = val.split_once(',').unwrap_or((val, "0"));
                let i: usize = i.parse().unwrap();
                let (at, front) = match what {
                    "chest" => (self.world.chests[i].pos, self.world.chests[i].front()),
                    "stone" => (self.world.waystones[i].1.pos, self.world.waystones[i].1.front()),
                    "herb" => (self.herbs[i], Vec3::Z),
                    _ => {
                        let s = self.world.spot(["plate", "tablet one", "tablet two", "tablet three"][i]);
                        (s.pos, s.front())
                    }
                };
                let q = at + front * 1.5;
                self.put(Vec3::new(q.x, self.world.floor(q + Vec3::Y), q.z), dir_yaw(-front));
            }
            _ => return false,
        }
        true
    }
}
