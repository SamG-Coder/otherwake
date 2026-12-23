//! Puts the built world on the terrain and answers "can I stand here?".

use crate::built::*;
use crate::{city, foliage, halls, kit, wilds};
use crate::kit::*;
use crate::market::{self, Trade};
use crate::math::*;
use crate::mesh::Mesh;
use crate::scene::{DrawList, Env, Inst, Library, Light, Model, Part};
use crate::terrain::{place, paths, Terrain};
use crate::town::{self, Kind, Paint, Sign, TIMBER};
use crate::wild::{Post, Wild};
use glam::{Quat, Vec2, Vec3, Vec4};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LampKind {
    /// Lit from dusk to dawn.
    Night,
    /// Magic: steady, always on.
    Always,
    /// Flickers, throws sparks.
    Fire,
    /// Blue ghost-fire in the crypt.
    Ghost,
    /// The throne hall's fires, which light one after another.
    Hall(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub pos: Vec3,
    pub radius: f32,
    pub color: Vec3,
    pub kind: LampKind,
    /// Across half: how soft the light is right next to it.
    pub size: f32,
    /// An open fire: where it burns and how high.
    pub flame: Option<(Vec3, f32)>,
}

impl Lamp {
    /// Its light when it burns with strength `k`.
    pub fn light(&self, k: f32) -> Light {
        Light { size: self.size, ..Light::new(self.pos, self.radius, self.color * k) }
    }
}

/// Oriented box that blocks movement.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub c: Vec2,
    pub half: Vec2,
    /// Direction of the box's local X axis.
    pub x: Vec2,
    pub y0: f32,
    pub y1: f32,
}

impl Wall {
    fn local(&self, p: Vec2) -> Vec2 {
        let d = p - self.c;
        Vec2::new(d.dot(self.x), d.dot(self.x.perp()))
    }
    /// Does the straight way from `a` to `b` lead into it?
    pub fn bars(&self, a: Vec3, b: Vec3, r: f32) -> bool {
        let y = (a.y + b.y) * 0.5;
        if y + 1.2 < self.y0 || y > self.y1 - 0.25 {
            return false;
        }
        let (p, q) = (self.local(xz(a)), self.local(xz(b)));
        let (d, h) = (q - p, self.half + Vec2::splat(r));
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p, d, h) in [(p.x, d.x, h.x), (p.y, d.y, h.y)] {
            if d.abs() < 1e-5 {
                if p.abs() > h {
                    return false;
                }
                continue;
            }
            let (u, v) = ((-h - p) / d, (h - p) / d);
            t0 = t0.max(u.min(v));
            t1 = t1.min(u.max(v));
        }
        t0 < t1
    }
    pub fn holds(&self, p: Vec3, r: f32) -> bool {
        let l = self.local(xz(p)).abs();
        p.y > self.y0 && p.y < self.y1 && l.x < self.half.x + r && l.y < self.half.y + r
    }
}

/// A walkable strip above the ground: bridges and the pier.
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub a: Vec3,
    pub b: Vec3,
    pub half: f32,
    pub rise: f32,
}

impl Deck {
    fn height(&self, p: Vec2) -> Option<f32> {
        let (a, b) = (xz(self.a), xz(self.b));
        let d = b - a;
        let t = (p - a).dot(d) / d.length_squared();
        let side = (p - a).perp_dot(d.normalize()).abs();
        ((0.0..=1.0).contains(&t) && side <= self.half).then(|| lerp(self.a.y, self.b.y, t) + hump(t) * self.rise)
    }
}

/// A place with a facing: where someone stands or something happens.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub pos: Vec3,
    pub yaw: f32,
}

impl Spot {
    /// Which way a building or prop looks: models are made with their front at +Z.
    pub fn front(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos())
    }
}

/// Models the game itself moves around.
#[derive(Clone, Copy, Default)]
pub struct Movers {
    pub sails: u16,
    pub chest: u16,
    pub chest_open: u16,
    pub door: u16,
    pub herb: u16,
    /// The clock window by night and by day, its short and its long hand.
    pub clock: [u16; 4],
    /// The measuring stone, what is left of it, its needle, and the note on it.
    pub assayer: [u16; 4],
    /// First drawing of a blue and of a warm fire; the others follow.
    pub flames: [u16; 2],
    /// What the scenes in the other places move about.
    pub sets: city::Sets,
}

pub struct World {
    pub terrain: Terrain,
    pub posts: Vec<Post>,
    pub walls: Vec<Wall>,
    pub decks: Vec<Deck>,
    pub lamps: Vec<Lamp>,
    pub smoke: Vec<Vec3>,
    /// Where falling water lands, and how wide the spray is.
    pub mist: Vec<(Vec3, f32)>,
    pub movers: Movers,
    pub sails_at: Spot,
    pub spots: HashMap<&'static str, Spot>,
    pub chests: Vec<Spot>,
    pub waystones: Vec<(&'static str, Spot)>,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

const HASH: f32 = 8.0;
/// Index bit that marks a wall rather than a post.
const WALL: u32 = 1 << 31;

/// Yaw that turns a +Z front towards `d`.
pub fn face(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}

/// The crypt lies far outside the valley, on the other side of the Gate.
pub const CRYPT: Vec3 = Vec3::new(6000.0, 0.0, 6000.0);
pub fn crypt(x: f32, y: f32, z: f32) -> Vec3 {
    CRYPT + Vec3::new(x, y, z)
}
pub fn in_crypt(p: Vec3) -> bool {
    p.x > 4000.0
}
/// Floor of the throne hall relative to the entrance.
pub const HALL_Y: f32 = -6.0;
/// The throne stands this much higher than the hall.
pub const THRONE_Y: f32 = halls::STEPS[5].0;
/// Holes in the first two vaults: centre and radius.
const OCULI: [(Vec3, f32); 2] = [(Vec3::new(0.0, 15.75, -8.0), 1.9), (Vec3::new(0.0, 18.4, -56.0), 2.9)];
/// Middle of the great clock.
const ROSE: Vec3 = Vec3::new(0.0, HALL_Y + 15.0, -151.72);

/// What the clock over the throne shows.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Morning behind it, not the moon.
    pub day: bool,
    pub light: f32,
    /// Minutes after twelve.
    pub minutes: f32,
}

impl Default for Clock {
    fn default() -> Self {
        Clock { day: false, light: 1.0, minutes: -5.0 }
    }
}

/// The air of the crypt around `eye`. One light falls in from outside: through a hole in the
/// first vault, through another in the second, and then through the clock.
pub fn crypt_env(eye: Vec3, clock: &Clock) -> Env {
    let mut e = Env::crypt();
    let z = eye.z - CRYPT.z;
    let k = smoothstep(0.5, 5.0, (z + 30.0).abs().min((z + 86.0).abs())) * clock.light;
    if z > -86.0 {
        let (p, r) = OCULI[(z < -30.0) as usize];
        e.key = Vec3::new(0.10, 1.0, 0.07);
        e.window = (CRYPT + p).extend(r);
        e.key_color = Vec3::new(0.66, 0.86, 1.12) * 4.6 * k;
    } else {
        e.key = Vec3::new(0.0, 0.505, -1.0);
        e.window = (CRYPT + ROSE).extend(halls::ROSE);
        e.dial = Vec4::new(clock.minutes / 720.0, clock.minutes / 60.0, 1.0, 0.0);
        e.key_color = if clock.day { Vec3::new(1.50, 1.02, 0.62) } else { Vec3::new(0.62, 0.84, 1.20) } * 4.8 * k;
    }
    e
}

fn crypt_floor(p: Vec3) -> f32 {
    let l = p - CRYPT;
    if l.z > -72.0 {
        0.0
    } else if l.z > -96.0 {
        HALL_Y * saturate((-72.0 - l.z) / 24.0)
    } else {
        // The steps up to the throne.
        let d = Vec2::new(l.x, l.z + 145.0).length();
        HALL_Y + halls::STEPS.iter().rev().find(|s| d < s.1).map_or(0.0, |s| s.0)
    }
}

struct Placer<'a> {
    w: &'a mut World,
    lib: &'a mut Library,
}

impl Placer<'_> {
    fn model(&mut self, name: &'static str, m: Mesh, far: f32) -> u16 {
        self.lib.add(Model::simple(name, m, far))
    }
    /// Something the light from outside passes through.
    fn shell(&mut self, name: &'static str, m: Mesh, far: f32) -> u16 {
        self.lib.add(Model { shell: true, ..Model::simple(name, m, far) })
    }
    fn ground(&self, p: Vec2) -> Vec3 {
        self.w.terrain.at(p)
    }
    fn put(&mut self, m: u16, p: Vec2, yaw: f32, s: f32) -> Vec3 {
        let g = self.ground(p);
        self.lib.place(m, Inst::new(g, yaw, s));
        g
    }
    fn lamp(&mut self, pos: Vec3, radius: f32, color: Vec3, kind: LampKind) {
        self.w.lamps.push(Lamp { pos, radius, color, kind, size: 0.12, flame: None });
    }
    /// Gives the last lamp an open fire, `h` high, at `at`.
    fn flame(&mut self, at: Vec3, h: f32) {
        self.w.lamps.last_mut().expect("no lamp").flame = Some((at, h));
    }
    fn wall(&mut self, c: Vec2, half: Vec2, yaw: f32, y0: f32, y1: f32) {
        let x = Quat::from_rotation_y(yaw) * Vec3::X;
        self.w.walls.push(Wall { c, half, x: xz(x), y0, y1 });
    }
    fn post(&mut self, pos: Vec3, radius: f32, height: f32) {
        self.w.posts.push(Post { pos, radius, height });
    }
    fn spot(&mut self, name: &'static str, p: Vec2, towards: Vec2) {
        let pos = self.ground(p);
        let d = towards - p;
        self.w.spots.insert(name, Spot { pos, yaw: dir_yaw(Vec3::new(d.x, 0.0, d.y)) });
    }
}

const WARM: Vec3 = Vec3::new(1.0, 0.56, 0.22);
const GHOST: Vec3 = Vec3::new(0.27, 0.66, 1.0);
const CORAL: Vec3 = Vec3::new(1.0, 0.36, 0.20);

impl World {
    pub fn build(terrain: Terrain, lib: &mut Library) -> World {
        let mut w = World {
            terrain,
            posts: vec![],
            walls: vec![],
            decks: vec![],
            lamps: vec![],
            smoke: vec![],
            mist: vec![],
            movers: Movers::default(),
            sails_at: Spot::default(),
            spots: HashMap::new(),
            chests: vec![],
            waystones: vec![],
            grid: HashMap::new(),
        };
        let wild = Wild::models(lib);
        let mut posts = vec![];
        wild.plant(&w.terrain, lib, &mut posts);
        w.posts = posts;
        let mut p = Placer { w: &mut w, lib };
        village(&mut p, &wild);
        crossings(&mut p);
        ruins(&mut p);
        camp(&mut p);
        den(&mut p, &wild);
        crypt_rooms(&mut p);
        elsewhere(&mut p);
        landmarks(&mut p);
        wayside(&mut p, &wild);
        w.index();
        w
    }

    fn index(&mut self) {
        self.grid.clear();
        let cell = |v: f32| (v / HASH).floor() as i32;
        for (i, p) in self.posts.iter().enumerate() {
            let r = p.radius + 0.9;
            for z in cell(p.pos.z - r)..=cell(p.pos.z + r) {
                for x in cell(p.pos.x - r)..=cell(p.pos.x + r) {
                    self.grid.entry((x, z)).or_default().push(i as u32);
                }
            }
        }
        for (i, q) in self.walls.iter().enumerate() {
            let e = q.x.abs() * q.half.x + q.x.perp().abs() * q.half.y + 0.9;
            for z in cell(q.c.y - e.y)..=cell(q.c.y + e.y) {
                for x in cell(q.c.x - e.x)..=cell(q.c.x + e.x) {
                    self.grid.entry((x, z)).or_default().push(i as u32 | WALL);
                }
            }
        }
    }

    fn near(&self, p: Vec3) -> &[u32] {
        self.grid.get(&((p.x / HASH).floor() as i32, (p.z / HASH).floor() as i32)).map_or(&[], |v| v)
    }

    /// Height of whatever is underfoot, given roughly where the feet are now.
    pub fn floor(&self, p: Vec3) -> f32 {
        if in_crypt(p) {
            return crypt_floor(p);
        }
        if city::away(p) {
            return city::floor(p);
        }
        let mut y = self.terrain.height(p.x, p.z);
        for d in &self.decks {
            if let Some(h) = d.height(xz(p)) {
                if h <= p.y + 0.75 && h > y {
                    y = h;
                }
            }
        }
        y
    }

    /// Moves a standing cylinder out of anything solid.
    pub fn push_out(&self, mut p: Vec3, r: f32) -> Vec3 {
        for _ in 0..2 {
            for &i in self.near(p) {
                if i & WALL != 0 {
                    let w = &self.walls[(i & !WALL) as usize];
                    if p.y + 1.2 < w.y0 || p.y > w.y1 - 0.25 {
                        continue;
                    }
                    let l = w.local(xz(p));
                    let q = l.clamp(-w.half, w.half);
                    let d = l - q;
                    let n = if d == Vec2::ZERO {
                        // Inside: leave through the nearest side.
                        let gap = w.half - l.abs();
                        if gap.x < gap.y {
                            Vec2::new(l.x.signum() * (gap.x + r), 0.0)
                        } else {
                            Vec2::new(0.0, l.y.signum() * (gap.y + r))
                        }
                    } else if d.length() < r {
                        d.normalize() * (r - d.length())
                    } else {
                        continue;
                    };
                    let m = w.x * n.x + w.x.perp() * n.y;
                    p += Vec3::new(m.x, 0.0, m.y);
                } else {
                    let c = &self.posts[i as usize];
                    if p.y > c.pos.y + c.height - 0.2 || p.y + 1.2 < c.pos.y {
                        continue;
                    }
                    let d = xz(p) - xz(c.pos);
                    let min = c.radius + r;
                    let l = d.length();
                    if l < min {
                        let n = if l > 1e-4 { d / l } else { Vec2::X } * (min - l);
                        p += Vec3::new(n.x, 0.0, n.y);
                    }
                }
            }
        }
        p
    }

    /// How much of the way from `a` to `b` a small ball travels before it hits a
    /// building, a thick pillar or the ground, 0..1.
    pub fn clear(&self, a: Vec3, b: Vec3, r: f32) -> f32 {
        // Thin poles do not count, and neither does what one leans against.
        self.way(a, b, r, |q| q.radius >= if q.height > 1.6 { 0.5 } else { 0.35 })
    }

    /// The same for the camera. Trees and pillars do not stop it, for the renderer opens whatever
    /// hides the hero, but it may not end up inside of one.
    pub fn arm(&self, a: Vec3, b: Vec3, r: f32) -> f32 {
        let k = self.way(a, b, r, |q| q.radius > 1.4);
        let long = (b - a).length() * k;
        let dir = (b - a).normalize_or(Vec3::Z);
        let within = |p: Vec3| self.near(p).iter().any(|&i| i & WALL == 0 && {
            let q = &self.posts[i as usize];
            q.radius > 0.2 && xz(p).distance(xz(q.pos)) < q.radius + 0.20 && p.y < q.pos.y + q.height + 0.2
        });
        let mut l = long;
        while l > 1.0 && within(a + dir * l) {
            l -= 0.12;
        }
        if l <= 1.0 { k } else { k * l / long.max(0.01) }
    }

    fn way(&self, a: Vec3, b: Vec3, r: f32, wide: impl Fn(&Post) -> bool) -> f32 {
        let n = ((b - a).length() / 0.22).ceil().max(1.0) as i32;
        let inside = |q: &Post, p: Vec3| xz(p).distance_squared(xz(q.pos)) < (q.radius + r) * (q.radius + r) && p.y < q.pos.y + q.height + r;
        let blocks = |q: &Post, p: Vec3| wide(q) && inside(q, p) && !inside(q, a);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let p = a.lerp(b, t);
            let ground = if in_crypt(p) { crypt_floor(p) } else if city::away(p) { city::floor(p) } else { self.terrain.height(p.x, p.z).max(-0.1) };
            let hit = p.y < ground + r
                || self.near(p).iter().any(|&i| if i & WALL != 0 { self.walls[(i & !WALL) as usize].holds(p, r) } else { blocks(&self.posts[i as usize], p) });
            if hit {
                return (i - 1) as f32 / n as f32;
            }
        }
        1.0
    }

    /// Can one see from `a` to `b`? Unlike for [`World::clear`], thin poles count as well.
    pub fn sees(&self, a: Vec3, b: Vec3) -> bool {
        let n = ((b - a).length() / 0.10).ceil().max(1.0) as i32;
        let hit = |p: Vec3| self.near(p).iter().any(|&i| i & WALL == 0 && {
            let q = &self.posts[i as usize];
            let on = |p: Vec3| xz(p).distance(xz(q.pos)) < q.radius + 0.03 && p.y < q.pos.y + q.height;
            on(p) && !on(a) && !on(b)
        });
        self.clear(a, b, 0.05) > 0.99 && !(1..n).any(|i| hit(a.lerp(b, i as f32 / n as f32)))
    }

    /// The fire of a lamp that burns with strength `k`: a drawing, turned to whoever looks at it.
    pub fn flame(&self, l: &Lamp, k: f32, eye: Vec3, time: f32) -> Option<(u16, Inst)> {
        let (p, h) = l.flame?;
        let first = self.movers.flames[(l.kind == LampKind::Fire) as usize];
        let n = halls::DRAWINGS as f32;
        let i = (time * 13.0 + p.x * 3.7 + p.z * 1.9).rem_euclid(n).min(n - 1.0) as u16;
        let k = saturate(k);
        Some((first + i, Inst::new(p, face(xz(eye - p)), h * (0.25 + 0.75 * k)).glow(0.4 + 0.6 * k)))
    }

    /// The great clock behind the throne.
    pub fn draw_clock(&self, list: &mut DrawList, clock: &Clock) {
        let c = CRYPT + ROSE;
        let [night, dawn, short, long] = self.movers.clock;
        list.props.push((if clock.day { dawn } else { night }, Inst::new(c, 0.0, 1.0).glow(clock.light)));
        let hand = |a: f32, z: f32| Inst::posed(c + Vec3::Z * z, Quat::from_rotation_z(-a * TAU), 1.0);
        list.props.push((short, hand(clock.minutes / 720.0, 0.40)));
        list.props.push((long, hand(clock.minutes / 60.0, 0.58)));
        let color = if clock.day { Vec3::new(1.5, 0.95, 0.5) } else { Vec3::new(0.42, 0.66, 1.25) };
        list.lights.push(Light { size: 3.0, ..Light::new(c + Vec3::new(0.0, -1.0, 7.0), 34.0, color * 30.0 * clock.light) });
    }

    pub fn spot(&self, name: &str) -> Spot {
        self.spots.get(name).copied().unwrap_or_else(|| panic!("no spot called {name}"))
    }
}

/// Puts up a building with its lamps, its smoke and the boxes that block the way. Returns the
/// ground under it and its yaw.
fn house(p: &mut Placer, h: town::Home, pos: Vec2, to: Vec2) -> (Vec3, f32) {
    let yaw = face(to);
    let m = p.lib.add(h.model);
    let g = p.put(m, pos, yaw, 1.0);
    let q = Quat::from_rotation_y(yaw);
    for (at, half) in h.walls {
        p.wall(pos + xz(q * Vec3::new(at.x, 0.0, at.y)), half, yaw, g.y - 2.0, g.y + 9.0);
    }
    for l in h.lamps {
        p.lamp(g + q * l, 8.5, WARM * 6.5, LampKind::Night);
    }
    p.w.smoke.push(g + q * h.smoke);
    (g, yaw)
}

fn village(p: &mut Placer, wild: &Wild) {
    let c = Vec2::new(0.0, 22.0);
    let mut r = Rng::new(2024);

    // ---- The hall.
    let hall = Vec2::new(-20.0, 1.0);
    let to = (c - hall).normalize();
    let side = Vec2::new(to.y, -to.x);
    let yaw = house(p, town::guild_hall(), hall, to).1;
    for s in [-1.0f32, 1.0] {
        let m = p.model("banner", town::pennant(1.15, 3.7, if s < 0.0 { 0x3e6fa8 } else { 0xc8433a }, 0xf2c14e), 420.0);
        let at = town::BANNER;
        let q = hall + to * (4.9 + at.z - 0.10) + side * at.x * s;
        p.lib.place(m, Inst::new(p.ground(hall) + (p.ground(q) - p.ground(hall)) * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * (at.y - 0.12), yaw, 1.0));
    }
    p.spot("maren", hall + to * 10.6 + side * 1.1, c);
    let q = hall + to * 11.2 + side * 2.35;
    p.spot("assayer", q, q - to);
    let foot = p.ground(q);
    p.post(foot, 0.30, 1.3);
    p.w.movers.assayer = [
        p.model("measuring stone", market::assayer(false), 180.0),
        p.model("broken measuring stone", market::assayer(true), 180.0),
        p.model("needle", market::needle(), 60.0),
        p.model("note", market::assayer_note(), 60.0),
    ];

    let smith = Vec2::new(18.5, 0.5);
    let to = (c - smith).normalize();
    let yaw = face(to);
    let m = p.lib.add(market::forge());
    let g = p.put(m, smith, yaw, 1.0);
    let side = Vec2::new(to.y, -to.x);
    let at = |lx: f32, lz: f32| smith + side * lx + to * lz;
    p.wall(at(-1.6, -1.45), Vec2::new(1.1, 0.8), yaw, g.y - 1.0, g.y + 3.0);
    p.wall(at(0.0, -2.4), Vec2::new(3.1, 0.15), yaw, g.y - 1.0, g.y + 3.0);
    for (x, z) in [(-3.0, 2.3), (3.0, 2.3)] {
        let q = p.ground(at(x, z));
        p.post(q, 0.16, 3.0);
    }
    p.lamp(p.ground(at(-1.6, -0.9)) + Vec3::Y * 1.6, 9.0, Vec3::new(1.0, 0.36, 0.10) * 13.0, LampKind::Fire);
    p.flame(p.ground(at(-1.6, -0.9)) + Vec3::Y * 1.0, 0.7);
    let m = p.model("anvil", anvil(), 140.0);
    let q = p.put(m, at(0.2, 0.3), yaw + 0.4, 1.0);
    p.post(q, 0.4, 0.9);
    let m = p.model("weapon rack", market::weapon_rack(), 160.0);
    let q = p.put(m, at(3.9, 1.0), yaw - 0.5, 1.0);
    p.post(q, 0.7, 1.4);
    p.spot("dagna", at(1.0, 0.9), c);
    p.w.smoke.push(p.ground(at(-1.6, -1.62)) + Vec3::Y * 7.0);

    // ---- Houses: position, what they look at, size, kind and colours.
    let v = Vec2::new;
    let (red, blue, gold, teal, plum) = (0xd9583fu32, 0x6388b0u32, 0xeda04au32, 0x5b9c90u32, 0x9a7196u32);
    let homes: [(Vec2, Vec2, f32, f32, Kind, u32, u32, u32); 21] = [
        (v(29.0, 53.0), v(12.0, 32.0), 7.6, 6.2, Kind::Hat, teal, 0xfff1d6, 0x4f8a52),                  // Sylwen, herbalist
        (v(-28.5, 33.0), c, 11.5, 7.5, Kind::Inn, red, 0xfff1d6, 0x3d7a55),                             // The Reluctant Slime
        (v(36.0, -19.0), v(20.0, 2.0), 7.4, 6.2, Kind::Stair, plum, 0xf6e4d0, 0x9c4a2c),               // Dagna's home
        // Round the square.
        (v(6.5, -5.5), c, 7.4, 6.4, Kind::Tower, blue, 0xfff1d6, 0xb8432f),
        (v(26.0, 12.5), c, 6.2, 7.2, Kind::Shop(Sign::Loaf), gold, 0xfdf5e4, 0xc8433a),
        (v(20.5, 36.8), c, 6.2, 7.2, Kind::Shop(Sign::Flask), blue, 0xe6eef4, 0x7a5a9a),
        (v(9.5, 44.6), c, 7.6, 6.4, Kind::Wing, red, 0xfff1d6, 0x4e7fb5),
        (v(-6.6, 45.3), c, 7.2, 6.2, Kind::Stair, teal, 0xffe9c0, 0xb8432f),
        (v(-26.0, 18.5), c, 6.2, 7.0, Kind::Shop(Sign::Sword), red, 0xf8ead8, 0x4e7fb5),
        // Farther out.
        (v(4.0, 58.0), v(1.0, 30.0), 7.6, 6.4, Kind::Hat, gold, 0xfff1d6, 0x4e7fb5),
        (v(-19.0, -45.0), v(-5.0, -44.0), 7.4, 6.2, Kind::Wing, red, 0xffe9c0, 0x3d7a55),
        (v(13.0, -40.0), v(-4.0, -42.0), 7.4, 6.4, Kind::Tower, teal, 0xfff1d6, 0xb8432f),
        (v(-20.0, -66.0), v(-6.0, -65.0), 7.2, 6.0, Kind::Hat, red, 0xf8ead8, 0x7a5a9a),
        (v(12.0, -64.0), v(-5.0, -65.0), 7.2, 6.2, Kind::Stair, gold, 0xfff1d6, 0x4e7fb5),
        (v(54.0, 17.0), v(54.0, 32.0), 7.8, 6.4, Kind::Wing, blue, 0xfdf5e4, 0xb8432f),
        (v(56.0, 48.0), v(55.0, 33.0), 7.4, 6.2, Kind::Stair, red, 0xffe9c0, 0x3d7a55),
        (v(77.0, 20.0), v(76.0, 35.0), 7.2, 6.0, Kind::Hat, gold, 0xfff1d6, 0xb8432f),
        (v(-28.0, 76.0), v(-46.0, 72.0), 7.4, 6.2, Kind::Tower, red, 0xfff1d6, 0x4e7fb5),
        (v(-62.0, 66.0), v(-50.0, 80.0), 7.4, 6.2, Kind::Wing, teal, 0xf8ead8, 0xb8432f),
        (v(-53.0, 6.0), v(-34.0, 16.0), 7.2, 6.0, Kind::Hat, blue, 0xfff1d6, 0xc8433a),
        (v(-52.0, -24.0), v(-36.0, -14.0), 7.2, 6.2, Kind::Wing, gold, 0xffe9c0, 0x4e7fb5),
    ];
    let barrel_m = p.model("barrel", barrel(), 170.0);
    let crate_m = p.model("crate", crate_box(), 170.0);
    let wood_m = p.model("woodpile", woodpile(), 170.0);
    let bench_m = p.model("bench", bench(), 140.0);
    let hedge_m = p.lib.add(market::hedge(2.3, 5));
    let step_m = p.model("stepping stones", market::stepping_stones(5), 140.0);
    let bed_m: Vec<u16> = (0..3).map(|k| p.lib.add(market::flower_bed(3 + k))).collect();
    for (i, (pos, look, w, d, kind, roof, wall, trim)) in homes.into_iter().enumerate() {
        let to = (look - pos).normalize();
        let paint = Paint { wall, frame: if i % 4 == 2 { 0x6b4630 } else { TIMBER }, sash: 0xf6e6c4, trim, roof };
        let built = town::home(kind, w, d, paint, 100 + i as u64);
        let (taken, door) = (built.walls.clone(), built.door);
        let (g, yaw) = house(p, built, pos, to);
        let q = Quat::from_rotation_y(yaw);
        // Clutter along the side walls, where nothing else stands.
        for (k, s) in [(0, -1.0f32), (1, 1.0)] {
            let base = |x: f32, z: f32| pos + xz(q * Vec3::new(s * (w / 2.0 + x), 0.0, z));
            let free = |z: f32| taken[1..].iter().all(|(a, h)| (Vec2::new(s * (w / 2.0 + 0.6), z) - *a).abs().cmpge(*h + 0.75).any());
            match (i + k) % 4 {
                0 if free(-d * 0.2) => {
                    let at = base(0.75, -d * 0.2);
                    let g = p.put(wood_m, at, yaw + PI * 0.5, 1.0);
                    p.wall(at, Vec2::new(0.9, 0.5), yaw + PI * 0.5, g.y - 1.0, g.y + 0.9);
                }
                1 => {
                    for j in 0..3 {
                        let z = -d * 0.42 + j as f32 * 0.82;
                        if free(z) {
                            let g = p.put(barrel_m, base(0.72 + 0.1 * r.f(), z), r.f() * TAU, r.range(0.9, 1.1));
                            p.post(g, 0.36, 0.9);
                        }
                    }
                }
                2 => {
                    for j in 0..2 {
                        let z = d * 0.20 + j as f32 * 0.86;
                        if free(z) {
                            let g = p.put(crate_m, base(0.75, z), yaw + r.s() * 0.2, 1.0);
                            p.post(g, 0.45, 0.75);
                            if j == 0 {
                                p.lib.place(crate_m, Inst::new(g + Vec3::Y * 0.72, yaw + 0.4, 0.8));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // Off the square every house has its garden: stones to the door between two hedges.
        if i == 0 || i >= 9 {
            let at = |x: f32, z: f32| pos + xz(q * Vec3::new(x, 0.0, z));
            let front = taken[1..].iter().fold(door.y, |a, (c, h)| a.max(c.y + h.y));
            p.put(step_m, at(door.x, door.y + 1.55), yaw + PI, 1.0);
            for s in [-1.0f32, 1.0] {
                for k in 0..2 {
                    let x = door.x + s * (2.25 + 2.3 * k as f32);
                    if x.abs() < w / 2.0 + 0.6 {
                        let c = at(x, front + 2.4);
                        let g = p.put(hedge_m, c, yaw, 1.0);
                        p.wall(c, v(1.2, 0.45), yaw, g.y - 1.0, g.y + 0.9);
                    }
                }
            }
            let x = if door.x > 0.0 { -w * 0.22 } else { w * 0.24 };
            if taken[1..].iter().all(|(c, h)| (v(x, door.y + 0.7) - *c).abs().cmpge(*h + v(1.3, 0.6)).any()) && (x - door.x).abs() > 2.0 {
                let c = at(x, door.y + 0.85);
                let g = p.put(bed_m[i % 3], c, yaw, 1.0);
                p.wall(c, v(1.25, 0.6), yaw, g.y - 1.0, g.y + 0.5);
            }
        }
        let _ = g;
        let side = v(to.y, -to.x);
        match i {
            0 => {
                p.spot("sylwen", pos + to * 7.0 + side * 1.4, c);
                // Her herbs.
                for k in 0..3 {
                    let c = pos - side * 6.9 + to * (k as f32 * 1.9 - 1.6);
                    let g = p.put(bed_m[k], c, yaw, 1.0);
                    p.wall(c, v(1.25, 0.6), yaw, g.y - 1.0, g.y + 0.5);
                }
            }
            1 => {
                p.spot("innkeep", pos + to * 6.0 + side * 0.6, c);
                for (k, (x, z)) in [(3.4f32, 7.2f32), (6.0, 6.0)].into_iter().enumerate() {
                    let m = p.model("inn table", market::inn_table(7 + k as u64), 200.0);
                    let c = pos + to * z - side * x;
                    let t = yaw + 0.35 - 0.6 * k as f32;
                    let g = p.put(m, c, t, 1.0);
                    p.wall(c, v(1.0, 0.95), t, g.y - 1.0, g.y + 0.8);
                }
            }
            _ => {}
        }
    }

    // ---- Plaza.
    let m = p.model("fountain", market::fountain(), 600.0);
    let g = p.put(m, c, 0.4, 1.0);
    p.post(g, 2.85, 1.0);
    p.post(g, 0.75, 4.0);
    p.lamp(g + Quat::from_rotation_y(0.4) * Vec3::new(0.46, 4.4, 0.30), 16.0, WARM * 16.0, LampKind::Night);
    for i in 0..4 {
        let a = i as f32 * PI * 0.5 + 0.62;
        let d = v(a.cos(), a.sin());
        let g = p.put(bench_m, c + d * 5.2, face(d), 1.0);
        p.wall(c + d * 5.2, v(0.85, 0.2), face(d), g.y - 1.0, g.y + 0.5);
    }
    for i in 0..4 {
        let a = i as f32 * PI * 0.5 + 0.62 + PI * 0.25;
        let d = v(a.cos(), a.sin());
        let g = p.put(bed_m[i % 3], c + d * 5.3, face(d), 1.0);
        p.wall(c + d * 5.3, v(1.25, 0.6), face(d), g.y - 1.0, g.y + 0.5);
    }
    let post_m = p.model("lamp post", market::lamp_post(true), 420.0);
    let side_m = p.model("road lamp", market::lamp_post(false), 420.0);
    // Poles and lantern strings over the square.
    let pole_m = p.model("pole", lantern_pole(), 420.0);
    let ring: Vec<Vec3> = [0.05f32, 1.02, 2.32, 3.15, 4.12, 5.45].iter().map(|a| p.ground(c + v(a.cos(), a.sin()) * 14.5)).collect();
    for g in &ring {
        p.lib.place(pole_m, Inst::new(*g, 0.0, 1.0));
        p.post(*g, 0.13, POLE);
    }
    for (k, (a, b)) in [(0usize, 2usize), (1, 3), (2, 4), (3, 5), (4, 0), (5, 1), (0, 1), (3, 4)].into_iter().enumerate() {
        let (a, b) = (ring[a] + Vec3::Y * POLE, ring[b] + Vec3::Y * POLE);
        let m = p.model("lantern string", lantern_string(b - a, 9, 40 + k as u64), 420.0);
        p.lib.place(m, Inst::new(a, 0.0, 1.0));
        p.lamp(a.lerp(b, 0.5) - Vec3::Y * (a.distance(b) * SAG + 0.5), 12.5, WARM * 6.5, LampKind::Night);
    }
    // Market.
    for (i, (pos, trade)) in [(v(15.0, 13.0), Trade::Greens), (v(17.5, 18.8), Trade::Trinkets), (v(15.0, 31.0), Trade::Bread)].into_iter().enumerate() {
        let m = p.lib.add(market::stall(trade));
        let yaw = face((c - pos).normalize());
        let g = p.put(m, pos, yaw, 1.0);
        p.wall(pos + (c - pos).normalize() * 0.25, v(1.65, 0.6), yaw, g.y - 1.0, g.y + 1.2);
        if i == 1 {
            p.spot("mikka", pos - (c - pos).normalize() * 0.75, c);
        }
    }
    let m = p.model("notice board", notice_board(), 260.0);
    let pos = v(-18.5, 11.5);
    let g = p.put(m, pos, face((c - pos).normalize()), 1.0);
    p.wall(pos, v(1.0, 0.15), face((c - pos).normalize()), g.y - 1.0, g.y + 2.0);
    p.spot("board", pos + (c - pos).normalize() * 1.3, pos);
    let m = p.model("well", market::well(), 300.0);
    let g = p.put(m, v(-16.5, 62.0), 0.5, 1.0);
    p.post(g, 1.0, 1.0);
    let m = p.model("cart", market::cart(), 260.0);
    for (pos, yaw) in [(v(45.0, 38.0), 0.3), (v(-44.0, 88.0), 2.1)] {
        let g = p.put(m, pos, yaw, 1.0);
        p.wall(pos, v(1.2, 0.85), yaw, g.y - 1.0, g.y + 1.2);
    }
    let m = p.model("hay", market::hay_bale(), 300.0);
    for (pos, yaw) in [(v(68.0, -38.0), 0.3), (v(70.2, -40.0), 1.2), (v(-70.0, 30.0), 0.7), (v(-68.0, 33.0), 2.0), (v(-72.0, 34.0), 1.4), (v(24.0, 78.0), 0.2), (v(27.0, 80.0), 1.0)] {
        let g = p.put(m, pos, yaw, 1.0);
        p.post(g, 0.65, 1.2);
    }
    let m = p.model("haystack", market::haystack(), 500.0);
    for pos in [v(-66.0, 36.5), v(30.0, 82.0), v(72.0, -42.5)] {
        let g = p.put(m, pos, pos.x, 1.0);
        p.post(g, 1.35, 2.5);
    }
    // Cherry trees in the square and by the lake road.
    for (pos, s) in [(v(-15.5, 39.5), 1.0f32), (v(12.0, 3.0), 0.85), (v(66.0, 40.0), 1.1), (v(38.0, 64.0), 1.05), (v(-44.0, 54.0), 0.95)] {
        let g = p.ground(pos) - Vec3::Y * 0.05;
        p.lib.place(wild.cherry, Inst::new(g, r.f() * TAU, s));
        p.post(g, 0.38 * s, 5.0);
    }

    // Shade trees between the houses.
    for (k, pos) in [
        v(-42.0, 20.0), v(-57.0, 46.0), v(-14.0, 74.0), v(17.0, 66.0), v(43.0, 56.0), v(68.0, 58.0), v(42.0, 6.0), v(66.0, 8.0),
        v(24.0, -28.0), v(2.0, -54.0), v(-30.0, -54.0), v(-44.0, -10.0), v(-64.0, -8.0), v(26.0, -52.0), v(-32.0, -30.0), v(-74.0, 88.0), v(46.0, -8.0),
    ].into_iter().enumerate() {
        let kind = [0u16, 6, 1, 7, 2][k % 5];
        let s = r.range(0.75, 1.0);
        let g = p.ground(pos) - Vec3::Y * 0.05;
        p.lib.place(wild.trees + kind, Inst::new(g, r.f() * TAU, s));
        p.post(g, 0.4 * s, 5.0);
        p.put(wild.undergrowth + 1 + (k % 2) as u16, pos + r.in_disc() * 3.0, r.f() * TAU, r.range(0.7, 1.0));
    }

    // ---- Windmill.
    let pos = v(62.0, -50.0);
    let to = v(-0.55, 0.83).normalize();
    let yaw = face(to);
    let m = p.lib.add(market::windmill_tower());
    let g = p.put(m, pos, yaw, 1.0);
    p.post(g, 3.6, 9.0);
    p.w.movers.sails = p.model("sails", market::windmill_sails(), 2400.0);
    p.w.sails_at = Spot { pos: g + Quat::from_rotation_y(yaw) * Vec3::new(0.0, 10.3, 3.25), yaw };

    // ---- Road gates, lamps and fences.
    let arch = p.lib.add(market::gate_arch());
    let roads = paths();
    for (road, at) in [(0usize, v(-66.0, 96.0)), (1, v(-6.0, -80.0)), (3, v(92.0, 37.5))] {
        let pts = &roads[road].pts;
        let i = (0..pts.len()).min_by(|a, b| pts[*a].distance(at).total_cmp(&pts[*b].distance(at))).unwrap().clamp(1, pts.len() - 2);
        let d = (pts[i + 1] - pts[i - 1]).normalize();
        let yaw = face(d);
        let g = p.put(arch, pts[i], yaw, 1.0);
        for s in [-1.0f32, 1.0] {
            let q = pts[i] + v(d.y, -d.x) * 3.3 * s;
            p.wall(q, v(0.80, 0.80), yaw, g.y - 2.0, g.y + 5.0);
            p.wall(pts[i] + v(d.y, -d.x) * 5.5 * s, v(1.6, 0.3), yaw, g.y - 2.0, g.y + 1.4);
        }
        p.lamp(g + Vec3::Y * 3.9, 13.0, WARM * 10.0, LampKind::Night);
        if road == 0 {
            p.spot("tobb", pts[i] + v(d.y, -d.x) * -2.0 - d * 1.6, v(-160.0, 220.0));
            p.spot("gate", pts[i], c);
        }
    }
    for (road, step) in [(0usize, 26.0f32), (1, 24.0), (3, 24.0)] {
        let pts = &roads[road].pts;
        let mut run = 0.0;
        for w in pts.windows(2) {
            run += w[0].distance(w[1]);
            let d = w[0].distance(c);
            if run < step || !(17.0..100.0).contains(&d) {
                continue;
            }
            run = 0.0;
            let dir = (w[1] - w[0]).normalize();
            let n = v(dir.y, -dir.x) * if r.chance(0.5) { 1.0 } else { -1.0 };
            let q = w[0] + n * 3.1;
            // The arm hangs over the road.
            let g = p.put(side_m, q, face(v(n.y, -n.x)), 1.0);
            p.post(g, 0.24, 3.0);
            p.lamp(g + Vec3::new(-n.x, 0.0, -n.y) * 0.5 + Vec3::Y * 2.65, 11.0, WARM * 9.0, LampKind::Night);
        }
    }
    for a in [0.55f32, 3.75] {
        let q = c + v(a.cos(), a.sin()) * 9.6;
        let g = p.put(post_m, q, r.f() * TAU, 1.0);
        p.post(g, 0.24, 3.0);
        p.lamp(g + Vec3::Y * 2.7, 13.0, WARM * 12.0, LampKind::Night);
    }
    let m = p.model("fence", fence(8.0), 260.0);
    for (a, b) in [
        (v(-76.0, 22.0), v(-76.0, 46.0)),
        (v(-76.0, 22.0), v(-60.0, 18.0)),
        (v(-76.0, 46.0), v(-60.0, 50.0)),
        (v(20.0, 70.0), v(44.0, 74.0)),
        (v(44.0, 74.0), v(46.0, 90.0)),
        (v(50.0, -40.0), v(50.0, -64.0)),
    ] {
        let n = (a.distance(b) / 8.0).round().max(1.0) as i32;
        let d = (b - a) / n as f32;
        for i in 0..n {
            let q = a + d * (i as f32 + 0.5);
            let g = p.put(m, q, face(v(-d.y, d.x)), d.length() / 8.0);
            p.wall(q, v(d.length() * 0.5, 0.08), face(v(-d.y, d.x)), g.y - 1.0, g.y + 1.1);
        }
    }
    p.spot("pip", c + v(-4.2, -4.8), c);
    p.spot("square", c + v(-8.0, 7.0), c);
}


/// Finds where a road dips below `level` and returns both ends of the gap.
fn gap(t: &Terrain, pts: &[Vec2], near: Vec2, level: f32) -> (Vec2, Vec2) {
    let mut fine = vec![];
    for w in pts.windows(2) {
        for k in 0..8 {
            fine.push(w[0].lerp(w[1], k as f32 / 8.0));
        }
    }
    let mid = (0..fine.len()).filter(|&i| fine[i].distance(near) < 45.0).min_by(|&a, &b| {
        t.height(fine[a].x, fine[a].y).total_cmp(&t.height(fine[b].x, fine[b].y))
    }).unwrap();
    let low = |i: usize| t.height(fine[i].x, fine[i].y) < level;
    let (mut a, mut b) = (mid, mid);
    while a > 0 && low(a) {
        a -= 1;
    }
    while b + 1 < fine.len() && low(b) {
        b += 1;
    }
    (fine[a], fine[b])
}

fn crossings(p: &mut Placer) {
    let roads = paths();
    // Stone bridge north of the village.
    let (a, b) = gap(&p.w.terrain, &roads[1].pts, place::BRIDGE, 0.85);
    let (a, b) = (a + (a - b).normalize() * 0.6, b + (b - a).normalize() * 0.6);
    let place_bridge = |p: &mut Placer, name, a: Vec2, b: Vec2, width: f32, rise: f32, stone: bool| {
        let (ga, gb) = (p.ground(a), p.ground(b));
        let y = ga.y.max(gb.y) + 0.05;
        let len = a.distance(b);
        let mesh = if stone { stone_bridge(len, width, rise) } else { wood_bridge(len, width, rise) };
        let m = p.model(name, mesh, 900.0);
        let mid = (a + b) * 0.5;
        let d = (b - a) / len;
        // Local X runs along the bridge.
        let yaw = (-d.y).atan2(d.x);
        p.lib.place(m, Inst::new(Vec3::new(mid.x, y, mid.y), yaw, 1.0));
        p.w.decks.push(Deck { a: Vec3::new(a.x, y, a.y), b: Vec3::new(b.x, y, b.y), half: width / 2.0, rise });
        let n = Vec2::new(-d.y, d.x);
        for s in [-1.0f32, 1.0] {
            let c = mid + n * s * (width / 2.0 + 0.05);
            p.wall(c, Vec2::new(len / 2.0 + 0.3, if stone { 0.24 } else { 0.08 }), yaw, y - 6.0, y + rise + 1.0);
            if stone {
                for e in [-1.0f32, 1.0] {
                    let q = mid + d * e * len * 0.5 + n * s * width * 0.5;
                    p.lamp(Vec3::new(q.x, y + 1.95, q.y), 10.0, WARM * 7.0, LampKind::Night);
                }
            }
        }
    };
    place_bridge(p, "stone bridge", a, b, 4.6, 1.9, true);
    p.spot("bridge", (a + b) * 0.5, b);
    p.spot("bridge north", b + (b - a).normalize() * 14.0, b + (b - a) * 3.0);
    let (a, b) = gap(&p.w.terrain, &roads[2].pts, Vec2::new(-90.0, -190.0), 0.7);
    let (a, b) = (a + (a - b).normalize() * 0.6, b + (b - a).normalize() * 0.6);
    place_bridge(p, "foot bridge", a, b, 2.6, 0.9, false);

    // Pier.
    let start = Vec2::new(112.0, 40.0);
    let d = Vec2::new(0.985, 0.17).normalize();
    let t = &p.w.terrain;
    let y = 1.05;
    let from = (-50..60).map(|i| start + d * i as f32 * 0.5).find(|q| t.height(q.x, q.y) < y - 0.25).unwrap_or(start);
    let len = ((start + d * 28.0 - from).dot(d) / 0.27).round() * 0.27;
    let m = p.model("pier", pier(len), 700.0);
    let yaw = (-d.y).atan2(d.x);
    p.lib.place(m, Inst::new(Vec3::new(from.x, y, from.y), yaw, 1.0));
    let end = from + d * len;
    p.w.decks.push(Deck { a: Vec3::new(from.x, y, from.y), b: Vec3::new(end.x, y, end.y), half: 1.4, rise: 0.0 });
    let head = end - d * HEAD.1;
    p.w.decks.push(Deck { a: Vec3::new(head.x, y, head.y), b: Vec3::new(end.x, y, end.y), half: HEAD.0, rise: 0.0 });
    let m = p.model("rowboat", rowboat(), 400.0);
    let n = Vec2::new(-d.y, d.x);
    for (k, s, a) in [(12.5f32, 1.0f32, 0.12f32), (3.2, -1.0, 3.0)] {
        let q = end - d * k + n * s * if k < 6.0 { 3.45 } else { 2.35 };
        p.lib.place(m, Inst::new(Vec3::new(q.x, 0.16, q.y), yaw + a, 1.0));
    }
    let m = p.model("pier lamp", market::lamp_post(false), 420.0);
    p.post(Vec3::new(end.x, y, end.y) + Vec3::new(-d.x * 3.2 + n.x * 2.0, 0.0, -d.y * 3.2 + n.y * 2.0), 0.7, 1.8);
    let q = end - d * 0.6 - n * 1.9;
    p.lib.place(m, Inst::new(Vec3::new(q.x, y - 0.1, q.y), yaw + 1.6, 0.85));
    p.lamp(Vec3::new(q.x, y + 2.3, q.y), 13.0, WARM * 11.0, LampKind::Night);
    p.w.spots.insert("pier", Spot { pos: Vec3::new(end.x - d.x * 4.0, y, end.y - d.y * 4.0), yaw: dir_yaw(Vec3::new(d.x, 0.0, d.y)) });
}

/// A round step of radius `r` at height `y`, in strips.
fn round(p: &mut Placer, c: Vec2, y: f32, r: f32) {
    for a in [0.30f32, 0.62, 0.94, 1.26] {
        let z = r * a.sin();
        p.w.decks.push(Deck { a: Vec3::new(c.x, y, c.y + z), b: Vec3::new(c.x, y, c.y - z), half: r * a.cos(), rise: 0.0 });
    }
}

fn ruins(p: &mut Placer) {
    let c = place::RUINS;
    let v = Vec2::new;
    const H: f32 = 8.0;
    let tall = [1u64, 2].map(|k| p.model("column", halls::column(H, false, k), 1300.0));
    let stub = [(3.6f32, 3u64), (1.7, 4), (5.2, 5)].map(|(h, k)| (p.model("broken column", halls::column(h, true, k), 900.0), h));
    let beam = p.model("architrave", halls::architrave(5.4), 1300.0);
    let rub = [1u64, 2].map(|k| p.model("rubble", halls::rubble(k, halls::SAND), 400.0));
    let mut r = Rng::new(88);
    // Avenue of columns up to the Gate. A beam lies wherever two in a row still stand.
    for s in [-1.0f32, 1.0] {
        let mut last: Option<Vec3> = None;
        for i in 0..6 {
            let q = c + v(s * 6.2, 27.0 - i as f32 * 5.4);
            let yaw = r.below(4) as f32 * PI * 0.5;
            if ![true, false, true, true, false, true][(i + if s > 0.0 { 2 } else { 0 }) % 6] {
                let (m, h) = stub[r.below(3)];
                let g = p.put(m, q, yaw, 1.0);
                p.post(g, 0.82, h - 0.4);
                last = None;
                continue;
            }
            let g = p.put(tall[i % 2], q, yaw, 1.0);
            p.post(g, 0.82, H);
            let top = g + Vec3::Y * (H + 0.95);
            if let Some(a) = last {
                p.lib.place(beam, Inst::posed((a + top) * 0.5, Quat::from_rotation_arc(Vec3::X, (top - a).normalize()), 1.0));
            }
            last = Some(top);
        }
    }
    // Two that lie where they fell, one that leans.
    for (x, z, a) in [(-9.6f32, 19.4f32, 2.62f32), (9.8, 4.2, 0.35)] {
        let q = c + v(x, z);
        let d = v(a.cos(), -a.sin());
        let (g, e) = (p.ground(q), p.ground(q + d * 8.4));
        let along = (e - g).normalize();
        p.lib.place(tall[0], Inst::posed(g + Vec3::Y * 0.52, Quat::from_rotation_arc(Vec3::Y, along), 1.0));
        p.wall(q + d * 4.2, v(4.9, 0.72), a, g.y - 1.0, g.y + 1.2);
    }
    let lean = c + v(-20.5, 8.0);
    let g = p.ground(lean);
    p.lib.place(stub[2].0, Inst::posed(g - Vec3::Y * 0.4, Quat::from_rotation_z(0.24) * Quat::from_rotation_x(0.10), 1.0));
    p.post(g, 1.1, 4.0);
    // Paving, wherever the grass has left some.
    let slabs = [1u64, 2, 3].map(|k| p.model("paving", halls::paving(k), 240.0));
    for j in 0..11 {
        for i in -1..=1 {
            if r.chance(if i == 0 { 0.06 } else { 0.24 }) {
                continue;
            }
            let q = c + v(i as f32 * 4.0, 29.0 - j as f32 * 4.0);
            let n = p.w.terrain.normal(q.x, q.y);
            let turn = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(r.below(4) as f32 * PI * 0.5);
            p.lib.place(slabs[r.below(3)], Inst::posed(p.ground(q) + n * 0.02, turn, 1.0));
        }
    }
    // Dais and Gate, and half a ring of arches behind it.
    let gate = c + v(0.0, -21.0);
    let m = p.model("dais", halls::dais(), 900.0);
    let g = p.put(m, gate, 0.0, 1.0);
    let top = g.y + 0.72;
    for (y, r) in [(0.18f32, 6.4f32), (0.36, 5.85), (0.54, 5.3), (0.72, 4.75)] {
        round(p, gate, g.y + y, r);
    }
    let m = p.model("gate ring", halls::gate_ring(halls::SAND), 1300.0);
    p.lib.place(m, Inst::new(Vec3::new(gate.x, top + 3.0, gate.y), 0.0, 1.0));
    for s in [-1.0f32, 1.0] {
        p.post(Vec3::new(gate.x + s * 3.75, top, gate.y), 0.8, 5.0);
    }
    p.w.spots.insert("gate ring", Spot { pos: Vec3::new(gate.x, top, gate.y), yaw: PI });
    p.w.spots.insert("gate front", Spot { pos: Vec3::new(gate.x, top, gate.y + 3.2), yaw: PI });
    let left = [1.0f32, 0.50, 1.0, 1.0, 0.86, 1.0, 0.66];
    let arches = [1.0f32, 0.50, 0.86, 0.66].map(|k| p.model("lone arch", halls::lone_arch(k), 1300.0));
    let mut stands = vec![];
    for (i, k) in left.into_iter().enumerate() {
        let a = (i as f32 - 3.0) * 0.45;
        let q = gate + v(a.sin(), -a.cos()) * 16.0;
        let yaw = face((gate - q).normalize());
        let m = arches[[1.0f32, 0.50, 0.86, 0.66].iter().position(|x| *x == k).expect("one of these")];
        let g = p.put(m, q, yaw, 1.0);
        for s in [-1.0f32, 1.0] {
            let x = Quat::from_rotation_y(yaw) * Vec3::X * s * 2.62;
            p.post(g + x, 0.62, if s > 0.0 && k < 1.0 { 7.0 * k - 1.0 } else { 6.0 });
        }
        stands.push(q);
    }
    for i in 0..22 {
        let a = i as f32 / 22.0 * TAU + r.s() * 0.1;
        let q = c + v(a.cos(), a.sin()) * r.range(21.0, 36.0);
        let k = r.below(4);
        if ((q.x - c.x).abs() < 21.0 && q.y > c.y) || stands.iter().any(|s| s.distance(q) < 5.0) {
            continue;
        }
        let g = p.put([rub[0], rub[1], stub[0].0, stub[1].0][k], q, r.f() * TAU, r.range(0.8, 1.2));
        p.post(g, 0.9, 1.4);
    }
    // Two giants kept watch over the road. One still does.
    for (legs, x) in [(false, -16.0f32), (true, 16.0)] {
        let m = p.model(if legs { "broken colossus" } else { "colossus" }, halls::colossus(legs), 1500.0);
        let q = c + v(x, 28.0);
        let g = p.ground(q) - Vec3::Y * 0.5;
        p.lib.place(m, Inst::new(g, -0.22 * x.signum(), 1.0));
        p.post(g, 5.1, if legs { 7.0 } else { 19.0 });
    }
    let m = p.model("fallen helm", halls::fallen_helm(), 900.0);
    let g = p.put(m, c + v(11.5, 39.0), 0.5, 1.0);
    p.post(g, 1.7, 2.8);
    // Rune pillars.
    for (i, a) in [-0.95f32, -0.33, 0.33, 0.95].into_iter().enumerate() {
        let q = c + v(a.sin() * 10.5, -6.0 + (1.0 - a.cos()) * 9.0);
        let m = p.model("rune pillar", halls::rune_pillar(i as u32), 500.0);
        let yaw = face((c + v(0.0, 6.0) - q).normalize());
        let g = p.put(m, q, yaw, 1.0);
        p.post(g, 0.7, 2.6);
        let name = ["rune dawn", "rune river", "rune flame", "rune night"][i];
        p.w.spots.insert(name, Spot { pos: g, yaw });
        p.lamp(g + Vec3::Y * 2.3, 6.5, Vec3::new(0.35, 0.75, 1.0) * 3.2, LampKind::Always);
    }
    p.spot("golem", c + v(14.0, -9.0), c + v(0.0, 6.0));
    p.spot("ruins", c + v(0.0, 30.0), c);
}

fn camp(p: &mut Placer) {
    let c = place::CAMP;
    let v = Vec2::new;
    let m = p.model("bonfire", bonfire(), 400.0);
    let g = p.put(m, c, 0.0, 1.0);
    p.post(g, 0.95, 0.7);
    p.lamp(g + Vec3::Y * 1.3, 17.0, Vec3::new(1.0, 0.42, 0.13) * 22.0, LampKind::Fire);
    p.flame(g + Vec3::Y * 0.12, 1.55);
    let m = p.model("cauldron", wilds::cauldron(), 300.0);
    p.put(m, c, 0.4, 1.0);
    let huts = [1u64, 2, 3].map(|i| p.model("hut", wilds::hut(i), 500.0));
    for (i, a) in [0.30f32, 1.14, 2.46, 4.32].into_iter().enumerate() {
        let q = c + v(a.cos(), a.sin()) * 9.6;
        let g = p.put(huts[i % 3], q, face((c - q).normalize()), [1.12, 1.0, 1.05, 0.94][i]);
        p.post(g, 2.15, 3.0);
    }
    // Logs side by side all round, but for the gate towards the road and two small ones where the
    // straight ways to the ruins and home lead through. Whoever only follows the marker slides
    // along the fence into them; anywhere else this would be a sack.
    let (n, ring) = (13, 15.0f32);
    let turn = TAU / n as f32;
    let ways = [place::RUINS + v(0.0, 30.0), place::VILLAGE].map(|to| (to - c).normalize());
    let gaps = [(v(-1.0, 0.0), 3.5f32), (ways[0], 2.5), (ways[1], 2.5)];
    let mut cut: Vec<(i32, u16)> = vec![];
    for i in 0..n {
        let mid = i as f32 * turn;
        let mut parts = vec![(mid - turn * 0.5, mid + turn * 0.5)];
        for (to, half) in gaps {
            let a = mid + wrap_angle(to.y.atan2(to.x) - mid);
            let (from, till) = (a - half / ring, a + half / ring);
            parts = parts.into_iter().flat_map(|(s, e)| [(s, e.min(from)), (s.max(till), e)]).filter(|(s, e)| e - s > 0.03).collect();
        }
        let yaw = face(v(-mid.cos(), -mid.sin()));
        for (s, e) in parts {
            // Both ends lie on the straight line between two corners.
            let [s, e] = [s, e].map(|a| c + v(a.cos(), a.sin()) * ring / (a - mid).cos());
            let long = s.distance(e);
            let size = (long * 20.0).round() as i32;
            let m = cut.iter().find(|x| x.0 == size).map(|x| x.1).unwrap_or_else(|| {
                let m = p.model("palisade", palisade(long + 0.06), 600.0);
                cut.push((size, m));
                m
            });
            let q = (s + e) * 0.5;
            let g = p.put(m, q, yaw, 1.0);
            p.wall(q, v(long * 0.5, 0.22), yaw, g.y - 2.0, g.y + 2.4);
        }
    }
    let west = face(v(-1.0, 0.0));
    let m = p.model("camp gate", wilds::camp_gate(), 700.0);
    let g = p.put(m, c + v(-14.7, 0.0), west, 1.0);
    for s in [-1.0f32, 1.0] {
        p.post(g + Vec3::Z * s * 3.5, 0.45, 5.0);
        p.lamp(g + Vec3::new(-0.6, 2.2, s * 3.5), 6.0, Vec3::new(1.0, 0.42, 0.13) * 3.0, LampKind::Night);
    }
    for out in ways {
        // Their posts stand in line with the ends of the fence, so there is nothing to catch on.
        let g = p.put(m, c + out * 14.88, face(out), 0.76);
        for s in [-1.0f32, 1.0] {
            let side = Vec3::new(-out.y, 0.0, out.x) * s * 2.66;
            p.lamp(g + side + Vec3::new(out.x * 0.5, 1.7, out.y * 0.5), 5.0, Vec3::new(1.0, 0.42, 0.13) * 2.4, LampKind::Night);
        }
    }
    let m = p.model("watchtower", wilds::watchtower(), 900.0);
    let q = c + v(-8.9, -7.6);
    let yaw = face(v(0.75, 0.66));
    let g = p.put(m, q, yaw, 1.0);
    for (x, z) in [(-1.6f32, -1.6f32), (1.6, -1.6), (1.6, 1.6), (-1.6, 1.6), (0.0, 2.5)] {
        p.post(g + Quat::from_rotation_y(yaw) * Vec3::new(x, 0.0, z), 0.26, 4.0);
    }
    let m = p.model("loot", wilds::loot(), 260.0);
    let g = p.put(m, c + v(11.0, -2.6), face(v(-1.0, 0.1)), 1.0);
    p.post(g, 1.25, 1.5);
    let m = p.model("totem", totem(), 300.0);
    for (x, s) in [(-20.0f32, -1.0f32), (-20.0, 1.0), (-27.0, -1.0)] {
        let q = c + v(x, s * 4.4);
        let g = p.put(m, q, west + s * 0.3, 1.1);
        p.post(g, 0.2, 2.5);
    }
    p.w.chests.push(Spot { pos: p.ground(c + v(8.0, -5.6)), yaw: face(v(-0.8, 0.55)) });
    p.spot("camp", c + v(-4.0, 0.0), c + v(-20.0, 0.0));
}

fn den(p: &mut Placer, wild: &Wild) {
    let c = place::DEN;
    let v = Vec2::new;
    let polar = |a: f32, d: f32| c + v(a.cos(), a.sin()) * d;
    let mut r = Rng::new(66);
    // The path arrives from the south-east, the cave lies opposite.
    let (way, back) = (0.655f32, PI + 0.20);
    let shapes = crate::foliage::rock_outlines();
    for i in 0..19 {
        let a = i as f32 / 19.0 * TAU;
        if wrap_angle(a - way).abs() < 0.36 || wrap_angle(a - back).abs() < 0.62 {
            continue;
        }
        let q = polar(a, r.range(19.0, 23.0));
        let kind = [0, 3, 1, 3, 2][i % 5];
        let s = r.range(2.8, 4.8) * if kind == 3 { 0.62 } else { 1.0 };
        let g = p.ground(q) - Vec3::Y * 0.5;
        let yaw = r.f() * TAU;
        p.lib.place(wild.rocks + kind as u16, Inst::new(g, yaw, s).tint(0.92));
        p.w.posts.extend(crate::wild::boulder(&shapes[kind], g, Quat::from_rotation_y(yaw), s));
    }
    let m = p.model("cave", wilds::cave(), 700.0);
    let q = polar(back, 18.6);
    let yaw = face((c - q).normalize());
    let g = p.put(m, q, yaw, 1.0);
    p.wall(q - xz(Quat::from_rotation_y(yaw) * Vec3::Z) * 1.4, v(6.2, 4.6), yaw, g.y - 3.0, g.y + 7.0);
    for (x, z, s) in [(-7.4f32, 0.4f32, 2.3f32), (7.6, 0.0, 2.3), (-9.9, 1.8, 1.4), (10.4, 1.2, 1.5), (-3.7, 4.0, 0.8), (4.4, 4.2, 0.9)] {
        p.post(g + Quat::from_rotation_y(yaw) * Vec3::new(x, 0.0, z), s, 3.0);
    }
    let m = p.model("rib arch", wilds::rib_arch(), 700.0);
    let q = polar(way, 19.5);
    let yaw = face((q - c).normalize());
    let g = p.put(m, q, yaw, 1.0);
    for z in [-5.1f32, -2.6, 0.0, 2.6, 5.0] {
        for s in [-1.0f32, 1.0] {
            p.post(g + Quat::from_rotation_y(yaw) * Vec3::new(s * 3.45, 0.0, z), 0.32, 3.0);
        }
    }
    let m = p.model("great skull", wilds::great_skull(), 400.0);
    let q = polar(way - 0.42, 18.0);
    let yaw = face(v((way - 0.15).cos(), (way - 0.15).sin()));
    let g = p.put(m, q, yaw, 1.0);
    p.post(g + Quat::from_rotation_y(yaw) * Vec3::Z * 0.7, 0.9, 1.4);
    // Nothing has leaves here.
    for (a, d) in [(1.45f32, 15.5f32), (2.05, 13.0), (2.62, 17.5), (4.05, 16.0), (4.75, 14.0), (5.35, 16.5), (5.95, 14.5)] {
        let q = polar(a, d);
        let s = r.range(0.85, 1.30);
        let g = p.ground(q);
        p.lib.place(wild.trees + 8, Inst::new(g - Vec3::Y * 0.05, r.f() * TAU, s));
        p.post(g, 0.32 * s, 6.0);
    }
    for i in 0..5u64 {
        let m = p.model("bones", bones(i), 160.0);
        let q = c + r.in_disc() * 12.0;
        p.put(m, q, r.f() * TAU, 1.0);
    }
    let q = polar(back, 12.6) + v(1.6, -3.0);
    p.w.chests.push(Spot { pos: p.ground(q), yaw: face(v(1.0, 0.45)) });
    p.spot("den", c, c + v(20.0, 6.0));
}

/// What stands by the road or can be seen from it.
fn wayside(p: &mut Placer, wild: &Wild) {
    let v = Vec2::new;
    // Far away: the needle, and water coming down the mountains.
    let m = p.model("spire", wilds::spire(), 4000.0);
    p.put(m, place::SPIRE, 0.0, 1.0);
    for (x, z, len, w) in [
        (10.0f32, -860.0f32, 400.0f32, 3.4f32), (-125.0, -1138.0, 340.0, 6.5), (-446.0, -1092.0, 340.0, 6.0),
        (776.0, -984.0, 340.0, 6.0), (78.0, -911.0, 290.0, 4.0), (-1091.0, -453.0, 340.0, 6.0), (1150.0, -378.0, 320.0, 6.0),
    ] {
        let (at, mesh) = wilds::cascade(&p.w.terrain, v(x, z), len, w);
        let m = p.lib.add(Model { name: "cascade", lods: vec![(Part { solid: Mesh::default(), leafy: mesh }, 4000.0)], impostor: 0.0, shell: false });
        p.lib.place(m, Inst::new(at, 0.0, 1.0));
    }
    let pool = place::FALLS + v(0.0, 14.0);
    let m = p.lib.add(wilds::falls());
    p.lib.place(m, Inst::new(Vec3::new(pool.x, 0.0, pool.y), 0.0, 1.0));
    for (x, y, r, w) in [(0.0f32, 0.4f32, 19.5f32, 8.5f32), (-0.5, 15.8, 30.0, 6.0), (0.0, 32.6, 40.0, 4.6)] {
        p.w.mist.push((Vec3::new(pool.x + x, y, pool.y - r), w));
    }

    // The island: rope and shrine, and a gate in the water towards the pier.
    let isle = place::ISLAND;
    let to = (v(112.0, 40.0) - isle).normalize();
    let g = p.ground(isle);
    let m = p.model("sacred rope", wilds::sacred_rope(1.18), 260.0);
    p.lib.place(m, Inst::new(g + Vec3::new(0.38, 2.45, 0.48), 0.0, 1.0));
    let m = p.model("cherry shrine", wilds::cherry_shrine(), 700.0);
    let q = isle + to * 5.4;
    let g = p.put(m, q, face(to), 1.0);
    for s in [-1.0f32, 1.0] {
        p.lamp(g + Quat::from_rotation_y(face(to)) * Vec3::new(s * 2.0, 1.3, 1.7), 7.0, WARM * 6.0, LampKind::Night);
    }
    let q = isle + to * 34.0;
    let m = p.model("torii", wilds::torii(), 1500.0);
    p.lib.place(m, Inst::new(Vec3::new(q.x, 0.0, q.y), face(to), 1.0));

    // Awakening Hill: old stones in a ring, and a tree that has seen a lot of weather.
    let hill = v(-300.0, 328.5);
    for (i, a) in [0.42f32, 1.12, 1.84, 2.52, 3.22, 3.90, 4.52].into_iter().enumerate() {
        let q = hill + v(a.cos(), a.sin()) * 10.4;
        let h = [2.2f32, 1.7, 2.6, 3.1, 2.4, 2.9, 1.5][i];
        let m = p.model("standing stone", wilds::standing_stone(h, 20 + i as u64), 500.0);
        let g = p.put(m, q, face((hill - q).normalize()), 1.0);
        p.post(g, h * 0.22, h);
    }
    let q = hill + v(-14.5, -7.5);
    let g = p.ground(q);
    let m = p.lib.add(foliage::windswept());
    p.lib.place(m, Inst::new(g - Vec3::Y * 0.05, 1.09, 1.15));
    p.post(g, 0.5, 6.0);

    // Boards at the forks.
    let home = |d: Vec2| face(d.normalize());
    for (name, q, look, arms) in [
        ("hill sign", v(-258.6, 303.0), v(-262.0, 300.0), vec![("LANTERNREST", home(v(0.68, -0.74)), 0xf6d890u32)]),
        ("fork sign", v(-19.8, -171.0), v(-14.0, -176.0), vec![("LANTERNREST", home(v(0.1, 1.0)), 0xf6d890), ("RUINS", home(v(-0.12, -1.0)), 0xd8dcf0), ("WHISPERWOOD", home(v(-1.0, -0.32)), 0xbfe0a0)]),
        ("ruin sign", v(38.2, -330.5), v(34.0, -330.0), vec![("RUINS", home(v(0.68, -0.73)), 0xd8dcf0), ("LANTERNREST", home(v(-0.4, 0.9)), 0xf6d890)]),
    ] {
        let _ = look;
        let m = p.model(name, wilds::signpost(&arms), 260.0);
        let g = p.put(m, q, 0.0, 1.0);
        p.post(g, 0.3, 2.5);
    }
    let lamp = p.model("road lamp", market::lamp_post(false), 420.0);
    let q = v(-10.2, -170.8);
    let g = p.put(lamp, q, 0.8, 0.9);
    p.post(g, 0.2, 3.0);
    p.lamp(g + Vec3::Y * 2.6, 11.0, WARM * 9.0, LampKind::Night);

    // The saint by the road, and what is left of a farm.
    let road = &paths()[0].pts;
    let side = |near: Vec2, off: f32| {
        let i = (1..road.len() - 1).min_by(|&a, &b| road[a].distance(near).total_cmp(&road[b].distance(near))).unwrap();
        let n = (road[i + 1] - road[i - 1]).normalize().perp();
        (road[i] + n * off, -n * off.signum(), n.perp())
    };
    let (q, look, _) = side(v(-196.0, 238.0), 4.2);
    let m = p.model("wayside shrine", wilds::wayside_shrine(), 320.0);
    let g = p.put(m, q, face(look), 1.0);
    p.post(g, 0.7, 2.6);
    p.lamp(g + Quat::from_rotation_y(face(look)) * Vec3::new(0.0, 1.6, 0.4), 5.0, WARM * 5.0, LampKind::Night);
    for (i, (near, off, len)) in [(v(-176.0, 230.0), 5.6f32, 7.0f32), (v(-160.0, 221.0), 6.2, 5.0), (v(-214.0, 243.0), -5.4, 6.0), (v(-98.0, 146.0), 5.2, 6.5), (v(-66.0, 94.0), -5.4, 5.5)].into_iter().enumerate() {
        let (q, look, _) = side(near, off);
        let m = p.model("old wall", wilds::broken_wall(len, 3 + i as u64), 320.0);
        let yaw = face(look) + 0.12;
        let g = p.put(m, q, yaw, 1.0);
        p.wall(q, v(len / 2.0, 0.3), yaw, g.y - 1.0, g.y + 1.3);
    }

    // The oak in the meadow, with a bench in its shade.
    let q = v(-137.0, 146.0);
    let g = p.ground(q);
    p.lib.place(wild.trees, Inst::new(g - Vec3::Y * 0.15, 0.4, 1.75));
    p.post(g, 0.72, 9.0);
    let bench = p.model("oak bench", kit::bench(), 220.0);
    let look = v(0.62, 0.78);
    let g = p.put(bench, q + look * 1.9, face(look), 1.0);
    p.post(g, 0.5, 0.7);

    // Along the river: wood, stones and reeds where the water is slow.
    let wood = [1u64, 2].map(|i| p.model("driftwood", wilds::driftwood(i), 260.0));
    let shapes = crate::foliage::rock_outlines();
    let mut r = Rng::new(808);
    for near in [v(-60.0, -190.0), v(-34.0, -122.0), v(40.0, -106.0), v(-112.0, -230.0), v(94.0, -70.0), v(150.0, 86.0), v(128.0, 6.0)] {
        let (mut logs, mut stones) = (0, 0);
        for _ in 0..400 {
            let q = near + r.in_disc() * 24.0;
            let h = p.w.terrain.height(q.x, q.y);
            if paths().iter().any(|w| w.pts.iter().any(|s| s.distance(q) < 7.0)) {
                continue;
            }
            if (0.10..0.38).contains(&h) && logs < 1 {
                logs += 1;
                p.put(wood[r.below(2)], q, r.f() * TAU, r.range(0.9, 1.4));
            } else if (-0.9..0.15).contains(&h) && stones < 5 {
                stones += 1;
                let kind = r.below(3);
                let (s, yaw) = (r.range(0.7, 2.0), r.f() * TAU);
                let g = Vec3::new(q.x, h - 0.1 * s, q.y);
                p.lib.place(wild.rocks + kind as u16, Inst::new(g, yaw, s));
                p.w.posts.extend(crate::wild::boulder(&shapes[kind], g, Quat::from_rotation_y(yaw), s));
            } else if (-0.42..0.10).contains(&h) {
                p.lib.place(wild.undergrowth + 3, Inst::new(Vec3::new(q.x, h - 0.05, q.y), r.f() * TAU, r.range(0.9, 1.5)));
            }
        }
    }
}

fn landmarks(p: &mut Placer) {
    let v = Vec2::new;
    let m = p.model("waystone", market::waystone(), 500.0);
    let roads = paths();
    for (name, at, look) in [
        ("Awakening Hill", v(-304.0, 336.0), v(-296.0, 322.0)),
        ("Lanternrest", v(-11.5, 31.5), v(0.0, 22.0)),
        ("North Bridge", v(1.0, -146.0), v(-9.0, -146.0)),
        ("Whisperwood", v(-226.0, -214.0), v(-230.0, -226.0)),
        ("Sunken Ruins", v(110.5, -441.0), v(118.0, -446.0)),
    ] {
        let yaw = face((look - at).normalize());
        let g = p.put(m, at, yaw, 1.0);
        p.post(g, 0.75, 2.2);
        p.w.waystones.push((name, Spot { pos: g, yaw }));
        p.lamp(g + Quat::from_rotation_y(yaw) * Vec3::new(0.0, 1.6, 0.7), 7.0, CORAL * 3.5, LampKind::Always);
    }
    // Chests off the beaten track.
    let end = p.w.spots["pier"];
    p.w.chests.push(Spot { pos: end.pos + yaw_dir(end.yaw) * 2.6, yaw: end.yaw });
    for q in [v(-186.0, -96.0), v(-318.0, 262.0), v(96.0, -520.0)] {
        p.w.chests.push(Spot { pos: p.ground(q), yaw: q.x });
    }
    p.w.movers.chest = p.model("chest", halls::chest(false), 200.0);
    p.w.movers.chest_open = p.model("open chest", halls::chest(true), 200.0);
    p.w.movers.herb = p.lib.add(foliage::glowcap_model());
    let chests: Vec<Spot> = p.w.chests.clone();
    for c in chests {
        p.post(c.pos, 0.5, 0.7);
    }
    // Old writing.
    let ruin = place::RUINS;
    let side = crypt(-3.35, 0.0, -36.0);
    for (i, (name, at, look)) in [
        ("plate", ruin + v(3.4, 18.5), ruin + v(1.0, 40.0)),
        ("tablet one", v(97.5, -386.0), v(88.0, -384.0)),
        ("tablet two", ruin + v(-13.5, -13.0), ruin + v(0.0, 4.0)),
        ("tablet three", xz(side), xz(side) + v(4.0, 0.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let m = p.model("stele", halls::stele(5 + i as u64), 260.0);
        let g = if in_crypt(Vec3::new(at.x, 0.0, at.y)) { side } else { p.ground(at) };
        let yaw = face((look - at).normalize());
        p.lib.place(m, Inst::new(g, yaw, 1.0));
        p.wall(at, v(0.6, 0.2), yaw, g.y - 1.0, g.y + 1.6);
        p.w.spots.insert(name, Spot { pos: g, yaw });
        p.lamp(g + Quat::from_rotation_y(yaw) * Vec3::new(0.0, 1.0, 0.6), 3.5, Vec3::new(0.35, 0.75, 1.0) * 1.6, LampKind::Always);
    }
    // Where the story starts.
    let hill = roads[0].pts[0];
    p.spot("start", hill + v(4.0, -6.0), v(-120.0, 150.0));
    p.spot("slimes", place::MEADOW, v(-300.0, 330.0));
}

fn crypt_rooms(p: &mut Placer) {
    let v = Vec2::new;
    let put = |p: &mut Placer, m: u16, x: f32, y: f32, z: f32, yaw: f32| p.lib.place(m, Inst::new(crypt(x, y, z), yaw, 1.0));
    let block = |p: &mut Placer, x: f32, z: f32, half: Vec2, y: f32, h: f32| p.wall(xz(crypt(x, 0.0, z)), half, 0.0, y - 1.0, y + h);
    // Vaults, with the walls across the rooms.
    for (name, m, y, z) in [
        ("arrival vault", halls::entry_shell(), 0.0, 4.0),
        ("passage vault", halls::passage_shell(), 0.0, -20.0),
        ("guard vault", halls::guard_shell(), 0.0, -40.0),
        ("stair vault", halls::stair_shell(), 0.0, -72.0),
        ("hall vault", halls::hall_shell(), HALL_Y, -96.0),
    ] {
        let m = p.shell(name, m, 300.0);
        put(p, m, 0.0, y, z, 0.0);
    }
    block(p, 0.0, 4.4, v(8.0, 0.5), 0.0, 6.0);
    for s in [-1.0f32, 1.0] {
        block(p, s * 6.4, -20.5, v(2.4, 0.5), 0.0, 6.0);
        block(p, s * 10.4, -39.6, v(6.4, 0.5), 0.0, 7.0);
        block(p, s * 9.6, -72.05, v(6.5, 0.85), 0.0, 7.0);
        block(p, s * 14.4, -95.6, v(10.4, 0.5), HALL_Y, 9.0);
    }
    block(p, 0.0, -152.3, v(24.0, 0.7), HALL_Y, 12.0);
    // Along the sides: half a width, from z to z, height of the floor, and two kinds of panel in turn.
    let floor = p.model("crypt floor", halls::floor_tile(), 240.0);
    for (room, x, z0, z1, y, kinds) in [
        (0usize, 8i32, 4i32, -20i32, 0.0f32, [2u32, 1]),
        (1, 4, -20, -40, 0.0, [1, 0]),
        (2, 16, -40, -72, 0.0, [1, 2]),
        (3, 4, -72, -96, HALL_Y, [3, 3]),
        (4, 24, -96, -152, HALL_Y, [2, 1]),
    ] {
        let h = halls::WALLS[room];
        let first = p.shell("crypt wall", halls::crypt_wall(h, kinds[0]), 240.0);
        let second = if kinds[1] == kinds[0] { first } else { p.shell("crypt wall", halls::crypt_wall(h, kinds[1]), 240.0) };
        for s in [-1.0f32, 1.0] {
            for i in 0..(z0 - z1) / 4 {
                put(p, [first, second][(i as usize + (s > 0.0) as usize) % 2], s * x as f32, y, z0 as f32 - 2.0 - 4.0 * i as f32, -s * PI * 0.5);
            }
            block(p, s * (x as f32 + 0.4), (z0 + z1) as f32 * 0.5, v(0.5, (z0 - z1) as f32 * 0.5), y, h);
        }
        if room == 3 {
            continue;
        }
        let mut r = Rng::new((x * 7 + z0 + 40) as u64);
        for z in (z1..z0).step_by(4) {
            for x in (-x..x).step_by(4) {
                p.lib.place(floor, Inst::new(crypt(x as f32 + 2.0, y, z as f32 + 2.0), r.below(4) as f32 * PI * 0.5, 1.0).tint(r.range(0.90, 1.08)));
            }
        }
    }
    let way = p.model("way", halls::way(), 200.0);
    for i in 0..19 {
        put(p, way, 0.0, 0.0, 2.0 - 4.0 * i as f32, 0.0);
    }
    let m = p.model("crypt stairs", halls::stairs(24.0, -HALL_Y), 240.0);
    put(p, m, 0.0, 0.0, -72.0, 0.0);

    // Fires.
    let first = |p: &mut Placer, c: [u32; 3]| (0..halls::DRAWINGS).map(|i| p.shell("flame", halls::flame(c, i), 160.0)).min().expect("drawings");
    p.w.movers.flames = [first(p, halls::GHOST_FIRE), first(p, halls::WOOD_FIRE)];
    let fire = p.model("brazier", halls::brazier(), 240.0);
    let burn = |p: &mut Placer, x: f32, y: f32, z: f32, kind: LampKind| {
        let q = crypt(x, y, z);
        p.lib.place(fire, Inst::new(q, x, 1.0));
        p.post(q, 0.6, 1.4);
        p.lamp(q + Vec3::Y * 2.0, 13.0, GHOST * 30.0, kind);
        p.flame(q + Vec3::Y * 1.36, 1.25);
    };
    let cup = p.model("sconce", halls::sconce(), 160.0);
    let pillar = p.model("crypt pillar", halls::pillar(4.6, 0.55), 240.0);
    let great = p.model("hall pillar", halls::pillar(7.0, 0.76), 300.0);
    let tomb = p.model("sarcophagus", halls::sarcophagus(), 180.0);
    let knight = p.model("statue", halls::statue(halls::Giant::Whole), 300.0);
    let broken = p.model("broken statue", halls::statue(halls::Giant::Legs), 300.0);
    let rub = p.model("crypt rubble", halls::rubble(7, halls::PALE), 160.0);
    let flags = [1u64, 2, 3].map(|k| p.model("banner", halls::banner(7.0, k), 300.0));
    let flag = p.model("banner", halls::banner(5.0, 5), 240.0);
    for s in [-1.0f32, 1.0] {
        burn(p, s * 6.2, 0.0, -1.0, LampKind::Ghost);
        burn(p, s * 6.2, 0.0, -17.6, LampKind::Ghost);
        burn(p, s * 13.6, 0.0, -43.0, LampKind::Ghost);
        burn(p, s * 13.6, 0.0, -69.0, LampKind::Ghost);
        burn(p, s * 3.0, 0.0, -30.0, LampKind::Ghost);
        for z in [-40.3f32, -48.0, -56.0, -64.0, -71.7] {
            put(p, pillar, s * 8.0, 0.0, z, 0.0);
            p.post(crypt(s * 8.0, 0.0, z), 0.95, 8.0);
        }
        for z in [-48.0f32, -56.0, -64.0] {
            if z != -56.0 || s > 0.0 {
                put(p, tomb, s * 12.4, 0.0, z, -s * PI * 0.5);
                block(p, s * 12.4, z, v(1.5, 0.8), 0.0, 1.1);
            }
        }
        put(p, flag, s * 6.1, 9.2, -71.95, 0.0);
        for z in [-76.0f32, -84.0, -92.0] {
            let q = crypt(s * 4.0, HALL_Y * (-72.0 - z) / 24.0 + 2.4, z);
            p.lib.place(cup, Inst::new(q, -s * PI * 0.5, 1.0));
            p.lamp(q + Vec3::new(-s * 0.7, 0.5, 0.0), 8.0, GHOST * 10.0, LampKind::Ghost);
            p.flame(q + Vec3::new(-s * 0.42, 0.0, 0.0), 0.62);
        }
        for z in [-96.2f32, -151.8].into_iter().chain(halls::ROWS.map(|z| z - 96.0)) {
            put(p, great, s * 16.0, HALL_Y, z, 0.0);
            p.post(crypt(s * 16.0, HALL_Y, z), 1.15, 12.0);
        }
        for i in 0..5 {
            let z = -96.0 + halls::ROWS[i];
            put(p, flags[(i + (s > 0.0) as usize) % 3], s * 14.62, HALL_Y + 13.0, z, -s * PI * 0.5);
            let z = z - 4.75;
            burn(p, s * 13.4, HALL_Y, z, LampKind::Hall(i as u8));
            let l = p.w.lamps.last_mut().expect("just lit");
            (l.radius, l.color) = (17.0, l.color * 1.8);
            let down = i == 3 && s > 0.0;
            put(p, if down { broken } else { knight }, s * 20.4, HALL_Y, z, -s * PI * 0.5);
            block(p, s * 20.4, z, v(1.9, 2.0), HALL_Y, 6.0);
        }
    }
    let mut r = Rng::new(17);
    for (x, z) in [(6.6f32, -8.0f32), (-6.4, -12.0), (14.2, -53.0), (-14.0, -60.0), (17.4, -137.6), (17.0, -131.8), (-22.4, -148.6)] {
        let y = crypt_floor(crypt(x, 0.0, z));
        put(p, rub, x, y, z, r.f() * TAU);
        p.post(crypt(x, y, z), 0.8, 0.5);
    }
    // Under the hole in the first vault.
    for (name, (at, r), k) in [("oculus", OCULI[0], 0), ("great oculus", OCULI[1], 1)] {
        let m = p.shell(name, halls::oculus(r), 240.0);
        p.lib.place(m, Inst::new(CRYPT + at, k as f32, 1.0));
    }
    let m = p.model("lone grave", halls::lone_grave(), 160.0);
    put(p, m, -2.1, 0.0, -9.2, 0.0);
    p.post(crypt(-2.1, 0.0, -9.2), 0.85, 0.5);
    let wheel = p.model("chandelier", halls::chandelier(13.2), 240.0);
    for z in [-46.0f32, -66.0] {
        let q = crypt(0.0, 6.5, z);
        p.lib.place(wheel, Inst::new(q, z, 1.0));
        p.lamp(q + Vec3::Y * 0.3, 16.0, GHOST * 26.0, LampKind::Ghost);
        p.w.lamps.last_mut().expect("just lit").size = 1.5;
    }

    // The throne on its steps, the runner that leads there, the door and the clock.
    let m = p.model("carpet", halls::carpet(38.6), 300.0);
    put(p, m, 0.0, HALL_Y, -97.2, 0.0);
    let m = p.model("throne steps", halls::throne_steps(), 300.0);
    put(p, m, 0.0, HALL_Y, -145.0, 0.0);
    let m = p.model("throne", halls::throne(), 300.0);
    put(p, m, 0.0, HALL_Y + THRONE_Y, -146.0, 0.0);
    block(p, 0.0, -146.75, v(1.5, 1.2), HALL_Y, 7.0);
    let m = p.model("portal", halls::portal(), 240.0);
    put(p, m, 0.0, 0.0, -72.0, 0.0);
    p.w.movers.door = p.model("crypt door", halls::crypt_door(), 240.0);
    p.w.movers.clock = [
        p.shell("clock window", halls::clock_window(false), 400.0),
        p.shell("dawn window", halls::clock_window(true), 400.0),
        p.shell("short hand", halls::clock_hand(halls::ROSE * 0.48, 0.34), 400.0),
        p.shell("long hand", halls::clock_hand(halls::ROSE * 0.80, 0.24), 400.0),
    ];
    // The way back, behind the player as they arrive.
    let m = p.model("return ring", halls::gate_ring(halls::SLATE), 240.0);
    p.lib.place(m, Inst::new(crypt(0.0, 3.0, 2.6), 0.0, 0.92));
    let mut spot = |name, at: Vec3, yaw| {
        p.w.spots.insert(name, Spot { pos: at, yaw });
    };
    // Far enough from the way back that the camera does not look through it.
    spot("crypt entry", crypt(0.0, 0.0, -7.5), 0.0);
    spot("crypt return", crypt(0.0, 0.0, 2.2), PI);
    spot("crypt door", crypt(0.0, 0.0, -72.0), 0.0);
    spot("hall entry", crypt(0.0, HALL_Y, -99.0), 0.0);
    spot("throne", crypt(0.0, HALL_Y + THRONE_Y, -145.0), PI);
    spot("hall centre", crypt(0.0, HALL_Y, -122.0), 0.0);
    p.w.chests.push(Spot { pos: crypt(-13.2, 0.0, -56.0), yaw: PI * 0.5 });
}

/// The crossing in the rain and the office behind it.
fn elsewhere(p: &mut Placer) {
    for piece in city::street().into_iter().chain(city::office()) {
        let m = if piece.shell { p.shell(piece.name, piece.mesh, 420.0) } else { p.model(piece.name, piece.mesh, 420.0) };
        for (at, yaw) in piece.at {
            p.lib.place(m, Inst::new(at, yaw, 1.0));
            for &(q, r, c) in &piece.lights {
                p.lamp(at + Quat::from_rotation_y(yaw) * q, r, c, LampKind::Always);
            }
        }
    }
    for (c, half, h) in city::solid() {
        p.wall(c, half, 0.0, -1.0, h);
    }
    let m: HashMap<&str, u16> = city::moved().into_iter().map(|(name, mesh)| (name, p.model(name, mesh, 260.0))).collect();
    p.w.movers.sets = city::Sets {
        truck: m["truck"],
        train: m["train"],
        signal: [m["signal wait"], m["signal walk"]],
        trap: [m["trapdoor"], m["open trapdoor"]],
        cloud: m["cloud"],
        umbrella: m["umbrella"],
        sheet: m["sheet"],
        pane: m["system pane"],
        parcel: [m["parcel"], m["open parcel"]],
        crate_: m["cardboard box"],
        cat: [m["cat"], m["cat head"], m["sleepy cat head"]],
        jar: m["jar"],
        returns: m["returns"],
    };
    p.w.spots.insert("street", Spot { pos: city::city(6.6, city::KERB, 40.5), yaw: 0.0 });
    p.w.spots.insert("desk", Spot { pos: city::DESK + city::TRAP, yaw: 0.0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> (World, Library) {
        let mut lib = Library::default();
        (World::build(Terrain::generate(), &mut lib), lib)
    }

    #[test]
    fn roads_and_spots_are_open() {
        let (w, lib) = world();
        let tris: usize = lib.models.iter().map(|m| m.lods[0].0.solid.tris() + m.lods[0].0.leafy.tris()).sum();
        println!("{} models, {tris} triangles, {} posts, {} walls, {} lamps", lib.models.len(), w.posts.len(), w.walls.len(), w.lamps.len());
        // One bad number makes a model vanish, and with it everything drawn in the same cell.
        for m in &lib.models {
            for (part, _) in &m.lods {
                let bad = part.solid.verts.iter().chain(&part.leafy.verts).filter(|v| !v.pos.iter().chain(&v.uv).all(|x| x.is_finite())).count();
                assert_eq!(bad, 0, "{} has vertices that are not numbers", m.name);
            }
        }
        assert!(lib.statics.iter().all(|(_, i)| i.pos.iter().chain(&i.rot).all(|x| x.is_finite())), "something stands nowhere");
        // You can walk every road from end to end without getting stuck or wet.
        for (k, road) in paths().iter().enumerate() {
            let mut y = w.terrain.at(road.pts[0]).y;
            for q in &road.pts {
                let f = w.floor(Vec3::new(q.x, y + 0.3, q.y));
                assert!(f > -0.3, "road {k} is under water at {q}: {f}");
                y = f;
                if q.distance(Vec2::new(0.0, 22.0)) < 6.0 {
                    continue; // The fountain.
                }
                let p = Vec3::new(q.x, f, q.y);
                let moved = (w.push_out(p, 0.4) - p).length();
                assert!(moved < 0.9, "road {k} is blocked at {q} by {moved}");
            }
        }
        for (name, s) in &w.spots {
            let p = s.pos;
            let moved = (w.push_out(p, 0.35) - p).length();
            assert!(moved < 0.6 || *name == "throne" || *name == "plate" || name.starts_with("tablet") || name.starts_with("rune") || *name == "gate ring" || *name == "assayer", "{name} is inside something: {moved}");
        }
        // The crypt is one connected walk.
        for i in 0..140 {
            let p = crypt(0.0, 0.0, -(i as f32));
            let p = Vec3::new(p.x, w.floor(p), p.z);
            assert!((w.push_out(p, 0.4) - p).length() < 0.05, "crypt blocked at {i}");
        }
    }

    /// Who only follows the marker walks straight at it and slides along whatever is in the way.
    #[test]
    fn the_camp_is_no_trap() {
        let (w, _) = world();
        let mut worst = 0;
        for to in [place::RUINS + Vec2::new(0.0, 30.0), place::VILLAGE] {
            for i in 0..60 {
                let (a, r) = (i as f32 * 2.4, 13.0 * ((i as f32 + 0.5) / 60.0).sqrt());
                let from = w.push_out(w.terrain.at(place::CAMP + Vec2::new(a.cos(), a.sin()) * r), 0.4);
                let (mut p, mut steps) = (from, 0);
                while xz(p).distance(place::CAMP) < 19.0 {
                    let d = (to - xz(p)).normalize() * 0.08;
                    p = w.push_out(p + Vec3::new(d.x, 0.0, d.y), 0.4);
                    p = w.terrain.at(xz(p));
                    steps += 1;
                    assert!(steps < 4000, "caught at {p} between {from} and {to}");
                }
                worst = worst.max(steps);
            }
        }
        println!("out of the camp in {worst} steps at most");
    }
}
