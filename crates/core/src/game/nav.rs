//! Finding the way: a coarse map of where feet can go, and the shortest walk on it.

use super::hero::walkable;
use crate::math::*;
use crate::terrain::paths;
use crate::world::{crypt, in_crypt, World, CRYPT, HALL_Y};
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const CELL: f32 = 7.0;
const X0: f32 = -588.0;
const Z0: f32 = -728.0;
const NX: i32 = 172;
const NZ: i32 = 176;

pub struct Nav {
    /// How hard it is to cross a cell; 0: not at all possible.
    cost: Vec<f32>,
    at: Vec<Vec3>,
    /// Which of the eight neighbours a wall keeps apart from a cell, one bit each.
    shut: Vec<u8>,
}

const NEXT: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
/// How many metres someone would rather walk than squeeze through where a wall is in the way.
const DETOUR: f32 = 90.0;

impl Nav {
    pub fn new(w: &World) -> Nav {
        let n = (NX * NZ) as usize;
        let (mut cost, mut at) = (vec![0.0f32; n], vec![Vec3::ZERO; n]);
        for j in 0..NZ {
            for i in 0..NX {
                let (x, z) = (X0 + (i as f32 + 0.5) * CELL, Z0 + (j as f32 + 0.5) * CELL);
                let y = w.floor(Vec3::new(x, 200.0, z));
                let k = (j * NX + i) as usize;
                let p = Vec3::new(x, y, z);
                let q = w.push_out(p, 0.7);
                let up = w.terrain.normal(x, z).y;
                at[k] = Vec3::new(q.x, w.floor(q + Vec3::Y), q.z);
                if y > -0.75 && up > 0.76 && q.distance(p) < 2.6 {
                    let wood = w.terrain.forest_at(Vec2::new(x, z));
                    let wet = if y < 0.0 { 1.5 } else { 0.0 };
                    cost[k] = 1.0 + 7.0 * (1.0 - up) + 0.8 * wood + wet;
                }
            }
        }
        // Roads are easy, and lead over the bridge.
        for r in paths() {
            for q in &r.pts {
                if let Some(k) = Nav::cell(*q) {
                    let p = Vec3::new(q.x, w.floor(Vec3::new(q.x, 200.0, q.y)), q.y);
                    if w.push_out(p, 0.5).distance(p) < 0.4 {
                        cost[k] = 0.5;
                        at[k] = p;
                    }
                }
            }
        }
        let mut shut = vec![0u8; n];
        for wall in &w.walls {
            let reach = wall.half.length() + CELL * 2.0;
            let lo = ((wall.c - reach - Vec2::new(X0, Z0)) / CELL).floor();
            let hi = ((wall.c + reach - Vec2::new(X0, Z0)) / CELL).floor();
            for j in (lo.y as i32).max(0)..=(hi.y as i32).min(NZ - 1) {
                for i in (lo.x as i32).max(0)..=(hi.x as i32).min(NX - 1) {
                    let k = (j * NX + i) as usize;
                    for (bit, (di, dj)) in NEXT.into_iter().enumerate() {
                        let (x, z) = (i + di, j + dj);
                        if (0..NX).contains(&x) && (0..NZ).contains(&z) && wall.bars(at[k], at[(z * NX + x) as usize], 0.25) {
                            shut[k] |= 1 << bit;
                        }
                    }
                }
            }
        }
        Nav { cost, at, shut }
    }
    fn cell(p: Vec2) -> Option<usize> {
        let (i, j) = (((p.x - X0) / CELL).floor() as i32, ((p.y - Z0) / CELL).floor() as i32);
        ((0..NX).contains(&i) && (0..NZ).contains(&j)).then(|| (j * NX + i) as usize)
    }
    /// The nearest cell someone can stand in, on this side of any wall.
    fn near(&self, w: &World, from: Vec3) -> Option<usize> {
        let p = xz(from);
        let walls: Vec<_> = w.walls.iter().filter(|w| w.c.distance(p) < w.half.length() + CELL * 5.0).collect();
        let c = Nav::cell(p)? as i32;
        let (ci, cj) = (c % NX, c / NX);
        let mut best = (f32::MAX, None);
        for j in cj - 3..=cj + 3 {
            for i in ci - 3..=ci + 3 {
                if (0..NX).contains(&i) && (0..NZ).contains(&j) {
                    let k = (j * NX + i) as usize;
                    let mut d = xz(self.at[k]).distance(p);
                    if self.cost[k] > 0.0 && d < best.0 {
                        if walls.iter().any(|w| w.bars(from, self.at[k], 0.25)) {
                            d += DETOUR;
                        }
                        if d < best.0 {
                            best = (d, Some(k));
                        }
                    }
                }
            }
        }
        best.1
    }

    /// Walkable points from `a` to `b`, a few metres apart.
    pub fn path(&self, w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
        if in_crypt(a) || in_crypt(b) {
            return crypt_path(w, a, b);
        }
        resample(w, &self.way(w, a, b))
    }
    /// The same as a bent line with as few corners as possible.
    fn way(&self, w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
        let mut pts = vec![a];
        if let (Some(s), Some(g)) = (self.near(w, a), self.near(w, b)) {
            pts.extend(self.search(s, g).into_iter().map(|k| self.at[k]));
        }
        pts.push(b);
        // Pull the string tight wherever one can walk straight.
        let mut out = vec![a];
        let mut i = 0;
        while i + 1 < pts.len() {
            let mut j = i + 1;
            for k in (i + 2..(i + 10).min(pts.len())).rev() {
                if straight(w, pts[i], pts[k]) {
                    j = k;
                    break;
                }
            }
            out.push(pts[j]);
            i = j;
        }
        out
    }

    /// The easiest way from one cell to another, or to the one nearest to it that can be reached.
    fn search(&self, s: usize, mut g: usize) -> Vec<usize> {
        let n = self.cost.len();
        let mut dist = vec![f32::MAX; n];
        let mut from = vec![usize::MAX; n];
        let mut open: BinaryHeap<(Reverse<u32>, usize)> = BinaryHeap::new();
        let h = |k: usize| xz(self.at[k]).distance(xz(self.at[g])) * 0.5;
        dist[s] = 0.0;
        open.push((Reverse(0), s));
        let mut nearest = (h(s), s);
        while let Some((_, k)) = open.pop() {
            if h(k) < nearest.0 {
                nearest = (h(k), k);
            }
            if k == g {
                break;
            }
            let (i, j) = (k as i32 % NX, k as i32 / NX);
            for (bit, (di, dj)) in NEXT.into_iter().enumerate() {
                let (x, z) = (i + di, j + dj);
                if !(0..NX).contains(&x) || !(0..NZ).contains(&z) {
                    continue;
                }
                let q = (z * NX + x) as usize;
                if self.cost[q] <= 0.0 {
                    continue;
                }
                let climb = (self.at[q].y - self.at[k].y).abs();
                let wall = if self.shut[k] & (1 << bit) != 0 { DETOUR } else { 0.0 };
                let d = dist[k] + self.at[k].distance(self.at[q]) * 0.5 * (self.cost[k] + self.cost[q]) + climb * 1.5 + wall;
                if d < dist[q] && climb < CELL * 0.9 {
                    dist[q] = d;
                    from[q] = k;
                    open.push((Reverse(((d + h(q)) * 16.0) as u32), q));
                }
            }
        }
        if s != g && from[g] == usize::MAX {
            g = nearest.1;
        }
        let mut out = vec![g];
        let mut k = g;
        while k != s {
            k = from[k];
            out.push(k);
        }
        out.reverse();
        out
    }
}

/// Is the straight line walkable?
fn straight(w: &World, a: Vec3, b: Vec3) -> bool {
    let n = (flat(b - a).length() / 0.6).ceil().max(1.0) as i32;
    let mut p = a;
    for i in 1..=n {
        let q = a.lerp(b, i as f32 / n as f32);
        let q = Vec3::new(q.x, w.floor(Vec3::new(q.x, p.y + 0.8, q.z)), q.z);
        if q.y < -0.7 || walkable(w, p, q).is_err() || w.push_out(q, 0.45).distance(q) > 0.05 || (q.y - p.y).abs() > 1.1 {
            return false;
        }
        p = q;
    }
    (p.y - b.y).abs() < 1.6
}

/// Doorways of the crypt, which lie in one line from north to south.
const DOORS: [f32; 4] = [-20.0, -40.0, -72.0, -96.0];

fn crypt_ground(z: f32) -> f32 {
    if z > -72.0 { 0.0 } else { HALL_Y * saturate((-72.0 - z) / 24.0) }
}

/// Whether a straight walk from `a` to `b` ends on the other bank of the river.
fn across(a: Vec2, b: Vec2) -> bool {
    static RIVER: std::sync::OnceLock<Vec<Vec2>> = std::sync::OnceLock::new();
    let left = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p) > 0.0;
    let river = RIVER.get_or_init(crate::terrain::river);
    river.windows(2).filter(|w| left(a, b, w[0]) != left(a, b, w[1]) && left(w[0], w[1], a) != left(w[0], w[1], b)).count() % 2 == 1
}

/// The bridge that makes the shortest way from `a` to `b`, or what comes after it.
fn over_the_river(w: &World, a: Vec3, b: Vec3) -> Vec3 {
    let (p, q) = (a.xz(), b.xz());
    if !across(p, q) {
        return b;
    }
    let ways = w.decks.iter().filter(|d| across(d.a.xz(), d.b.xz())).map(|d| {
        let (near, far) = if across(p, d.a.xz()) { (d.b, d.a) } else { (d.a, d.b) };
        (p.distance(near.xz()) + far.xz().distance(q), near, far, d.half)
    });
    let Some((_, near, far, half)) = ways.min_by(|x, y| x.0.total_cmp(&y.0)) else { return b };
    let along = (far - near).xz().normalize_or_zero();
    let d = p - near.xz();
    // Between the railings already, and not beside them in the water?
    if d.dot(along) > -3.4 && d.perp_dot(along).abs() < half && a.y > near.y - 0.8 {
        return far;
    }
    // The road in front of it, so that nobody arrives at the outside of the railing.
    let door = near.xz() - along * 2.6;
    Vec3::new(door.x, near.y, door.y)
}

/// Where to head first on the way from `a` to `b`, so that no marker points through a wall or
/// across deep water: the next doorway below ground, the next bridge above it.
pub fn first_turn(w: &World, a: Vec3, b: Vec3) -> Vec3 {
    if !in_crypt(a) && !in_crypt(b) {
        return over_the_river(w, a, b);
    }
    if !in_crypt(a) || !in_crypt(b) {
        return b;
    }
    let (za, zb) = (a.z - CRYPT.z, b.z - CRYPT.z);
    let way = (zb - za).signum();
    // Someone standing in a doorway is through it already.
    let near = if (a.x - CRYPT.x).abs() < 3.4 { za + way * 2.0 } else { za };
    let next = DOORS.into_iter().filter(|d| (near - d) * (zb - d) < 0.0).min_by(|p, q| (p - za).abs().total_cmp(&(q - za).abs()));
    next.map_or(b, |d| crypt(0.0, crypt_ground(d), d))
}

/// Below ground there is one way: from doorway to doorway.
fn crypt_path(w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
    let f = crypt_ground;
    let (za, zb) = (a.z - CRYPT.z, b.z - CRYPT.z);
    let mut out = vec![a];
    let mut doors = DOORS;
    if zb > za {
        doors.reverse();
    }
    for d in doors {
        if (za - d) * (zb - d) < 0.0 {
            let s = (zb - za).signum() * 2.2;
            for z in [d - s, d + s] {
                if (z - za) * (z - zb) < 0.0 {
                    out.push(crypt(0.0, f(z), z));
                }
            }
        }
    }
    out.push(b);
    resample(w, &out)
}

/// Evenly spaced points on the ground along a bent line.
fn resample(w: &World, pts: &[Vec3]) -> Vec<Vec3> {
    let mut out = vec![pts[0]];
    let mut left = 0.0;
    for s in pts.windows(2) {
        let l = flat(s[1] - s[0]).length();
        let mut t = 3.0 - left;
        while t < l {
            let q = s[0].lerp(s[1], t / l);
            out.push(Vec3::new(q.x, w.floor(q + Vec3::Y * 1.5), q.z));
            t += 3.0;
        }
        left = (left + l) % 3.0;
    }
    out.push(*pts.last().unwrap());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;

    #[test]
    fn markers_lead_through_doorways_and_over_bridges() {
        let w = World::build(Terrain::generate(), &mut Library::default());
        let first_turn = |a: Vec3, b: Vec3| first_turn(&w, a, b);
        // The ruins lie beyond the river.
        let (home, ruins) = (w.spot("square").pos, w.spot("ruins").pos);
        let south = first_turn(home, ruins);
        assert!(south.xz().distance(crate::terrain::place::BRIDGE) < 20.0 && south.z > crate::terrain::place::BRIDGE.y, "{south}");
        let north = first_turn(south, ruins);
        assert!(north.z < south.z - 6.0 && north.xz().distance(crate::terrain::place::BRIDGE) < 20.0, "{north}");
        assert_eq!(first_turn(south.lerp(north, 0.3), ruins), north);
        assert_eq!(first_turn(north, ruins), ruins);
        // In the water beside the bridge: back to where it begins.
        let side = (north - south).normalize().cross(Vec3::Y) * 3.0;
        let wet = south.lerp(north, 0.3) + side - Vec3::Y * 2.0;
        assert_eq!(first_turn(wet, ruins), south);
        // And the same way home.
        let back = first_turn(ruins, home);
        assert!(back.distance(north) < 4.0 && back.z < north.z, "{back}");
        assert!(first_turn(north, home).distance(south) < 4.0);
        // The wood does not.
        let den = w.spot("den").pos;
        assert_eq!(first_turn(home, den), den);
        let throne = crypt(0.0, HALL_Y, -145.0);
        // Against the north wall of the pillared room, beside the door.
        assert_eq!(first_turn(crypt(11.0, 0.0, -71.0), throne), crypt(0.0, 0.0, -72.0));
        // In the doorway the next one counts, in the last room the thing itself.
        assert_eq!(first_turn(crypt(1.0, 0.0, -71.0), throne), crypt(0.0, HALL_Y, -96.0));
        assert_eq!(first_turn(crypt(9.0, HALL_Y, -110.0), throne), throne);
        // Back out again.
        assert_eq!(first_turn(crypt(6.0, 0.0, -50.0), crypt(0.0, 0.0, 0.0)), crypt(0.0, 0.0, -40.0));
    }
    use crate::terrain::Terrain;

    #[test]
    fn every_quest_can_be_walked_to() {
        let mut lib = Library::default();
        let w = World::build(Terrain::generate(), &mut lib);
        let t = std::time::Instant::now();
        let nav = Nav::new(&w);
        println!("map in {:?}", t.elapsed());
        let s = |n: &str| w.spot(n).pos;
        let trips = [("start", "slimes"), ("slimes", "tobb"), ("tobb", "maren"), ("maren", "den"), ("den", "maren"), ("maren", "ruins"), ("ruins", "dagna"), ("dagna", "gate front"), ("square", "camp"), ("square", "pier")];
        for (a, b) in trips {
            let t = std::time::Instant::now();
            let p = nav.path(&w, s(a), s(b));
            let len: f32 = p.windows(2).map(|x| x[0].distance(x[1])).sum();
            println!("{a} -> {b}: {len:.0} m, {} points, {:?}", p.len(), t.elapsed());
            assert!(len < 3.0 * s(a).distance(s(b)) + 60.0, "{a} -> {b} is {len} m long");
            for q in &p {
                assert!(q.y > -0.95, "{a} -> {b} swims at {q}");
            }
            let way = nav.way(&w, s(a), s(b));
            println!("   {}", way.iter().map(|p| format!("{:.0},{:.0}", p.x, p.z)).collect::<Vec<_>>().join(" "));
            for q in way.windows(2) {
                let wall = w.walls.iter().find(|w| w.bars(q[0], q[1], 0.0));
                assert!(wall.is_none(), "{a} -> {b} goes through a wall at {}: {wall:?}", q[0]);
            }
        }
    }
}
