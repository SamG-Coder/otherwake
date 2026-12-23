//! The camera: over the shoulder, on a target, or wherever a scene wants it.

use super::Game;
use crate::math::*;
use crate::scene::View;
use crate::world::in_crypt;
use glam::{Quat, Vec3, Vec4};

/// Where a scene puts the camera.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub eye: Vec3,
    pub look: Vec3,
    pub fov: f32,
    /// Seconds to get there; 0 cuts, and less than that cuts on the way out as well.
    pub ease: f32,
}

pub struct Cam {
    pub yaw: f32,
    /// Positive looks up.
    pub pitch: f32,
    pub dist: f32,
    now: f32,
    focus: Vec3,
    fov: f32,
    pub view: View,
    /// Jumped this frame.
    pub cut: bool,
    scene: Option<Stand>,
    /// Which shot of a conversation this is.
    take: u32,
    /// See [`crate::scene::Env::lens`].
    pub lens: Vec4,
    from: View,
    mix: f32,
    len: f32,
    /// Seconds since the player last turned the view.
    pub still: f32,
    /// A fight is on, 0 to 1, and how long ago the last enemy was near.
    fight: f32,
    calm: f32,
    /// How much further back than the player wants it.
    room: f32,
    /// Over which shoulder: 1 the right one, -1 the left one.
    side: f32,
    /// The middle of the picture moves towards the enemies.
    lean: Vec3,
    /// A camera of its own, for pictures and films. See `film.rs`.
    pub film: Option<Stand>,
    /// What the player likes: how wide the view is, and how much of every shake arrives.
    pub wide: f32,
    pub sway: f32,
}

impl Cam {
    pub fn new(focus: Vec3, yaw: f32) -> Cam {
        Cam {
            yaw,
            pitch: -0.14,
            dist: 4.3,
            now: 4.3,
            focus,
            fov: 1.0,
            view: View { pos: focus - yaw_dir(yaw) * 4.3 + Vec3::Y, rot: Quat::from_rotation_y(yaw), fov: 1.0 },
            cut: true,
            scene: None,
            take: 0,
            lens: Vec4::ZERO,
            from: View::default(),
            mix: 1.0,
            len: 1.0,
            still: 9.0,
            fight: 0.0,
            calm: 99.0,
            room: 0.0,
            side: 1.0,
            lean: Vec3::ZERO,
            film: None,
            wide: 1.0,
            sway: 1.0,
        }
    }
    /// How far something at `p` with radius `r` should fade because it stands before the lens.
    /// Scenes are framed on purpose, so nothing fades there.
    pub fn veil(&self, p: Vec3, r: f32) -> f32 {
        if self.scene.is_some() {
            return 0.0;
        }
        0.9 * smoothstep(1.15, 0.45, p.distance(self.view.pos) - r)
    }
    /// How far a friend at `p` with radius `r` should fade: when close to the lens, or when standing
    /// between it and something at `to` with radius `size`.
    pub fn aside(&self, p: Vec3, r: f32, to: Vec3, size: f32) -> f32 {
        if self.scene.is_some() {
            return 0.0;
        }
        let eye = self.view.pos;
        let line = to - eye;
        let len = line.length().max(0.1);
        let along = ((p - eye).dot(line) / len).clamp(0.0, len);
        let gap = p.distance(eye + line * (along / len)) - r;
        let between = smoothstep(0.25, -0.30, gap) * smoothstep(0.2, 0.8, len - along - size);
        (0.92 * smoothstep(2.0, 0.6, p.distance(eye) - r)).max(0.72 * between)
    }
    /// Straight behind someone, without gliding there.
    pub fn jump(&mut self, pos: Vec3, yaw: f32) {
        self.yaw = yaw;
        self.pitch = -0.14;
        self.focus = pos + Vec3::Y * 1.5;
        self.now = self.dist;
        self.cut = true;
        self.mix = 1.0;
        self.scene = None;
        (self.fight, self.calm, self.room, self.side, self.lean) = (0.0, 99.0, 0.0, 1.0, Vec3::ZERO);
    }
    /// How much of whatever stands before the hero thins out.
    pub fn window(&self) -> f32 {
        if self.scene.is_some() { 0.0 } else { smoothstep(0.6, 1.0, self.mix) }
    }
}

impl Game {
    /// Moves the view. Runs on real time, whatever the world is doing.
    pub fn camera(&mut self, dt: f32) {
        let want = self.cam.film.or_else(|| self.stand());
        let lens = self.lens(want.as_ref());
        let turn = self.input.look;
        let target = self.hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id));
        let big = target.map_or(0.0, |f| f.radius());
        let tall = target.map_or(0.0, |f| f.height());
        let at = target.map(|f| f.pos + Vec3::Y * (f.lift * 0.5 + f.height() * 0.55));
        // Who is after him. Whoever is about to strike belongs in the picture.
        let me = self.hero.pos;
        let near: Vec<(Vec3, bool)> = if self.quiet() {
            vec![]
        } else {
            self.foes.iter().filter(|f| f.after_hero() && f.pos.distance(me) < if f.info().boss { 20.0 } else { 12.0 }).map(|f| (f.pos, f.current().is_some())).collect()
        };
        let first = near.iter().min_by(|a, b| a.0.distance(me).total_cmp(&b.0.distance(me))).copied();
        let threat = near.iter().filter(|f| f.1).min_by(|a, b| a.0.distance(me).total_cmp(&b.0.distance(me))).copied();
        let wide = ((self.cam.view.fov * 0.5).tan() * self.aspect).atan();
        let dodge = self.hero.act == super::hero::Act::Dodge;
        let c = &mut self.cam;
        if want.is_none() {
            c.calm = if near.is_empty() { c.calm + dt } else { 0.0 };
            let on = c.calm < 2.5;
            let rate = if on { 2.5 } else { 1.3 };
            c.fight = damp(c.fight, on as u8 as f32, rate, dt);
            // On a target the view is good as it is.
            let far = if !on || target.is_some() { 0.0 } else { (if near.len() > 2 { 6.4 } else { 5.6 } - c.dist).max(0.0) };
            c.room = damp(c.room, far, rate * 0.8, dt);
            let to = if near.is_empty() || target.is_some() { Vec3::ZERO } else { flat(near.iter().map(|f| f.0 - me).sum::<Vec3>() / near.len() as f32) * 0.22 };
            c.lean = c.lean.lerp(to.clamp_length_max(1.0), 1.0 - (-2.0 * dt).exp());
            // Over the shoulder on their side, so that he does not hide them.
            let r = Quat::from_rotation_y(c.yaw) * Vec3::X;
            let x = first.map_or(1.0, |f| flat(f.0 - me).normalize_or_zero().dot(r));
            if first.is_none() || x.abs() > 0.22 {
                c.side = damp(c.side, if x < 0.0 { -1.0 } else { 1.0 }, 2.2, dt);
            }
            if target.is_none() && on {
                if c.still > 1.0 {
                    c.pitch = damp(c.pitch, c.pitch.min(-0.25), 1.3 * c.fight, dt);
                }
                if let (Some(f), true) = (threat, c.still > 0.5) {
                    let off = wrap_angle(dir_yaw(flat(f.0 - c.view.pos)) - c.yaw);
                    let over = off.abs() - wide * 0.8;
                    if over > 0.0 {
                        c.yaw = wrap_angle(c.yaw + off.signum() * (0.9 * dt).min(over));
                    }
                }
                // Somebody right behind him, as seen from here: a step to the side.
                if let (Some(f), true) = (first, c.still > 0.5) {
                    let (a, b) = (flat(f.0 - c.view.pos), flat(me - c.view.pos));
                    let sep = wrap_angle(dir_yaw(a) - dir_yaw(b));
                    let gap = a.length() - b.length();
                    if sep.abs() < 0.15 && gap > 0.3 && gap < 5.0 {
                        let way = if sep.abs() > 0.02 { -sep.signum() } else { c.side.signum() };
                        c.yaw = wrap_angle(c.yaw + way * 1.1 * (1.0 - sep.abs() / 0.15) * c.fight * dt);
                    }
                }
            }
            c.yaw = wrap_angle(c.yaw - turn.x);
            c.pitch = (c.pitch - turn.y).clamp(-1.25, 0.95);
            c.dist = (c.dist * (1.0 + 0.10 * self.input.zoom)).clamp(2.2, 9.0);
        }
        c.still = if turn.length_squared() > 1e-8 { 0.0 } else { c.still + dt };
        // Follow the hero, softly in height so that steps do not shake the view.
        let low = matches!(self.hero.act, super::hero::Act::Down | super::hero::Act::Dead);
        // Somebody half as tall is looked at from half as high, and from nearer by.
        let short = if self.story.past.is_some() { 1.0 } else { self.hero.body.size.min(1.0) };
        let goal = me + Vec3::Y * if low { 0.9 } else { 1.52 } * lerp(short, 1.0, 0.15);
        let goal = goal + c.lean * self.world.clear(goal, goal + c.lean, 0.3);
        let d = goal - c.focus;
        if d.length() > 9.0 {
            c.focus = goal;
            c.cut = true;
        } else {
            // He gets a little ahead of it, so that speed can be felt, but not far.
            let k = 1.0 - (-(9.0 + 17.0 * smoothstep(0.35, 1.2, flat(d).length())) * dt).exp();
            c.focus += Vec3::new(d.x * k, d.y * (1.0 - (-9.0 * dt).exp()), d.z * k);
        }
        if let Some(p) = at {
            let d = p - c.focus;
            let near = flat(d).length();
            let hold = if c.still < 0.5 { 1.0 } else { 6.0 };
            // A little from one side: straight behind, the hero would hide what there is to see.
            let len = c.dist + big * 1.1;
            let aside = (0.13 * (len + near) / near.max(0.5)).min(0.46) * lerp(1.0, 0.55, smoothstep(2.4, 3.6, tall));
            c.yaw = damp_angle(c.yaw, dir_yaw(d) + aside, hold, dt);
            let tilt = (d.y.atan2(near.max(1.5)) * 0.55 - 0.18).clamp(-0.55, 0.32);
            c.pitch = damp(c.pitch, tilt, hold * 0.7, dt);
        }
        let rot = Quat::from_rotation_y(c.yaw) * Quat::from_rotation_x(c.pitch);
        let right = rot * Vec3::X;
        let dir = rot * Vec3::NEG_Z;
        let shoulder = lerp(lerp(0.52, 0.25, smoothstep(4.0, 9.0, c.dist)), 0.75, if target.is_some() { 0.0 } else { c.fight }) * c.side;
        let side = right * shoulder * self.world.clear(c.focus, c.focus + right * shoulder, 0.2);
        let pivot = c.focus + side;
        let len = c.dist * lerp(short, 1.0, 0.45) + c.room + big * 1.1 + if self.hero.sprint { 0.35 } else { 0.0 };
        let mut back = -dir * len;
        if in_crypt(pivot) {
            // Keep the head under the vault.
            let top = self.world.floor(pivot) + if self.hall() { 6.7 } else { 4.2 };
            if pivot.y + back.y > top {
                back.y = top - pivot.y;
            }
        }
        let free = len * self.world.arm(pivot, pivot + back, 0.24).max(0.12);
        let c = &mut self.cam;
        // In fast, but not in a jump, and out slowly.
        c.now = if free < c.now { damp(c.now, free, 24.0, dt) } else { damp(c.now, free, 4.0, dt) };
        let mut eye = pivot + back.normalize_or(-dir) * c.now;
        // With a wall right behind, look down over the shoulder rather than into the neck.
        let tight = smoothstep(2.4, 0.9, c.now);
        eye.y += 0.50 * tight;
        let rot = rot * Quat::from_rotation_x(-0.16 * tight);
        let ground = self.world.floor(eye).max(if in_crypt(eye) { -99.0 } else { 0.0 });
        eye.y = eye.y.max(ground + 0.28);
        let fov = if self.hero.thinking {
            0.90
        } else if self.hero.sprint && self.hero.speed > 7.0 {
            1.10
        } else {
            lerp(1.0, 1.05, c.fight)
        } + 0.10 * tight + if dodge { 0.06 } else { 0.0 };
        c.fov = damp(c.fov, fov, if dodge { 14.0 } else { 5.0 }, dt);
        let play = View { pos: eye, rot, fov: 2.0 * ((c.fov * 0.5).tan() * c.wide).atan() };
        // Into and out of scenes, and from shot to shot.
        let take = self.talk.as_ref().map_or(0, |t| t.cuts);
        let next = want.is_some() && take != c.take;
        c.take = take;
        let changed = next || match (&want, &c.scene) {
            (Some(a), Some(b)) => a.eye.distance(b.eye) > 1.2 || a.look.distance(b.look) > 2.5,
            (None, None) => false,
            _ => true,
        };
        if changed {
            c.from = c.view;
            c.mix = 0.0;
            let away = c.scene.is_some_and(|s| s.ease < 0.0);
            c.len = if away { 0.0 } else { want.map_or(0.9, |s| s.ease) };
            if c.len <= 0.0 {
                c.mix = 1.0;
                c.cut = true;
            }
        }
        c.scene = want;
        let to = want.map_or(play, |s| View { pos: s.eye, rot: look_rot(s.look - s.eye, Vec3::Y), fov: s.fov });
        c.mix = (c.mix + dt / c.len.max(1e-3)).min(1.0);
        let k = smoothstep(0.0, 1.0, c.mix);
        c.view = if k >= 1.0 { to } else { View { pos: c.from.pos.lerp(to.pos, k), rot: c.from.rot.slerp(to.rot, k), fov: lerp(c.from.fov, to.fov, k) } };
        c.lens = if c.cut || c.lens.y < 1e-4 {
            lens
        } else if lens.y <= 0.0 {
            // On the way back into the game the world comes back into focus.
            Vec4::new(c.lens.x, damp(c.lens.y, 0.0, 7.0, dt), c.lens.z, lens.w)
        } else {
            c.lens.lerp(lens, 1.0 - (-9.0 * dt).exp()).with_w(lens.w)
        };
        // Shake.
        let s = self.fx.shake.min(1.0) * c.sway;
        if s > 0.001 {
            let t = self.real * 23.0;
            let n = |k: u32| noise2(t, k as f32 * 7.7, 90 + k);
            let a = s * s * 0.055 + s * 0.006;
            c.view.rot *= Quat::from_euler(glam::EulerRot::XYZ, n(1) * a, n(2) * a, n(3) * a * 1.3);
            c.view.pos += Vec3::new(n(4), n(5), n(6)) * a * 1.2;
        }
    }

    /// Position on screen: x and y from -1 to 1 and the distance; `None` behind the camera.
    pub fn project(&self, p: Vec3) -> Option<(f32, f32, f32)> {
        let v = &self.cam.view;
        let q = v.rot.inverse() * (p - v.pos);
        if q.z > -0.15 {
            return None;
        }
        let f = 1.0 / (v.fov * 0.5).tan();
        Some((q.x * f / self.aspect / -q.z, q.y * f / -q.z, -q.z))
    }
}
