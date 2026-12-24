//! Sparks, smoke, light and shockwaves, plus the sounds that go with them.

use crate::math::*;
use crate::scene::{mark, part, ribbon, shape, DrawList, Light, Mark, Particle, RibbonVert, Shape, ShapeMesh};
use glam::{Quat, Vec3, Vec4};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Elem {
    Fire,
    Ice,
    Storm,
    Wind,
    Earth,
    Water,
    Light,
    Shade,
}

pub const ELEMS: [Elem; 8] = [Elem::Fire, Elem::Ice, Elem::Storm, Elem::Wind, Elem::Earth, Elem::Water, Elem::Light, Elem::Shade];

impl Elem {
    pub fn name(self) -> &'static str {
        ["fire", "ice", "storm", "wind", "earth", "water", "light", "shade"][self as usize]
    }
    pub fn from_name(s: &str) -> Option<Elem> {
        ELEMS.into_iter().find(|e| e.name() == s)
    }
    /// Linear colour, bright enough to glow.
    pub fn color(self) -> Vec3 {
        let v = Vec3::new;
        match self {
            Elem::Fire => v(4.2, 1.15, 0.22),
            Elem::Ice => v(0.75, 2.1, 3.6),
            Elem::Storm => v(1.9, 1.7, 4.6),
            Elem::Wind => v(0.7, 2.6, 1.7),
            Elem::Earth => v(2.4, 1.35, 0.45),
            Elem::Water => v(0.25, 1.2, 3.4),
            Elem::Light => v(3.6, 2.7, 1.3),
            Elem::Shade => v(1.5, 0.35, 2.9),
        }
    }
}

pub const EMBER: Vec3 = Vec3::new(3.4, 1.72, 0.34);
pub const SYSTEM: Vec3 = Vec3::new(0.35, 1.5, 3.4);

/// One particle on its way.
#[derive(Clone, Copy)]
pub struct Puff {
    pub pos: Vec3,
    pub vel: Vec3,
    pub gravity: f32,
    pub drag: f32,
    pub size: (f32, f32),
    pub color: Vec3,
    pub opacity: f32,
    pub kind: f32,
    pub stretch: f32,
    pub rot: f32,
    pub spin: f32,
    pub age: f32,
    pub life: f32,
    pub seed: f32,
    /// Bounces off this height.
    pub floor: f32,
}

impl Puff {
    pub fn new(kind: f32, pos: Vec3, color: Vec3, size: f32, life: f32) -> Puff {
        Puff {
            pos,
            vel: Vec3::ZERO,
            gravity: 0.0,
            drag: 0.0,
            size: (size, size),
            color,
            opacity: 0.0,
            kind,
            stretch: 0.0,
            rot: 0.0,
            spin: 0.0,
            age: 0.0,
            life,
            seed: 0.0,
            floor: f32::MIN,
        }
    }
    pub fn vel(mut self, v: Vec3) -> Puff {
        self.vel = v;
        self
    }
    pub fn fall(mut self, gravity: f32, drag: f32) -> Puff {
        self.gravity = gravity;
        self.drag = drag;
        self
    }
    pub fn grow(mut self, to: f32) -> Puff {
        self.size.1 = to;
        self
    }
    pub fn stretch(mut self, s: f32) -> Puff {
        self.stretch = s;
        self
    }
    pub fn solid(mut self, opacity: f32) -> Puff {
        self.opacity = opacity;
        self
    }
    pub fn spin(mut self, rot: f32, spin: f32) -> Puff {
        self.rot = rot;
        self.spin = spin;
        self
    }
    pub fn floor(mut self, y: f32) -> Puff {
        self.floor = y;
        self
    }
}

/// Glowing geometry with a lifetime. Size and opacity follow simple curves.
#[derive(Clone, Copy)]
struct Flash {
    mesh: ShapeMesh,
    s: Shape,
    /// Scale over the lifetime.
    scale: (f32, f32),
    age: f32,
    life: f32,
    /// Shoots up within two drawings, stands, and breaks into this many pieces.
    pop: usize,
}

#[derive(Clone, Copy)]
struct Spot {
    m: Mark,
    age: f32,
    life: f32,
    /// Drive progress 0..1 over the lifetime instead of fading.
    run: bool,
}

#[derive(Clone, Copy)]
struct Glow {
    l: Light,
    age: f32,
    life: f32,
}

struct Arc {
    a: Vec3,
    b: Vec3,
    color: Vec3,
    width: f32,
    age: f32,
    life: f32,
    seed: u64,
    how: Line,
}

#[derive(Clone, Copy, PartialEq)]
enum Line {
    /// Lightning: a new way through the air twelve times a second.
    Bolt,
    /// A straight flash through a wound.
    Cut,
    /// The same in black, and it stays a little longer.
    Slit,
    /// A blade of wind: goes round `a` at the distance and from the angle of `b`, this far.
    Whirl(f32),
}

#[derive(Default)]
struct Trail {
    /// Guard, tip, and when it was there.
    pts: Vec<(Vec3, Vec3, f32)>,
    color: Vec3,
    seed: f32,
    live: bool,
    began: Option<f32>,
    /// See [`ribbon`].
    kind: f32,
}

/// Something for the ears.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub name: &'static str,
    pub pos: Option<Vec3>,
    pub gain: f32,
    /// Pitch factor.
    pub rate: f32,
}

/// A number or word that pops out of a hit.
#[derive(Clone, Debug)]
pub struct Pop {
    pub pos: Vec3,
    pub text: String,
    /// Style class for the HUD: hit, crit, weak, hurt, heal, block, word.
    pub kind: &'static str,
    pub age: f32,
    pub seed: f32,
}

pub struct Fx {
    puffs: Vec<Puff>,
    flashes: Vec<Flash>,
    spots: Vec<Spot>,
    glows: Vec<Glow>,
    arcs: Vec<Arc>,
    trails: HashMap<u32, Trail>,
    pub pops: Vec<Pop>,
    pub sounds: Vec<Sound>,
    pub shake: f32,
    pub rng: Rng,
    pub time: f32,
}

impl Default for Fx {
    fn default() -> Self {
        Fx { puffs: vec![], flashes: vec![], spots: vec![], glows: vec![], arcs: vec![], trails: HashMap::new(), pops: vec![], sounds: vec![], shake: 0.0, rng: Rng::new(77), time: 0.0 }
    }
}

const TRAIL: f32 = 0.22;

/// How big a cloud is over its life: it bursts out, then is eaten away.
fn puffed(t: f32) -> f32 {
    if t < 0.10 { 0.55 + 4.5 * t } else { 1.0 + 0.30 * (t - 0.10) }
}
/// Three drawings: too small, too big, right.
fn popped(age: f32, life: f32) -> f32 {
    let k = if age < 1.0 / 24.0 { 0.62 } else if age < 2.0 / 24.0 { 1.12 } else { 1.0 };
    k * smoothstep(life, life - 0.05, age)
}

impl Fx {
    pub fn clear(&mut self) {
        self.puffs.clear();
        self.flashes.clear();
        self.spots.clear();
        self.glows.clear();
        self.arcs.clear();
        self.trails.clear();
        self.pops.clear();
    }
    pub fn count(&self) -> usize {
        self.puffs.len()
    }

    // ------------------------------------------------------------ Building blocks

    pub fn puff(&mut self, mut p: Puff) {
        if self.puffs.len() < 5200 {
            p.seed = self.rng.f();
            self.puffs.push(p);
        }
    }
    pub fn sound(&mut self, name: &'static str, pos: Vec3, gain: f32) {
        let rate = self.rng.range(0.93, 1.07);
        self.sounds.push(Sound { name, pos: Some(pos), gain, rate });
    }
    pub fn sound_at(&mut self, name: &'static str, pos: Vec3, gain: f32, rate: f32) {
        self.sounds.push(Sound { name, pos: Some(pos), gain, rate });
    }
    /// A sound without a place.
    pub fn ui(&mut self, name: &'static str) {
        self.sounds.push(Sound { name, pos: None, gain: 1.0, rate: 1.0 });
    }
    pub fn jolt(&mut self, k: f32) {
        self.shake = (self.shake + k).min(1.2);
    }
    pub fn pop(&mut self, pos: Vec3, text: impl Into<String>, kind: &'static str) {
        let seed = self.rng.f();
        self.pops.push(Pop { pos, text: text.into(), kind, age: 0.0, seed });
    }
    pub fn light(&mut self, pos: Vec3, radius: f32, color: Vec3, life: f32) {
        self.glows.push(Glow { l: Light::new(pos, radius, color), age: 0.0, life });
    }
    pub fn flash(&mut self, mesh: ShapeMesh, s: Shape, to: f32, life: f32) {
        self.flashes.push(Flash { mesh, scale: (s.scale, to), s, age: 0.0, life, pop: 0 });
    }
    /// A crystal or a rock that shoots out of `pos` along `dir`, stands for a moment and shatters.
    fn spike(&mut self, kind: f32, pos: Vec3, dir: Vec3, len: f32, thick: f32, color: Vec3, life: f32) {
        let mut s = Shape::new(kind, pos, len, color);
        let roll = Quat::from_rotation_z(self.rng.f() * TAU);
        s.rot = (Quat::from_rotation_arc(Vec3::Z, dir.normalize_or(Vec3::Y)) * roll).into();
        s.size = [thick, thick, 1.0, 1.0];
        self.flashes.push(Flash { mesh: ShapeMesh::Spike, scale: (len, len), s, age: 0.0, life, pop: 3 });
    }
    /// A ring of them out of the ground, or all round something in the air.
    pub fn crown(&mut self, kind: f32, pos: Vec3, r: f32, color: Vec3, standing: bool) {
        let n = 9;
        for i in 0..n {
            let a = (i as f32 + self.rng.range(-0.3, 0.3)) / n as f32 * TAU;
            let lean = self.rng.range(0.26, 0.74);
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let len = r * self.rng.range(0.62, 1.05);
            let life = self.rng.range(0.42, 0.56);
            let (at, dir) = if standing {
                (pos + d * r * self.rng.range(0.16, 0.42) - Vec3::Y * 0.05 * len, d * lean.sin() + Vec3::Y * lean.cos())
            } else {
                let v = (d + Vec3::Y * self.rng.range(-0.5, 1.1)).normalize();
                (pos + v * r * 0.12, v)
            };
            let thick = self.rng.range(1.25, 1.85);
            self.spike(kind, at + dir * len * 0.25, dir, len, thick, color, life);
        }
        if standing {
            let len = r * 1.35;
            self.spike(kind, pos + Vec3::Y * len * 0.22, Vec3::new(0.06, 1.0, 0.02), len, 1.45, color, 0.6);
        }
    }
    /// Where a blow lands: a star that is there at once.
    pub fn star(&mut self, pos: Vec3, color: Vec3, size: f32, life: f32) {
        let a = self.rng.f() * TAU;
        self.puff(Puff::new(part::STAR, pos, color, size, life).spin(a, 0.0));
    }
    /// Balls of fire that burn down to smoke.
    pub fn fire(&mut self, pos: Vec3, color: Vec3, n: usize, r: f32) {
        for _ in 0..n {
            let mut d = self.rng.unit3();
            d.y = d.y.abs() * 0.8 + 0.05;
            let s = (r * self.rng.range(0.34, 0.60)).min(1.25);
            let life = self.rng.range(0.45, 0.85);
            let v = d * r * self.rng.range(4.0, 9.0);
            let (a, b) = (self.rng.f() * TAU, self.rng.s() * 1.4);
            self.puff(Puff::new(part::FIRE, pos + d * r * 0.1, color, s, life).vel(v).fall(-1.2, 7.0).solid(1.0).spin(a, b));
        }
    }
    /// Tongues that lick outwards from a point: splashes, dark fire.
    pub fn tongues(&mut self, pos: Vec3, color: Vec3, n: usize, r: f32) {
        for i in 0..n {
            let a = (i as f32 + self.rng.f() * 0.7) / n as f32 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let s = r * self.rng.range(0.30, 0.55);
            let life = self.rng.range(0.28, 0.45);
            let v = d * r * 2.6 + Vec3::Y * r * self.rng.range(2.4, 4.4);
            self.puff(Puff::new(part::FLAME, pos + d * r * 0.3, color, s * 0.6, life).vel(v).fall(9.0 * r, 2.0).stretch(0.05).solid(1.0));
        }
    }
    /// Blades of wind that go round.
    pub fn whirl(&mut self, pos: Vec3, color: Vec3, n: usize, r: f32, life: f32) {
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + self.rng.s() * 0.4;
            let d = r * self.rng.range(0.55, 1.05);
            let h = self.rng.range(-0.25, 0.85) * r.min(2.0);
            let sweep = self.rng.range(1.9, 3.3);
            let seed = self.rng.next_u64();
            let width = self.rng.range(0.16, 0.34) * r.clamp(0.6, 2.4);
            let life = life * self.rng.range(0.75, 1.15);
            self.arcs.push(Arc { a: pos + Vec3::Y * h, b: Vec3::new(d, a, self.rng.s() * 0.25), color, width, age: 0.0, life, seed, how: Line::Whirl(sweep) });
        }
    }
    pub fn mark(&mut self, kind: f32, pos: Vec3, radius: f32, color: Vec3, life: f32, run: bool) {
        self.mark_at(kind, pos, radius, color, life, run, 0.0, 0.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn mark_at(&mut self, kind: f32, pos: Vec3, radius: f32, color: Vec3, life: f32, run: bool, yaw: f32, arc: f32) {
        let m = Mark { pos: pos.into(), radius, kind, progress: 0.0, yaw, arc, color: color.into(), strength: 1.0 };
        self.spots.push(Spot { m, age: 0.0, life, run });
    }
    /// A jagged bolt of lightning.
    pub fn arc(&mut self, a: Vec3, b: Vec3, color: Vec3, width: f32, life: f32) {
        let seed = self.rng.next_u64();
        self.arcs.push(Arc { a, b, color, width, age: 0.0, life, seed, how: Line::Bolt });
    }
    /// Adds a blade position to the trail of `key`.
    pub fn trail(&mut self, key: u32, guard: Vec3, tip: Vec3, color: Vec3, at: f32) {
        self.swish(key, guard, tip, color, at, ribbon::TRAIL);
    }
    /// The same for blows that cut the light itself: a black crescent with a burning edge.
    pub fn black_trail(&mut self, key: u32, guard: Vec3, tip: Vec3, color: Vec3, at: f32) {
        self.swish(key, guard, tip, color, at, ribbon::BLACK);
    }
    fn swish(&mut self, key: u32, guard: Vec3, tip: Vec3, color: Vec3, at: f32, kind: f32) {
        let seed = self.rng.f();
        let t = self.trails.entry(key).or_default();
        if !t.live && t.pts.iter().all(|p| self.time - p.2 > TRAIL) {
            t.pts.clear();
            t.seed = seed;
            t.began = Some(at);
        }
        t.live = true;
        t.color = color;
        t.kind = kind;
        t.pts.push((guard, tip, at));
    }

    // ------------------------------------------------------------ Set pieces

    pub fn sparks(&mut self, pos: Vec3, dir: Vec3, color: Vec3, n: usize, speed: f32) {
        for _ in 0..n {
            let v = (dir * 0.9 + self.rng.unit3()).normalize_or(Vec3::Y) * speed * self.rng.range(0.3, 1.0);
            let size = self.rng.range(0.012, 0.030);
            let life = self.rng.range(0.16, 0.42);
            self.puff(Puff::new(part::SPARK, pos, color, size, life).vel(v).fall(9.0, 2.5).stretch(0.034).grow(size * 0.3).solid(1.0));
        }
    }
    /// Splinters of light.
    pub fn shards(&mut self, pos: Vec3, color: Vec3, n: usize, speed: f32, size: f32) {
        self.pieces(pos, color, n, speed, size, 0.0);
    }
    /// Splinters of stone, ice, wood: things that lie in the sun.
    pub fn chips(&mut self, pos: Vec3, color: Vec3, n: usize, speed: f32, size: f32) {
        self.pieces(pos, color, n, speed, size, 1.0);
    }
    fn pieces(&mut self, pos: Vec3, color: Vec3, n: usize, speed: f32, size: f32, solid: f32) {
        for _ in 0..n {
            let v = (self.rng.unit3() + Vec3::Y * 0.5) * speed * self.rng.range(0.3, 1.0);
            let s = size * self.rng.range(0.4, 1.2);
            let life = self.rng.range(0.45, 1.0);
            let (a, b) = (self.rng.f() * TAU, self.rng.s() * 9.0);
            self.puff(Puff::new(part::SHARD, pos, color, s, life).vel(v).fall(if solid > 0.5 { 9.0 } else { 4.0 }, 1.8).grow(s * 0.2).spin(a, b).solid(solid));
        }
    }
    /// Little squares of light that spray along `dir`: what the System shows instead of blood.
    pub fn flakes(&mut self, pos: Vec3, dir: Vec3, color: Vec3, n: usize, speed: f32, size: f32) {
        for _ in 0..n {
            let v = (dir * 1.1 + self.rng.unit3() * 0.9 + Vec3::Y * 0.35) * speed * self.rng.range(0.25, 1.0);
            // A few big ones and many small ones.
            let s = size * lerp(0.35, 1.5, self.rng.f().powi(3));
            let life = self.rng.range(0.35, 0.95);
            let a = self.rng.f() * TAU;
            let b = self.rng.s() * 5.0;
            let at = pos + self.rng.unit3() * 0.08;
            self.puff(Puff::new(part::CHIP, at, color, s, life).vel(v).fall(5.0, 2.6).solid(1.0).spin(a, b));
        }
    }
    /// A straight black cut from `a` to `b`, burning along its edges.
    pub fn slit(&mut self, a: Vec3, b: Vec3, color: Vec3, width: f32, life: f32) {
        let seed = self.rng.next_u64();
        self.arcs.push(Arc { a, b, color, width, age: 0.0, life, seed, how: Line::Slit });
    }
    /// Clouds of dust, steam or snow in the colour of what they are made of.
    pub fn dust(&mut self, pos: Vec3, color: Vec3, n: usize, size: f32, speed: f32) {
        for _ in 0..n.div_ceil(2) {
            let d = self.rng.in_disc();
            let v = Vec3::new(d.x, 0.10 + self.rng.f() * 0.16, d.y) * speed * 2.1;
            let s = size * self.rng.range(0.55, 1.0);
            let life = self.rng.range(0.50, 0.90) * (0.8 + 0.5 * size).min(1.5);
            self.puff(Puff::new(part::CLOUD, pos + Vec3::new(d.x * 0.7 * size, s * 0.55, d.y * 0.7 * size), color, s, life).vel(v).fall(-0.10, 4.5).solid(0.72).grow(s * 2.1));
        }
    }
    /// Dust thrown outwards along a circle, for things too big for one cloud.
    pub fn dust_ring(&mut self, pos: Vec3, color: Vec3, n: usize, r: f32, speed: f32) {
        for k in 0..n {
            let a = (k as f32 + self.rng.f()) / n as f32 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let s = self.rng.range(0.24, 0.42) * (0.7 + 0.14 * r).min(1.6);
            let life = self.rng.range(0.55, 0.95);
            let q = pos + d * r * self.rng.range(0.25, 0.45) + Vec3::Y * s * 0.55;
            let v = speed * self.rng.range(1.0, 1.7);
            self.puff(Puff::new(part::CLOUD, q, color, s, life).vel(d * v + Vec3::Y * 0.3).fall(-0.12, 5.0).solid(0.72).grow(s * 2.4));
        }
    }
    pub fn droplets(&mut self, pos: Vec3, color: Vec3, n: usize, speed: f32, size: f32, floor: f32) {
        for _ in 0..n {
            let mut v = self.rng.unit3() * speed * self.rng.range(0.4, 1.0);
            v.y = v.y.abs() * 1.1;
            let s = size * self.rng.range(0.6, 1.7);
            let life = self.rng.range(0.4, 0.95);
            self.puff(Puff::new(part::DROP, pos, color, s, life).vel(v).fall(11.0, 0.6).solid(1.0).grow(s * 0.4).stretch(0.010).floor(floor));
        }
    }
    pub fn motes(&mut self, pos: Vec3, color: Vec3, n: usize, radius: f32, rise: f32) {
        for _ in 0..n {
            let p = pos + self.rng.unit3() * radius * self.rng.f().cbrt();
            let v = Vec3::new(self.rng.s() * 0.25, rise * self.rng.range(0.4, 1.0), self.rng.s() * 0.25);
            let s = self.rng.range(0.030, 0.095);
            let life = self.rng.range(0.6, 1.6);
            self.puff(Puff::new(part::MOTE, p, color, s, life).vel(v).fall(-0.2, 0.6).grow(0.012));
        }
    }
    pub fn runes(&mut self, pos: Vec3, color: Vec3, n: usize, radius: f32) {
        for _ in 0..n {
            let d = self.rng.in_disc() * radius;
            let s = self.rng.range(0.05, 0.11);
            let life = self.rng.range(0.8, 1.6);
            let v = Vec3::Y * self.rng.range(0.4, 1.3);
            let h = self.rng.f() * 0.6;
            self.puff(Puff::new(part::RUNE, pos + Vec3::new(d.x, h, d.y), color, s, life).vel(v).fall(0.0, 0.8).grow(s * 0.8));
        }
    }
    pub fn ring(&mut self, pos: Vec3, color: Vec3, from: f32, to: f32, life: f32) {
        self.puff(Puff::new(part::RING, pos, color, from, life).grow(to));
    }
    pub fn glint(&mut self, pos: Vec3, color: Vec3, size: f32, life: f32) {
        let a = self.rng.range(-0.3, 0.3);
        self.puff(Puff::new(part::GLINT, pos, color, size * 0.4, life).grow(size).spin(a, 0.6));
    }

    /// Steel meets something: a star, a flash along the cut, splinters of light.
    pub fn strike(&mut self, pos: Vec3, dir: Vec3, color: Vec3, power: f32) {
        self.star(pos, color, (0.36 + 0.42 * power).min(1.9), 0.13 + 0.02 * power.min(2.0));
        self.sparks(pos, dir, color, (5.0 + 8.0 * power) as usize, 6.0 + 4.0 * power);
        self.light(pos, 4.0 + 3.0 * power, color * 0.8, 0.14);
        let side = dir.cross(self.rng.unit3()).normalize_or(Vec3::X);
        let s = 0.75 + 0.75 * power;
        let seed = self.rng.next_u64();
        self.arcs.push(Arc { a: pos - side * s, b: pos + side * s, color, width: 0.055 + 0.06 * power, age: 0.0, life: 0.15, seed, how: Line::Cut });
        if power > 0.9 {
            self.ring(pos, color, 0.30, 0.60 + 0.40 * power, 0.20);
        }
    }
    /// An explosion of an element.
    pub fn blast(&mut self, e: Elem, pos: Vec3, r: f32) {
        let c = e.color();
        self.light(pos + Vec3::Y * 0.5, r * 4.0 + 3.0, c * 1.6, 0.45);
        self.mark(mark::WAVE, pos, r * 1.7, c, 0.5, true);
        self.jolt(0.10 + 0.07 * r);
        if r >= 1.6 {
            self.burst(pos + Vec3::Y * 0.2, c, r.min(4.0));
        }
        // However big it gets, the star stays a drawing and never fills the picture.
        let star = (r * 1.75).clamp(0.7, 3.6);
        let n = (14.0 * r) as usize;
        let foot = pos - Vec3::Y * (0.4_f32).min(r * 0.5);
        match e {
            Elem::Fire => {
                self.fire(pos, c, (9.0 + 6.0 * r).min(40.0) as usize, r);
                self.star(pos, c, star, 0.13);
                self.sparks(pos, Vec3::Y, c, n.min(40), 5.0 + 2.0 * r);
                self.motes(pos, c, n.min(36), r * 0.8, 2.4);
                self.mark(mark::CRACKS, pos, r * 1.1, c, 3.0, true);
            }
            Elem::Ice => {
                self.crown(shape::CRYSTAL, if r > 0.9 { foot } else { pos }, r * 1.05, c, r > 0.9);
                self.star(pos, c, star * 0.8, 0.12);
                self.sparks(pos, Vec3::Y, c, (n / 2).min(24), 5.0 + r);
                self.dust(foot, Vec3::new(0.80, 0.92, 1.05), (n / 2).clamp(4, 14), (r * 0.30).min(0.5), 1.6 * r);
            }
            Elem::Storm => {
                self.star(pos, c, star, 0.13);
                for _ in 0..(3.0 + r * 2.0) as usize {
                    let d = self.rng.unit3() * r * 1.5;
                    self.arc(pos, pos + Vec3::new(d.x, d.y.abs(), d.z), c, 0.08, 0.26);
                }
                if r > 0.9 {
                    // It comes from above.
                    let d = self.rng.in_disc() * 1.6;
                    self.arc(pos + Vec3::new(d.x, 9.0, d.y), pos, c, 0.17, 0.30);
                    self.mark(mark::CRACKS, pos, r * 0.9, c, 1.6, true);
                }
                self.sparks(pos, Vec3::Y, c, n.min(30), 9.0);
            }
            Elem::Wind => {
                self.whirl(pos, c, (7.0 + 2.0 * r).min(14.0) as usize, r * 1.1, 0.38);
                self.leaves(pos, n.min(30), r);
                self.dust_ring(foot, Vec3::new(0.80, 0.86, 0.80), (n / 2).clamp(7, 18), r, 3.0 * r.min(3.0));
            }
            Elem::Earth => {
                let brown = Vec3::new(0.34, 0.25, 0.17);
                self.crown(shape::STONE, foot, r * 0.95, brown, r > 0.9);
                self.chips(pos, brown, n.min(34), 5.5, 0.13);
                self.dust_ring(foot, Vec3::new(0.62, 0.50, 0.36), (n / 2).clamp(6, 18), r, 2.6 * r.min(3.0));
                self.mark(mark::CRACKS, pos, r * 1.3, c, 4.0, true);
            }
            Elem::Water => {
                self.tongues(foot, c, (9.0 + 2.0 * r).min(16.0) as usize, r);
                self.droplets(pos, Vec3::new(0.24, 0.62, 1.0), (n * 2).min(60), 6.0, 0.06, pos.y - 0.5);
                self.dust_ring(foot, Vec3::new(0.80, 0.93, 1.05), (n / 2).clamp(6, 16), r, 2.4 * r.min(3.0));
            }
            Elem::Light => {
                self.star(pos, c, star, 0.16);
                self.ring(pos, c, 0.3 * r, 1.3 * r.min(4.0), 0.32);
                self.glint(pos + Vec3::Y * 0.3, c, r * 1.1, 0.4);
                self.motes(pos, c, (n * 2).min(70), r, 1.6);
            }
            Elem::Shade => {
                self.fire(pos, c, (8.0 + 5.0 * r).min(40.0) as usize, r);
                self.star(pos, c, star, 0.13);
                self.motes(pos, c, (n * 2).min(70), r, 0.8);
                self.mark(mark::CRACKS, pos, r, c, 2.2, true);
            }
        }
    }
    /// What comes before the fire of a big one: lines run together, a star of four points, a ball
    /// of white heat, and that tears into strips.
    fn burst(&mut self, pos: Vec3, c: Vec3, r: f32) {
        for _ in 0..9 {
            let mut d = self.rng.unit3();
            d.y = d.y.abs() * 0.8;
            let (near, far) = (r * self.rng.range(0.7, 1.0), r * self.rng.range(1.9, 2.9));
            let (seed, life) = (self.rng.next_u64(), self.rng.range(0.10, 0.18));
            self.arcs.push(Arc { a: pos + d * far, b: pos + d * near, color: c, width: 0.030 * r, age: 0.0, life, seed, how: Line::Cut });
        }
        self.glint(pos, c, r * 2.1, 0.24);
        self.ring(pos, c, r * 0.4, r * 1.5, 0.26);
        let mut ball = Shape::new(shape::SOLID, pos, r * 0.30, c);
        ball.size = [1.0, 0.92, 1.0, 1.0];
        self.flash(ShapeMesh::Sphere, ball, r * 0.92, 0.17);
        self.whirl(pos, c, 5, r * 1.05, 0.30);
    }
    pub fn leaves(&mut self, pos: Vec3, n: usize, r: f32) {
        for _ in 0..n {
            let d = self.rng.unit3() * r;
            let v = Vec3::new(-d.z, 1.5 + self.rng.f() * 2.0, d.x) * 1.6;
            let c = *self.rng.pick(&[Vec3::new(0.35, 0.55, 0.14), Vec3::new(0.55, 0.60, 0.18), Vec3::new(0.60, 0.42, 0.14)]);
            let life = self.rng.range(0.8, 1.8);
            let (a, b) = (self.rng.f() * TAU, self.rng.s() * 7.0);
            self.puff(Puff::new(part::LEAF, pos + d * 0.6, c, 0.045, life).vel(v).fall(1.6, 1.4).solid(1.0).spin(a, b));
        }
    }
    /// Column of light: level-ups, waystones, arrivals.
    pub fn pillar(&mut self, pos: Vec3, color: Vec3, r: f32, h: f32, life: f32) {
        let mut s = Shape::new(shape::COLUMN, pos, 1.0, color);
        s.size = [r, h, r, 1.0];
        self.flash(ShapeMesh::Column, s, 1.0, life);
        self.light(pos + Vec3::Y, 12.0, color * 1.3, life);
        self.motes(pos + Vec3::Y * 0.8, color, 46, r * 1.4, 2.6);
        self.mark(mark::SPELL, pos, r * 2.4, color * 0.3, life * 1.3, true);
    }

    // ------------------------------------------------------------ Time

    pub fn step(&mut self, dt: f32, wind: Vec3) {
        self.time += dt;
        self.shake = (self.shake - dt * (1.3 + self.shake * 1.6)).max(0.0);
        self.puffs.retain_mut(|p| {
            p.age += dt;
            if p.age >= p.life {
                return false;
            }
            p.vel.y -= p.gravity * dt;
            p.vel *= (-p.drag * dt).exp();
            p.pos += p.vel * dt;
            if matches!(p.kind, part::SMOKE | part::LEAF | part::CLOUD) {
                p.pos += wind * dt * 0.8;
            }
            if p.pos.y < p.floor {
                p.pos.y = p.floor;
                p.vel = Vec3::new(p.vel.x * 0.4, -p.vel.y * 0.25, p.vel.z * 0.4);
            }
            p.rot += p.spin * dt;
            true
        });
        let mut broken: Vec<(Shape, usize)> = vec![];
        self.flashes.retain_mut(|f| {
            f.age += dt;
            if f.age >= f.life && f.pop > 0 {
                broken.push((f.s, f.pop));
            }
            f.age < f.life
        });
        for (s, n) in broken {
            let at = Vec3::from(s.pos) + Quat::from_array(s.rot) * Vec3::Z * s.scale * 0.35;
            let (c, size) = (Vec4::from(s.color).truncate(), (s.scale * 0.13).clamp(0.05, 0.22));
            if s.kind == shape::STONE {
                self.chips(at, c, n, 2.6, size);
            } else {
                self.shards(at, c, n, 2.6, size);
            }
        }
        self.spots.retain_mut(|s| {
            s.age += dt;
            s.age < s.life
        });
        self.glows.retain_mut(|g| {
            g.age += dt;
            g.age < g.life
        });
        self.arcs.retain_mut(|a| {
            a.age += dt;
            a.age < a.life
        });
        let now = self.time;
        self.trails.retain(|_, t| {
            t.pts.retain(|p| now - p.2 < TRAIL);
            let keep = !t.pts.is_empty();
            t.live = false;
            keep
        });
    }
    /// Pops live in real time, so numbers stay readable in slow motion.
    /// Somebody's words are in the air.
    pub fn calls(&self) -> bool {
        self.pops.iter().any(|p| matches!(p.kind, "voice" | "sword") && p.age < 2.5)
    }
    pub fn step_pops(&mut self, dt: f32) {
        self.pops.retain_mut(|p| {
            p.age += dt;
            // Whoever says something wants it to be read.
            p.age < if matches!(p.kind, "voice" | "sword") { 2.9 } else { 1.1 }
        });
    }

    /// Only what flies about in pieces: for a close-up, where nothing else may be in the way.
    pub fn draw_splinters(&self, list: &mut DrawList) {
        self.draw_puffs(list, |p| p.kind == part::SHARD);
    }
    fn draw_puffs(&self, list: &mut DrawList, which: impl Fn(&Puff) -> bool) {
        for p in self.puffs.iter().filter(|p| which(p)) {
            let t = p.age / p.life;
            // Drawings do not fade: they are there, get smaller, and are gone.
            let (fade, size) = match p.kind {
                part::STAR | part::RING => (1.0, 1.0),
                // Dust and smoke are eaten from their edges instead.
                part::CLOUD => (1.0, 1.0),
                part::FIRE => (1.0, puffed(t)),
                part::SPARK | part::SHARD | part::DROP | part::MOTE | part::FLAME => (1.0, 1.0 - t * t * t),
                // On and off a last time before they go.
                part::CHIP => (1.0, if t > 0.72 && (t * 40.0) as i32 % 2 == 0 { 0.0 } else { 1.0 - 0.55 * t }),
                _ => (smoothstep(0.0, 0.08, t) * (1.0 - t * t), 1.0),
            };
            list.particles.push(Particle {
                pos: p.pos.into(),
                size: lerp(p.size.0, p.size.1, ease_out(t)) * size,
                vel: p.vel.into(),
                stretch: p.stretch,
                color: (p.color * fade).into(),
                opacity: p.opacity * fade,
                kind: p.kind,
                rot: p.rot,
                age: t,
                seed: p.seed,
            });
        }
    }

    pub fn draw(&self, list: &mut DrawList) {
        self.draw_puffs(list, |_| true);
        for f in &self.flashes {
            let t = f.age / f.life;
            let mut s = f.s;
            s.scale = lerp(f.scale.0, f.scale.1, ease_out(t));
            s.progress = t;
            if f.pop > 0 {
                s.scale *= popped(f.age, f.life);
                // One that shoots right past the lens would hide everything else.
                let (at, way) = (Vec3::from(s.pos), Quat::from_array(s.rot) * Vec3::Z * s.scale);
                let eye = list.view.pos;
                if seg_seg_dist(at - way * 0.5, at + way, eye, eye).0 < 0.6 + 0.2 * s.scale {
                    continue;
                }
            } else {
                s.opacity = f.s.opacity * smoothstep(0.0, 0.12, t) * smoothstep(1.0, 0.55, t);
            }
            list.shapes.push((f.mesh, s));
        }
        for s in &self.spots {
            let t = s.age / s.life;
            let mut m = s.m;
            if s.run {
                // A wave shoots out and slows down.
                m.progress = if m.kind == mark::WAVE { 1.0 - (1.0 - t).powf(2.4) } else { t };
                m.strength *= smoothstep(0.0, 0.05, t);
            } else {
                m.strength *= smoothstep(0.0, 0.15, t) * smoothstep(1.0, 0.7, t);
            }
            list.marks.push(m);
        }
        for g in &self.glows {
            let mut l = g.l;
            let k = (1.0 - g.age / g.life).powi(2);
            l.color = (Vec3::from(l.color) * k).into();
            list.lights.push(l);
        }
        for a in &self.arcs {
            let t = a.age / a.life;
            match a.how {
                Line::Cut => list.streak(&[a.a, a.a.lerp(a.b, 0.25), a.a.lerp(a.b, 0.5), a.a.lerp(a.b, 0.75), a.b], a.width * (1.0 - t * t), a.width * (1.0 - t * t), a.color, ribbon::CUT, 0.0, 0.95),
                Line::Slit => {
                    // There at once from end to end; then it closes.
                    let w = a.width * (1.0 - t * t * t);
                    list.streak(&[a.a, a.a.lerp(a.b, 0.25), a.a.lerp(a.b, 0.5), a.a.lerp(a.b, 0.75), a.b], w, w, a.color, ribbon::SLIT, a.seed as u8 as f32 / 256.0, 0.98);
                }
                Line::Whirl(sweep) => {
                    // Shoots round, then its tail catches up.
                    let (r, from, tilt) = (a.b.x * (0.55 + 0.55 * ease_out(t)), a.b.y, a.b.z);
                    let (p, q) = (sweep * smoothstep(0.35, 1.0, t), sweep * ease_out((t * 1.8).min(1.0)));
                    let pts: Vec<Vec3> = (0..=14)
                        .map(|i| {
                            let u = from + lerp(p, q, i as f32 / 14.0) + t * 1.2;
                            a.a + Vec3::new(u.cos() * r, (u * 1.0).sin() * r * tilt, u.sin() * r)
                        })
                        .collect();
                    let w = a.width * smoothstep(1.0, 0.45, t);
                    list.streak(&pts, w, w, a.color, ribbon::CUT, 0.0, 0.92);
                }
                Line::Bolt => {
                    let step = (a.age * 14.0) as u64;
                    let mut r = Rng::new(a.seed.wrapping_add(step * 7919));
                    let k = a.width * (1.0 - 0.75 * t);
                    let eye = list.view.pos;
                    let pts = bolt(&mut r, a.a, a.b, eye, 0.75, 0.42);
                    list.streak(&pts, k * 2.0, k * 1.4, a.color, ribbon::BOLT, 0.0, 0.95);
                    // Side branches lose their way.
                    let whole = a.b - a.a;
                    for _ in 0..if whole.length() > 1.5 { 3 } else { 1 } {
                        let j = 1 + r.below(pts.len().saturating_sub(3).max(1));
                        let view = (eye - pts[j]).normalize_or(Vec3::Z);
                        let turn = r.range(0.38, 0.66) * if r.chance(0.5) { 1.0 } else { -1.0 };
                        let left = 1.0 - j as f32 / pts.len() as f32;
                        let end = pts[j] + Quat::from_axis_angle(view, turn) * whole * left * 0.42;
                        let side = bolt(&mut r, pts[j], end, eye, 0.42, 0.42);
                        list.streak(&side, k * 1.1, k * 0.15, a.color, ribbon::BOLT, 0.0, 0.95);
                    }
                }
            }
        }
        for t in self.trails.values() {
            let n = t.pts.len();
            for i in 1..n {
                let v = |k: usize, tip: bool| {
                    let p = &t.pts[k];
                    let age = saturate((self.time - p.2) / TRAIL);
                    RibbonVert {
                        // The cut reaches further than the blade.
                        pos: if tip { p.0 + (p.1 - p.0) * if t.kind == ribbon::BLACK { 1.55 } else { 1.28 } } else { p.0 }.into(),
                        uv: [age, if tip { 1.0 } else { 0.0 }],
                        // How far the swing had come.
                        color: t.color.extend(smoothstep(0.0, 1.0, t.began.map_or(1.0, |b| (p.2 - b) / 0.045))).into(),
                        misc: [t.kind, t.seed, 0.0, 0.0],
                    }
                };
                let (a, b, c, d) = (v(i - 1, false), v(i - 1, true), v(i, true), v(i, false));
                list.ribbons.extend([a, b, c, a, c, d]);
            }
        }
    }
}

/// A zigzag from `a` to `b`, as seen from `eye`: always to the other side, never by the same amount.
fn bolt(r: &mut Rng, a: Vec3, b: Vec3, eye: Vec3, step: f32, amp: f32) -> Vec<Vec3> {
    let d = b - a;
    let len = d.length().max(0.05);
    let n = ((len / step).round() as usize).clamp(3, 22);
    let side = d.cross(eye - (a + b) * 0.5).normalize_or(Vec3::Y);
    let mut s = if r.chance(0.5) { 1.0 } else { -1.0 };
    let step = len / n as f32;
    (0..=n)
        .map(|i| {
            if i == 0 || i == n {
                return a + d * (i as f32 / n as f32);
            }
            s = -s;
            let t = (i as f32 + r.range(-0.28, 0.28)) / n as f32;
            a + d * t + side * s * amp * r.range(0.45, 1.0) * step
        })
        .collect()
}
