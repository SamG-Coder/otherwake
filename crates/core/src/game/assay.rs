//! The stone on the porch of the guild. It reads what somebody is worth, one at a time.

use super::cam::Stand;
use super::hero::Act;
use super::story::Beat;
use super::Game;
use crate::anim::Move;
use crate::fx::{EMBER, SYSTEM};
use crate::market::{BALL, DIAL, LEAN};
use crate::math::*;
use crate::scene::{part, DrawList, Inst, Light, Particle};
use glam::{Quat, Vec3};

/// How long it takes, when each of the two readings begins, and when the stone has had enough.
pub const ASSAY: f32 = 5.0;
const FIRST: f32 = 1.2;
const SECOND: f32 = 2.6;
const SNAP: f32 = 4.2;
/// The angle of the letter E. The S is as far on the other side, and four more are between them.
const E: f32 = 75.0;

/// Where the needle points, as an angle from straight up, positive to the left.
fn needle(t: f32) -> f32 {
    // Up to the E, and there it trembles.
    let wake = (t - FIRST).max(0.0);
    let one = lerp(E + 17.0, E, 1.0 - (-7.0 * wake).exp() * (wake * 13.0).cos());
    // Then somebody else is on it too.
    let k = saturate((t - SECOND) / (SNAP - SECOND));
    let swing = (k * TAU * (1.1 + 3.4 * k)).cos();
    let two = swing * (E + 14.0 * k);
    let on = lerp(one + 1.2 * (t * 41.0).sin() * smoothstep(FIRST + 0.4, FIRST + 0.7, t), two, smoothstep(0.0, 0.06, k)).to_radians();
    let after = t - SNAP;
    if after <= 0.0 {
        return on;
    }
    // It hangs from its pin and swings itself out.
    -PI + (needle(SNAP) + PI) * (-3.0 * after).exp() * (after * 11.0).cos()
}

impl Game {
    /// Has it been broken in some earlier hour?
    fn assayed(&self) -> bool {
        self.story.assay <= 0.0 && (self.story.has("assayed") || self.story.beat > Beat::Guild)
    }

    /// A hand on the stone.
    pub fn begin_assay(&mut self) {
        let s = self.world.spot("assayer");
        self.story.flags.remove("assayed");
        self.story.assay = 1e-3;
        // Beside the dial, so that everybody can see it.
        let p = s.pos - yaw_dir(s.yaw) * 0.47 + yaw_dir(s.yaw - PI * 0.5) * 0.44;
        let ball = s.pos + Quat::from_rotation_y(s.yaw) * BALL;
        self.hero.place(Vec3::new(p.x, self.world.floor(p + Vec3::Y), p.z), dir_yaw(flat(ball - p)) - 0.24);
        self.hero.go(Act::Do(Move::Touch), 0.0);
        self.hero.armed = 0.0;
        self.fx.ui("assay");
        let p = self.hero.pos;
        if let Some(t) = &mut self.talk {
            t.wait = ASSAY;
            if let Some(f) = t.with.map(|i| &mut self.folk[i]) {
                f.turn_to = Some(p);
            }
        }
    }

    pub fn step_assay(&mut self, real: f32) {
        let before = self.story.assay;
        if before <= 0.0 {
            return;
        }
        let t = before + real;
        self.story.assay = t;
        let s = self.world.spot("assayer");
        let ball = s.pos + Quat::from_rotation_y(s.yaw) * BALL;
        if before < 0.01 {
            // He has only just got here, and so has his scarf.
            self.hero.body.settle(&self.stage);
        }
        if before < SNAP && t >= SNAP {
            self.fx.sound("ward_break", ball, 1.0);
            self.fx.sound("impact", ball, 0.4);
            self.fx.star(ball, Vec3::new(5.0, 4.6, 4.2), 0.55, 0.12);
            for c in [SYSTEM, EMBER] {
                self.fx.chips(ball, c, 14, 2.6, 0.022);
                self.fx.sparks(ball, Vec3::Y, c, 10, 3.2);
            }
            self.fx.shards(ball, Vec3::new(0.75, 0.90, 1.05), 16, 2.4, 0.05);
            self.fx.dust(ball, Vec3::new(0.62, 0.64, 0.70), 5, 0.12, 0.5);
            self.fx.jolt(0.35);
        }
        if t >= ASSAY || self.talk.is_none() {
            self.story.assay = 0.0;
            self.story.set("assayed");
            if matches!(self.hero.act, Act::Do(Move::Touch)) {
                self.hero.go(Act::Free, 0.0);
            }
            if let Some(f) = self.talk.as_ref().and_then(|t| t.with).map(|i| &self.folk[i]) {
                self.hero.yaw = dir_yaw(flat(f.pos - self.hero.pos));
            }
        }
    }

    /// First the three of them, then past his left shoulder at the dial.
    pub fn assay_stand(&self) -> Option<Stand> {
        let t = self.story.assay;
        if t <= 0.0 {
            return None;
        }
        let s = self.world.spot("assayer");
        let (ahead, right) = (yaw_dir(s.yaw), yaw_dir(s.yaw - PI * 0.5));
        let near = smoothstep(FIRST, SNAP, t);
        let close = s.pos - ahead * lerp(1.16, 1.00, near) - right * lerp(0.34, 0.26, near) + Vec3::Y * lerp(1.68, 1.60, near);
        let wide = s.pos - ahead * 3.3 - right * 1.15 + Vec3::Y * 2.15;
        let k = smoothstep(0.55, 1.25, t);
        Some(Stand { eye: wide.lerp(close, k), look: s.pos + Vec3::Y * lerp(0.98, 1.12, k) + right * lerp(-0.42, 0.08, k), fov: lerp(0.74, lerp(0.62, 0.56, near), k), ease: 0.0 })
    }

    pub fn draw_assayer(&self, list: &mut DrawList) {
        let s = self.world.spot("assayer");
        let eye = list.view.pos;
        if s.pos.distance(eye) > 150.0 {
            return;
        }
        let t = self.story.assay;
        let over = self.assayed();
        let broken = over || t >= SNAP;
        let [whole, rest, hand, note] = self.world.movers.assayer;
        list.props.push((if broken { rest } else { whole }, Inst::new(s.pos, s.yaw, 1.0)));
        let q = Quat::from_rotation_y(s.yaw);
        let lean = q * Quat::from_rotation_x(-LEAN);
        let a = if over { -PI + 0.05 } else { needle(t) };
        list.props.push((hand, Inst::posed(s.pos + q * DIAL + lean * Vec3::Z * 0.024, lean * Quat::from_rotation_z(a), 1.0)));
        if over {
            list.props.push((note, Inst::new(s.pos, s.yaw, 1.0)));
        }
        if broken || s.pos.distance(eye) > 45.0 {
            return;
        }
        // One light in it, and then two.
        let ball = s.pos + q * BALL;
        let one = 0.16 + 0.03 * (self.time * 1.7).sin() + 0.75 * smoothstep(FIRST - 0.4, FIRST + 0.2, t);
        let two = smoothstep(SECOND, SECOND + 0.5, t);
        let beat = 0.5 + 0.5 * (t * lerp(9.0, 26.0, two)).sin();
        let blue = SYSTEM * one * lerp(1.0, 0.35 + 0.65 * beat, two);
        let ember = EMBER * two * lerp(1.0, 0.35, beat);
        let front = ball + (eye - ball).normalize_or(Vec3::Y) * 0.15;
        let mut glow = |pos: Vec3, c: Vec3, size: f32| list.particles.push(Particle { pos: pos.into(), size, color: c.into(), kind: part::GLOW, ..Default::default() });
        glow(ball, blue * 0.55, 0.34);
        glow(ball, ember * 0.55, 0.40);
        glow(front, blue * 0.30, 0.15);
        glow(front, ember * 0.62, 0.16);
        list.lights.push(Light { size: 0.10, ..Light::new(ball, 2.4, (blue + ember) * 1.1) });
    }
}

#[cfg(test)]
mod tests {
    use super::super::bout::real_world;
    use super::super::input::Input;
    use super::*;

    #[test]
    fn the_needle_finds_an_e_and_then_everything() {
        let letter = |t: f32| (E - needle(t).to_degrees()) / 30.0;
        assert!((letter(2.4)).abs() < 0.12, "first an E, not {}", letter(2.4));
        let seen: Vec<f32> = (0..200).map(|i| letter(SECOND + (SNAP - SECOND) * i as f32 / 200.0)).collect();
        assert!(seen.iter().cloned().fold(f32::MIN, f32::max) > 5.0, "never got as far as the S");
        // No jumps, except that it gets quicker and quicker.
        for i in 0..500 {
            let (a, b) = (needle(i as f32 * 0.01), needle((i + 1) as f32 * 0.01));
            assert!((a - b).abs() < 0.75, "{} jumps from {a} to {b}", i as f32 * 0.01);
        }
        assert!((needle(9.0) + PI).abs() < 0.01, "it hangs");
    }

    #[test]
    fn it_only_measures_once() {
        let mut g = real_world();
        g.story.beat = Beat::Guild;
        assert!(!g.assayed());
        let i = g.folk.iter().position(|f| f.key() == "maren").unwrap();
        g.hero.pos = g.folk[i].pos + yaw_dir(g.folk[i].yaw) * 1.7;
        g.begin_talk("maren_rank", Some(i));
        for _ in 0..60 * 30 {
            g.talk_next();
            g.update(1.0 / 60.0, Input::default());
            if g.story.assay > 0.0 {
                break;
            }
        }
        assert!(g.story.assay > 0.0 && g.assay_stand().is_some());
        for _ in 0..60 * 6 {
            g.update(1.0 / 60.0, Input::default());
        }
        assert!(g.assayed() && g.assay_stand().is_none());
        assert!(g.talk.is_some(), "Maren has something to say about it");
        let near = flat(g.hero.pos - g.folk[i].pos).length();
        assert!((0.8..3.0).contains(&near), "he stands {near} m from her");
        g.story.beat = Beat::Free;
        g.story.flags.clear();
        assert!(g.assayed(), "in an old life too");
    }
}
