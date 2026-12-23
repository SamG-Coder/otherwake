//! Plants the wilderness: forests, undergrowth, boulders and forest litter.

use crate::foliage;
use crate::math::*;
use crate::scene::{Inst, Library};
use crate::terrain::{place, Terrain, WORLD};
use glam::{Quat, Vec2, Vec3};

/// Model numbers of everything that grows.
pub struct Wild {
    pub trees: u16,
    pub undergrowth: u16,
    pub rocks: u16,
    pub log: u16,
    pub stump: u16,
    pub glowcap: u16,
    pub cherry: u16,
    pub great_cherry: u16,
}

/// Something round that stops you: a trunk or a boulder.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub pos: Vec3,
    pub radius: f32,
    pub height: f32,
}

/// The outline of a big boulder, put down like the boulder itself.
pub fn boulder(shape: &[(Vec2, f32, f32)], pos: Vec3, rot: Quat, s: f32) -> impl Iterator<Item = Post> + '_ {
    shape.iter().map(move |(c, r, h)| Post { pos: pos + rot * Vec3::new(c.x, 0.0, c.y) * s, radius: r * s, height: h * s })
}

impl Wild {
    pub fn models(lib: &mut Library) -> Wild {
        let mut many = |v: Vec<crate::scene::Model>| {
            let first = lib.models.len() as u16;
            lib.models.extend(v);
            first
        };
        Wild {
            trees: many(foliage::trees()),
            undergrowth: many(foliage::undergrowth()),
            rocks: many(foliage::rocks()),
            log: many(vec![foliage::log_model()]),
            stump: many(vec![foliage::stump_model()]),
            glowcap: many(vec![foliage::glowcap_model()]),
            cherry: many(vec![foliage::cherry()]),
            great_cherry: many(vec![foliage::great_cherry()]),
        }
    }

    /// Kinds, by offset from `trees`.
    fn species(&self, p: Vec2, h: f32, r: &mut Rng) -> (u16, f32) {
        let grove = noise2(p.x / 74.0, p.y / 74.0, 901);
        let north = smoothstep(-120.0, -900.0, p.y) + smoothstep(55.0, 150.0, h);
        let kind = if r.f() < north * 0.9 + (grove - 0.28).max(0.0) * 3.0 {
            3 + r.below(3)
        } else if grove < -0.22 || r.chance(0.10) {
            6 + r.below(2)
        } else {
            r.below(3)
        };
        let radius = [0.36, 0.44, 0.30, 0.30, 0.38, 0.22, 0.20, 0.23, 0.30][kind];
        (self.trees + kind as u16, radius)
    }

    pub fn plant(&self, t: &Terrain, lib: &mut Library, posts: &mut Vec<Post>) {
        let mut r = Rng::new(404);
        let half = WORLD * 0.5 - 40.0;

        // ---- Trees: a fine jittered grid near home, a coarse one far away.
        for (cell, inner, outer) in [(7.2f32, 0.0f32, 860.0f32), (12.0, 860.0, 1800.0)] {
            let n = (outer / cell) as i32;
            for j in -n..=n {
                for i in -n..=n {
                    let p = (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f()) * 0.86) * cell;
                    let d = p.length();
                    if d < inner || d >= outer || p.x.abs() > half || p.y.abs() > half {
                        continue;
                    }
                    let b = t.biome_at(p.x, p.y);
                    // Out in the open they stand in small company, never alone.
                    let lone = smoothstep(0.42, 0.52, noise2(p.x / 31.0, p.y / 31.0, 733)) * 0.42;
                    let chance = (b[1] * 0.86).max(lone) * (1.0 - smoothstep(0.02, 0.12, t.road_near(p.x, p.y))) * (1.0 - b[2]);
                    if !r.chance(chance) {
                        continue;
                    }
                    let h = t.height(p.x, p.y);
                    let line = 232.0 + noise2(p.x / 60.0, p.y / 60.0, 77) * 46.0;
                    if h < 0.9 || h > line || p.distance(place::VILLAGE) < 88.0 || p.distance(place::START) < 34.0 {
                        continue;
                    }
                    // Nothing stands in front of the falls or in the brook above them.
                    let q = p - (place::FALLS + Vec2::new(0.0, 14.0));
                    if q.length() < 47.0 && (q.x.abs() < 15.0 || q.length() < 27.0) || crate::wilds::BROOK.windows(2).any(|w| seg_dist2(q, w[0], w[1]).0 < 6.5) {
                        continue;
                    }
                    if p.distance(place::ISLAND) < 40.0 || p.distance(place::RUINS) < 50.0 {
                        continue;
                    }
                    if 1.0 - t.normal(p.x, p.y).y > 0.215 {
                        continue;
                    }
                    let (kind, radius) = self.species(p, h, &mut r);
                    let s = r.range(0.78, 1.28) * lerp(1.0, 0.62, smoothstep(line - 70.0, line, h));
                    let pos = Vec3::new(p.x, h - 0.05, p.y);
                    lib.place(kind, Inst::new(pos, r.f() * TAU, s).tint(r.range(0.84, 1.16)));
                    if d < 900.0 {
                        posts.push(Post { pos, radius: radius * s, height: 6.0 });
                    }
                }
            }
        }

        // ---- Understory, only where the player can walk.
        let cell = 3.1f32;
        let n = (640.0 / cell) as i32;
        for j in -n..=n {
            for i in -n..=n {
                let p = (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f()) * 0.9) * cell;
                let roll = r.f();
                if roll > 0.42 || p.length() > 640.0 {
                    continue;
                }
                let b = t.biome_at(p.x, p.y);
                if t.road_near(p.x, p.y) > 0.04 {
                    continue;
                }
                let h = t.height(p.x, p.y);
                let yaw = r.f() * TAU;
                let s = r.range(0.7, 1.3);
                let tint = r.range(0.85, 1.12);
                let mut put = |m: u16, sink: f32, s: f32| {
                    lib.place(m, Inst::new(Vec3::new(p.x, h - sink, p.y), yaw, s).tint(tint));
                };
                if h > -0.45 && h < 0.30 {
                    if roll < 0.30 && noise2(p.x / 21.0, p.y / 21.0, 55) > -0.05 {
                        put(self.undergrowth + 3, 0.05, s);
                    }
                    continue;
                }
                if h < 0.6 || 1.0 - t.normal(p.x, p.y).y > 0.25 {
                    continue;
                }
                let near_village = p.distance(place::VILLAGE) < 80.0;
                let f = b[1];
                if roll < 0.17 * f {
                    put(self.undergrowth, 0.02, s);
                } else if roll < 0.24 * f + 0.004 && !near_village {
                    put(self.undergrowth + 1 + (tint > 1.0) as u16, 0.04, s);
                } else if roll < 0.252 * f + 0.004 && !near_village {
                    put(self.glowcap, 0.0, s * 1.2);
                } else if roll < 0.258 * f + 0.004 && !near_village {
                    put(self.stump, 0.0, s);
                    posts.push(Post { pos: Vec3::new(p.x, h, p.y), radius: 0.4 * s, height: 0.5 * s });
                } else if roll < 0.264 * f + 0.004 && !near_village {
                    put(self.log, 0.05, s.max(0.85));
                }
            }
        }

        // ---- Boulders, more of them where the ground is steep.
        let shapes = foliage::rock_outlines();
        let cell = 11.0f32;
        let n = (1500.0 / cell) as i32;
        for j in -n..=n {
            for i in -n..=n {
                let p = (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f())) * cell;
                let steep = 1.0 - t.normal(p.x, p.y).y;
                let b = t.biome_at(p.x, p.y);
                let chance = (0.012 + 0.30 * smoothstep(0.10, 0.24, steep) + 0.10 * b[2]) * smoothstep(0.38, 0.28, steep);
                if !r.chance(chance) || t.road_near(p.x, p.y) > 0.03 || p.distance(place::VILLAGE) < 95.0 || p.distance(place::START) < 16.0 {
                    continue;
                }
                let h = t.height(p.x, p.y);
                if h < -1.5 {
                    continue;
                }
                let s = 0.35 + r.f().powi(3) * if p.length() > 700.0 { 4.2 } else { 1.9 };
                let n = t.normal(p.x, p.y);
                let rot = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, 0.7).normalize()) * Quat::from_rotation_y(r.f() * TAU);
                let pos = Vec3::new(p.x, h - 0.10 * s, p.y);
                let kind = if s > 2.2 && r.chance(0.30) { 3 } else { r.below(3) };
                lib.place(self.rocks + kind as u16, Inst::posed(pos, rot, s).tint(r.range(0.75, 1.1)));
                if s > 1.2 {
                    posts.extend(boulder(&shapes[kind], pos, rot, s));
                } else if s > 0.55 {
                    posts.push(Post { pos, radius: 0.88 * s, height: 0.8 * s });
                }
            }
        }

        // ---- The great cherry on the island.
        let p = place::ISLAND;
        let pos = t.at(p) - Vec3::Y * 0.1;
        lib.place(self.great_cherry, Inst::new(pos, 0.6, 1.0));
        posts.push(Post { pos, radius: 1.15, height: 7.0 });
    }
}
