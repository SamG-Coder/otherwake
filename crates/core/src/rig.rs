//! The humanoid skeleton. A pose says where hands and feet should be and how the
//! torso bends; inverse kinematics fills in the rest.
//!
//! Model space: feet at the origin, facing -Z, +X on the character's right.

use crate::math::*;
use crate::scene::{joint, Joint};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec3};

pub mod bone {
    pub const HIPS: u8 = 0;
    pub const SPINE: u8 = 1;
    pub const CHEST: u8 = 2;
    pub const NECK: u8 = 3;
    pub const HEAD: u8 = 4;
    pub const MOUTH: u8 = 5;
    pub const LIDS: u8 = 6;
    pub const CLAV: [u8; 2] = [7, 11];
    pub const ARM: [u8; 2] = [8, 12];
    pub const FORE: [u8; 2] = [9, 13];
    pub const HAND: [u8; 2] = [10, 14];
    pub const THIGH: [u8; 2] = [15, 19];
    pub const SHIN: [u8; 2] = [16, 20];
    pub const FOOT: [u8; 2] = [17, 21];
    pub const TOE: [u8; 2] = [18, 22];
    pub const COUNT: usize = 23;
}
use bone::*;

/// Index of the left and right side in every pair.
pub const L: usize = 0;
pub const R: usize = 1;
pub const SIDE: [f32; 2] = [-1.0, 1.0];

/// Hanging cloth, hair or a tail: a string of points held at the first one.
#[derive(Clone, Debug)]
pub struct Chain {
    pub parent: u8,
    pub pts: Vec<Vec3>,
    /// Pull back towards the rest shape, per second.
    pub stiff: f32,
    pub drag: f32,
    pub gravity: f32,
    pub wind: f32,
    pub keep: Keep,
    /// How far it swings away from its rest shape at most, in radians.
    pub swing: f32,
    /// The string next to it in the same cloth.
    pub next: Option<usize>,
}

/// What a string stays off, and by how much more than it must.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Keep {
    Nothing,
    /// The legs and the back, like a skirt that hangs around both: more for an outer layer.
    Legs(f32),
    /// Head, neck and back, like a scarf.
    Back(f32),
}

/// Body proportions, relative to an athletic adult 1.78 m tall.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub leg: f32,
    pub torso: f32,
    pub arm: f32,
    pub shoulders: f32,
    pub hips: f32,
    pub head: f32,
    /// How much lower the head sits, in head sizes: short faces would leave a long neck.
    pub low: f32,
    pub bulk: f32,
    /// Uniform scale applied last.
    pub scale: f32,
}

impl Default for Build {
    fn default() -> Self {
        Build { leg: 1.0, torso: 1.0, arm: 1.0, shoulders: 1.0, hips: 1.0, head: 1.0, low: 0.0, bulk: 1.0, scale: 1.0 }
    }
}

#[derive(Clone, Debug)]
pub struct Rig {
    pub rest: [Vec3; COUNT],
    pub chains: Vec<Chain>,
    pub scale: f32,
    pub head: f32,
    /// How stout: cloth keeps this far from the legs.
    pub bulk: f32,
}

impl Rig {
    pub fn new(b: &Build) -> Rig {
        let v = Vec3::new;
        let mut p = [Vec3::ZERO; COUNT];
        let ankle = 0.088;
        let hip = ankle + (0.925 - ankle) * b.leg;
        let up = |y: f32| hip + (y - 0.925) * b.torso;
        p[HIPS as usize] = v(0.0, up(0.955), 0.0);
        p[SPINE as usize] = v(0.0, up(1.06), 0.008);
        p[CHEST as usize] = v(0.0, up(1.225), 0.012);
        p[NECK as usize] = v(0.0, up(1.478), 0.022);
        let head = up(1.478) + 0.035 * b.head.sqrt() * b.torso.min(1.0) - b.low * b.head;
        p[HEAD as usize] = v(0.0, head, 0.008);
        p[MOUTH as usize] = v(0.0, head + 0.044 * b.head, -0.082 * b.head);
        p[LIDS as usize] = v(0.0, head + 0.1165 * b.head, -0.07 * b.head);
        for s in 0..2 {
            let x = SIDE[s];
            let sh = 0.172 * b.shoulders;
            let d = v(x * 0.669, -0.743, 0.0);
            p[CLAV[s] as usize] = v(x * 0.025, up(1.435), 0.0);
            let a = v(x * sh, up(1.425) - 0.014, 0.015);
            p[ARM[s] as usize] = a;
            p[FORE[s] as usize] = a + d * 0.275 * b.arm;
            p[HAND[s] as usize] = a + d * 0.53 * b.arm - v(0.0, 0.0, 0.012);
            let hx = 0.088 * b.hips;
            p[THIGH[s] as usize] = v(x * hx, hip, 0.0);
            p[SHIN[s] as usize] = v(x * (hx + 0.004), ankle + (0.50 - ankle) * b.leg, -0.004);
            p[FOOT[s] as usize] = v(x * (hx + 0.006), ankle, 0.018);
            p[TOE[s] as usize] = v(x * (hx + 0.012), 0.028, -0.125);
        }
        Rig { rest: p, chains: vec![], scale: b.scale, head: b.head, bulk: b.bulk }
    }

    pub fn arm_len(&self) -> f32 {
        self.rest[ARM[R] as usize].distance(self.rest[FORE[R] as usize]) + self.rest[FORE[R] as usize].distance(self.rest[HAND[R] as usize])
    }
    pub fn leg_len(&self) -> f32 {
        self.rest[THIGH[R] as usize].distance(self.rest[SHIN[R] as usize]) + self.rest[SHIN[R] as usize].distance(self.rest[FOOT[R] as usize])
    }
    /// Joints including chains.
    pub fn joint_count(&self) -> usize {
        COUNT + self.chains.iter().map(|c| c.pts.len() - 1).sum::<usize>()
    }
    /// First joint of chain `i`.
    pub fn chain_base(&self, i: usize) -> u8 {
        (COUNT + self.chains[..i].iter().map(|c| c.pts.len() - 1).sum::<usize>()) as u8
    }
}

/// Everything is a plain number, so poses blend with a lerp.
/// Lengths are in arm or leg lengths, so one pose fits every build.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Pose {
    /// Hip offset from standing, in leg lengths.
    pub hips: Vec3,
    /// Hip rotation: forward pitch, left yaw, roll.
    pub lean: Vec3,
    /// Extra bend spread over spine and chest.
    pub torso: Vec3,
    /// Head relative to the chest.
    pub head: Vec3,
    /// Hands from the shoulders, in chest space and arm lengths.
    pub hand: [Vec3; 2],
    /// Where the thumb side points: the blade, for a hand that holds one.
    pub aim: [Vec3; 2],
    pub elbow: [Vec3; 2],
    /// Ankles relative to the ground under the body, in leg lengths.
    pub foot: [Vec3; 2],
    /// Heel lift (pitch), outward yaw, toe bend.
    pub sole: [Vec3; 2],
    pub mouth: f32,
    /// 0 open, 1 closed.
    pub lids: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Pose::stand()
    }
}

const FLOATS: usize = std::mem::size_of::<Pose>() / 4;
/// Pose floats that belong to the legs and hips.
const LOWER: [std::ops::Range<usize>; 2] = [0..6, 30..42];

impl Pose {
    pub fn stand() -> Pose {
        let v = Vec3::new;
        Pose {
            hips: v(0.0, -0.005, 0.0),
            lean: Vec3::ZERO,
            torso: v(-0.02, 0.0, 0.0),
            head: v(0.04, 0.0, 0.0),
            hand: [v(-0.15, -0.965, -0.10), v(0.15, -0.965, -0.10)],
            aim: [v(0.25, -0.25, -0.95), v(-0.25, -0.25, -0.95)],
            elbow: [v(-0.24, 0.0, 1.0), v(0.24, 0.0, 1.0)],
            foot: [v(-0.125, 0.105, 0.03), v(0.125, 0.105, 0.0)],
            sole: [v(0.0, 0.16, 0.0), v(0.0, 0.16, 0.0)],
            mouth: 0.0,
            lids: 0.0,
        }
    }

    pub fn lerp(&self, o: &Pose, t: f32) -> Pose {
        let (a, b): (&[f32; FLOATS], &[f32; FLOATS]) = (bytemuck::cast_ref(self), bytemuck::cast_ref(o));
        let mut r = [0.0f32; FLOATS];
        for i in 0..FLOATS {
            r[i] = a[i] + (b[i] - a[i]) * t;
        }
        bytemuck::cast(r)
    }

    /// Different blend for the upper and the lower body.
    pub fn split(&self, o: &Pose, upper: f32, lower: f32) -> Pose {
        let (a, b): (&[f32; FLOATS], &[f32; FLOATS]) = (bytemuck::cast_ref(self), bytemuck::cast_ref(o));
        let mut r = [0.0f32; FLOATS];
        for i in 0..FLOATS {
            let t = if LOWER.iter().any(|l| l.contains(&i)) { lower } else { upper };
            r[i] = a[i] + (b[i] - a[i]) * t;
        }
        bytemuck::cast(r)
    }

    /// Adds `k` times the difference between two poses.
    pub fn add(&self, a: &Pose, b: &Pose, k: f32) -> Pose {
        let (s, a, b): (&[f32; FLOATS], &[f32; FLOATS], &[f32; FLOATS]) = (bytemuck::cast_ref(self), bytemuck::cast_ref(a), bytemuck::cast_ref(b));
        let mut r = [0.0f32; FLOATS];
        for i in 0..FLOATS {
            r[i] = s[i] + (b[i] - a[i]) * k;
        }
        bytemuck::cast(r)
    }

    pub fn mirrored(&self) -> Pose {
        let m = |p: Vec3| Vec3::new(-p.x, p.y, p.z);
        let e = |p: Vec3| Vec3::new(p.x, -p.y, -p.z);
        Pose {
            hips: m(self.hips),
            lean: e(self.lean),
            torso: e(self.torso),
            head: e(self.head),
            hand: [m(self.hand[1]), m(self.hand[0])],
            aim: [m(self.aim[1]), m(self.aim[0])],
            elbow: [m(self.elbow[1]), m(self.elbow[0])],
            foot: [m(self.foot[1]), m(self.foot[0])],
            sole: [self.sole[1], self.sole[0]],
            ..*self
        }
    }
}

/// Forward pitch, left yaw, roll.
pub fn bend(v: Vec3) -> Quat {
    Quat::from_rotation_y(v.y) * Quat::from_rotation_x(-v.x) * Quat::from_rotation_z(v.z)
}

fn basis(dir: Vec3, pole: Vec3) -> Mat3 {
    let y = dir.normalize_or(Vec3::Y);
    let mut z = pole - y * pole.dot(y);
    if z.length_squared() < 1e-6 {
        z = y.any_orthogonal_vector();
    }
    let z = z.normalize();
    Mat3::from_cols(y.cross(z), y, z)
}

/// Rotation that takes one direction-and-pole pair to another.
pub fn turn(d0: Vec3, p0: Vec3, d: Vec3, p: Vec3) -> Quat {
    Quat::from_mat3(&(basis(d, p) * basis(d0, p0).transpose())).normalize()
}

/// Middle joint and reachable end of a two-bone limb.
fn two_bone(root: Vec3, target: Vec3, l1: f32, l2: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = target - root;
    let len = d.length().clamp((l1 - l2).abs() + 0.01, (l1 + l2) * 0.9985);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let c = ((l1 * l1 + len * len - l2 * l2) / (2.0 * l1 * len)).clamp(-1.0, 1.0);
    let mut side = pole - dir * pole.dot(dir);
    if side.length_squared() < 1e-6 {
        side = dir.any_orthogonal_vector();
    }
    let mid = root + (dir * c + side.normalize() * (1.0 - c * c).sqrt()) * l1;
    (mid, root + dir * len)
}

/// Joint positions and rotations in model space.
#[derive(Clone, Copy)]
pub struct Solved {
    pub pos: [Vec3; COUNT],
    pub rot: [Quat; COUNT],
    pub mouth: f32,
    pub lids: f32,
}

impl Rig {
    pub fn solve(&self, p: &Pose) -> Solved {
        let r = &self.rest;
        let mut pos = *r;
        let mut rot = [Quat::IDENTITY; COUNT];
        let i = |b: u8| b as usize;
        let leg = self.leg_len();
        let arm = self.arm_len();

        // ---- Trunk.
        pos[i(HIPS)] = r[i(HIPS)] + p.hips * leg;
        rot[i(HIPS)] = bend(p.lean);
        let child = |pos: &mut [Vec3; COUNT], rot: &mut [Quat; COUNT], c: u8, parent: u8, q: Quat| {
            pos[i(c)] = pos[i(parent)] + rot[i(parent)] * (r[i(c)] - r[i(parent)]);
            rot[i(c)] = rot[i(parent)] * q;
        };
        child(&mut pos, &mut rot, SPINE, HIPS, bend(p.torso * 0.45));
        child(&mut pos, &mut rot, CHEST, SPINE, bend(p.torso * 0.55));
        child(&mut pos, &mut rot, NECK, CHEST, bend(p.head * 0.4));
        child(&mut pos, &mut rot, HEAD, NECK, bend(p.head * 0.6));
        child(&mut pos, &mut rot, MOUTH, HEAD, Quat::IDENTITY);
        child(&mut pos, &mut rot, LIDS, HEAD, Quat::IDENTITY);

        for s in 0..2 {
            // ---- Arms, reaching for targets in chest space.
            let x = SIDE[s];
            let (cl, up, fo, ha) = (CLAV[s], ARM[s], FORE[s], HAND[s]);
            let chest = rot[i(CHEST)];
            let h = p.hand[s];
            // The collar bone follows a raised or reaching arm.
            let lift = smoothstep(-0.55, 0.9, h.y) * 0.42;
            let reach = (-h.z * 0.28 + (-h.x * x).max(0.0) * 0.22).clamp(-0.15, 0.38);
            child(&mut pos, &mut rot, cl, CHEST, Quat::from_rotation_y(x * reach) * Quat::from_rotation_z(x * lift));
            pos[i(up)] = pos[i(cl)] + rot[i(cl)] * (r[i(up)] - r[i(cl)]);
            // Measured from the resting shoulder, so shrugging does not move the hand.
            let base = pos[i(CHEST)] + chest * (r[i(up)] - r[i(CHEST)]);
            let target = base + chest * (h * arm);
            let pole = chest * p.elbow[s];
            let (l1, l2) = (r[i(up)].distance(r[i(fo)]), r[i(fo)].distance(r[i(ha)]));
            let (mid, end) = two_bone(pos[i(up)], target, l1, l2, pole);
            pos[i(fo)] = mid;
            pos[i(ha)] = end;
            let d0 = (r[i(ha)] - r[i(up)]).normalize();
            rot[i(up)] = turn(d0, Vec3::Z, mid - pos[i(up)], pole);
            let fore = turn(d0, Vec3::Z, end - mid, pole);
            // ---- Hand: thumb side along `aim`, fingers carrying on from the forearm.
            let aim = (chest * p.aim[s]).normalize_or(Vec3::NEG_Z);
            let hand = turn(Vec3::NEG_Z, d0, aim, end - mid);
            rot[i(ha)] = hand;
            // Half of the wrist's roll happens in the forearm.
            let q = fore.inverse() * hand;
            let along = Vec3::new(q.x, q.y, q.z).dot(d0);
            let mut roll = 2.0 * along.atan2(q.w);
            roll = wrap_angle(roll).clamp(-2.2, 2.2);
            rot[i(fo)] = fore * Quat::from_axis_angle(d0, roll * 0.5);

            // ---- Legs, reaching for the ground.
            let (th, sh, ft, to) = (THIGH[s], SHIN[s], FOOT[s], TOE[s]);
            pos[i(th)] = pos[i(HIPS)] + rot[i(HIPS)] * (r[i(th)] - r[i(HIPS)]);
            let yaw = p.lean.y - x * p.sole[s].y;
            let facing = Quat::from_rotation_y(yaw);
            let pole = facing * Vec3::NEG_Z;
            let (l1, l2) = (r[i(th)].distance(r[i(sh)]), r[i(sh)].distance(r[i(ft)]));
            let (mid, end) = two_bone(pos[i(th)], p.foot[s] * leg, l1, l2, pole);
            pos[i(sh)] = mid;
            pos[i(ft)] = end;
            let d0 = Vec3::NEG_Y;
            rot[i(th)] = turn(d0, Vec3::NEG_Z, mid - pos[i(th)], pole);
            rot[i(sh)] = turn(d0, Vec3::NEG_Z, end - mid, pole);
            rot[i(ft)] = facing * Quat::from_rotation_x(-p.sole[s].x);
            pos[i(to)] = pos[i(ft)] + rot[i(ft)] * (r[i(to)] - r[i(ft)]);
            rot[i(to)] = rot[i(ft)] * Quat::from_rotation_x(p.sole[s].z);
        }
        Solved { pos, rot, mouth: p.mouth, lids: p.lids }
    }

    /// Skinning matrices for the body bones, given where the model stands.
    pub fn joints(&self, s: &Solved, world: &Mat4, out: &mut Vec<Joint>) {
        for b in 0..COUNT {
            let scale = match b as u8 {
                MOUTH => Vec3::new(1.0 - 0.18 * s.mouth, 0.06 + s.mouth, 1.0),
                LIDS => Vec3::new(1.0, s.lids.max(0.02), 1.0),
                _ => Vec3::ONE,
            };
            let m = Mat4::from_scale_rotation_translation(scale, s.rot[b], s.pos[b]) * Mat4::from_translation(-self.rest[b]);
            out.push(joint(&(*world * m)));
        }
    }
}

/// Moving points of every chain, in world space.
#[derive(Clone, Default)]
pub struct Strings {
    p: Vec<Vec<Vec3>>,
    q: Vec<Vec<Vec3>>,
    /// Where the points would hang at rest, and where the hips were.
    home: Vec<Vec<Vec3>>,
    root: Vec3,
    /// How fast the cloth believes it is being carried along: a coat, and what flutters.
    felt: [Vec3; 2],
}

/// Turns `d` towards `axis` until there are no more than `most` radians between them.
fn within(d: Vec3, axis: Vec3, most: f32) -> Vec3 {
    let (sn, cs) = most.sin_cos();
    let c = d.dot(axis);
    if c >= cs {
        return d;
    }
    axis * cs + (d - axis * c).normalize_or(axis.any_orthonormal_vector()) * sn
}

impl Strings {
    /// Rest positions of all points once the body has moved.
    fn homes(rig: &Rig, s: &Solved, world: &Mat4) -> Vec<Vec<Vec3>> {
        rig.chains
            .iter()
            .map(|c| {
                let b = c.parent as usize;
                c.pts.iter().map(|p| world.transform_point3(s.pos[b] + s.rot[b] * (*p - rig.rest[b]))).collect()
            })
            .collect()
    }

    pub fn reset(&mut self, rig: &Rig, s: &Solved, world: &Mat4) {
        self.home = Self::homes(rig, s, world);
        self.p = self.home.clone();
        self.q = self.home.clone();
        self.root = world.transform_point3(s.pos[HIPS as usize]);
        self.felt = [Vec3::ZERO; 2];
    }

    pub fn step(&mut self, rig: &Rig, s: &Solved, world: &Mat4, wind: Vec3, dt: f32) {
        let scale = world.x_axis.length();
        let at = |b: u8| world.transform_point3(s.pos[b as usize]);
        let (home, root) = (Self::homes(rig, s, world), at(HIPS));
        // Teleports would fling the cloth about.
        if self.p.len() != rig.chains.len() || root.distance(self.root) > 1.5 {
            self.reset(rig, s, world);
        }
        // A sudden move takes all of the cloth along. Only one that lasts makes it trail behind:
        // a coat streams out in a run, but does not stay where it was at a lunge.
        let mv = root - self.root;
        for (f, late) in self.felt.iter_mut().zip([0.13, 0.05]) {
            *f += (mv / dt - *f) * (1.0 - (-dt / late).exp());
        }
        let go = self.felt.map(|f| mv - f * dt * 0.80);
        for (i, ((p, q), (new, old))) in self.p.iter_mut().zip(&mut self.q).zip(home.iter().zip(&self.home)).enumerate() {
            let go = go[matches!(rig.chains[i].keep, Keep::Nothing | Keep::Back(_)) as usize];
            for k in 1..p.len() {
                let d = go + (new[k] - old[k] - mv) * 0.65;
                p[k] += d;
                q[k] += d;
            }
        }
        self.home = home;
        self.root = root;

        // Legs and back as rows of balls. A skirt hangs around both legs at once, like a ring
        // laid about them, so each string asks how far they reach in its own direction.
        let k = rig.bulk;
        let mut balls: Vec<(Vec3, f32)> = Vec::with_capacity(36);
        let mut row = |a: Vec3, b: Vec3, ra: f32, rb: f32, n: usize| {
            balls.extend((0..n).map(|i| { let t = i as f32 / (n - 1) as f32; (a.lerp(b, t), lerp(ra, rb, t) * scale) }));
        };
        row(at(HIPS), at(CHEST), 0.022 + 0.115 * k, 0.022 + 0.110 * k, 4);
        row(at(CHEST), at(NECK), 0.022 + 0.110 * k, 0.012 + 0.066 * k, 3);
        let up = s.rot[HEAD as usize] * Vec3::Y * 0.115 * rig.head;
        let crown = world.transform_point3(s.pos[HEAD as usize] + up);
        row(at(NECK), crown, 0.012 + 0.060 * k, 0.128 * rig.head, 3);
        let trunk = 4..10;
        for s in [L, R] {
            row(at(THIGH[s]), at(SHIN[s]), 0.012 + 0.080 * k, 0.028 + 0.058 * k, 6);
            row(at(SHIN[s]), at(FOOT[s]), 0.026 + 0.056 * k, 0.026 + 0.046 * k, 6);
        }
        let below = |i: usize| !trunk.contains(&i);
        // Whoever sits has a lap, and a short jacket lies on it instead of standing round the knees.
        let seated = [L, R].iter().all(|s| {
            let d = at(SHIN[*s]) - at(THIGH[*s]);
            d.y.abs() < 0.36 * d.length()
        });
        let legs = trunk.end..balls.len();
        let axis = at(HIPS);
        let steps = 2;
        let h = (dt / steps as f32).min(1.0 / 50.0);
        let outward: Vec<Vec3> = rig
            .chains
            .iter()
            .map(|c| flat(world.transform_vector3(s.rot[c.parent as usize] * flat(c.pts[c.pts.len() - 1] - rig.rest[HIPS as usize]))).normalize_or(Vec3::Z))
            .collect();
        for _ in 0..steps {
            for (ci, c) in rig.chains.iter().enumerate() {
                let (p, q, home) = (&mut self.p[ci], &mut self.q[ci], &self.home[ci]);
                (p[0], q[0]) = (home[0], home[0]);
                for k in 1..p.len() {
                    let v = (p[k] - q[k]) * (1.0 - c.drag * h).max(0.0) + (Vec3::NEG_Y * 9.8 * c.gravity + wind * c.wind) * h * h;
                    let x = p[k] + v;
                    q[k] = p[k];
                    p[k] = x + (home[k] - x) * (1.0 - (-c.stiff * h).exp());
                }
            }
            for _ in 0..3 {
                // Neighbours in one cloth neither part nor bunch up.
                for (ci, c) in rig.chains.iter().enumerate() {
                    let Some(ni) = c.next else { continue };
                    for k in 1..c.pts.len().min(rig.chains[ni].pts.len()) {
                        let rest = c.pts[k].distance(rig.chains[ni].pts[k]) * scale;
                        let d = self.p[ni][k] - self.p[ci][k];
                        let l = d.length().max(1e-5);
                        let fix = d * (0.5 * (1.0 - l.clamp(rest * 0.70, rest * 1.25) / l));
                        self.p[ci][k] += fix;
                        self.p[ni][k] -= fix;
                    }
                }
                for (ci, c) in rig.chains.iter().enumerate() {
                    let n = c.pts.len();
                    let (p, home) = (&mut self.p[ci], &self.home[ci]);
                    // From the held end down: every link keeps its length, and bends no
                    // further from the one above and from its place at rest than cloth would.
                    let bend = (2.4 / (n - 1) as f32).min(c.swing);
                    let mut turned = Quat::IDENTITY;
                    for k in 1..n {
                        let link = home[k] - home[k - 1];
                        let len = link.length();
                        let rest = link / len.max(1e-6);
                        let mut d = (p[k] - p[k - 1]).normalize_or(rest);
                        if k > 1 {
                            d = within(d, turned * rest, bend);
                        }
                        d = within(d, rest, c.swing);
                        turned = Quat::from_rotation_arc(rest, d);
                        p[k] = p[k - 1] + d * len;
                    }
                    // Braids begin at the head, so they do not have to stay off it.
                    let from_head = c.parent == HEAD;
                    match c.keep {
                        Keep::Nothing => {}
                        Keep::Back(more) => {
                            for x in &mut p[1..] {
                                for (c, r) in &balls[..if from_head { 7 } else { 10 }] {
                                    let (d, r) = (*x - *c, r + more * scale);
                                    if d.length_squared() < r * r {
                                        *x = *c + d.normalize_or(Vec3::Y) * r;
                                    }
                                }
                            }
                        }
                        Keep::Legs(more) => {
                            let away = outward[ci];
                            let lap = seated && home.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() < 0.42 * scale;
                            // How far a point has to move to lie outside the legs.
                            let out = |p: Vec3, down: f32| {
                                let mut reach = f32::MIN;
                                for (c, r) in balls.iter().enumerate().filter(|(i, _)| below(*i) && !(lap && legs.contains(i))).map(|(_, b)| b) {
                                    let dy = p.y - c.y;
                                    let q = r * r - dy * dy;
                                    if q > 0.0 {
                                        reach = reach.max((*c - axis).dot(away) + q.sqrt());
                                    }
                                }
                                // A little more, for the straight line between two strings.
                                away * (reach * lerp(1.0, 1.05, down) + more * scale * down - (p - axis).dot(away)).max(0.0)
                            };
                            for k in 1..n {
                                let down = (k as f32 * 1.6 / n as f32).min(1.0);
                                let d = out(p[k], down);
                                p[k] += d;
                                // A knee must not slip through between two joints either.
                                for t in [0.33f32, 0.67] {
                                    let (a, b) = (p[k - 1], p[k]);
                                    let d = out(a.lerp(b, t), down);
                                    if d != Vec3::ZERO {
                                        if k > 1 {
                                            p[k - 1] = a + d * (1.0 - t);
                                        }
                                        p[k] = b + d * if k > 1 { t } else { 1.0 };
                                    }
                                }
                                if lap {
                                    for (c, r) in &balls[legs.clone()] {
                                        let r = r + 0.5 * more * scale;
                                        let q = r * r - flat(p[k] - *c).length_squared();
                                        if q > 0.0 {
                                            p[k].y = p[k].y.max(c.y + q.sqrt());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn joints(&self, rig: &Rig, s: &Solved, world: &Mat4, out: &mut Vec<Joint>) {
        let scale = world.x_axis.length();
        let base = Quat::from_mat3(&Mat3::from_mat4(*world * (1.0 / scale)));
        for (c, p) in rig.chains.iter().zip(&self.p) {
            let q0 = base * s.rot[c.parent as usize];
            for k in 0..c.pts.len() - 1 {
                let d0 = (c.pts[k + 1] - c.pts[k]).normalize();
                let d = (p[k + 1] - p[k]).normalize_or(q0 * d0);
                let q = Quat::from_rotation_arc((q0 * d0).normalize(), d) * q0;
                let m = Mat4::from_scale_rotation_translation(Vec3::splat(scale), q, p[k]) * Mat4::from_translation(-c.pts[k]);
                out.push(joint(&m));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_keeps_feet_down_and_hands_close() {
        let rig = Rig::new(&Build::default());
        let s = rig.solve(&Pose::stand());
        for k in 0..2 {
            let f = s.pos[FOOT[k] as usize];
            assert!((f.y - 0.088).abs() < 0.01, "{f}");
            let h = s.pos[HAND[k] as usize];
            assert!(h.y < 1.0 && h.x.abs() < 0.36, "{h}");
            // Bones keep their length.
            let l = s.pos[ARM[k] as usize].distance(s.pos[FORE[k] as usize]);
            assert!((l - 0.275).abs() < 1e-3);
            // Knees bend forwards, elbows backwards.
            assert!(s.pos[SHIN[k] as usize].z < s.pos[THIGH[k] as usize].z);
        }
        assert!(s.rot.iter().all(|q| q.is_normalized()));
    }

    #[test]
    fn the_blade_points_where_it_is_told() {
        let rig = Rig::new(&Build::default());
        let mut p = Pose::stand();
        p.hand[R] = Vec3::new(0.1, 0.2, -0.7);
        p.aim[R] = Vec3::new(0.2, 1.0, -0.3);
        let s = rig.solve(&p);
        let blade = s.rot[HAND[R] as usize] * Vec3::NEG_Z;
        let chest = s.rot[CHEST as usize];
        assert!(blade.dot((chest * p.aim[R]).normalize()) > 0.999);
    }

    #[test]
    fn mirroring_twice_changes_nothing() {
        let mut p = Pose::stand();
        p.torso = Vec3::new(0.1, 0.4, -0.2);
        p.hand[L] = Vec3::new(-0.5, 0.3, -0.2);
        let q = p.mirrored().mirrored();
        assert_eq!(bytemuck::bytes_of(&p), bytemuck::bytes_of(&q));
    }
}
