//! Bodies on stage: which mesh and skeleton everyone has, how poses flow into
//! each other, where feet find the ground, and what cloth and weapons do.

use crate::anim::{wolf_clip, Moves, WolfClip, WolfMove};
use crate::beast::{self, Gait, Jelly, Kind, Quad, Stance, GELS};
use crate::body::grip;
use crate::cast::{self, Gear, GEAR};
use crate::math::*;
use crate::mesh::{SkinMesh, SKETCH};
use crate::rig::{bone, Pose, Rig, Solved, Strings, R};
use crate::scene::{joint, part, Actor, DrawList, Expression, Joint, Library, Particle};
use crate::world::World;
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use std::collections::HashMap;

/// Everything about bodies that is built once.
pub struct Stage {
    mesh: HashMap<Kind, u16>,
    rigs: HashMap<Kind, Rig>,
    pub quad: Quad,
    pub tail: Rig,
    pub moves: Moves,
    wolf: Vec<WolfClip>,
}

const WOLF: [WolfMove; 7] = [WolfMove::Bite, WolfMove::Pounce, WolfMove::Tail, WolfMove::Howl, WolfMove::Flinch, WolfMove::Die, WolfMove::Stagger];

impl Default for Stage {
    fn default() -> Self {
        let quad = Quad::default();
        Stage { mesh: HashMap::new(), rigs: HashMap::new(), tail: quad.tail_rig(), quad, moves: Moves::default(), wolf: WOLF.map(wolf_clip).into() }
    }
}

impl Stage {
    /// Everything that has to be built, one entry per loading step.
    pub fn parts() -> Vec<Kind> {
        let mut v: Vec<Kind> = cast::ALL.iter().map(|w| Kind::Person(w.0)).collect();
        v.extend([Kind::Wolf(0), Kind::Wolf(1), Kind::Wolf(2), Kind::Golem]);
        v.extend((0..GELS.len()).map(|i| Kind::Slime(i as u8)));
        v.extend(GEAR.map(Kind::Gear));
        v
    }
    /// The slow part, which can run on any thread.
    pub fn make(k: Kind) -> (SkinMesh, Option<Rig>) {
        let (mut mesh, rig) = match k {
            Kind::Person(w) => {
                let b = cast::make(w);
                (b.mesh, Some(b.rig))
            }
            Kind::Golem => {
                let b = beast::golem();
                (b.mesh, Some(b.rig))
            }
            Kind::Wolf(i) => (beast::wolf(i), None),
            Kind::Slime(beast::BOX) => (beast::mimic(), None),
            Kind::Slime(i) => (beast::slime(GELS[i as usize].0, GELS[i as usize].1), None),
            Kind::Gear(g) => (cast::gear(g), None),
        };
        mesh.sketch = SKETCH.map(|c| mesh.sketched(c));
        (mesh, rig)
    }
    pub fn add(&mut self, k: Kind, made: (SkinMesh, Option<Rig>), lib: &mut Library) {
        if let Some(r) = made.1 {
            self.rigs.insert(k, r);
        }
        self.mesh.insert(k, lib.bodies.len() as u16);
        lib.bodies.push(made.0);
    }
    pub fn build(&mut self, k: Kind, lib: &mut Library) {
        self.add(k, Stage::make(k), lib);
    }
    /// Skeletons only: enough for tests that never draw.
    #[cfg(test)]
    pub fn bare() -> Stage {
        use crate::rig::Build;
        let mut s = Stage::default();
        for (i, k) in Stage::parts().into_iter().enumerate() {
            s.mesh.insert(k, i as u16);
            let scale = if k == Kind::Golem { 2.05 } else { 1.0 };
            s.rigs.insert(k, Rig::new(&Build { scale, ..Default::default() }));
        }
        s
    }
    pub fn wolf(&self, m: WolfMove) -> &WolfClip {
        &self.wolf[m as usize]
    }
    pub fn rig(&self, k: Kind) -> &Rig {
        &self.rigs[&k]
    }
    pub fn mesh(&self, k: Kind) -> u16 {
        self.mesh[&k]
    }
    /// A weapon on its own: stuck in a hill, say.
    pub fn draw_gear(&self, g: Gear, key: u32, m: &Mat4, look: &Look, list: &mut DrawList) {
        let start = list.joints.len() as u32;
        list.joints.push(joint(m));
        list.actors.push(look.actor(key, self.mesh(Kind::Gear(g)), (start, 1), m.transform_point3(Vec3::Y * 0.5), 1.5));
    }
}

/// The two colours of a Resonance: Aldovic's on his left, the System's on his right.
pub const TWIN: [Vec3; 2] = [Vec3::new(0.92, 0.17, 0.050), Vec3::new(0.035, 0.27, 1.0)];

/// How a body is lit and coloured this frame.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub tint: Vec3,
    pub spectral: f32,
    /// 1 is gone; below 0 see-through instead, -1 being invisible.
    pub dissolve: f32,
    /// White for a moment; below 0 what shines on the body goes out instead, -1 being dark.
    pub flash: f32,
    pub glow: Vec3,
    pub rim: f32,
    /// Colour and strength of the power that pours off the body.
    pub aura: Vec4,
}

impl Default for Look {
    fn default() -> Self {
        Look { tint: Vec3::ONE, spectral: 0.0, dissolve: 0.0, flash: 0.0, glow: Vec3::ONE, rim: 0.0, aura: Vec4::ZERO }
    }
}

/// Tongues of power that climb behind a body `size` times as big as a man. `roots` are places
/// on it and how wide the tongues are there.
fn pour(list: &mut DrawList, aura: Vec4, key: u32, size: f32, roots: &[(Vec3, f32, usize)]) {
    if aura.w < 0.02 {
        return;
    }
    // More than one body can hold, and more than one in it: two colours, one a side.
    let twin = aura.w > 1.0;
    let reach = if twin { aura.w - 1.0 } else { aura.w };
    // On twelves, like everything that burns here.
    let t = (list.time * 12.0).floor() / 12.0;
    // It comes from the feet up, and goes out from the head down.
    let (lo, hi) = roots.iter().fold((f32::MAX, f32::MIN), |a, r| (a.0.min(r.0.y), a.1.max(r.0.y)));
    let there = saturate(reach / 0.36) * 1.7;
    for (i, (p, w, side)) in roots.iter().enumerate() {
        let lit = saturate(there - 0.7 * (p.y - lo) / (hi - lo).max(0.1));
        if lit < 0.05 {
            continue;
        }
        let (k, i) = (key as i32, i as i32);
        let seed = hash01(k, i, 31);
        let turn = t / (0.50 + 0.30 * seed) + seed * 7.0;
        let (age, r) = (turn.fract(), hash01(k + turn.floor() as i32, i, 57));
        // Up quickly, thin at the end.
        let grow = smoothstep(0.0, 0.35, age) * (1.0 - 0.45 * age);
        let high = size * lerp(0.55, 1.10, r) * grow * lerp(0.45, 1.0, reach) * 0.5 * lit;
        let wide = size * w * lerp(0.75, 1.25, hash01(k, i + turn.floor() as i32, 91)) * (1.0 - 0.6 * age * age) * lerp(0.7, 1.0, reach) * lit.sqrt();
        let back = (*p - list.view.pos).normalize_or(Vec3::Z) * 0.34 * size;
        let up = high * 0.70 + age * 0.22 * size - 0.05 * size;
        list.particles.push(Particle {
            pos: (*p + back + Vec3::Y * up).into(),
            size: wide,
            vel: (Vec3::Y * (high - wide).max(0.02)).into(),
            stretch: 1.0,
            color: (if twin { TWIN[*side] } else { aura.truncate() } * 2.0).into(),
            opacity: 1.0,
            kind: part::AURA,
            age,
            seed: r,
            ..Default::default()
        });
    }
}

impl Look {
    fn actor(&self, key: u32, mesh: u16, joints: (u32, u32), center: Vec3, radius: f32) -> Actor {
        Actor {
            key,
            mesh,
            joints,
            tint: self.tint,
            spectral: self.spectral,
            dissolve: self.dissolve,
            flash: self.flash,
            glow: self.glow,
            rim: self.rim,
            aura: self.aura,
            center,
            radius,
            face: Expression::default(),
        }
    }
}

/// What someone feels: the game says, the face follows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// -1 angry, 1 worried.
    pub brow: f32,
    /// -1 grim, 1 beaming.
    pub smile: f32,
    pub blush: f32,
    /// Light in the eyes.
    pub glow: f32,
    /// See [`Expression`].
    pub shrink: f32,
    pub teeth: f32,
    pub sweat: f32,
    pub gloom: f32,
    /// Eyelids: 1 shut, below 0 torn open.
    pub lids: f32,
    /// Lips apart, talking or not.
    pub gape: f32,
}

impl Mood {
    pub const ANGRY: Mood = Mood { teeth: 0.9, ..Mood::new(-0.95, -0.30) };
    pub const KEEN: Mood = Mood::new(-0.60, -0.05);
    pub const HURT: Mood = Mood { teeth: 0.7, sweat: 0.5, ..Mood::new(0.65, -0.75) };
    pub const GLAD: Mood = Mood::new(0.15, 0.75);

    pub const fn new(brow: f32, smile: f32) -> Mood {
        Mood { brow, smile, blush: 0.0, glow: 0.0, shrink: 0.0, teeth: 0.0, sweat: 0.0, gloom: 0.0, lids: 0.0, gape: 0.0 }
    }
    /// The faces the script asks for by name.
    pub fn named(name: &str) -> Option<Mood> {
        let m = Mood::new;
        Some(match name {
            "angry" => Mood { lids: 0.10, ..m(-0.95, -0.50) },
            "keen" => Mood { lids: 0.06, ..m(-0.60, 0.10) },
            "wary" => Mood { lids: 0.30, ..m(-0.40, -0.25) },
            "flat" => Mood { lids: 0.44, ..m(0.0, -0.35) },
            "tired" => Mood { lids: 0.50, ..m(0.40, -0.40) },
            "smug" => Mood { lids: 0.34, ..m(-0.40, 0.70) },
            "proud" => Mood { lids: 1.0, blush: 0.25, ..m(-0.15, 0.95) },
            "happy" => Mood { lids: 1.0, blush: 0.35, gape: 0.45, ..m(0.25, 0.95) },
            "glad" => m(0.15, 0.60),
            "soft" => Mood { lids: 0.20, blush: 0.10, ..m(0.20, 0.45) },
            "shy" => Mood { lids: 0.22, blush: 0.90, ..m(0.50, 0.30) },
            "touched" => Mood { lids: 0.14, blush: 0.60, ..m(0.80, 0.45) },
            "awe" => Mood { lids: -0.60, gape: 0.55, blush: 0.35, ..m(0.55, 0.80) },
            "puzzled" => Mood { lids: -0.15, ..m(0.45, -0.20) },
            "shock" => Mood { lids: -0.80, shrink: 0.75, sweat: 1.0, gape: 0.50, ..m(0.85, -0.25) },
            "sweat" => Mood { sweat: 1.0, blush: 0.15, lids: 0.10, ..m(0.65, 0.25) },
            "scared" => Mood { lids: -0.30, shrink: 0.45, sweat: 1.0, gloom: 0.45, ..m(0.95, -0.75) },
            "gloom" => Mood { lids: 0.30, gloom: 0.90, ..m(0.35, -0.60) },
            "sad" => Mood { lids: 0.30, ..m(0.85, -0.60) },
            _ => return None,
        })
    }
    /// Everyone's usual face.
    pub fn of(who: cast::Who) -> Mood {
        use cast::Who::*;
        let (brow, smile, blush) = match who {
            Hero | Before => (0.0, 0.10, 0.0),
            Temp => return Mood { lids: 0.34, ..Mood::new(0.30, -0.12) },
            Souta => (0.10, 0.45, 0.15),
            Noriko => return Mood { lids: 0.30, ..Mood::new(0.35, -0.10) },
            Idris => return Mood { lids: 0.16, ..Mood::new(0.12, 0.25) },
            Collector => return Mood { lids: 0.18, ..Mood::new(-0.10, -0.25) },
            Bailiff => return Mood { lids: 0.14, ..Mood::new(-0.45, -0.20) },
            Maren => (-0.12, 0.12, 0.0),
            Dagna => (-0.10, 0.45, 0.25),
            Sylwen => (0.0, 0.25, 0.05),
            Tobb => (0.35, 0.05, 0.0),
            Pip => (0.20, 0.70, 0.40),
            Mikka => (0.10, 0.70, 0.25),
            Bram => (0.10, 0.50, 0.15),
            Elder => (0.20, 0.40, 0.0),
            Farmer | Weaver | Potter => (0.05, 0.35, 0.10),
            Goblin | Prodder | Foreman => (-0.20, 0.10, 0.0),
            Knight | Captain | King => (0.0, 0.0, 0.0),
        };
        Mood { blush, ..Mood::new(brow, smile) }
    }
    /// What someone with this usual face looks like when the script asks for another.
    pub fn put(self, face: Mood) -> Mood {
        self.lerp(Mood::default(), 0.65).plus(face)
    }
    /// This face, with nothing else going on in it.
    pub fn still(self) -> Expression {
        Expression { lids: self.lids, mouth: self.gape, gaze: Vec2::ZERO, brow: self.brow, smile: self.smile, blush: self.blush, glow: self.glow, shrink: self.shrink, teeth: self.teeth, sweat: self.sweat * 0.45, gloom: self.gloom }
    }
    pub fn lerp(self, o: Mood, k: f32) -> Mood {
        self.with(o, |a, b| lerp(a, b, k))
    }
    pub fn plus(self, o: Mood) -> Mood {
        let add = |a: f32, b: f32| (a + b).clamp(-1.0, 1.0);
        self.with(o, add)
    }
    fn with(self, o: Mood, f: impl Fn(f32, f32) -> f32) -> Mood {
        Mood {
            brow: f(self.brow, o.brow),
            smile: f(self.smile, o.smile),
            blush: f(self.blush, o.blush),
            glow: f(self.glow, o.glow),
            shrink: f(self.shrink, o.shrink),
            teeth: f(self.teeth, o.teeth),
            sweat: f(self.sweat, o.sweat),
            gloom: f(self.gloom, o.gloom),
            lids: f(self.lids, o.lids),
            gape: f(self.gape, o.gape),
        }
    }
}

/// Moves what a joint carries by one more transform, in the world.
fn warp(j: &mut Joint, m: &Mat4) {
    let r = |i: usize| Vec4::from(j[i]);
    let old = Mat4::from_cols(r(0), r(1), r(2), Vec4::W).transpose();
    *j = joint(&(*m * old));
}

/// Keys of weapons lie this far from their bearer's.
const GEAR_KEY: u32 = 1 << 20;

/// Anyone on two legs, golems included.
#[derive(Clone)]
pub struct Human {
    pub kind: Kind,
    /// On top of the size built into the skeleton.
    pub size: f32,
    /// How big the head is, and how deep the whole body: a sheet of paper has next to nothing.
    pub head: f32,
    pub depth: f32,
    pub pose: Pose,
    from: Pose,
    fade: f32,
    len: f32,
    pub gear: Option<Gear>,
    /// In the hand rather than on the back.
    pub drawn: bool,
    /// Over the face.
    pub mask: Option<Gear>,
    /// What the eyes follow.
    pub look: Option<Vec3>,
    gaze: Vec2,
    /// 0 silent, 1 talking.
    pub speak: f32,
    pub mood: Mood,
    felt: Mood,
    /// Where the eyes point within the face, right and up.
    eyes: Vec2,
    lips: f32,
    pub seed: f32,
    strings: Strings,
    pub solved: Solved,
    pub world: Mat4,
}

impl Human {
    pub fn new(stage: &Stage, kind: Kind, gear: Option<Gear>, seed: f32) -> Human {
        let pose = Pose::stand();
        Human {
            kind,
            size: 1.0,
            head: 1.0,
            depth: 1.0,
            pose,
            from: pose,
            fade: 1.0,
            len: 1.0,
            gear,
            drawn: true,
            mask: None,
            look: None,
            gaze: Vec2::ZERO,
            speak: 0.0,
            mood: Mood::default(),
            felt: Mood::default(),
            eyes: Vec2::ZERO,
            lips: 0.0,
            seed,
            strings: Strings::default(),
            solved: stage.rig(kind).solve(&pose),
            world: Mat4::IDENTITY,
        }
    }
    /// From here on, blend out of the present pose for `len` seconds.
    pub fn cross(&mut self, len: f32) {
        self.from = self.pose;
        self.fade = 0.0;
        self.len = len.max(1e-3);
    }
    pub fn scale(&self, stage: &Stage) -> f32 {
        stage.rig(self.kind).scale * self.size
    }

    /// Takes up `target` at a place. `ground`: let the feet find the floor.
    #[allow(clippy::too_many_arguments)]
    pub fn act(&mut self, stage: &Stage, ground: Option<&World>, target: &Pose, pos: Vec3, rot: Quat, wind: Vec3, time: f32, dt: f32) {
        let rig = stage.rig(self.kind);
        self.fade = (self.fade + dt / self.len).min(1.0);
        self.pose = self.from.lerp(target, smoothstep(0.0, 1.0, self.fade));
        let mut p = self.pose;
        let scale = rig.scale * self.size;
        let leg = rig.leg_len() * scale;
        if let Some(w) = ground {
            // Each foot stands at its own height; the hips follow the lower one.
            let mut low = 0.0f32;
            for s in 0..2 {
                let at = pos + rot * Vec3::new(p.foot[s].x * leg, 0.0, p.foot[s].z * leg);
                let dy = ((w.floor(at + Vec3::Y * 0.3) - pos.y) / leg).clamp(-0.32, 0.42);
                p.foot[s].y += dy;
                low = low.min(dy);
            }
            p.hips.y += low * 0.9;
        }
        // Eyes.
        let want = self.look.map_or(Vec2::ZERO, |t| {
            let head = pos + rot * (self.solved.pos[bone::HEAD as usize] * scale);
            let d = rot.inverse() * (t - head);
            let yaw = (-d.x).atan2(-d.z);
            if yaw.abs() > 2.0 {
                return Vec2::ZERO;
            }
            Vec2::new(yaw.clamp(-1.1, 1.1), (-d.y).atan2(Vec2::new(d.x, d.z).length()).clamp(-0.6, 0.6))
        });
        let k = 1.0 - (-7.0 * dt).exp();
        self.gaze += (want - self.gaze) * k;
        p.head.y += self.gaze.x * 0.72;
        p.torso.y += self.gaze.x * 0.20;
        p.head.x += self.gaze.y * 0.85;
        // The eyes are there first and the head comes after. In between they wander a little.
        let ahead = want - Vec2::new(self.gaze.x * 0.92, self.gaze.y * 0.85);
        let i = (time * 0.55 + self.seed * 17.0).floor() as i32;
        let wander = if self.look.is_some() && i % 3 != 0 { Vec2::ZERO } else { Vec2::new(hash01(i, 1, 91) - 0.5, (hash01(i, 2, 91) - 0.5) * 0.4) * 0.7 };
        let eyes = (wander - ahead / 0.45).clamp(Vec2::splat(-1.0), Vec2::ONE);
        self.eyes += (eyes - self.eyes) * (1.0 - (-28.0 * dt).exp());
        self.felt = self.felt.lerp(self.mood, 1.0 - (-10.0 * dt).exp());
        // Blinks and speech.
        let b = (time * 0.29 + self.seed * 7.3).fract();
        p.lids = p.lids.max(smoothstep(0.0, 0.012, b) * smoothstep(0.045, 0.028, b));
        if self.kind == Kind::Person(cast::Who::Elder) {
            // Smiles with eyes shut, unless something is the matter.
            p.lids = p.lids.max(1.0 - smoothstep(0.35, 0.6, self.felt.brow));
        }
        // Half shut, or torn open unless it is just blinking.
        p.lids = p.lids.max(self.felt.lids);
        p.lids += self.felt.lids.min(0.0) * (1.0 - p.lids.clamp(0.0, 1.0));
        p.mouth = p.mouth.max(self.felt.gape);
        if self.speak > 0.0 {
            // Drawn mouths know a few shapes and change them a few times a second.
            let i = (time * 9.0 + self.seed * 5.0).floor() as i32;
            let shape = [0.0, 0.30, 0.62, 0.85, 0.42][(hash01(i, 3, 47) * 4.99) as usize];
            self.lips = damp(self.lips, shape * self.speak, 45.0, dt);
            p.mouth = p.mouth.max(self.lips);
            p.head.x += 0.05 * noise2(time * 1.9, self.seed, 7) * self.speak;
            p.head.y += 0.07 * noise2(time * 1.3, self.seed, 8) * self.speak;
        }
        self.solved = rig.solve(&p);
        self.world = Mat4::from_scale_rotation_translation(Vec3::splat(scale), rot, pos);
        if !rig.chains.is_empty() && dt > 0.0 {
            self.strings.step(rig, &self.solved, &self.world, wind, dt);
        }
    }
    /// Cloth jumps to rest: after a teleport.
    pub fn settle(&mut self, stage: &Stage) {
        self.strings.reset(stage.rig(self.kind), &self.solved, &self.world);
    }

    pub fn joint(&self, b: u8) -> Vec3 {
        self.world.transform_point3(self.solved.pos[b as usize])
    }
    /// Wears a mood at once, without growing into it.
    pub fn feel(&mut self, m: Mood) {
        self.mood = m;
        self.felt = m;
    }
    pub fn facing(&self) -> (Vec3, Vec3) {
        let r = self.solved.rot[bone::HEAD as usize];
        (self.world.transform_vector3(r * Vec3::Y).normalize(), self.world.transform_vector3(r * Vec3::NEG_Z).normalize())
    }
    fn weapon(&self, stage: &Stage, s: &Solved, world: &Mat4) -> Mat4 {
        let rig = stage.rig(self.kind);
        let (b, m) = if self.drawn {
            (bone::HAND[R] as usize, grip(rig, R))
        } else {
            let c = rig.rest[bone::CHEST as usize];
            // A sword hangs point down; the head of a staff looks over the shoulder.
            let m = if self.gear == Some(cast::Gear::Staff) {
                Mat4::from_rotation_translation(Quat::from_rotation_z(-0.40), c + Vec3::new(-0.045, 0.060, 0.215))
            } else {
                Mat4::from_rotation_translation(Quat::from_rotation_z(2.55), c + cast::BACK)
            };
            (bone::CHEST as usize, m)
        };
        *world * Mat4::from_rotation_translation(s.rot[b], s.pos[b]) * Mat4::from_translation(-rig.rest[b]) * m
    }
    /// Where something held in a hand is, modelled like a weapon.
    pub fn held(&self, stage: &Stage, s: usize) -> Mat4 {
        let rig = stage.rig(self.kind);
        let b = bone::HAND[s] as usize;
        self.world * Mat4::from_rotation_translation(self.solved.rot[b], self.solved.pos[b]) * Mat4::from_translation(-rig.rest[b]) * grip(rig, s)
    }
    /// Guard and tip of the blade.
    pub fn blade(&self, stage: &Stage) -> (Vec3, Vec3) {
        self.blade_of(stage, &self.solved, &self.world)
    }
    fn blade_of(&self, stage: &Stage, s: &Solved, world: &Mat4) -> (Vec3, Vec3) {
        let m = self.weapon(stage, s, world);
        let len = self.gear.map_or(0.25, cast::reach);
        (m.transform_point3(Vec3::Y * len * 0.22), m.transform_point3(Vec3::Y * len))
    }
    /// Where the blade would be in another pose, for smooth trails.
    pub fn blade_at(&self, stage: &Stage, pose: &Pose, pos: Vec3, rot: Quat) -> (Vec3, Vec3) {
        let rig = stage.rig(self.kind);
        let world = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale * self.size), rot, pos);
        self.blade_of(stage, &rig.solve(pose), &world)
    }

    /// Head, mouth, lids and every strand of hair grow around the top of the neck.
    fn swell(&self, rig: &Rig, joints: &mut [Joint]) {
        if (self.head - 1.0).abs() < 1e-3 {
            return;
        }
        let c = self.joint(bone::HEAD);
        let m = Mat4::from_translation(c) * Mat4::from_scale(Vec3::splat(self.head)) * Mat4::from_translation(-c);
        for b in [bone::HEAD, bone::MOUTH, bone::LIDS] {
            warp(&mut joints[b as usize], &m);
        }
        let mut i = bone::COUNT;
        for c in &rig.chains {
            let n = c.pts.len() - 1;
            if c.parent == bone::HEAD {
                joints[i..i + n].iter_mut().for_each(|j| warp(j, &m));
            }
            i += n;
        }
    }
    /// What makes a sheet of paper out of him: everything pressed into the plane he stands in.
    fn pressed(&self) -> Option<Mat4> {
        (self.depth < 0.999).then(|| {
            let (s, r, t) = self.world.to_scale_rotation_translation();
            let at = Mat4::from_rotation_translation(r, t + r * Vec3::NEG_Z * 0.02 * s.x);
            at * Mat4::from_scale(Vec3::new(1.0, 1.0, self.depth)) * at.inverse()
        })
    }

    pub fn draw(&self, stage: &Stage, key: u32, look: &Look, list: &mut DrawList) {
        let rig = stage.rig(self.kind);
        let start = list.joints.len() as u32;
        rig.joints(&self.solved, &self.world, &mut list.joints);
        if !rig.chains.is_empty() {
            self.strings.joints(rig, &self.solved, &self.world, &mut list.joints);
        }
        self.swell(rig, &mut list.joints[start as usize..]);
        let flat = self.pressed();
        if let Some(m) = &flat {
            list.joints[start as usize..].iter_mut().for_each(|j| warp(j, m));
        }
        let center = self.joint(bone::SPINE);
        let radius = 1.9 * rig.scale * self.size * self.head.max(1.0);
        let n = list.joints.len() as u32 - start;
        let (s, m) = (&self.solved, self.felt);
        // A drop at the temple does not stay where it is.
        let drip = if m.sweat > 0.05 { lerp(0.02, 0.98, (list.time * 0.42 + self.seed).fract()) * smoothstep(0.05, 0.25, m.sweat) } else { 0.0 };
        let face = Expression { lids: s.lids, mouth: s.mouth, gaze: self.eyes, brow: m.brow, smile: m.smile, blush: m.blush, glow: m.glow, shrink: m.shrink, teeth: m.teeth, sweat: drip, gloom: m.gloom };
        list.actors.push(Actor { face, ..look.actor(key, stage.mesh(self.kind), (start, n), center, radius) });
        if look.aura.w > 0.02 {
            use bone::*;
            let k = rig.scale * self.size;
            let j = |b: u8| self.joint(b);
            let mid = |a: u8, b: u8| (j(a) + j(b)) * 0.5;
            // What rises from the middle takes turns.
            let mut roots = vec![(j(HEAD), 0.20, 0), (j(HEAD) + Vec3::Y * 0.10 * k, 0.16, 1), (j(NECK), 0.22, 0), (j(CHEST), 0.26, 1), (j(HIPS), 0.26, 0), (j(SPINE), 0.26, 1)];
            for s in 0..2 {
                roots.extend([(j(ARM[s]), 0.19, s), (mid(ARM[s], FORE[s]), 0.17, s), (j(FORE[s]), 0.16, s), (j(HAND[s]), 0.13, s), (mid(THIGH[s], SHIN[s]), 0.20, s), (j(SHIN[s]), 0.18, s), (j(FOOT[s]), 0.15, s)]);
            }
            pour(list, look.aura, key, k, &roots);
        }
        if let Some(g) = self.gear {
            let start = list.joints.len() as u32;
            let m = self.weapon(stage, &self.solved, &self.world);
            list.joints.push(joint(&flat.map_or(m, |f| f * m)));
            list.actors.push(look.actor(key + GEAR_KEY, stage.mesh(Kind::Gear(g)), (start, 1), center, radius + 1.5));
        }
        if let Some(g) = self.mask {
            let start = list.joints.len() as u32;
            let m = self.visor(stage);
            list.joints.push(joint(&flat.map_or(m, |f| f * m)));
            list.actors.push(look.actor(key + 2 * GEAR_KEY, stage.mesh(Kind::Gear(g)), (start, 1), center, radius));
        }
    }
    /// Where the middle of the head is, for whatever is worn on it: modelled for a head of size one.
    pub fn visor(&self, stage: &Stage) -> Mat4 {
        let rig = stage.rig(self.kind);
        let b = bone::HEAD as usize;
        let size = rig.head * self.head;
        self.world * Mat4::from_rotation_translation(self.solved.rot[b], self.solved.pos[b]) * Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, Vec3::new(0.0, 0.117, -0.008) * size)
    }
}

/// Wolves.
#[derive(Clone)]
pub struct Beast {
    /// Which of the wolves.
    pub coat: u8,
    pub size: f32,
    pub stance: Stance,
    from: Stance,
    fade: f32,
    len: f32,
    strings: Strings,
    gait: Gait,
    tail: Solved,
    tilt: f32,
    pub world: Mat4,
}

impl Beast {
    pub fn new(stage: &Stage, coat: u8, size: f32) -> Beast {
        let stance = Stance::default();
        let gait = stage.quad.solve(&stance);
        Beast { coat, size, stance, from: stance, fade: 1.0, len: 1.0, strings: Strings::default(), tail: stage.quad.tail_solved(&gait, 0.0), gait, tilt: 0.0, world: Mat4::IDENTITY }
    }
    pub fn cross(&mut self, len: f32) {
        self.from = self.stance;
        self.fade = 0.0;
        self.len = len.max(1e-3);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn act(&mut self, stage: &Stage, ground: Option<&World>, target: &Stance, pos: Vec3, yaw: f32, wind: Vec3, dt: f32) {
        self.fade = (self.fade + dt / self.len).min(1.0);
        self.stance = self.from.lerp(target, smoothstep(0.0, 1.0, self.fade));
        let d = yaw_dir(yaw) * 0.42 * self.size;
        let want = ground.map_or(0.0, |w| {
            let (a, b) = (w.floor(pos + d + Vec3::Y * 0.3), w.floor(pos - d + Vec3::Y * 0.3));
            (a - b).atan2(0.84 * self.size).clamp(-0.6, 0.6)
        });
        self.tilt = damp(self.tilt, want, 12.0, dt);
        self.world = Mat4::from_scale_rotation_translation(Vec3::splat(self.size), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(self.tilt), pos);
        self.gait = stage.quad.solve(&self.stance);
        self.tail = stage.quad.tail_solved(&self.gait, self.stance.tail);
        self.strings.step(&stage.tail, &self.tail, &self.world, wind, dt.max(1e-4));
    }
    pub fn joint(&self, b: usize) -> Vec3 {
        self.world.transform_point3(self.gait.pos[b])
    }
    /// The left eye, wherever the head is turned.
    pub fn eye(&self) -> Vec3 {
        use beast::paw::HEAD;
        self.world.transform_point3(self.gait.pos[HEAD] + self.gait.rot[HEAD] * Vec3::new(-0.051, 0.043, -0.112))
    }
    pub fn draw(&self, stage: &Stage, key: u32, look: &Look, list: &mut DrawList) {
        let start = list.joints.len() as u32;
        stage.quad.joints(&self.gait, &self.world, &mut list.joints);
        self.strings.joints(&stage.tail, &self.tail, &self.world, &mut list.joints);
        let n = list.joints.len() as u32 - start;
        list.actors.push(look.actor(key, stage.mesh(Kind::Wolf(self.coat)), (start, n), self.joint(beast::paw::SPINE), 1.6 * self.size));
        if look.aura.w > 0.02 {
            use beast::paw::*;
            let j = |b: usize| self.joint(b);
            let mut roots = vec![(j(HEAD), 0.17, 0), (j(NECK), 0.20, 0), (j(CHEST), 0.24, 0), (j(SPINE), 0.24, 0), (j(PELVIS), 0.24, 0)];
            for w in [PELVIS, SPINE, CHEST, NECK, HEAD].windows(2) {
                roots.push(((j(w[0]) + j(w[1])) * 0.5, 0.22, 0));
            }
            roots.extend(LEG.iter().flat_map(|l| [(j(*l), 0.17, 0), (j(*l + 1), 0.14, 0)]));
            pour(list, look.aura, key, self.size, &roots);
        }
    }
}

/// Slimes wobble on two springs.
#[derive(Clone)]
pub struct Blob {
    pub gel: u8,
    pub size: f32,
    pub jelly: Jelly,
    v_squash: f32,
    v_lean: Vec3,
    pub world: Mat4,
}

impl Blob {
    pub fn new(gel: u8, size: f32) -> Blob {
        Blob { gel, size, jelly: Jelly::default(), v_squash: 0.0, v_lean: Vec3::ZERO, world: Mat4::IDENTITY }
    }
    /// How high its top is, for whatever stands on it.
    pub fn tall(&self) -> f32 {
        self.size * self.jelly.squash
    }
    /// A push: positive squash speeds stretch it upwards.
    pub fn kick(&mut self, squash: f32, lean: Vec3) {
        self.v_squash += squash;
        self.v_lean += lean;
    }
    /// `rest` is the height the body settles at, 1 when calm.
    pub fn act(&mut self, rest: f32, blink: f32, mouth: f32, pos: Vec3, yaw: f32, dt: f32) {
        let n = (dt / 0.006).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as i32 {
            self.v_squash += ((rest - self.jelly.squash) * 230.0 - self.v_squash * 9.0) * h;
            // Cardboard gives less than jelly does.
            let (lo, hi) = if self.gel == crate::beast::BOX { (0.66, 1.35) } else { (0.35, 1.8) };
            self.jelly.squash = (self.jelly.squash + self.v_squash * h).clamp(lo, hi);
            self.v_lean += (-self.jelly.lean * 190.0 - self.v_lean * 8.0) * h;
            self.jelly.lean = (self.jelly.lean + self.v_lean * h).clamp_length_max(0.5);
        }
        self.jelly.blink = blink;
        self.jelly.mouth = mouth;
        self.world = Mat4::from_scale_rotation_translation(Vec3::splat(self.size), Quat::from_rotation_y(yaw), pos);
    }
    pub fn draw(&self, stage: &Stage, key: u32, look: &Look, list: &mut DrawList) {
        let start = list.joints.len() as u32;
        self.jelly.joints(&self.world, &mut list.joints);
        let c = self.world.transform_point3(Vec3::Y * 0.3);
        list.actors.push(look.actor(key, stage.mesh(Kind::Slime(self.gel)), (start, Jelly::JOINTS as u32), c, 1.1 * self.size));
        let roots: Vec<(Vec3, f32, usize)> = (0..9).map(|i| { let a = i as f32 * 2.4; (self.world.transform_point3(Vec3::new(a.cos() * 0.34, 0.06 + 0.05 * i as f32, a.sin() * 0.34)), 0.20, 0) }).collect();
        pour(list, look.aura, key, self.size * 0.8, &roots);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::unpack_normal;

    /// One point that is not a number, and a figure is drawn as a fan across the whole screen.
    #[test]
    fn figures_are_sound() {
        let kinds = Stage::parts();
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    while let Some(k) = kinds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let (mesh, _) = Stage::make(*k);
                        assert!(!mesh.idx.is_empty() && mesh.idx.len() % 3 == 0, "{k:?} has no triangles");
                        assert!(mesh.idx.iter().all(|i| (*i as usize) < mesh.verts.len()), "{k:?} points past its corners");
                        for (i, v) in mesh.verts.iter().enumerate() {
                            let p = Vec3::from(v.v.pos);
                            assert!(p.is_finite() && p.length() < 9.0, "{k:?}: corner {i} is at {p}");
                            assert!(Vec2::from(v.v.uv).is_finite(), "{k:?}: corner {i} has no place on its cloth");
                            let n = unpack_normal(v.v.normal).length();
                            assert!((0.9..1.1).contains(&n), "{k:?}: normal {i} is {n} long at {p}");
                            assert_eq!(v.weights.iter().map(|w| *w as u32).sum::<u32>(), 255, "{k:?}: corner {i} hangs loose");
                        }
                        // Their sketches are simpler, and still as big as they are.
                        let size = |idx: &[u32]| {
                            let p = || idx.iter().map(|i| Vec3::from(mesh.verts[*i as usize].v.pos));
                            p().fold(Vec3::MIN, Vec3::max) - p().fold(Vec3::MAX, Vec3::min)
                        };
                        let mut last = mesh.idx.len();
                        for (idx, cube) in mesh.sketch.iter().zip(SKETCH) {
                            assert!(!idx.is_empty() && idx.len() % 3 == 0 && idx.len() <= last, "{k:?}: {} corners in a sketch, {last} before", idx.len());
                            assert!((size(&mesh.idx) - size(idx)).max_element() < cube * 2.0, "{k:?} lost {}", size(&mesh.idx) - size(idx));
                            last = idx.len();
                        }
                    }
                });
            }
        });
    }
}
