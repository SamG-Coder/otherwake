//! Creatures: noticing, circling, taking turns to attack, falling over.
//! Echoes are the same creatures on the hero's side.

use super::data::*;
use super::fate::Lot;
use super::hero::walk;
use super::{By, Game, Hit, Note};
use crate::anim::{locomotion, stride, wolf_gait, wolf_stride, Loco, Move, WolfMove};
use crate::beast::{paw, Kind};
use crate::cast::Who;
use crate::doll::{Beast, Blob, Human, Look, Mood, Stage};
use crate::fx::{Elem, CORAL, SYSTEM};
use crate::math::*;
use crate::rig::bone;
use crate::scene::{mark, DrawList, Mark};
use glam::{Quat, Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Dormant until a scene wakes it.
    Sleep,
    Idle,
    Roam,
    Notice,
    Chase,
    Circle,
    Strike,
    Flinch,
    Stagger,
    Dead,
    /// Lost interest, walks back.
    Home,
    /// Plays a move, harmless and unharmed.
    Show(Move),
}

pub enum Body {
    Man(Human),
    Dog(Beast),
    Gel(Blob),
}

pub struct Foe {
    pub id: u32,
    pub breed: Breed,
    pub lvl: u32,
    pub echo: bool,
    pub pos: Vec3,
    vel: Vec3,
    pub yaw: f32,
    /// Height above the ground during leaps.
    pub lift: f32,
    pub hp: f32,
    pub max: f32,
    pub poise: f32,
    pub state: State,
    pub t: f32,
    cool: f32,
    pub home: Vec3,
    roam: f32,
    pub nest: usize,
    pub aware: bool,
    pub(super) phase: f32,
    speed: f32,
    dir: Vec2,
    turn: f32,
    pub body: Body,
    pub flash: f32,
    /// How much of its power shows.
    aura: f32,
    pub gone: f32,
    pub burn: (f32, f32),
    pub chill: f32,
    pub frozen: f32,
    seed: f32,
    side: f32,
    pub(super) goal: Vec3,
    /// Velocity of the present hop.
    hop: Vec3,
    pub blow: usize,
    from: Vec3,
    aim: Vec3,
    aimed: bool,
    pub struck: bool,
    pre: f32,
    /// Direction the weak point faces, relative to the body.
    pub weak: f32,
    pub shown: f32,
    pub stage: u8,
    pub target: Option<u32>,
    think: f32,
    pub glow: f32,
    /// Damage just taken, drawn as a pale bar that catches up.
    pub lag: f32,
    /// Will not flinch again for this long.
    brave: f32,
    /// Seconds since it woke up.
    awake: f32,
    /// How it falls: thrown on its back or not, and facing where.
    fell: (bool, f32),
    /// The last blow: which way it went and how hard, which way it turned him, and how long ago.
    knock: (Vec3, f32, f32),
    /// Stands guard instead of wandering about.
    pub still: bool,
    /// On its way to its goal, and not interested in anybody.
    pub calm: bool,
    /// How much faster than at a walk.
    pub haste: f32,
    /// How much of an Echo is still in the ground, 1 to 0.
    rise: f32,
}

/// What the others look like to one of them.
struct Other {
    id: u32,
    pos: Vec3,
    radius: f32,
    echo: bool,
    live: bool,
    aware: bool,
    calm: bool,
}

/// Things decided during the round and done after it.
enum Order {
    Lands { id: u32, blow: usize },
    Burn { id: u32, dmg: f32 },
    Alert { from: Vec3, nest: usize },
}

impl Foe {
    /// An Echo comes up out of the ground.
    pub fn climb(&mut self) {
        self.set(State::Show(Move::Roar));
        self.rise = 1.0;
    }
    /// How much power pours off it right now, 0 to 1.
    fn power(&self) -> f32 {
        let hurt = 1.0 - self.hp / self.max;
        match self.breed {
            _ if !self.alive() || self.state == State::Sleep => 0.0,
            _ if self.echo => 0.42,
            Breed::Nocturne => 0.62 + 0.30 * hurt,
            Breed::Captain => 0.42 + 0.45 * hurt,
            Breed::Double => 0.38 + 0.40 * hurt,
            Breed::Bailiff => 0.34 + 0.40 * hurt,
            Breed::Noriko => 0.30 + 0.45 * hurt,
            Breed::Collector => 0.40 + 0.45 * hurt,
            // Freed, he burns no more.
            Breed::King if self.stage >= 3 => 0.0,
            Breed::King => 0.45 + 0.55 * hurt,
            _ => 0.0,
        }
    }
    pub fn info(&self) -> &'static Info {
        self.breed.info()
    }
    pub fn size(&self) -> f32 {
        self.info().size
    }
    pub fn radius(&self) -> f32 {
        self.info().radius
    }
    pub fn height(&self) -> f32 {
        self.info().height
    }
    pub fn alive(&self) -> bool {
        self.state != State::Dead
    }
    pub fn hostile(&self) -> bool {
        self.alive() && !self.echo && !matches!(self.state, State::Sleep | State::Show(_))
    }
    /// Has seen him and means it.
    pub fn after_hero(&self) -> bool {
        self.hostile() && self.aware && self.target.is_none() && self.state != State::Home
    }
    pub fn solid(&self) -> bool {
        self.alive() && !self.echo && self.lift < 0.6
    }
    pub fn atk(&self) -> f32 {
        self.info().atk * (1.0 + 0.09 * (self.lvl as f32 - 1.0))
    }
    pub fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.lift + self.height() * 0.55)
    }
    pub fn head(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.lift + self.height() + 0.25)
    }
    /// The fight begins, though not before whoever plays has found the sword again.
    /// No attack before so many seconds have passed.
    pub fn wait(&mut self, secs: f32) {
        self.cool = self.cool.max(secs);
    }
    pub fn begin(&mut self) {
        self.set(State::Chase);
        self.aware = true;
        self.cool = self.cool.max(1.1);
    }
    pub fn set(&mut self, s: State) {
        self.state = s;
        self.t = 0.0;
        self.lift = 0.0;
        match &mut self.body {
            Body::Man(b) => b.cross(0.14),
            Body::Dog(b) => b.cross(0.14),
            Body::Gel(_) => {}
        }
    }
    pub fn shove(&mut self, v: Vec3) {
        self.vel += v / (1.0 + self.radius() * 1.6);
    }
    /// Wind-up, end of the hit, end of the move, in seconds from the start.
    pub fn times(&self, stage: &Stage) -> (f32, f32, f32) {
        let b = &self.info().blows[self.blow];
        let (hit, len) = match b.anim {
            Anim::Man(m) => {
                let p = self.pace(&stage.moves[m]);
                let c = &stage.moves[m];
                return (self.pre + p.up + (c.hit.0 - p.top) / p.swing, self.pre + p.up + (c.hit.1 - p.top) / p.swing, self.pre + p.up + (p.over - p.top) / p.swing + (c.len - p.over) / p.back);
            }
            Anim::Beast(m) => (stage.wolf(m).hit, stage.wolf(m).len),
            Anim::Hop => ((1.02, 1.10), 1.75),
        };
        (self.pre + hit.0 / b.rate, self.pre + hit.1 / b.rate, self.pre + len / b.rate)
    }
    /// How fast somebody with two legs goes through the parts of the present attack.
    fn pace(&self, c: &crate::anim::Clip) -> Pace {
        let info = self.info();
        let b = &info.blows[self.blow];
        let top = c.keys.iter().find(|k| k.stop && k.t > 0.0).map_or(0.0, |k| k.t).min(c.hit.0);
        // Spells go at their own speed, whatever weighs more than a man a little slower than he would.
        let spell = matches!(b.extra, Extra::Nightfall | Extra::Spears | Extra::Howl | Extra::Boulder);
        let swing = if spell { b.rate } else { b.rate.max(if self.breed == Breed::Golem { 0.70 } else { 0.86 }) };
        let least = if b.weight == 0.0 && !spell { 0.27 } else if info.boss { 0.62 } else { 0.42 } + if b.heavy { 0.06 } else { 0.0 };
        let over = c.hit.1 + 0.04;
        let back = ((c.len - over) / b.rate).clamp(0.50, 0.95);
        Pace { up: (top / b.rate).max(least), top, swing, over, back: (c.len - over) / back }
    }
    /// Where in its clip an attack is `t` seconds after it began: slowly back, still for a moment,
    /// and then all at once.
    fn swing_at(&self, c: &crate::anim::Clip, t: f32) -> f32 {
        let p = self.pace(c);
        let through = (p.over - p.top) / p.swing;
        if t < p.up {
            let k = saturate(t / (p.up * 0.66));
            p.top * (1.0 - (1.0 - k) * (1.0 - k))
        } else if t < p.up + through {
            p.top + (t - p.up) * p.swing
        } else {
            p.over + (t - p.up - through) * p.back
        }
    }
    pub fn current(&self) -> Option<&'static Blow> {
        (self.state == State::Strike).then(|| &self.info().blows[self.blow])
    }
}

/// How long the wind-up takes, where in the clip it ends, how fast the blade then goes, where that
/// ends, and how fast he recovers.
struct Pace {
    up: f32,
    top: f32,
    swing: f32,
    over: f32,
    back: f32,
}

/// Creatures that live somewhere and come back.
pub struct Nest {
    pub breed: Breed,
    pub lvl: u32,
    pub pos: Vec3,
    pub r: f32,
    pub n: usize,
    /// Seconds until they return; 0: never.
    pub again: f32,
    pub on: bool,
    pub night: bool,
    pub live: bool,
    pub wait: f32,
}

impl Nest {
    pub fn new(breed: Breed, lvl: u32, pos: Vec3, r: f32, n: usize, again: f32) -> Nest {
        Nest { breed, lvl, pos, r, n, again, on: true, night: false, live: false, wait: 0.0 }
    }
}

fn inside(a: &Area, pos: Vec3, yaw: f32, p: Vec3, r: f32) -> bool {
    let d = flat(p - pos);
    let f = yaw_dir(yaw);
    match *a {
        Area::Cone { r: reach, half } => {
            let l = d.length();
            l < reach + r && (l < 0.8 || d.dot(f) / l > (half + (r / l.max(0.3)).min(0.5)).cos())
        }
        Area::Circle { r: reach, ahead } => (d - f * ahead).length() < reach + r,
        Area::Lane { len, half } => {
            let y = d.dot(f);
            y > -0.4 && y < len + r && (d - f * y).length() < half + r
        }
    }
}

impl Game {
    /// Puts a creature into the world.
    pub fn spawn(&mut self, breed: Breed, lvl: u32, pos: Vec3, yaw: f32, nest: usize) -> usize {
        let info = breed.info();
        let hp = info.hp * (1.0 + 0.13 * (lvl as f32 - 1.0));
        self.next_id += 1;
        let seed = self.rng.f();
        let body = match info.kind {
            Kind::Wolf(coat) => Body::Dog(Beast::new(&self.stage, coat, info.size)),
            Kind::Slime(g) => Body::Gel(Blob::new(g, info.size)),
            k => {
                let mut h = Human::new(&self.stage, k, info.gear, seed);
                h.size = info.size;
                Body::Man(h)
            }
        };
        let pos = Vec3::new(pos.x, self.world.floor(pos), pos.z);
        self.foes.push(Foe {
            id: self.next_id,
            breed,
            lvl,
            echo: false,
            pos,
            vel: Vec3::ZERO,
            yaw,
            lift: 0.0,
            hp,
            max: hp,
            poise: info.poise,
            state: State::Idle,
            t: seed * 2.0,
            cool: 0.6 + seed,
            home: pos,
            roam: 6.0,
            nest,
            aware: false,
            phase: seed,
            speed: 0.0,
            dir: Vec2::Y,
            turn: 0.0,
            body,
            flash: 0.0,
            aura: 0.0,
            awake: 9.0,
            fell: (false, 0.0),
            knock: (Vec3::ZERO, 0.0, 9.0),
            gone: 0.0,
            burn: (0.0, 0.0),
            chill: 0.0,
            frozen: 0.0,
            seed,
            side: if seed > 0.5 { 1.0 } else { -1.0 },
            goal: pos,
            hop: Vec3::ZERO,
            blow: 0,
            from: pos,
            aim: pos,
            aimed: false,
            struck: false,
            pre: 0.0,
            weak: self.rng.range(-PI, PI),
            shown: 0.0,
            stage: 0,
            target: None,
            think: 0.0,
            glow: 1.0,
            lag: 0.0,
            brave: 0.0,
            still: false,
            calm: false,
            haste: 1.0,
            rise: 0.0,
        });
        self.foes.len() - 1
    }

    fn nests_step(&mut self, dt: f32) {
        let p = self.hero.pos;
        for i in 0..self.nests.len() {
            let n = &self.nests[i];
            let d = flat(n.pos - p).length();
            // By the clock: a night that lasts a minute wakes nobody.
            let up = n.on && (!n.night || smoothstep(0.12, -0.05, super::sun_at(self.hour).y) > 0.6);
            if n.live {
                let left = self.foes.iter().filter(|f| f.nest == i && f.alive()).count();
                if left == 0 {
                    let n = &mut self.nests[i];
                    if n.again <= 0.0 {
                        n.on = false;
                        n.live = false;
                    } else {
                        n.wait += dt;
                        if n.wait > n.again && d > 42.0 {
                            n.live = false;
                        }
                    }
                } else if d > 150.0 || (!up && d > 30.0) {
                    self.foes.retain(|f| f.nest != i);
                    self.nests[i].live = false;
                }
            } else if up && d < 95.0 {
                let (breed, lvl, pos, r, count) = (n.breed, n.lvl, n.pos, n.r, n.n);
                self.nests[i].live = true;
                self.nests[i].wait = 0.0;
                for _ in 0..count {
                    let mut q = pos;
                    for _ in 0..12 {
                        let o = self.rng.in_disc() * r;
                        q = pos + Vec3::new(o.x, 0.0, o.y);
                        q.y = self.world.floor(q + Vec3::Y * 0.5);
                        let free = self.world.push_out(q, 0.9).distance(q) < 0.05;
                        if free && (q.y > 0.1 || crate::world::in_crypt(q)) && self.foes.iter().all(|f| f.pos.distance(q) > 2.0) {
                            break;
                        }
                    }
                    let yaw = self.rng.range(-PI, PI);
                    let k = self.spawn(breed, lvl, q, yaw, i);
                    self.foes[k].roam = r;
                }
            }
        }
    }

    pub fn step_foes(&mut self, dt: f32) {
        self.nests_step(dt);
        let mut foes = std::mem::take(&mut self.foes);
        let all: Vec<Other> = foes.iter().map(|f| Other { id: f.id, pos: f.pos, radius: f.radius(), echo: f.echo, live: f.alive() && !matches!(f.state, State::Sleep | State::Show(_)), aware: f.aware, calm: f.calm }).collect();
        let mut busy = foes.iter().filter(|f| f.state == State::Strike && !f.echo && !f.info().boss).count();
        let mut orders = vec![];
        for f in foes.iter_mut() {
            self.think(f, &all, &mut busy, &mut orders, dt);
            self.show(f, dt);
        }
        foes.retain(|f| f.gone < 1.0);
        // Anything called in meanwhile joins the rest.
        foes.append(&mut self.foes);
        self.foes = foes;
        for o in orders {
            match o {
                Order::Lands { id, blow } => {
                    if let Some(i) = self.foes.iter().position(|f| f.id == id) {
                        self.lands(i, blow);
                    }
                }
                Order::Burn { id, dmg } => {
                    if let Some(i) = self.foes.iter().position(|f| f.id == id && f.alive()) {
                        let at = self.foes[i].center();
                        self.hurt_foe(i, Hit { dmg, poise: 0.0, from: at, at, push: 0.0, elem: Some(Elem::Fire), weight: 0.0, by: By::Hero, magic: true });
                    }
                }
                Order::Alert { from, nest } => {
                    for f in self.foes.iter_mut() {
                        if !f.aware && !f.echo && f.nest == nest && f.pos.distance(from) < 16.0 && matches!(f.state, State::Idle | State::Roam) {
                            f.aware = true;
                            f.set(State::Chase);
                            f.cool = 0.8 + f.seed;
                        }
                    }
                }
            }
        }
    }

    fn think(&mut self, f: &mut Foe, all: &[Other], busy: &mut usize, out: &mut Vec<Order>, dt: f32) {
        let info = f.info();
        f.flash = (f.flash - dt * 6.0).max(0.0);
        f.aura = damp(f.aura, f.power(), 2.2, dt);
        f.shown = (f.shown - dt).max(0.0);
        f.brave = (f.brave - dt).max(0.0);
        f.knock.2 += dt;
        f.awake = if f.state == State::Sleep { 0.0 } else { f.awake + dt };
        f.lag = damp(f.lag, 0.0, 3.0, dt);
        if f.state == State::Dead {
            let before = f.t;
            f.t += dt;
            if f.vel.length_squared() > 0.01 {
                f.pos = walk(&self.world, f.pos, f.vel * dt, f.radius() * 0.8).0;
                f.pos.y = self.world.floor(f.pos + Vec3::Y * 0.6);
                f.vel *= (-4.2 * dt).exp();
            }
            if f.t < 0.35 && !f.echo {
                f.yaw = damp_angle(f.yaw, f.fell.1, 16.0, dt);
            }
            let ground = if f.fell.0 { 0.34 } else if matches!(info.kind, Kind::Wolf(_)) { 0.48 } else { 1.10 };
            if before < ground && f.t >= ground && !matches!(info.kind, Kind::Slime(_)) {
                let size = f.size();
                self.kick_dust(f.pos, 8, 0.34 * size, 1.5 * size);
                self.fx.sound("thud", f.pos, 0.35 * size);
            }
            let wait = if info.boss { 1.6 } else { 0.75 };
            if f.t > wait {
                if f.gone == 0.0 {
                    self.fx.sound("dissolve", f.pos, 0.5);
                }
                f.gone += dt / 1.5;
                let c = if f.echo { CORAL } else { SYSTEM };
                let r = f.radius();
                let p = f.pos + Vec3::Y * r * 0.5;
                self.fx.motes(p, c * 0.8, 1, r * 1.3, 1.6);
                self.fx.flakes(p + self.rng.unit3() * r, Vec3::Y, c * 0.6, 1, 1.6, 0.075);
            }
            return;
        }
        // Still on the way up.
        if f.rise > 0.0 {
            f.t += dt;
            f.rise = (f.rise - dt / 0.80).max(0.0);
            if f.rise == 0.0 {
                f.set(State::Circle);
                f.cool = 0.1;
            }
            return;
        }
        // Fire, frost.
        if f.burn.1 > 0.0 {
            let before = (f.burn.1 * 2.0) as i32;
            f.burn.1 -= dt;
            if (f.burn.1 * 2.0) as i32 != before {
                out.push(Order::Burn { id: f.id, dmg: f.burn.0 * 0.5 });
                let (c, r) = (f.center(), f.radius());
                self.fx.motes(c, Elem::Fire.color(), 6, r, 1.6);
            }
        }
        f.frozen = (f.frozen - dt).max(0.0);
        f.chill = (f.chill - dt).max(0.0);
        let dt = if f.frozen > 0.0 { 0.0 } else { dt * if f.chill > 0.0 { 0.6 } else { 1.0 } };
        f.t += dt;
        f.cool -= dt;
        f.think -= dt;
        if !matches!(f.state, State::Stagger) {
            f.poise = (f.poise + dt * info.poise * 0.07).min(info.poise);
        }
        // Being pushed around.
        if f.vel.length_squared() > 0.01 {
            let (p, _) = walk(&self.world, f.pos, f.vel * dt, f.radius() * 0.8);
            f.pos = p;
            f.vel *= (-6.5 * dt).exp();
        }
        // Who to look at.
        let hero = self.hero.pos;
        let hero_ok = self.hero.act != super::hero::Act::Dead && !self.quiet();
        let mut goal: Option<(Vec3, f32)> = None;
        if f.echo {
            let near = |o: &&Other| o.live && !o.echo && (o.aware || !o.calm) && o.pos.distance(hero) < 17.0 && (o.aware || self.hero.alone < 3.0);
            let best = all.iter().filter(near).min_by(|a, b| a.pos.distance(f.pos).total_cmp(&b.pos.distance(f.pos)));
            if let Some(o) = best {
                goal = Some((o.pos, o.radius));
                f.target = Some(o.id);
            } else {
                f.target = None;
            }
        } else if hero_ok {
            let d = hero.distance(f.pos);
            goal = Some((hero, 0.35));
            f.target = None;
            if f.aware {
                if let Some(o) = all.iter().filter(|o| o.echo && o.live).min_by(|a, b| a.pos.distance(f.pos).total_cmp(&b.pos.distance(f.pos))) {
                    if o.pos.distance(f.pos) < d * 0.55 {
                        goal = Some((o.pos, o.radius));
                        f.target = Some(o.id);
                    }
                }
            }
        }
        let (tp, tr) = goal.unwrap_or((hero, 0.35));
        let to = flat(tp - f.pos);
        let dist = to.length();
        let gap = (dist - f.radius() - tr).max(0.0);
        let old = f.yaw;
        let mut want = Vec3::ZERO;
        let mut face: Option<Vec3> = None;
        if f.calm && matches!(f.state, State::Chase | State::Circle | State::Notice | State::Home) {
            f.state = State::Roam;
        }
        match f.state {
            State::Sleep | State::Dead => {}
            State::Idle | State::Roam if f.calm => {
                let d = flat(f.goal - f.pos);
                if d.length() > 0.35 {
                    want = d.normalize() * info.walk * f.haste;
                }
            }
            State::Show(m) => {
                if f.t > self.stage.moves[m].len {
                    f.set(State::Circle);
                    f.aware = true;
                    f.cool = 0.4;
                }
            }
            State::Idle | State::Roam if f.echo => {
                if goal.is_some() {
                    f.set(State::Chase);
                    f.aware = true;
                } else {
                    self.follow(f, &mut want);
                }
            }
            State::Idle | State::Roam => {
                if f.state == State::Roam {
                    let d = flat(f.goal - f.pos);
                    if d.length() < 0.7 || f.t > 7.0 {
                        f.set(State::Idle);
                    } else {
                        want = d.normalize() * info.walk;
                    }
                } else if f.t > 2.5 + f.seed * 4.0 && !f.still {
                    let o = self.rng.in_disc() * f.roam;
                    f.goal = f.home + Vec3::new(o.x, 0.0, o.y);
                    f.set(State::Roam);
                    f.t = 0.0;
                }
                if goal.is_some() && f.think <= 0.0 {
                    f.think = 0.2;
                    let sneak = if self.hero.speed < 2.0 { 0.55 } else { 1.0 };
                    let seen = yaw_dir(f.yaw).dot(to.normalize_or(Vec3::Z)) > -0.25 || dist < 3.5;
                    if dist < info.sight * sneak * self.presence() && seen && (tp.y - f.pos.y).abs() < 7.0 {
                        f.set(State::Notice);
                        f.aware = true;
                        self.fx.pop(f.head() + Vec3::Y * 0.2, "!", "alert");
                        self.voice(f, 0);
                        self.note(Note::Seen(f.breed));
                        out.push(Order::Alert { from: f.pos, nest: f.nest });
                    }
                }
            }
            State::Notice => {
                face = Some(to);
                if f.t > 0.55 {
                    f.set(State::Chase);
                }
            }
            State::Home => {
                let d = flat(f.home - f.pos);
                want = d.normalize_or(Vec3::Z) * info.run * 0.6;
                f.hp = (f.hp + info.hp * 0.2 * dt).min(f.max);
                if d.length() < 2.0 {
                    f.aware = false;
                    f.set(State::Idle);
                }
            }
            State::Chase | State::Circle => {
                if goal.is_none() {
                    // During scenes everyone holds still.
                    if f.echo || !self.quiet() {
                        f.set(if f.echo { State::Idle } else { State::Home });
                    }
                } else {
                    face = Some(to);
                    self.hunt(f, to, dist, gap, busy, &mut want);
                    // They do not queue up: each looks for a side of its own, at its own pace, and
                    // stops now and then to look.
                    if f.state == State::Circle && f.target.is_none() && !f.echo && !info.boss {
                        let mine = dir_yaw(-to);
                        let mut push = 0.0;
                        for o in all.iter().filter(|o| o.live && !o.echo && o.aware && o.id != f.id) {
                            let it = flat(o.pos - hero);
                            if it.length() < 9.0 {
                                let a = wrap_angle(mine - dir_yaw(it));
                                push += if a < 0.0 { -1.0 } else { 1.0 } * smoothstep(1.05, 0.35, a.abs());
                            }
                        }
                        let rest = if (self.time * 0.27 + f.seed * 9.0).fract() < 0.2 { 0.1 } else { 0.85 + 0.3 * f.seed };
                        want *= rest;
                        want += yaw_dir(mine + PI * 0.5) * f32::clamp(push, -1.0, 1.0) * info.walk * 1.7;
                    }
                }
            }
            State::Strike => self.strike(f, to, gap, out, dt),
            State::Flinch => {
                if f.t > if info.boss { 0.6 } else { 0.42 } {
                    f.set(State::Circle);
                    f.cool = f.cool.max(0.25);
                }
            }
            State::Stagger => {
                if f.t > if info.boss { 3.4 } else { 1.9 } {
                    f.poise = info.poise;
                    f.set(State::Circle);
                    f.cool = 0.5;
                }
            }
        }
        // Keep apart from each other.
        for o in all.iter().filter(|o| o.live && o.id != f.id) {
            let d = flat(f.pos - o.pos);
            let min = f.radius() + o.radius + 0.25;
            if d.length_squared() < min * min && f.state != State::Strike {
                want += d.normalize_or(yaw_dir(f.seed * TAU)) * 1.6;
            }
        }
        self.move_foe(f, want, face, dt);
        f.turn = damp(f.turn, wrap_angle(f.yaw - old) / dt.max(1e-3), 8.0, dt);
        if let Some(a) = self.arena {
            let v = flat(f.pos - a.0);
            if v.length() > a.1 && !f.echo {
                f.pos = Vec3::new(a.0.x, f.pos.y, a.0.z) + v.normalize() * a.1;
            }
        }
    }

    /// An Echo with nothing to fight stays near.
    fn follow(&mut self, f: &mut Foe, want: &mut Vec3) {
        let k = self.foes_order(f.id);
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let back = self.hero.pos - yaw_dir(self.hero.yaw) * (1.6 + 1.2 * f.radius() + 0.5 * k as f32) + yaw_dir(self.hero.yaw - PI * 0.5) * side * (1.5 + f.radius());
        let d = flat(back - f.pos);
        let l = d.length();
        if l > 40.0 {
            f.pos = Vec3::new(back.x, self.world.floor(back + Vec3::Y), back.z);
            self.fx.motes(f.pos + Vec3::Y, CORAL, 20, 0.8, 1.0);
        } else if l > 1.2 {
            let v = (l * 1.6).min(f.info().run.max(9.0));
            *want = d / l * v;
        }
    }
    fn foes_order(&self, id: u32) -> usize {
        self.echoes.iter().position(|e| *e == id).unwrap_or(0)
    }

    /// Closing in, circling, choosing an attack.
    fn hunt(&mut self, f: &mut Foe, to: Vec3, dist: f32, gap: f32, busy: &mut usize, want: &mut Vec3) {
        let info = f.info();
        let dir = to.normalize_or(Vec3::Z);
        if !f.echo && !info.boss && f.nest != super::fate::FATE && (flat(f.pos - f.home).length() > 46.0 || dist > 44.0) {
            f.set(State::Home);
            return;
        }
        let slime = matches!(info.kind, Kind::Slime(_));
        // Friends come from the side, not from between the player's eyes and the fight. Unless it
        // takes too long to get there.
        if f.echo && f.cool > -1.4 && gap < 9.0 {
            let (p, r, it) = (f.center(), f.radius() + 0.35, f.pos + to);
            let hides = self.cam.aside(p, r, self.hero.pos + Vec3::Y * 1.2, 0.0).max(self.cam.aside(p, r, it + Vec3::Y, 0.8));
            if hides > 0.2 {
                let look = flat(it - self.cam.view.pos).normalize_or(Vec3::Z);
                let across = Vec3::new(-look.z, 0.0, look.x);
                let s = (f.pos - it).dot(across);
                let side = if s.abs() > 0.3 { s.signum() } else { f.side };
                let spot = it + across * side * (dist - gap + 1.6) + look * 0.8;
                *want = flat(spot - f.pos).normalize_or(look) * info.run * 0.85;
                return;
            }
        }
        // Take a turn: two at a time at most, bosses whenever they please.
        let turn = f.echo || info.boss || *busy < 2;
        if f.cool <= 0.0 && turn {
            if let Some(b) = self.pick_blow(f, gap) {
                f.blow = b;
                f.set(State::Strike);
                self.begin_blow(f);
                if !f.echo && !info.boss {
                    *busy += 1;
                }
                return;
            }
        }
        let near = if slime { 1.8 } else if info.boss { 2.2 } else { 2.9 + 0.8 * f.seed };
        if gap > near + 1.6 || (f.cool <= 0.0 && turn) {
            *want = dir * if gap > near + 3.0 || f.cool <= 0.0 { info.run } else { info.run * 0.6 };
            if f.state != State::Chase {
                f.state = State::Chase;
            }
        } else {
            if f.state != State::Circle {
                f.state = State::Circle;
                f.side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            }
            let around = Vec3::new(-dir.z, 0.0, dir.x) * f.side;
            let radial = dir * ((gap - near) * 0.9).clamp(-1.0, 1.0);
            *want = (around * 0.8 + radial) * info.walk * if slime { 0.7 } else { 1.25 };
            if self.rng.chance(0.004) {
                f.side = -f.side;
            }
        }
    }

    fn pick_blow(&mut self, f: &Foe, gap: f32) -> Option<usize> {
        let blows = f.info().blows;
        let n = match (f.breed, f.stage) {
            (Breed::King, 0) => 6,
            // Nobody has lent him anything yet, or he has just given it back.
            (Breed::Collector, 0 | 2) => blows.len() - 1,
            _ => blows.len(),
        };
        let fit = |b: &Blow| b.weight > 0.0 && gap >= b.reach.0 * 0.8 && gap <= b.reach.1;
        let sum: f32 = blows[..n].iter().filter(|b| fit(b)).map(|b| b.weight).sum();
        if sum <= 0.0 {
            return None;
        }
        let mut x = self.rng.f() * sum;
        for (i, b) in blows[..n].iter().enumerate() {
            if fit(b) {
                // The same thing twice in a row is dull.
                x -= b.weight;
                if x <= 0.0 {
                    return Some(i);
                }
            }
        }
        None
    }

    pub fn begin_blow(&mut self, f: &mut Foe) {
        let b = &f.info().blows[f.blow];
        f.struck = false;
        f.aimed = false;
        f.from = f.pos;
        // Whoever is outside the picture waits a moment longer: that is only fair.
        let unseen = !f.echo && b.weight > 0.0 && !self.project(f.center()).is_some_and(|p| p.0.abs() < 1.05);
        f.pre = if b.extra == Extra::Blink { 0.62 } else if unseen { 0.25 } else { 0.0 };
        let head = match &f.body {
            Body::Man(h) => h.joint(bone::HEAD),
            Body::Dog(d) => d.joint(paw::HEAD),
            Body::Gel(_) => f.pos + Vec3::Y * 0.5,
        };
        if !f.echo {
            if !matches!(b.anim, Anim::Man(_)) {
                self.warn(f, head);
            }
            self.voice(f, 1);
            let (h0, _, _) = f.times(&self.stage);
            if f.target.is_none() {
                self.note(Note::WindUp { id: f.id, breed: f.breed, call: b.call, parry: b.parry, mark: b.mark, eta: h0 });
            }
        }
        if b.extra == Extra::Blink {
            self.fx.sound("blink", f.pos, 0.9);
        }
    }

    /// A glint of warning: gold can be parried, red cannot.
    /// What marks the ground where it will hurt. Red on grass is not for every pair of eyes.
    pub fn danger_color(&self) -> Vec3 {
        [Vec3::new(2.6, 0.25, 0.14), Vec3::new(0.10, 0.62, 2.8), Vec3::new(2.7, 2.0, 0.10)][self.peril.min(2)]
    }

    fn warn(&mut self, f: &Foe, p: Vec3) {
        let c = match (f.info().blows[f.blow].parry, self.peril) {
            (true, 2) => Vec3::splat(3.4),
            (true, _) => Vec3::new(3.4, 2.4, 0.9),
            _ => self.danger_color() * 1.6,
        };
        self.fx.glint(p, c, 0.5 + 0.35 * f.radius(), 0.30);
        self.fx.sound("glint", p, 0.5);
    }

    fn strike(&mut self, f: &mut Foe, to: Vec3, gap: f32, out: &mut Vec<Order>, dt: f32) {
        let b = &f.info().blows[f.blow];
        let (h0, h1, len) = f.times(&self.stage);
        let t = f.t;
        let boss = f.info().boss;
        // Out of the dark, behind you.
        if b.extra == Extra::Blink && t >= f.pre * 0.62 && t - dt < f.pre * 0.62 {
            let back = yaw_dir(self.hero.yaw + self.rng.range(-0.5, 0.5));
            let p = self.hero.pos - back * 4.6;
            let (q, _) = walk(&self.world, self.hero.pos, p - self.hero.pos, 0.7);
            self.fx.motes(f.center(), Elem::Shade.color(), 50, 1.4, 1.2);
            f.pos = Vec3::new(q.x, self.world.floor(q + Vec3::Y * 0.3), q.z);
            f.yaw = dir_yaw(flat(self.hero.pos - f.pos));
            self.fx.motes(f.center(), Elem::Shade.color(), 50, 1.4, 1.2);
            self.fx.sound("blink", f.pos, 1.0);
        }
        // Always the same quarter of a second before it lands, and on the very thing that will.
        if let (Body::Man(h), false) = (&f.body, f.echo) {
            let at = h0 + (h1 - h0) * 0.5 - 0.27;
            if t >= at && t - dt < at {
                let p = if f.info().gear.is_some() { h.blade(&self.stage).1 } else { h.joint(bone::HAND[1]) };
                self.warn(f, p);
            }
        }
        let start = match b.anim {
            // Off the ground when the clip is.
            Anim::Man(m) if b.leap > 0.0 => f.pre + f.pace(&self.stage.moves[m]).up,
            _ => f.pre + (h0 - f.pre) * if b.leap > 0.0 { 0.56 } else { 0.62 },
        };
        if t < start.max(h0 * 0.66) {
            f.yaw = damp_angle(f.yaw, dir_yaw(to), if boss { 5.0 } else { 7.5 }, dt);
        }
        if t >= start && !f.aimed {
            f.aimed = true;
            f.from = f.pos;
            let stay = match b.area {
                Area::Circle { ahead, .. } if b.leap > 0.0 => ahead * 0.8,
                Area::Lane { len, .. } => len * 0.45,
                _ => 0.35,
            };
            let go = (gap - stay).clamp(0.0, b.lunge);
            f.aim = f.pos + yaw_dir(f.yaw) * if b.leap > 0.0 { go.max(b.lunge * 0.3) } else { go };
            if b.leap > 0.0 {
                self.fx.sound("leap", f.pos, 0.5);
                self.kick_dust(f.pos, 5, 0.25 * f.size(), 1.4);
            }
        }
        if f.aimed && t <= h0 + dt && b.lunge > 0.0 {
            let k = saturate((t - start) / (h0 - start));
            let goal = f.from.lerp(f.aim, if b.leap > 0.0 { k } else { smoothstep(0.0, 1.0, k) });
            let (p, _) = walk(&self.world, f.pos, flat(goal - f.pos), f.radius() * 0.8);
            f.pos = p;
            f.lift = b.leap * 4.0 * k * (1.0 - k);
        }
        let when = h0 + (h1 - h0) * if matches!(b.anim, Anim::Man(Move::Slash1 | Move::Slash2 | Move::Slash3)) { 0.6 } else { 0.4 };
        if t >= when && !f.struck {
            f.struck = true;
            f.lift = 0.0;
            out.push(Order::Lands { id: f.id, blow: f.blow });
        }
        if let (Some(n), true) = (b.then, t > h1 + 0.16) {
            f.blow = n as usize;
            f.set(State::Strike);
            self.begin_blow(f);
            f.struck = false;
            return;
        }
        if t > len {
            let (lo, hi) = f.info().pause;
            f.cool = self.rng.range(lo, hi) * if f.echo { 0.7 } else { self.mercy };
            f.set(State::Circle);
            if self.hero.thinking {
                f.weak = self.rng.range(-PI, PI);
            }
        }
    }

    fn move_foe(&mut self, f: &mut Foe, want: Vec3, face: Option<Vec3>, dt: f32) {
        let info = f.info();
        if let Kind::Slime(_) = info.kind {
            // Slimes only move while they are in the air.
            if matches!(f.state, State::Strike | State::Flinch | State::Stagger | State::Sleep) {
                f.speed = 0.0;
                f.phase = 0.0;
            } else {
                let l = want.length();
                if l > 0.2 || f.phase > 0.42 {
                    let before = f.phase;
                    f.phase += dt * (0.75 + l * 0.12);
                    let air = f.phase > 0.42 && f.phase < 0.85;
                    if before <= 0.42 && f.phase > 0.42 {
                        f.hop = want;
                        if let Body::Gel(b) = &mut f.body {
                            b.kick(7.0, Vec3::ZERO);
                        }
                        self.fx.sound("hop", f.pos, 0.28);
                    }
                    if air {
                        let k = (f.phase - 0.42) / 0.43;
                        f.lift = 4.0 * k * (1.0 - k) * (0.28 + 0.05 * l);
                        let (p, _) = walk(&self.world, f.pos, f.hop * 1.9 * dt, f.radius() * 0.8);
                        f.pos = p;
                    }
                    if before < 0.85 && f.phase >= 0.85 {
                        f.lift = 0.0;
                        if let Body::Gel(b) = &mut f.body {
                            b.kick(-6.0, Vec3::ZERO);
                        }
                    }
                    if f.phase > 1.0 {
                        f.phase = 0.0;
                    }
                }
                let d = face.unwrap_or(want);
                if d.length_squared() > 0.05 {
                    f.yaw = damp_angle(f.yaw, dir_yaw(d), 6.0, dt);
                }
            }
        } else if !matches!(f.state, State::Strike) {
            let l = want.length();
            if l > 0.05 {
                let before = f.pos;
                let (p, _) = walk(&self.world, f.pos, want * dt, f.radius() * 0.8);
                f.pos = p;
                let v = flat(p - before).length() / dt.max(1e-4);
                f.speed = damp(f.speed, v.min(l), 7.0, dt);
            } else {
                f.speed = damp(f.speed, 0.0, 9.0, dt);
            }
            let run = l > info.walk * 1.7;
            let d = if run { want } else { face.unwrap_or(want) };
            if d.length_squared() > 0.02 {
                f.yaw = damp_angle(f.yaw, dir_yaw(d), if run { 8.0 } else { 6.0 }, dt);
            }
            let (a, r) = (yaw_dir(f.yaw), yaw_dir(f.yaw - PI * 0.5));
            let v = want.normalize_or(a);
            f.dir = f.dir.lerp(Vec2::new(v.dot(r), v.dot(a)), 1.0 - (-8.0 * dt).exp());
            let scale = match &f.body {
                Body::Man(h) => h.scale(&self.stage),
                Body::Dog(b) => b.size,
                Body::Gel(_) => 1.0,
            };
            let s = f.speed / scale;
            let step = if matches!(info.kind, Kind::Wolf(_)) { wolf_stride(s) } else { stride(s) };
            let before = f.phase;
            f.phase += s * dt / step;
            // The earth notices golems.
            if f.breed == Breed::Golem && (before * 2.0).floor() != (f.phase * 2.0).floor() && f.speed > 0.4 {
                self.fx.sound("stomp", f.pos, 0.7);
                let near = 1.0 - saturate(f.pos.distance(self.hero.pos) / 22.0);
                self.fx.jolt(0.10 * near);
                self.kick_dust(f.pos, 5, 0.4, 1.0);
            }
        }
        let floor = self.world.floor(f.pos + Vec3::Y * 0.4);
        f.pos.y = damp(f.pos.y, floor, 18.0, dt.max(1e-3));
    }

    /// Growls, squeaks and shouts. `what`: 0 noticing, 1 attacking, 2 hurt, 3 dying.
    fn voice(&mut self, f: &Foe, what: usize) {
        let n = match f.info().kind {
            Kind::Slime(crate::beast::BOX) => ["mimic", "snap", "crunch", "crumple"][what],
            Kind::Slime(_) => ["blip", "blip", "squish", "pop"][what],
            Kind::Wolf(_) => ["growl", "snarl", "yelp", "whine"][what],
            Kind::Golem => ["rumble", "rumble", "stone", "crumble"][what],
            Kind::Person(w) if w.goblin() => ["cackle", "grunt", "yap", "croak"][what],
            Kind::Person(crate::cast::Who::Hero | crate::cast::Who::Noriko) => ["breath", "breath", "hurt", "collapse"][what],
            Kind::Person(crate::cast::Who::Collector) => ["talk_mask", "breath", "paper", "collapse"][what],
            _ => ["armour", "breath", "clank", "collapse"][what],
        };
        let rate = (1.25 - 0.28 * f.size()).clamp(0.5, 1.3) * (0.94 + 0.12 * f.seed);
        self.fx.sound_at(n, f.center(), if f.info().boss { 1.0 } else { 0.6 }, rate);
    }

    /// Poses the body for this frame.
    fn show(&mut self, f: &mut Foe, dt: f32) {
        // Far away nobody sees the details.
        let far = f.pos.distance(self.cam.view.pos);
        if far > 260.0 {
            return;
        }
        let wind = self.wind();
        let time = self.time + f.seed * 40.0;
        let info = f.info();
        let slow = if f.frozen > 0.0 { 0.0 } else { dt };
        let ground = (f.lift < 0.05 && f.rise == 0.0 && f.state != State::Dead).then_some(&self.world);
        let sink = f.rise * f.rise * (3.0 - 2.0 * f.rise) * (f.height() + 0.25);
        let at = f.pos + Vec3::Y * (f.lift - sink);
        let hero = self.hero.pos;
        let raised = if self.story.beat == super::story::Beat::End { smoothstep(0.8, 3.0, self.story.t) } else { 0.0 };
        let moves = &self.stage.moves;
        let (swing, fast, top) = match (f.state, info.blows[f.blow.min(info.blows.len() - 1)].anim) {
            (State::Strike, Anim::Man(m)) => (f.swing_at(&moves[m], (f.t - f.pre).max(0.0)), f.pace(&moves[m]).swing, f.pace(&moves[m]).top),
            _ => (0.0, 1.0, 0.0),
        };
        // What the last blow still does to him: 50 ms there, 200 back, and a little too far.
        let (way, turn, age) = f.knock;
        let blow = if age < 0.05 { smoothstep(0.0, 0.05, age) } else { (-(age - 0.05) * 9.0).exp() * ((age - 0.05) * 13.0).cos() };
        let blow = if age < 0.8 { blow } else { 0.0 };
        let (own_r, own_f) = (yaw_dir(f.yaw - PI * 0.5), yaw_dir(f.yaw));
        let (side, back) = (way.dot(own_r) * blow, -way.dot(own_f) * blow);
        // While everything stands still he trembles where he was hit.
        let at = if self.stop > 0.0 && age < 0.08 { at + way * 0.026 * (self.real * 125.0).sin() } else { at };
        match &mut f.body {
            Body::Man(h) => {
                let scale = h.scale(&self.stage);
                let goblin = matches!(info.kind, Kind::Person(w) if w.goblin());
                let golem = f.breed == Breed::Golem;
                let armed = if golem { 0.0 } else if f.aware || !goblin { 1.0 } else { 0.55 };
                let base = Loco {
                    phase: f.phase,
                    speed: f.speed / scale,
                    dir: f.dir,
                    armed,
                    bank: 0.0,
                    time,
                    hunch: if info.kind == Kind::Person(Who::Foreman) { 0.45 } else if goblin { 0.85 } else { 0.0 },
                    heavy: if golem { 1.0 } else { 0.0 },
                    ..Loco::default()
                };
                let mut spin = 0.0;
                let mut trail = None;
                let mut pose = match f.state {
                    State::Strike => {
                        let b = &info.blows[f.blow];
                        match b.anim {
                            Anim::Man(m) => {
                                let t = swing;
                                // No ribbon before the blade really goes.
                                let c0 = top + 0.004;
                                spin = moves[m].turn(t);
                                if t > c0 && t < moves[m].hit.1 + 0.05 {
                                    trail = Some((m, t, fast));
                                }
                                moves[m].at(t)
                            }
                            _ => locomotion(&base),
                        }
                    }
                    State::Flinch => moves[Move::Flinch].at(f.t),
                    State::Stagger => {
                        let end = if info.boss { 3.4 } else { 1.9 };
                        let c = &moves[Move::Parried];
                        c.at(if f.t < 0.8 { f.t } else { (1.60 - (end - f.t)).max(0.8) })
                    }
                    State::Dead => moves[if f.fell.0 { Move::Fall } else { Move::Die }].at(f.t),
                    State::Show(m) => moves[m].at(f.t),
                    State::Sleep if golem => crate::anim::heap(),
                    State::Sleep if f.breed == Breed::King => crate::anim::sit(time),
                    _ => locomotion(&base),
                };
                // He fights with his eyes shut until he wakes.
                if f.breed == Breed::King && f.stage == 0 {
                    pose.lids = 1.0;
                }
                // Nobody gets out of a chair with a straight back.
                if let (Breed::King, Some(k)) = (f.breed, self.king_up()) {
                    let k = (PI * smoothstep(0.0, 0.92, k)).sin();
                    pose.torso.x += 0.42 * k;
                    pose.lean.x += 0.22 * k;
                    pose.head.x -= 0.30 * k;
                }
                // At the end he kneels, and then lifts his face to talk.
                if f.breed == Breed::King && matches!(f.state, State::Show(Move::Kneel)) {
                    pose.head.x = lerp(pose.head.x, -0.16, raised);
                    pose.torso.x = lerp(pose.torso.x, 0.02, raised);
                    pose.lids *= 1.0 - 0.65 * raised;
                }
                if blow != 0.0 && f.state != State::Dead {
                    pose.torso += Vec3::new(-0.17 * back, 0.30 * turn * blow, -0.16 * side);
                    pose.lean += Vec3::new(-0.05 * back, 0.08 * turn * blow, -0.05 * side);
                    pose.head += Vec3::new(-0.16 * back, 0.14 * turn * blow, -0.12 * side);
                    pose.hips.z += 0.04 * back;
                }
                if goblin && matches!(f.state, State::Strike) {
                    pose.lean.x += 0.10;
                    pose.hips.y -= 0.04;
                }
                // What the king does with his hands while he says goodbye.
                if let Some(t) = self.talk.as_ref().filter(|t| t.who == "king" && f.breed == Breed::King && !t.done()) {
                    use crate::gesture::{Gesture, Say};
                    let what = match t.text.get(..15).unwrap_or("") {
                        "Take the crown." => Some((Gesture::Crown, 2.6)),
                        "They asked what" => Some((Gesture::Open, 3.0)),
                        "...Oh. That's b" => Some((Gesture::Heart, 3.2)),
                        _ => None,
                    };
                    if let Some((what, len)) = what {
                        Say { what, t: t.t, len }.over(self.stage.rig(h.kind), &mut pose, crate::rig::L, false);
                    }
                }
                h.look = (f.aware && !matches!(f.state, State::Dead | State::Stagger | State::Sleep)).then_some(hero + Vec3::Y * 1.5);
                h.mood = match f.state {
                    State::Flinch | State::Stagger | State::Dead => Mood::HURT,
                    // Goblins enjoy themselves.
                    State::Strike if goblin => Mood { smile: 0.55, ..Mood::ANGRY },
                    State::Strike => Mood::ANGRY,
                    // The King, when all is said and done.
                    State::Show(_) if self.story.cine.as_ref().is_some_and(|c| c.name == "rise") => Mood { lids: 0.05, ..Mood::named("soft").unwrap() },
                    State::Show(Move::Parried) if f.breed == Breed::King => super::story::FREED,
                    State::Show(_) => self.talk.as_ref().filter(|t| t.who == "king" && f.breed == Breed::King).map_or(Mood::default(), |t| t.mood),
                    State::Sleep => Mood::default(),
                    _ if f.aware && goblin => Mood { smile: 0.35, ..Mood::KEEN },
                    _ if f.aware => Mood::KEEN,
                    _ => Mood::default(),
                };
                // Freed, he has his own eyes again.
                if f.breed == Breed::King && f.stage >= 3 {
                    let t = self.last_blow().unwrap_or(9.0);
                    h.mood.glow = -smoothstep(3.7, 4.3, t);
                    h.mood.brow += 0.35;
                }
                if goblin && matches!(f.state, State::Strike) {
                    pose.mouth = pose.mouth.max(0.7);
                }
                // Close up there is time for a face.
                if let Some(t) = self.reso.looking_at(f.id) {
                    h.feel(match f.breed {
                        Breed::King => Mood { brow: -0.55, glow: 1.0, ..Mood::default() },
                        Breed::Foreman => Mood { shrink: 0.75, teeth: 1.0, gape: 0.55, ..Mood::ANGRY },
                        _ => Mood { glow: 1.0, ..Mood::ANGRY },
                    });
                    if f.breed == Breed::King {
                        pose.lids = smoothstep(0.42, 0.33, t);
                        pose.mouth = 0.0;
                    }
                }
                let rot = Quat::from_rotation_y(f.yaw + spin);
                if let Some((m, t, rate)) = trail {
                    let c = &moves[m];
                    let color = if f.echo { CORAL * 0.7 } else { Vec3::new(1.7, 0.55, 0.40) };
                    for k in 1..=6 {
                        let s = t - slow * rate * (1.0 - k as f32 / 6.0);
                        if s > top {
                            let r = Quat::from_rotation_y(f.yaw + c.turn(s));
                            let (g, tip) = h.blade_at(&self.stage, &c.at(s), at, r);
                            self.fx.trail(f.id, g, tip, color, self.fx.time - slow * (1.0 - k as f32 / 6.0));
                        }
                    }
                }
                h.act(&self.stage, ground, &pose, at, rot, wind, time, slow.max(1e-4));
            }
            Body::Dog(d) => {
                let mut pose = match f.state {
                    State::Strike => match info.blows[f.blow].anim {
                        Anim::Beast(m) => self.stage.wolf(m).at((f.t - f.pre).max(0.0) * info.blows[f.blow].rate),
                        _ => Default::default(),
                    },
                    State::Flinch => self.stage.wolf(WolfMove::Flinch).at(f.t),
                    State::Stagger => self.stage.wolf(WolfMove::Stagger).at(f.t.min(1.5)),
                    State::Dead => self.stage.wolf(WolfMove::Die).at(f.t),
                    State::Sleep => self.stage.wolf(WolfMove::Die).at(9.0),
                    State::Show(_) => self.stage.wolf(WolfMove::Howl).at(f.t),
                    _ => {
                        let low = matches!(f.state, State::Circle | State::Notice) as u8 as f32;
                        // Backwards and sideways steps swing the other way.
                        let v = f.speed / d.size * if f.dir.y < -0.3 { -1.0 } else { 1.0 };
                        wolf_gait(if v < 0.0 { -f.phase } else { f.phase }, v.abs(), (f.turn * 0.25).clamp(-1.0, 1.0), time, low)
                    }
                };
                if blow != 0.0 && f.state != State::Dead {
                    pose.lean += Vec3::new(-0.10 * back, 0.20 * turn * blow, -0.20 * side);
                    pose.neck += Vec3::new(-0.24 * back, 0.30 * turn * blow, 0.0);
                    pose.hips += Vec3::new(0.05 * side, -0.05 * blow.abs(), 0.06 * back);
                    pose.jaw = pose.jaw.max(0.8 * blow);
                }
                d.act(&self.stage, ground, &pose, at, f.yaw, wind, slow.max(1e-4));
            }
            Body::Gel(b) => {
                let mut rest = 1.0 + 0.025 * (time * 2.4).sin();
                let mut mouth = 0.0;
                let mut lean = Vec3::ZERO;
                match f.state {
                    State::Strike => {
                        let t = f.t - f.pre;
                        if t < 0.56 {
                            rest = lerp(1.0, 0.58, smoothstep(0.0, 0.45, t));
                            lean = Vec3::new((t * 70.0).sin() * 0.5, 0.0, 0.0);
                        } else if t < 1.02 {
                            rest = 1.28;
                            mouth = 1.0;
                        } else if t < 1.2 {
                            rest = 0.62;
                        }
                    }
                    State::Chase | State::Roam | State::Circle => {
                        if f.phase > 0.12 && f.phase < 0.42 {
                            rest = 0.72;
                        } else if f.phase >= 0.42 && f.phase < 0.85 {
                            rest = 1.16;
                        }
                    }
                    State::Stagger => {
                        rest = 0.62;
                        lean = Vec3::new((f.t * 9.0).sin() * 0.2, 0.0, (f.t * 7.0).cos() * 0.2);
                    }
                    State::Dead => rest = lerp(0.9, 0.35, smoothstep(0.0, 0.3, f.t)),
                    State::Notice => rest = 1.2,
                    _ => {}
                }
                if slow > 0.0 {
                    b.kick(0.0, lean * slow * 60.0);
                }
                let bl = (time * 0.31).fract();
                let blink = if f.state == State::Stagger || f.state == State::Dead { 1.0 } else { smoothstep(0.0, 0.012, bl) * smoothstep(0.045, 0.03, bl) };
                b.act(rest, blink, mouth, at, f.yaw, slow);
            }
        }
    }

    /// The moment an attack arrives.
    fn lands(&mut self, i: usize, blow: usize) {
        let f = &self.foes[i];
        let info = f.info();
        let b = &info.blows[blow];
        let (id, pos, yaw, echo, atk, size) = (f.id, f.pos, f.yaw, f.echo, f.atk(), f.size() * if f.breed == Breed::Golem { 2.0 } else { 1.0 });
        let dir = yaw_dir(yaw);
        let area = b.area;
        // Its own noise and dust.
        match (info.kind, b.anim) {
            (Kind::Slime(g), _) => {
                self.fx.sound("splat", pos, 0.6);
                let c = crate::math::hex(crate::beast::GELS[g as usize].0);
                self.fx.droplets(pos + Vec3::Y * 0.15, c * 0.9, 14, 3.4, 0.035, pos.y);
                if g == 2 {
                    self.fx.blast(Elem::Fire, pos + Vec3::Y * 0.2, 1.2);
                }
            }
            (Kind::Wolf(_), Anim::Beast(WolfMove::Bite)) => self.fx.sound("snap", pos, 0.8),
            (Kind::Wolf(_), _) => {
                self.fx.sound("thud", pos, 0.4 * size);
                self.kick_dust(pos, (6.0 * size) as usize, 0.3 * size, 2.0);
            }
            (_, Anim::Man(m)) => {
                let heavy = b.heavy || b.mark;
                self.fx.sound_at("swing", pos + Vec3::Y, 0.8, if heavy { 0.62 } else { 0.9 });
                if matches!(m, Move::Overhead | Move::Slam | Move::Stomp | Move::LeapSlash) {
                    let at = pos + dir * 1.3 * size;
                    self.fx.sound("thud", at, (0.5 * size).min(1.0));
                    self.kick_dust(at, (7.0 * size) as usize, 0.32 * size, 2.4);
                    let near = 1.0 - saturate(pos.distance(self.hero.pos) / 26.0);
                    self.fx.jolt((0.12 * size * near).min(0.5));
                    if size > 1.4 {
                        self.fx.mark(mark::CRACKS, at, 1.6 * size, Vec3::new(1.2, 0.6, 0.25), 3.0, true);
                    }
                }
            }
            _ => {}
        }
        let mut hits = vec![];
        for g in self.foes.iter().filter(|g| g.alive() && g.echo != echo && !matches!(g.state, State::Sleep | State::Show(_))) {
            if inside(&area, pos, yaw, g.pos, g.radius()) {
                hits.push(g.id);
            }
        }
        for g in hits {
            if let Some(k) = self.foes.iter().position(|f| f.id == g) {
                let at = self.foes[k].center();
                let boost = if echo && self.sheet.has(Trinket::Collar) { 1.3 } else { 1.0 };
                let dmg = atk * b.dmg * boost * if echo { 0.75 + 0.02 * self.sheet.int() } else { 1.0 };
                self.hurt_foe(k, Hit { dmg, poise: 14.0 * size, from: pos, at, push: 2.0, elem: None, weight: 0.4, by: if echo { By::Echo } else { By::Foe }, magic: false });
            }
        }
        let p = self.hero.pos;
        if !echo {
            let level = (p.y - pos.y).abs() < 2.2;
            // A jump clears anything that stays on the ground.
            let over = p.y - self.world.floor(p) > 0.7 && matches!(b.anim, Anim::Man(Move::Sweep | Move::Stomp));
            if b.dmg > 0.0 && level && !over && inside(&area, pos, yaw, p, 0.32) && b.extra != Extra::Nightfall {
                let d = atk * b.dmg * self.rng.range(0.92, 1.08);
                self.hurt_hero(d, pos, Some(id), b.heavy, b.parry);
            }
            self.special(id, b, pos, yaw, atk);
        }
    }

    /// Damage to a creature, with everything that follows from it.
    pub fn hurt_foe(&mut self, i: usize, hit: Hit) {
        let thinking = self.hero.thinking;
        let hero = self.hero.pos;
        let mine = matches!(hit.by, By::Hero);
        let crit = mine && self.rng.chance(self.sheet.crit() + if self.under(Lot::Ink) { 0.25 } else { 0.0 });
        let (dealt, shout) = if mine { (self.dealt(), if self.under(Lot::Loud) && !hit.magic { 1.6 } else { 1.0 }) } else { (1.0, 1.0) };
        let crit_dmg = self.sheet.crit_dmg();
        let floor = self.floor_hp(i);
        // The first big slime is a lesson: its moss drinks blows until Claude has had a think.
        let padded = self.story.beat == super::story::Beat::Moss && !self.story.has("thought");
        let f = &mut self.foes[i];
        let padded = padded && f.breed == Breed::Moss && f.nest == usize::MAX;
        if !f.alive() || matches!(f.state, State::Show(_) | State::Sleep) {
            return;
        }
        let info = f.info();
        let mut d = hit.dmg * dealt * self.rng.range(0.93, 1.07);
        let mut kind = "hit";
        let tick = hit.weight == 0.0;
        if let Some(e) = hit.elem {
            if info.weak == Some(e) {
                d *= 1.5;
                kind = "weak";
            } else if info.tough == Some(e) {
                d *= 0.6;
            }
        }
        d *= 100.0 / (100.0 + 4.0 * info.def);
        if padded {
            d *= 0.22;
        }
        if f.state == State::Stagger {
            d *= if f.breed == Breed::Golem { 1.7 } else { 1.35 };
        }
        let mut poise = hit.poise * shout;
        // Extended Thinking shows from where to strike.
        let mut found = false;
        if thinking && matches!(hit.by, By::Hero) && !tick {
            let from = wrap_angle(dir_yaw(flat(hero - f.pos)) - f.yaw - f.weak);
            if from.abs() < 0.62 {
                found = true;
                d *= 2.2 + 0.02 * self.sheet.per();
                poise *= 2.0;
                kind = "crit";
                f.weak = wrap_angle(f.weak + self.rng.range(1.3, 2.6) * if self.rng.chance(0.5) { 1.0 } else { -1.0 });
            }
        }
        if !f.aware && !f.echo && !tick {
            d *= 1.6;
            kind = "crit";
        } else if crit && !tick && !found {
            d *= crit_dmg;
            kind = "crit";
        }
        if matches!(hit.by, By::Foe) {
            kind = "faint";
        }
        let d = d.max(1.0).round();
        f.hp = (f.hp - d).max(floor.min(f.hp));
        f.lag += d;
        f.shown = 7.0;
        let v = flat(f.pos - hit.from).normalize_or(Vec3::X);
        if !tick {
            f.flash = 1.0;
            // The next cut comes from the other side, and turns him the other way.
            let k = (0.75 + 0.45 * hit.weight).min(1.6) * if info.boss { 0.42 } else { 1.0 };
            f.knock = (v * k, if f.knock.1 > 0.0 { -k } else { k }, 0.0);
        }
        if hit.push > 0.0 {
            f.vel += v * hit.push * 2.2 / (0.55 + info.radius * info.radius * 2.4);
        }
        if !f.echo && !f.aware {
            f.aware = true;
        }
        // A parade is a peaceful thing, up to here.
        if f.nest == super::fate::PARADE {
            f.calm = false;
        }
        match hit.elem {
            Some(Elem::Fire) if !tick => f.burn = (d * 0.10 + 2.0, 3.0),
            Some(Elem::Ice) => {
                f.chill = 3.5;
                if !info.boss && self.rng.chance(0.30 + 0.2 * hit.weight) {
                    f.frozen = 1.3;
                }
            }
            Some(Elem::Storm | Elem::Earth) => poise *= 1.5,
            _ => {}
        }
        f.poise -= poise;
        let (at, dead) = (hit.at, f.hp <= 0.0);
        let mut broke = false;
        if !dead {
            if f.poise <= 0.0 && f.state != State::Stagger {
                f.set(State::Stagger);
                broke = true;
            } else if !info.boss && f.brave <= 0.0 && poise > info.poise * 0.35 && !matches!(f.state, State::Stagger | State::Flinch) && !(f.state == State::Strike && f.t > 0.35) {
                f.set(State::Flinch);
                f.brave = 1.2;
                f.cool = f.cool.min(0.7);
            } else if f.state == State::Idle || f.state == State::Roam {
                f.set(State::Chase);
            }
            if let Body::Gel(b) = &mut f.body {
                b.kick(-7.0 * hit.weight.min(1.5), flat(f.pos - hit.from).normalize_or(Vec3::X) * 3.0);
            }
        }
        let breed = f.breed;
        let echo = f.echo;
        let to = (at - hit.from).normalize_or(Vec3::Y);
        // Steel strikes gold, and a lucky blow fire.
        let steel = if kind == "crit" { Vec3::new(4.6, 1.45, 0.30) } else { Vec3::new(4.2, 2.7, 0.95) };
        let c = hit.elem.map_or(steel, |e| e.color());
        // What flies off depends on what was hit.
        if !tick {
            match info.kind {
                Kind::Slime(crate::beast::BOX) => {
                    self.fx.flakes(at, to, Vec3::new(0.95, 0.66, 0.38), (10.0 + 6.0 * hit.weight) as usize, 5.0, 0.07);
                    self.fx.sound("crunch", at, 0.7 + 0.2 * hit.weight);
                }
                Kind::Slime(g) => {
                    let col = hex(crate::beast::GELS[g as usize].0);
                    self.fx.droplets(at, col * 0.9, 12, 4.2, 0.04, at.y - 1.0);
                    self.fx.sound("squish", at, 0.6 + 0.2 * hit.weight);
                }
                Kind::Golem => {
                    self.fx.shards(at, Vec3::new(0.30, 0.29, 0.26), 9, 4.0, 0.09);
                    self.fx.dust(at, Vec3::splat(0.4), 3, 0.25, 0.8);
                    self.fx.sound("stone", at, 0.7);
                }
                Kind::Person(w) if w.sleepless() => {
                    self.fx.flakes(at, to, SYSTEM * 0.8, (9.0 + 5.0 * hit.weight) as usize, 5.5, 0.055);
                    self.fx.sound("clank", at, 0.7);
                }
                _ => {
                    // The System does not care for blood. It shows what a body is made of here.
                    let c = if echo { CORAL * 0.8 } else if matches!(breed, Breed::Double | Breed::Bailiff | Breed::Noriko | Breed::Collector) { SYSTEM * 0.8 } else { Vec3::new(3.4, 0.17, 0.15) };
                    self.fx.flakes(at, to, c, (10.0 + 6.0 * hit.weight) as usize, 5.5, 0.055);
                    self.fx.sound("cut", at, 0.7 + 0.2 * hit.weight);
                }
            }
            self.fx.strike(at, to, c, 0.45 * hit.weight + if kind == "crit" { 0.5 } else { 0.0 });
        }
        let jitter = Vec3::new(self.rng.s() * 0.3, 0.25 + self.rng.f() * 0.25, self.rng.s() * 0.3);
        self.fx.pop(at + jitter, format!("{d}"), if tick { "faint" } else { kind });
        if matches!(hit.by, By::Hero) && !tick {
            self.hero.alone = 0.0;
            if !hit.magic {
                self.stop((0.068 + (hit.weight - 1.0).max(0.0) * 0.16).min(0.165) + if kind == "crit" { 0.035 } else { 0.0 });
                if hit.weight > 1.3 {
                    self.impact(at, c);
                }
                self.fx.jolt(0.06 + 0.08 * hit.weight);
            }
            if found {
                self.fx.ring(at, CORAL * 0.5, 0.2, 1.3, 0.35);
                self.fx.sound("weakpoint", at, 0.9);
                self.attune(0.05);
                self.note(Note::Weak);
            }
        }
        if mine && !tick {
            if kind == "crit" {
                self.count(Lot::Ink, 1.0);
            }
            if self.under(Lot::Midas) {
                let n = 2 + self.sheet.lvl / 3;
                self.gain_gold(n);
                self.fx.droplets(at, Vec3::new(1.0, 0.78, 0.18), 7, 3.6, 0.045, self.hero.pos.y);
                self.fx.sound_at("coin", at, 0.5, 1.15);
            }
        }
        if broke {
            self.fx.pop(at + Vec3::Y * 0.9, "Staggered", "word");
            self.fx.sound("stagger", at, 0.9);
            self.fx.ring(at, Vec3::new(1.5, 1.0, 0.45), 0.2, 1.2, 0.35);
        }
        if dead {
            self.kill(i, hit.by);
        } else {
            if !tick && self.rng.chance(0.5) {
                let f = std::mem::take(&mut self.foes);
                self.voice(&f[i], 2);
                self.foes = f;
            }
            self.milestones(i);
        }
        if !echo {
            let k = &mut self.sheet.known[breed as usize];
            *k = (*k + 0.006).min(1.0);
        }
    }

    fn kill(&mut self, i: usize, by: By) {
        let f = std::mem::take(&mut self.foes);
        self.voice(&f[i], 3);
        self.foes = f;
        let f = &mut self.foes[i];
        f.hp = 0.0;
        // The way the last blow went: from the front it throws him on his back, from behind on
        // his face.
        let (way, front) = (f.knock.0.normalize_or_zero(), yaw_dir(f.yaw));
        let back = -way.dot(front);
        let light = !f.info().boss && !matches!(f.info().kind, Kind::Golem);
        f.fell = if back > 0.2 && light {
            f.vel = way * f.vel.length().max(3.2);
            (true, dir_yaw(-way))
        } else if back < -0.2 && light {
            f.vel = way * f.vel.length().max(1.6);
            (false, dir_yaw(way))
        } else {
            (false, f.yaw)
        };
        f.set(State::Dead);
        f.lift = 0.0;
        let (info, pos, breed, lvl, id) = (f.info(), f.pos, f.breed, f.lvl, f.id);
        let c = f.center();
        if f.echo {
            self.echoes.retain(|e| *e != id);
            self.fx.shards(c, CORAL * 0.5, 40, 4.0, 0.12);
            self.note(Note::EchoLost(breed));
            return;
        }
        if self.hero.lock == Some(id) {
            self.hero.lock = None;
            let dir = yaw_dir(self.cam.yaw);
            self.hero.lock = self.seek(dir, 13.0).filter(|&k| self.foes[k].aware).map(|k| self.foes[k].id);
        }
        match info.kind {
            Kind::Slime(crate::beast::BOX) => {
                self.fx.flakes(c, Vec3::Y, Vec3::new(0.95, 0.66, 0.38), 46, 5.5, 0.09);
                self.fx.dust(pos, Vec3::new(0.62, 0.52, 0.40), 10, 0.5, 1.6);
            }
            Kind::Slime(g) => {
                let col = hex(crate::beast::GELS[g as usize].0);
                self.fx.droplets(c, col, 46, 6.0, 0.06, pos.y);
                self.fx.ring(c, col, 0.2, 0.9, 0.25);
            }
            Kind::Golem => {
                self.fx.shards(c, Vec3::new(0.3, 0.29, 0.26), 70, 7.0, 0.16);
                self.fx.dust(pos, Vec3::new(0.56, 0.50, 0.43), 26, 1.1, 2.4);
            }
            _ => {
                self.fx.shards(c, SYSTEM * 0.4, 12, 4.0, 0.08);
                self.fx.flakes(c, Vec3::Y * 0.6, SYSTEM * 0.8, 34, 5.0, 0.075);
            }
        }
        if info.boss {
            self.slow(0.18, 1.8);
            self.great_fall(id);
            self.impact(c, SYSTEM);
            self.fx.jolt(0.6);
            self.fx.sound("boss_down", c, 1.0);
        }
        self.attune(if info.boss { 0.25 } else { 0.05 });
        self.sheet.kills[breed as usize] += 1;
        let k = &mut self.sheet.known[breed as usize];
        *k = (*k + if info.boss { 0.5 } else { 0.14 }).min(1.0);
        // Experience and loot, less for prey far below you.
        let gap = self.sheet.lvl.saturating_sub(lvl) as f32;
        let xp = (info.xp as f32 * (1.0 + 0.12 * (lvl as f32 - 1.0)) * (1.0 - 0.12 * gap).max(0.15)).round() as u32;
        let gold = (info.gold as f32 * self.rng.range(0.7, 1.3)).round() as u32;
        self.gain_gold(gold);
        if let Some((item, p)) = info.drop {
            if self.rng.chance(p) {
                self.gain(item, 1);
            }
        }
        self.gain_xp(xp);
        if breed.binds() && self.story.binding && !matches!(by, By::Foe) {
            self.remnant = Some((pos, breed, lvl, 22.0));
            self.note(Note::Remnant(breed));
        }
        self.note(Note::Kill(breed));
    }

    pub fn parried(&mut self, i: usize) {
        let f = &mut self.foes[i];
        let info = f.info();
        f.poise -= if info.boss { 42.0 } else { 999.0 };
        f.shown = 7.0;
        if f.poise <= 0.0 {
            f.set(State::Stagger);
            let c = f.center();
            self.fx.sound("stagger", c, 0.9);
        } else {
            f.set(State::Flinch);
        }
    }

    /// What a creature looks like when nothing is going on.
    fn look_of(f: &Foe) -> Look {
        let mut look = Look { flash: f.flash * 0.55, dissolve: f.gone, ..Look::default() };
        match f.breed {
            Breed::Nocturne => look.rim = 0.8,
            Breed::Foreman => look.tint = Vec3::new(1.05, 0.82, 0.70),
            Breed::Captain => look.tint = Vec3::new(1.1, 0.9, 0.75),
            Breed::Golden => (look.rim, look.glow) = (0.7, Vec3::splat(1.35)),
            // The same, but with the light off.
            Breed::Double => (look.tint, look.rim) = (Vec3::new(0.30, 0.34, 0.50), 0.9),
            Breed::Bailiff | Breed::Collector => look.rim = 0.35,
            // The heart is out until something wakes it.
            Breed::Golem if f.state == State::Sleep => look.flash = -1.0,
            Breed::Golem if f.awake < 1.0 => look.flash = smoothstep(0.05, 0.75, f.awake) - 1.0,
            _ => {}
        }
        look.glow *= f.glow;
        look
    }
    /// One of them alone, for a look into its eyes.
    pub fn draw_one(&self, id: u32, list: &mut DrawList) {
        let Some(f) = self.foes.iter().find(|f| f.id == id) else { return };
        let look = Look { flash: 0.0, ..Game::look_of(f) };
        match &f.body {
            Body::Man(b) => b.draw(&self.stage, f.id * 2 + 100, &look, list),
            Body::Dog(b) => b.draw(&self.stage, f.id * 2 + 100, &look, list),
            Body::Gel(b) => b.draw(&self.stage, f.id * 2 + 100, &look, list),
        }
    }

    pub fn draw_foes(&self, list: &mut DrawList) {
        let hero = self.hero.pos;
        // Whoever the hero is fighting: locked on to, or else the nearest.
        let rival = self
            .foes
            .iter()
            .filter(|f| f.hostile() && f.aware && f.pos.distance(hero) < 12.0)
            .min_by_key(|f| (Some(f.id) != self.hero.lock, (f.pos.distance(hero) * 100.0) as i32))
            .map(|f| (f.center(), f.radius()));
        for f in &self.foes {
            if f.pos.distance(list.view.pos) > 260.0 {
                continue;
            }
            let mut look = Game::look_of(f);
            // Some have more power than a body can hold.
            let hue = match f.breed {
                _ if f.echo => 0xe0673a,
                Breed::Captain => 0x2f6bff,
                Breed::Double => 0x35c8ff,
                Breed::Bailiff => 0xd0302a,
                Breed::Noriko => 0xf2cf6a,
                _ => 0x7a2fe0,
            };
            look.aura = hex(hue).extend(f.aura);
            if f.frozen > 0.0 {
                look.tint = look.tint.lerp(Vec3::new(0.7, 1.3, 2.0), 0.7);
            }
            if f.echo {
                look.spectral = 1.0;
                look.glow = Vec3::new(0.80, 0.30, 0.15);
                look.aura.w = look.aura.w.max(0.62);
                // They step out of scenes, and nobody has to look around them.
                look.dissolve = look.dissolve.max(self.aside);
                if look.dissolve > 0.96 {
                    continue;
                }
                if look.dissolve < 0.02 {
                    let me = self.cam.aside(f.center(), f.radius(), hero + Vec3::Y * 1.2, 0.0);
                    let it = rival.map_or(0.0, |r| self.cam.aside(f.center(), f.radius(), r.0, r.1 + 0.4));
                    look.dissolve = -me.max(it);
                    look.glow *= 1.0 + 0.8 * look.dissolve;
                }
            }
            if !f.echo && look.dissolve <= 0.0 {
                look.dissolve = -self.cam.veil(f.center(), f.radius());
            }
            // Stepping through the dark.
            if f.state == State::Strike && f.pre > 0.0 && f.t < f.pre {
                let k = f.t / f.pre;
                look.dissolve = if k < 0.62 { smoothstep(0.1, 0.55, k) } else { smoothstep(1.0, 0.65, k) }.min(0.98);
            }
            look.aura.w *= smoothstep(0.5, 0.0, look.dissolve.abs());
            match &f.body {
                Body::Man(b) => b.draw(&self.stage, f.id * 2 + 100, &look, list),
                Body::Dog(b) => b.draw(&self.stage, f.id * 2 + 100, &look, list),
                Body::Gel(b) => b.draw(&self.stage, f.id * 2 + 100, &look, list),
            }
            if f.lift < 1.0 {
                list.push.push(f.pos.extend(f.radius() * 1.4));
            }
            if let (Some(b), false) = (f.current(), f.struck) {
                if b.mark {
                    let (h0, _, _) = f.times(&self.stage);
                    let color = if f.echo { CORAL * 0.4 } else { self.danger_color() };
                    let d = yaw_dir(f.yaw);
                    let base = if f.aimed { f.aim } else { f.pos + d * if b.leap > 0.0 { (flat(hero - f.pos).length() - f.radius() - 0.5).clamp(0.0, b.lunge) } else { 0.0 } };
                    let ground = |p: Vec3| Vec3::new(p.x, self.world.floor(p + Vec3::Y * 0.5), p.z);
                    let k = saturate(f.t / h0);
                    let m = match b.area {
                        Area::Circle { r, ahead } => Mark { pos: ground(base + d * ahead).into(), radius: r + 0.3, kind: mark::CIRCLE, ..Default::default() },
                        Area::Cone { r, half } => Mark { pos: ground(base).into(), radius: r + 0.3, kind: mark::CONE, arc: half, ..Default::default() },
                        Area::Lane { len, half } => Mark { pos: ground(base).into(), radius: len + 0.3, kind: mark::LANE, arc: (half + 0.25) / len, ..Default::default() },
                    };
                    list.marks.push(Mark { progress: k, yaw: f.yaw, color: color.into(), strength: smoothstep(0.0, 0.12, k), ..m });
                }
            }
            // Extended Thinking: stand here, strike there.
            if self.hero.thinking && f.hostile() && f.pos.distance(hero) < 22.0 {
                let y = f.yaw + f.weak;
                let r = f.radius() + 1.9;
                let c = CORAL * 0.9;
                list.marks.push(Mark { pos: f.pos.into(), radius: r, kind: mark::CONE, progress: 0.9, yaw: y, arc: 0.62, color: c.into(), strength: 0.8 });
                let p = f.center() + yaw_dir(y) * f.radius() * 0.9;
                list.particles.push(crate::scene::Particle { pos: p.into(), size: 0.34 + 0.05 * (self.real * 9.0).sin(), color: (CORAL * 1.3).into(), kind: crate::scene::part::GLINT, rot: self.real * 0.8, age: 0.4, seed: f.seed, ..Default::default() });
            }
        }
    }
}

