//! Dev tool: draws maps and frames of the game to PNG files.
#![cfg(not(target_arch = "wasm32"))]

use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use otherwake_core::beast::{self, Quad, GELS};
use otherwake_core::doll::{Mood, Stage};
use otherwake_core::foliage::LeafAtlas;
use otherwake_core::game::{sun_at, Game, Input, BTNS};
use otherwake_core::rig::{self, Pose, Strings};
use otherwake_core::scene::{joint, Actor, DrawList, Env, Expression, Inst, Library, View};
use otherwake_core::world::{crypt, crypt_env, Clock, LampKind, World};
use otherwake_core::{anim, body, cast, gesture, math::*, terrain::*};
use otherwake_render::{Gpu, Quality, Renderer};

fn save(path: &str, w: u32, h: u32, rgba: &[u8]) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).expect("create png"));
    let mut e = png::Encoder::new(f, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
    println!("wrote {path}");
}

fn map(out: &str, span: f32, center: Vec2) {
    let t0 = std::time::Instant::now();
    let a = Terrain::stage1();
    println!("shape   {:?}", t0.elapsed());
    let t1 = std::time::Instant::now();
    let a = Terrain::stage2(a);
    println!("erosion {:?}", t1.elapsed());
    let t1 = std::time::Instant::now();
    let a = Terrain::stage3(a);
    println!("detail  {:?}", t1.elapsed());
    let t1 = std::time::Instant::now();
    let t = Terrain::stage4(a);
    println!("biome   {:?}", t1.elapsed());
    let n = 1200usize;
    let mut img = vec![255u8; n * n * 4];
    let sun = Vec3::new(-0.6, 0.6, -0.5).normalize();
    for j in 0..n {
        for i in 0..n {
            let p = center + (Vec2::new(i as f32, j as f32) / n as f32 - 0.5) * span;
            let h = t.height(p.x, p.y);
            let nn = t.normal(p.x, p.y);
            let b = t.biome_at(p.x, p.y);
            let mut c = Vec3::new(0.30, 0.42, 0.16).lerp(Vec3::new(0.10, 0.24, 0.08), b[1]);
            c = c.lerp(Vec3::new(0.40, 0.37, 0.33), smoothstep(0.16, 0.36, 1.0 - nn.y));
            c = c.lerp(Vec3::splat(0.9), smoothstep(330.0, 420.0, h) * smoothstep(0.5, 0.3, 1.0 - nn.y));
            c = c.lerp(Vec3::new(0.62, 0.50, 0.32), b[0]);
            c = c.lerp(Vec3::new(0.70, 0.64, 0.46), b[2] * 0.8);
            if h < 0.0 {
                c = Vec3::new(0.10, 0.30, 0.42).lerp(Vec3::new(0.02, 0.08, 0.16), saturate(-h / 10.0));
            } else {
                c *= 0.35 + 0.95 * nn.dot(sun).max(0.0);
                if (h / 20.0).fract() < 0.03 {
                    c *= 0.8;
                }
            }
            let o = (j * n + i) * 4;
            for k in 0..3 {
                img[o + k] = unorm8(c[k].powf(1.0 / 2.0));
            }
        }
    }
    save(out, n as u32, n as u32, &img);
}

/// A device without a window.
struct Headless {
    gpu: Gpu,
    tex: wgpu::Texture,
    size: (u32, u32),
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Headless {
    fn open(size: (u32, u32)) -> (Gpu, wgpu::Texture) {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .expect("no GPU");
        println!("gpu     {} ({:?})", adapter.get_info().name, adapter.get_info().backend);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: Renderer::limits(),
            ..Default::default()
        }))
        .expect("device");
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shot"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        (Gpu::new(device, queue), tex)
    }
}

fn read_back(g: &Gpu, tex: &wgpu::Texture) -> Vec<u8> {
    let (w, h) = (tex.width(), tex.height());
    let row = (w * 4).next_multiple_of(256);
    let buf = g.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = g.device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
        },
        tex.size(),
    );
    g.queue.submit([enc.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
    g.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = buf.slice(..).get_mapped_range().unwrap();
    let mut out: Vec<u8> = data.chunks(row as usize).flat_map(|r| r[..(w * 4) as usize].to_vec()).collect();
    out.chunks_mut(4).for_each(|p| p[3] = 255);
    out
}

/// Looks up a `key=value` argument.
fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(key)?.strip_prefix('='))
}
fn nums(s: &str) -> Vec<f32> {
    s.split(',').map(|v| v.trim().parse().expect("number")).collect()
}


/// `view=x,z,yaw,pitch[,above ground]`, separated by `;` for several pictures.
fn land(args: &[String]) {
    let t0 = std::time::Instant::now();
    let terrain = Terrain::generate();
    println!("terrain {:?}", t0.elapsed());
    let t0 = std::time::Instant::now();
    let leaves = LeafAtlas::paint(512);
    println!("leaves  {:?}", t0.elapsed());
    let t0 = std::time::Instant::now();
    let mut lib = Library::default();
    let world = World::build(terrain, &mut lib);
    let terrain = &world.terrain;
    println!("world   {:?}: {} placed, {} lamps", t0.elapsed(), lib.statics.len(), world.lamps.len());

    let size = arg(args, "size").map(nums).map_or((1600, 900), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let h = Headless { gpu, tex, size };
    let target = h.tex.create_view(&Default::default());
    let t0 = std::time::Instant::now();
    let mut r = Renderer::new(h.gpu, FORMAT, h.size, Quality::HIGH, terrain, &leaves, &mut lib);
    println!("setup   {:?}", t0.elapsed());
    let hour = arg(args, "hour").map_or(9.5, |v| v.parse().unwrap());
    let frames: u32 = arg(args, "frames").map_or(40, |v| v.parse().unwrap());
    for (n, v) in arg(args, "view").unwrap_or("-300,330,-0.8,-0.05").split(';').enumerate() {
        let v = nums(v);
        let up = v.get(4).copied().unwrap_or(2.2);
        let mut list = DrawList {
            view: View {
                pos: Vec3::new(v[0], world.floor(Vec3::new(v[0], 100.0, v[1])).max(0.0) + up, v[1]),
                rot: Quat::from_rotation_y(v[2]) * Quat::from_rotation_x(v[3]),
                fov: 1.0,
            },
            env: if v[0] > 4000.0 { crypt_env(Vec3::new(v[0], 0.0, v[1]), &Clock { day: hour < 9.0, ..Default::default() }) } else { Env { sun: sun_at(hour), ..Default::default() } },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        let night = smoothstep(0.12, -0.05, sun_at(hour).y);
        let mut lamps: Vec<_> = world.lamps.iter().filter(|l| night > 0.0 || l.kind != LampKind::Night).collect();
        lamps.sort_by(|a, b| a.pos.distance_squared(list.view.pos).total_cmp(&b.pos.distance_squared(list.view.pos)));
        list.lights = lamps.iter().take(60).map(|l| l.light(if l.kind == LampKind::Night { night } else { 1.0 })).collect();
        let eye = list.view.pos;
        list.props.extend(lamps.iter().take(60).filter_map(|l| world.flame(l, 1.0, eye, 20.0)));
        let s = world.sails_at;
        list.props.push((world.movers.sails, Inst::new(s.pos, s.yaw, 1.0)));
        if v[0] > 4000.0 {
            world.draw_clock(&mut list, &Clock { day: hour < 9.0, ..Default::default() });
            if arg(args, "door").is_none() {
                list.props.push((world.movers.door, Inst::new(crypt(0.0, 0.0, -72.2), 0.0, 1.0)));
            }
        }
        let t0 = std::time::Instant::now();
        for i in 0..frames {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        println!("render  {:.2} ms a frame, {:?} instances", t0.elapsed().as_secs_f32() * 1000.0 / frames as f32, r.stats());
        let out = args[1].replace("%", &n.to_string());
        save(&out, size.0, size.1, &read_back(&r.gpu, &h.tex));
    }
}

enum Doll {
    /// A weapon, standing in the air.
    Thing,
    Human(rig::Rig),
    Wolf(Quad),
    Slime,
}

/// Characters on an empty lawn: `who out%.png who=hero,maren at=yaw,dist,height,look;... hour=10`.
fn who(args: &[String]) {
    let mut lib = Library::default();
    let terrain = Terrain::flat();
    let mut dolls = vec![];
    let names: Vec<&str> = arg(args, "who").unwrap_or("hero").split(',').collect();
    for name in names.iter().copied() {
        let t0 = std::time::Instant::now();
        let (mesh, doll) = match name {
            "wolf" => (beast::wolf(0), Doll::Wolf(Quad::default())),
            "wolf1" => (beast::wolf(1), Doll::Wolf(Quad::default())),
            "wolf2" => (beast::wolf(2), Doll::Wolf(Quad::default())),
            _ if name.starts_with("gear") => (cast::gear(cast::GEAR[name[4..].parse::<usize>().unwrap()]), Doll::Thing),
            "slime" => (beast::slime(GELS[0].0, GELS[0].1), Doll::Slime),
            "slime1" => (beast::slime(GELS[1].0, GELS[1].1), Doll::Slime),
            "slime2" => (beast::slime(GELS[2].0, GELS[2].1), Doll::Slime),
            "slime3" => (beast::slime(GELS[3].0, GELS[3].1), Doll::Slime),
            "mimic" => (beast::mimic(), Doll::Slime),
            "golem" => {
                let b = beast::golem();
                (b.mesh, Doll::Human(b.rig))
            }
            _ => {
                let (who, _) = cast::ALL.iter().find(|w| w.1 == name).expect("no such character");
                let b = cast::make(*who);
                (b.mesh, Doll::Human(b.rig))
            }
        };
        println!("{name:8} {:?}: {} triangles", t0.elapsed(), mesh.tris());
        lib.bodies.push(mesh);
        dolls.push(doll);
    }
    let swords = lib.bodies.len() as u16;
    for g in cast::GEAR {
        lib.bodies.push(cast::gear(g));
    }
    let size = arg(args, "size").map(nums).map_or((1000, 1000), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let mut r = Renderer::new(gpu, FORMAT, size, Quality::HIGH, &terrain, &leaves, &mut lib);
    let hour = arg(args, "hour").map_or(10.0, |v| v.parse().unwrap());
    let gap = arg(args, "gap").map_or(0.9, |v| v.parse().unwrap());
    let tier: Option<u16> = arg(args, "sword").map(|v| v.parse().unwrap());
    let still = arg(args, "pose") == Some("stand");
    // face=lids,mouth,gaze right,gaze up,brow,smile,blush,glow,shrink,teeth,sweat,gloom
    let mood = arg(args, "face").map(nums).map_or(Expression::default(), |v| {
        let k = |i: usize| v.get(i).copied().unwrap_or(0.0);
        Expression { lids: k(0), mouth: k(1), gaze: Vec2::new(k(2), k(3)), brow: k(4), smile: k(5), blush: k(6), glow: k(7), shrink: k(8), teeth: k(9), sweat: k(10), gloom: k(11) }
    });
    // moods=shock,flat,... one for each of them, by the names the script uses
    let moods: Vec<Expression> = arg(args, "moods").map_or(vec![], |v| {
        v.split(',').enumerate().map(|(i, m)| {
            let own = names.get(i).and_then(|n| cast::ALL.iter().find(|w| w.1 == *n)).map_or(Mood::default(), |w| Mood::of(w.0));
            Mood::named(m).map_or(own, |m| own.put(m)).still()
        }).collect()
    });
    for (n, v) in arg(args, "at").unwrap_or("0.5,2.6,1.0,1.0").split(';').enumerate() {
        let v = nums(v);
        let (yaw, dist, height, look) = (v[0], v[1], v[2], v[3]);
        let eye = yaw_dir(yaw + PI) * dist + Vec3::Y * height;
        let mut list = DrawList {
            view: View { pos: eye, rot: look_rot(Vec3::Y * look - eye, Vec3::Y), fov: arg(args, "fov").map_or(0.72, |v| v.parse().unwrap()) },
            env: Env { sun: sun_at(hour), ..Default::default() },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        for (i, doll) in dolls.iter().enumerate() {
            let x = (i as f32 - (dolls.len() - 1) as f32 * 0.5) * gap;
            let start = list.joints.len() as u32;
            let mut actor = Actor {
                key: i as u32 + 1,
                mesh: i as u16,
                joints: (start, 0),
                tint: Vec3::ONE,
                spectral: 0.0,
                dissolve: 0.0,
                flash: 0.0,
                glow: Vec3::new(0.3, 0.6, 1.0),
                rim: 0.0,
                aura: arg(args, "aura").map_or(Vec4::ZERO, |v| {
                    let (c, k) = v.split_once(',').expect("aura=2f6bff,0.7");
                    hex(u32::from_str_radix(c, 16).unwrap()).extend(k.parse().unwrap())
                }),
                center: Vec3::new(x, 1.0, 0.0),
                radius: 2.5,
                face: moods.get(i).copied().unwrap_or(mood),
            };
            let scale = if let Doll::Human(r) = doll { r.scale } else { 1.0 };
            let world = Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::from_rotation_y(PI), Vec3::new(x, 0.0, 0.0));
            let mut strings = Strings::default();
            let mut swing = |rig: &rig::Rig, s: &rig::Solved, joints: &mut Vec<_>| {
                strings.reset(rig, s, &world);
                for k in 0..90 {
                    let gust = 0.6 + 0.4 * (k as f32 * 0.07).sin();
                    strings.step(rig, s, &world, Vec3::new(1.2, 0.0, 0.6) * gust, 1.0 / 60.0);
                }
                strings.joints(rig, s, &world, joints);
            };
            match doll {
                Doll::Human(rig) => {
                    let time = 4.0 + i as f32 * 1.7;
                    let own = names.get(i).and_then(|n| cast::ALL.iter().find(|w| w.1 == *n)).map(|w| w.0);
                    let p = if still { Pose::stand() } else { anim::bearing(rig, own.map_or(anim::Manner::Easy, anim::Manner::of), time) };
                    let tier = tier.or(own.filter(|w| !still && *w != cast::Who::Sylwen).and_then(cast::carries).map(|g| cast::GEAR.iter().position(|q| *q == g).unwrap() as u16));
                    let s = rig.solve(&p);
                    rig.joints(&s, &world, &mut list.joints);
                    swing(rig, &s, &mut list.joints);
                    actor.joints.1 = list.joints.len() as u32 - start;
                    list.actors.push(actor);
                    if own == Some(cast::Who::Collector) && arg(args, "mask").is_some() {
                        let h = rig::bone::HEAD as usize;
                        let on = Mat4::from_scale_rotation_translation(Vec3::splat(rig.head), Quat::IDENTITY, Vec3::new(0.0, 0.117, -0.008) * rig.head);
                        let m = world * Mat4::from_rotation_translation(s.rot[h], s.pos[h]) * on;
                        let mesh = swords + cast::GEAR.iter().position(|q| *q == cast::Gear::Mask).unwrap() as u16;
                        list.actors.push(Actor { key: actor.key + 200, mesh, joints: (list.joints.len() as u32, 1), ..actor });
                        list.joints.push(joint(&m));
                    }
                    if let Some(t) = tier {
                        let h = rig::bone::HAND[rig::R] as usize;
                        let m = world * Mat4::from_rotation_translation(s.rot[h], s.pos[h]) * Mat4::from_translation(-rig.rest[h]) * body::grip(rig, rig::R);
                        actor.key += 100;
                        actor.mesh = swords + t;
                        actor.joints = (list.joints.len() as u32, 1);
                        list.joints.push(joint(&m));
                        list.actors.push(actor);
                    }
                }
                Doll::Wolf(q) => {
                    let g = q.solve(&Default::default());
                    q.joints(&g, &world, &mut list.joints);
                    swing(&q.tail_rig(), &q.tail_solved(&g, 0.0), &mut list.joints);
                    actor.joints.1 = list.joints.len() as u32 - start;
                    list.actors.push(actor);
                }
                Doll::Thing => {
                    list.joints.push(joint(&(Mat4::from_translation(Vec3::Y * 0.25) * world)));
                    actor.joints.1 = 1;
                    list.actors.push(actor);
                }
                Doll::Slime => {
                    beast::Jelly::default().joints(&world, &mut list.joints);
                    actor.joints.1 = list.joints.len() as u32 - start;
                    list.actors.push(actor);
                }
            }
        }
        for i in 0..40 {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        save(&args[1].replace("%", &n.to_string()), size.0, size.1, &read_back(&r.gpu, &tex));
    }
}

/// Models of the world, each by itself: `props out%.png what=cart,barrel,57 yaw=0.6 pitch=-0.25 zoom=1`.
/// One picture each; without `what`, a list of everything there is.
fn props(args: &[String]) {
    let mut all = Library::default();
    let world = World::build(Terrain::generate(), &mut all);
    drop(world);
    let used = |k: usize| all.statics.iter().filter(|s| s.0 as usize == k).count();
    let Some(what) = arg(args, "what") else {
        for (k, m) in all.models.iter().enumerate() {
            let (a, b) = m.lods[0].0.bounds();
            println!("{k:3} {:16} {:6} triangles, {:.1} x {:.1} x {:.1} m, placed {}", m.name, m.lods[0].0.solid.tris() + m.lods[0].0.leafy.tris(), b.x - a.x, b.y - a.y, b.z - a.z, used(k));
        }
        return;
    };
    let picks: Vec<usize> = what.split(',').flat_map(|w| match w.parse::<usize>() {
        Ok(k) => vec![k],
        _ => all.models.iter().enumerate().filter(|m| m.1.name == w).map(|m| m.0).take(1).collect(),
    }).collect();
    let mut lib = Library::default();
    let mut spots = vec![];
    for (i, k) in picks.iter().enumerate() {
        let m = &all.models[*k];
        let (a, b) = m.lods[0].0.bounds();
        let at = Vec3::new((i as f32 - picks.len() as f32 * 0.5) * 60.0, (-a.y).max(0.0) * (m.name.contains("string") || m.name.contains("ring") || m.name == "banner" || m.name == "sails") as u8 as f32, -300.0);
        let id = lib.add(otherwake_core::scene::Model { name: m.name, lods: m.lods.clone(), impostor: 0.0, shell: false });
        lib.place(id, Inst::new(at, 0.0, 1.0));
        spots.push((at + (a + b) * 0.5, (b - a).length() * 0.5));
    }
    let size = arg(args, "size").map(nums).map_or((900, 700), |v| (v[0] as u32, v[1] as u32));
    let num = |k: &str, d: f32| arg(args, k).map_or(d, |v| v.parse().unwrap());
    let terrain = Terrain::flat();
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(512);
    let mut r = Renderer::new(gpu, FORMAT, size, Quality::HIGH, &terrain, &leaves, &mut lib);
    for (n, (at, rad)) in spots.iter().enumerate() {
        let fov = 0.6f32;
        let rot = Quat::from_rotation_y(num("yaw", 0.6)) * Quat::from_rotation_x(num("pitch", -0.25));
        let mut eye = *at + rot * Vec3::Z * (rad / (fov * 0.5).tan() * 0.95 / num("zoom", 1.0) + 0.3);
        eye.y = eye.y.max(0.15);
        let mut list = DrawList {
            view: View { pos: eye, rot, fov },
            env: Env { sun: sun_at(num("hour", 9.5)), ..Default::default() },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        for i in 0..40 {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        let k = picks[n];
        save(&args[1].replace("%", &format!("{k}-{}", all.models[k].name.replace(' ', "_"))), size.0, size.1, &read_back(&r.gpu, &tex));
    }
}

/// Film strips: `reel out%.png who=hero move=slash1;run:5.2 n=8 yaw=1.2 sword=1`. One picture per move.
fn reel(args: &[String]) {
    let mut lib = Library::default();
    let terrain = Terrain::flat();
    let name = arg(args, "who").unwrap_or("hero");
    let doll = match name {
        "wolf" => {
            lib.bodies.push(beast::wolf(0));
            Doll::Wolf(Quad::default())
        }
        _ => {
            let b = if name == "golem" { beast::golem() } else { cast::make(cast::ALL.iter().find(|w| w.1 == name).expect("no such character").0) };
            lib.bodies.push(b.mesh);
            Doll::Human(b.rig)
        }
    };
    let gear = arg(args, "sword").map(|v| cast::GEAR[v.parse::<usize>().unwrap()]);
    lib.bodies.push(cast::gear(gear.unwrap_or(cast::Gear::Rusty)));
    let size = arg(args, "size").map(nums).map_or((2000, 560), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let mut r = Renderer::new(gpu, FORMAT, size, Quality::HIGH, &terrain, &leaves, &mut lib);
    let count: usize = arg(args, "n").map_or(9, |v| v.parse().unwrap());
    let yaw: f32 = arg(args, "yaw").map_or(1.05, |v| v.parse().unwrap());
    let gap: f32 = arg(args, "gap").map_or(1.55, |v| v.parse().unwrap());
    let moves = anim::Moves::default();
    for (n, m) in arg(args, "move").unwrap_or("slash1").split(';').enumerate() {
        let width = gap * count as f32;
        let fov = 0.5f32;
        let dist = width * 0.5 / ((fov * 0.5).tan() * size.0 as f32 / size.1 as f32) + 0.4;
        let up = gap * 0.62;
        let mut list = DrawList {
            view: View { pos: Vec3::new(0.0, up + dist * 0.12, dist), rot: Quat::from_rotation_x(-0.12), fov },
            env: Env { sun: sun_at(10.0), ..Default::default() },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        let (label, what) = m.split_once(':').unwrap_or((m, ""));
        let speed = what.parse::<f32>().unwrap_or(0.0);
        for i in 0..count {
            let k = i as f32 / (count - 1).max(1) as f32;
            let x = (i as f32 - (count - 1) as f32 * 0.5) * gap;
            let start = list.joints.len() as u32;
            let mut actor = Actor {
                key: i as u32 + 1,
                mesh: 0,
                joints: (start, 0),
                tint: Vec3::ONE,
                spectral: 0.0,
                dissolve: 0.0,
                flash: 0.0,
                glow: Vec3::ONE,
                rim: 0.0,
                aura: Vec4::ZERO,
                center: Vec3::new(x, 1.0, 0.0),
                radius: 3.0,
                face: Expression::default(),
            };
            let place = |scale: f32, turn: f32| Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::from_rotation_y(PI + yaw + turn), Vec3::new(x, 0.0, 0.0));
            match &doll {
                Doll::Human(rig) => {
                    let armed = gear.is_some() as u32 as f32;
                    let (pose, turn) = match label {
                        "run" => (anim::locomotion(&anim::Loco { phase: k, speed, armed, hunch: if name == "goblin" { 1.0 } else { 0.0 }, heavy: if name == "golem" { 1.0 } else { 0.0 }, ..Default::default() }), 0.0),
                        "back" => (anim::locomotion(&anim::Loco { phase: k, speed, armed, dir: Vec2::NEG_Y, ..Default::default() }), 0.0),
                        "side" => (anim::locomotion(&anim::Loco { phase: k, speed, armed, dir: Vec2::X, ..Default::default() }), 0.0),
                        "idle" => (anim::idle(k * 6.0, armed, 0.0), 0.0),
                        "air" => (anim::airborne(1.0 - 2.0 * k, armed), 0.0),
                        "say" => {
                            let who = cast::ALL.iter().find(|w| w.1 == name).unwrap().0;
                            let g = gesture::Gesture::named(what).expect("no such gesture");
                            let mut p = anim::bearing(rig, anim::Manner::of(who), 0.0);
                            gesture::Say { t: k * 2.4, ..gesture::Say::new(g, 2.4) }.over(rig, &mut p, rig::R, true);
                            (p, 0.0)
                        }
                        _ => {
                            let c = &moves[anim::MOVES.iter().find(|x| x.1 == label).expect("no such move").0];
                            (c.at(k * c.len), c.turn(k * c.len))
                        }
                    };
                    let world = place(rig.scale, turn);
                    let s = rig.solve(&pose);
                    rig.joints(&s, &world, &mut list.joints);
                    let mut strings = Strings::default();
                    strings.reset(rig, &s, &world);
                    for _ in 0..40 {
                        strings.step(rig, &s, &world, Vec3::ZERO, 1.0 / 60.0);
                    }
                    strings.joints(rig, &s, &world, &mut list.joints);
                    actor.joints.1 = list.joints.len() as u32 - start;
                    list.actors.push(actor);
                    if gear.is_some() {
                        let h = rig::bone::HAND[rig::R] as usize;
                        let m = world * Mat4::from_rotation_translation(s.rot[h], s.pos[h]) * Mat4::from_translation(-rig.rest[h]) * body::grip(rig, rig::R);
                        actor.key += 100;
                        actor.mesh = 1;
                        actor.joints = (list.joints.len() as u32, 1);
                        list.joints.push(joint(&m));
                        list.actors.push(actor);
                    }
                }
                Doll::Wolf(q) => {
                    use anim::WolfMove::*;
                    let clip = [("bite", Bite), ("pounce", Pounce), ("tail", Tail), ("howl", Howl), ("flinch", Flinch), ("die", Die), ("stagger", Stagger)].into_iter().find(|c| c.0 == label);
                    let pose = match clip {
                        Some((_, c)) => {
                            let c = anim::wolf_clip(c);
                            c.at(k * c.len)
                        }
                        None => anim::wolf_gait(k, speed, 0.0, k * 2.0, if label == "stalk" { 1.0 } else { 0.0 }),
                    };
                    let world = place(1.0, 0.0);
                    let g = q.solve(&pose);
                    q.joints(&g, &world, &mut list.joints);
                    let (rig, s) = (q.tail_rig(), q.tail_solved(&g, pose.tail));
                    let mut strings = Strings::default();
                    strings.reset(&rig, &s, &world);
                    strings.joints(&rig, &s, &world, &mut list.joints);
                    actor.joints.1 = list.joints.len() as u32 - start;
                    list.actors.push(actor);
                }
                Doll::Slime | Doll::Thing => {}
            }
        }
        for i in 0..24 {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        save(&args[1].replace("%", &n.to_string()), size.0, size.1, &read_back(&r.gpu, &tex));
    }
}

/// The whole world with everyone in it, built on all cores.
fn game(lib: &mut Library) -> Game {
    let t0 = std::time::Instant::now();
    let parts = Stage::parts();
    let (world, made) = std::thread::scope(|s| {
        let jobs: Vec<_> = parts.iter().map(|k| s.spawn(move || Stage::make(*k))).collect();
        let world = World::build(Terrain::generate(), lib);
        (world, jobs.into_iter().map(|j| j.join().unwrap()).collect::<Vec<_>>())
    });
    let mut stage = Stage::default();
    for (k, m) in parts.into_iter().zip(made) {
        stage.add(k, m, lib);
    }
    println!("built   {:?}", t0.elapsed());
    Game::new(world, stage)
}

/// Runs the real game from a script and takes pictures:
/// `play out%.png do="at=-150,170,0.8 spawn=slime,2,4 tap=attack wait=0.2 snap ..."`.
fn play(args: &[String]) {
    let mut lib = Library::default();
    let mut g = game(&mut lib);
    let size = arg(args, "size").map(nums).map_or((1280, 720), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(512);
    let mut r = Renderer::new(gpu, FORMAT, size, Quality::HIGH, &g.world.terrain, &leaves, &mut lib);
    g.aspect = size.0 as f32 / size.1 as f32;
    let fps: f32 = arg(args, "fps").map_or(60.0, |v| v.parse().unwrap());
    let log = arg(args, "log").is_some();
    let mut list = DrawList::default();
    let mut input = Input::default();
    let mut shots = 0;
    let btn = |s: &str| BTNS.iter().find(|b| b.0 == s).unwrap_or_else(|| panic!("no button {s}")).1;
    let t0 = std::time::Instant::now();
    let mut frames = 0u32;
    let mut run = |g: &mut Game, input: &mut Input, secs: f32, r: &mut Renderer| {
        for i in 0..(secs * fps).round().max(1.0) as u32 {
            g.update(1.0 / fps, *input);
            input.after();
            let e = g.events();
            if log && e.len() > 2 {
                println!("{:7.2} {e}", g.real);
            }
            g.draw(&mut list, 1.0 / fps);
            r.render(&list, &target);
            frames += 1;
            if i % 6 == 5 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
    };
    let script = arg(args, "do").expect("do=").to_string();
    for word in script.split_whitespace() {
        let (cmd, val) = word.split_once('=').unwrap_or((word, ""));
        match cmd {
            "tap" => {
                input.press(btn(val));
                run(&mut g, &mut input, 0.03, &mut r);
                input.release(btn(val));
            }
            "hold" => input.press(btn(val)),
            "drop" => input.release(btn(val)),
            "mv" => {
                let v = nums(val);
                input.mv = Vec2::new(v[0], v[1]);
            }
            "wait" => run(&mut g, &mut input, val.parse().unwrap(), &mut r),
            "do" => {
                let _ = g.command(&val.replace('_', " "));
            }
            // Prints what the page would be told.
            "say" => println!("{val}: {}", g.command(&val.replace('_', " "))),
            "hud" => println!("hud: {}", g.hud(1280.0, 720.0)),
            "events" => println!("events: {}", g.events()),
            // Lets time pass without drawing it.
            "skip" => {
                let secs: f32 = val.parse().unwrap();
                for _ in 0..(secs * fps) as u32 {
                    g.update(1.0 / fps, input);
                    input.after();
                    let e = g.events();
                    if log && e.len() > 2 {
                        println!("{:7.2} {e}", g.real);
                    }
                }
            }
            "new" => {
                g.new_story(val);
                g.settle_world();
            }
            "until" => {
                // Runs on until a scene, a conversation or neither.
                let ok = |g: &Game| match val {
                    "talk" => g.talk.is_some(),
                    "cine" => g.story.cine.is_some(),
                    _ => !g.quiet(),
                };
                let t0 = g.real;
                while !ok(&g) && g.real < t0 + 30.0 {
                    run(&mut g, &mut input, 0.05, &mut r);
                }
            }
            // One line further: on=2 takes the second answer if there is a choice.
            "on" => {
                let i: usize = val.parse().unwrap_or(1);
                if g.talk.as_ref().is_some_and(|t| !t.picks.is_empty()) {
                    g.talk_pick(i - 1);
                } else {
                    g.talk_next();
                }
            }
            // Clicks through a conversation, taking the first answer each time.
            "through" => {
                for _ in 0..400 {
                    let Some(t) = &g.talk else { break };
                    if t.done() && !t.picks.is_empty() {
                        g.talk_pick(0);
                    } else {
                        g.talk_next();
                    }
                    g.update(1.0 / fps, input);
                }
            }
            "snap" => {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                save(&args[1].replace("%", &shots.to_string()), size.0, size.1, &read_back(&r.gpu, &tex));
                shots += 1;
            }
            "state" => {
                println!(
                    "{:?} hero {:?} t{:.2} hp {:.0}/{:.0} mp {:.0} sp {:.0} pos {:.1} talk {:?} | {}",
                    g.story.beat,
                    g.hero.act,
                    g.hero.t,
                    g.hero.hp,
                    g.sheet.max_hp(),
                    g.hero.mp,
                    g.hero.sp,
                    g.hero.pos,
                    g.talk.as_ref().map(|t| format!("{}: {}", t.who, t.text)),
                    g.foes.iter().map(|f| format!("{} {:?} {:.2} hp {:.0}/{:.0} at {:.1}", f.breed.key(), f.state, f.t, f.hp, f.max, f.pos.distance(g.hero.pos))).collect::<Vec<_>>().join(" | ")
                );
            }
            // Everything about who stands where: see `film.rs`.
            _ if g.direct(word) => {}
            _ => panic!("unknown command {word}"),
        }
    }
    println!("{frames} frames, {:.2} ms each, stats {:?}", t0.elapsed().as_secs_f32() * 1000.0 / frames.max(1) as f32, r.stats());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("map") => {
            let span = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4096.0);
            map(&args[1], span, Vec2::ZERO);
        }
        Some("land") => land(&args),
        Some("who") => who(&args),
        Some("reel") => reel(&args),
        Some("props") => props(&args),
        Some("play") => play(&args),
        _ => println!("usage: shot map out.png [span]\n       shot land out%.png view=x,z,yaw,pitch[,up];... hour=9.5 size=1600,900"),
    }
}
