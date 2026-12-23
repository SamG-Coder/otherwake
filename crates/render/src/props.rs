//! Placed models and characters: storage, culling, level of detail and drawing.

use crate::frame::{Volume, CASCADES};
use crate::gpu::*;
use crate::ground::SHADOW_BIAS;
use glam::{Quat, Vec3};
use otherwake_core::foliage::leaf;
use otherwake_core::mesh::{Features, Mesh, SkinVertex, Vertex, SKETCH};
use otherwake_core::scene::{Actor, DrawList, Expression, Inst, Joint, Library};
use std::collections::HashMap;
use std::ops::Range;
use wgpu::*;

const CELL: f32 = 64.0;
const VIEWS: usize = CASCADES + 1;
const RGBA8: TextureFormat = TextureFormat::Rgba8Unorm;

#[derive(Clone, Default)]
struct Geo {
    idx: Range<u32>,
    base: i32,
}

struct Lod {
    solid: Geo,
    leafy: Geo,
    until: f32,
}

struct ModelGpu {
    lods: Vec<Lod>,
    /// Layer in the impostor atlas.
    picture: Option<u32>,
    far: f32,
    center: Vec3,
    radius: f32,
    /// First of `lods.len() + 1` buckets; the last one is the impostor.
    bucket: usize,
    /// Casts no shadow.
    shell: bool,
}

struct Cell {
    lo: Vec3,
    hi: Vec3,
    items: Range<usize>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ActorGpu {
    root: [f32; 4],
    tint: [f32; 4],
    glow: [f32; 4],
    live: Expression,
    face: Features,
    aura: [f32; 4],
}
/// Beyond this distance nobody needs an outline.
const INK_FAR: f32 = 48.0;

struct Pipes {
    solid: RenderPipeline,
    leafy: RenderPipeline,
    imp: RenderPipeline,
    skin: RenderPipeline,
    ink: RenderPipeline,
    aura: RenderPipeline,
    solid_s: RenderPipeline,
    leafy_s: RenderPipeline,
    imp_s: RenderPipeline,
    skin_s: RenderPipeline,
}

/// A growable GPU buffer.
struct Grow {
    buf: Buffer,
    cap: u64,
    usage: BufferUsages,
    label: &'static str,
}

impl Grow {
    fn new(g: &Gpu, label: &'static str, cap: u64, usage: BufferUsages) -> Self {
        Grow { buf: g.buffer(label, cap, usage), cap, usage, label }
    }
    /// Returns true if the buffer was replaced and bind groups must be rebuilt.
    fn write(&mut self, g: &Gpu, data: &[u8]) -> bool {
        let need = data.len() as u64;
        let grew = need > self.cap;
        if grew {
            self.cap = need.next_power_of_two();
            self.buf = g.buffer(self.label, self.cap, self.usage);
        }
        if need > 0 {
            g.queue.write_buffer(&self.buf, 0, data);
        }
        grew
    }
}

pub struct Props {
    vb: Buffer,
    ib: Buffer,
    svb: Buffer,
    sib: Buffer,
    models: Vec<ModelGpu>,
    /// Everybody in full, and the two sketches of them.
    bodies: Vec<[Geo; 3]>,
    /// Which of the three a shadow is made of. The camera's own view decides for each one.
    sketch: [usize; VIEWS],
    faces: Vec<Features>,
    items: Vec<(u16, Inst)>,
    cells: Vec<Cell>,
    buckets: Vec<[Vec<Inst>; VIEWS]>,
    ranges: Vec<[Range<u32>; VIEWS]>,
    insts: Grow,
    joints: Grow,
    actors: Grow,
    group: Bound,
    pub cascade: Vec<BindGroup>,
    pub cascade_layout: BindGroupLayout,
    pipes: Pipes,
    prev: HashMap<u32, (u32, u32)>,
    prev_joints: Vec<Joint>,
    /// Mesh, which of its three forms the camera sees, which views see it at all, and whether
    /// it gets an ink line and an aura.
    drawn: Vec<(u16, usize, [bool; VIEWS], [bool; 2])>,
    pub lod_scale: f32,
    /// The same for shadows.
    pub shadow_lod: f32,
}

/// Many pieces one after another in one buffer. They go to the graphics card one by one, because
/// a phone may not have the room for all of them twice.
struct Pile {
    buf: Buffer,
    at: u64,
}
impl Pile {
    fn new<T>(g: &Gpu, label: &str, n: usize, usage: BufferUsages) -> Pile {
        Pile { buf: g.buffer(label, (n * size_of::<T>()) as u64, usage), at: 0 }
    }
    /// Where they lie, counted in pieces of their own size.
    fn put<T: bytemuck::Pod>(&mut self, g: &Gpu, data: &[T]) -> Range<u32> {
        let from = (self.at / size_of::<T>() as u64) as u32;
        if !data.is_empty() {
            g.queue.write_buffer(&self.buf, self.at, bytemuck::cast_slice(data));
            self.at += size_of_val(data) as u64;
        }
        from..from + data.len() as u32
    }
}

const ATTRS: [VertexAttribute; 5] = [
    VertexAttribute { format: VertexFormat::Float32x3, offset: 0, shader_location: 0 },
    VertexAttribute { format: VertexFormat::Float32x2, offset: 12, shader_location: 1 },
    VertexAttribute { format: VertexFormat::Snorm16x4, offset: 20, shader_location: 2 },
    VertexAttribute { format: VertexFormat::Unorm8x4, offset: 28, shader_location: 3 },
    VertexAttribute { format: VertexFormat::Uint8x4, offset: 32, shader_location: 4 },
];
const SKIN_ATTRS: [VertexAttribute; 8] = [
    ATTRS[0],
    ATTRS[1],
    ATTRS[2],
    ATTRS[3],
    ATTRS[4],
    VertexAttribute { format: VertexFormat::Uint8x4, offset: 36, shader_location: 5 },
    VertexAttribute { format: VertexFormat::Unorm8x4, offset: 40, shader_location: 6 },
    VertexAttribute { format: VertexFormat::Snorm8x4, offset: 44, shader_location: 7 },
];

const PIC: u32 = 256;

/// A model that needs photographing for the impostor atlas.
struct Picture {
    model: usize,
    lo: Vec3,
    hi: Vec3,
    pink: bool,
}

impl Props {
    pub fn new(g: &Gpu, lib: &mut Library, group0: &Bound, mats: &Bound, targets: &[(TextureFormat, Option<BlendState>)]) -> Self {
        // One vertex buffer and one index buffer hold every model.
        let all = || lib.models.iter().flat_map(|m| &m.lods).flat_map(|(p, _)| [&p.solid, &p.leafy]);
        let mut verts = Pile::new::<Vertex>(g, "models", all().map(|m| m.verts.len()).sum(), BufferUsages::VERTEX);
        let mut idx = Pile::new::<u32>(g, "model idx", all().map(|m| m.idx.len()).sum(), BufferUsages::INDEX);
        let mut put = |m: &Mesh| Geo { base: verts.put(g, &m.verts).start as i32, idx: idx.put(g, &m.idx) };
        let mut models = Vec::new();
        let mut bucket = 0;
        let mut pictures: Vec<Picture> = Vec::new();
        for (i, m) in std::mem::take(&mut lib.models).into_iter().enumerate() {
            let (lo, hi) = m.lods[0].0.bounds();
            let picture = (m.impostor > 0.0).then(|| {
                let pink = m.lods[0].0.leafy.verts.first().is_some_and(|v| v.mat[0] & 31 == leaf::SAKURA);
                pictures.push(Picture { model: i, lo, hi, pink });
                pictures.len() as u32 - 1
            });
            let lods: Vec<Lod> = m.lods.iter().map(|(p, d)| Lod { solid: put(&p.solid), leafy: put(&p.leafy), until: *d }).collect();
            let far = m.impostor.max(m.lods.last().unwrap().1);
            let n = lods.len() + 1;
            models.push(ModelGpu { lods, picture, far, center: (lo + hi) * 0.5, radius: (hi - lo).length() * 0.5, bucket, shell: m.shell });
            bucket += n;
        }
        let (vb, ib) = (verts.buf, idx.buf);

        let faces = lib.bodies.iter().map(|b| b.face.unwrap_or_default()).collect();
        let mut verts = Pile::new::<SkinVertex>(g, "bodies", lib.bodies.iter().map(|b| b.verts.len()).sum(), BufferUsages::VERTEX);
        let mut idx = Pile::new::<u32>(g, "body idx", lib.bodies.iter().map(|b| b.idx.len() + b.sketch.iter().map(Vec::len).sum::<usize>()).sum(), BufferUsages::INDEX);
        let bodies = std::mem::take(&mut lib.bodies)
            .into_iter()
            .map(|b| {
                let base = verts.put(g, &b.verts).start as i32;
                let full = Geo { idx: idx.put(g, &b.idx), base };
                let [near, far] = b.sketch.each_ref().map(|s| if s.is_empty() { full.clone() } else { Geo { idx: idx.put(g, s), base } });
                [full, near, far]
            })
            .collect();
        let (svb, sib) = (verts.buf, idx.buf);

        // Bucket the world into cells.
        let mut items = std::mem::take(&mut lib.statics);
        let key = |i: &Inst| ((i.pos[2] / CELL).floor() as i32, (i.pos[0] / CELL).floor() as i32);
        items.sort_by_key(|(m, i)| (key(i), *m));
        let mut cells: Vec<Cell> = Vec::new();
        let mut cur = None;
        for (n, (m, i)) in items.iter().enumerate() {
            if cur != Some(key(i)) {
                cur = Some(key(i));
                cells.push(Cell { lo: Vec3::splat(f32::MAX), hi: Vec3::splat(f32::MIN), items: n..n });
            }
            let c = cells.last_mut().unwrap();
            c.items.end = n + 1;
            let md = &models[*m as usize];
            let r = md.radius * i.scale;
            let p = Vec3::from(i.pos) + Quat::from_array(i.rot) * md.center * i.scale;
            c.lo = c.lo.min(p - r);
            c.hi = c.hi.max(p + r);
        }

        let st = BufferUsages::STORAGE;
        let insts = Grow::new(g, "instances", 48 << 14, st);
        let joints = Grow::new(g, "joints", 48 << 12, st);
        let actors = Grow::new(g, "actors", (size_of::<ActorGpu>() as u64) << 7, st);
        let group = Self::group(g, &insts, &joints, &actors);

        let m = g.shader("scene", crate::shaders::SCENE);
        let buffers = [VertexBufferLayout { array_stride: 36, step_mode: VertexStepMode::Vertex, attributes: &ATTRS }];
        let sbuffers = [VertexBufferLayout { array_stride: size_of::<SkinVertex>() as u64, step_mode: VertexStepMode::Vertex, attributes: &SKIN_ATTRS }];

        let (alb, nor, info) = Self::photograph(g, &m, &buffers, &vb, &ib, &models, &pictures, group0, mats);
        let mut cascade = Vec::new();
        let mut cascade_layout = None;
        for i in 0..CASCADES as u32 {
            let u = g.buffer_init("cascade", bytemuck::bytes_of(&[i, 0, 0, 0]), BufferUsages::UNIFORM);
            let b = g.bind("cascade", ShaderStages::VERTEX_FRAGMENT, &[B::Uniform(&u), B::TexArray(&alb), B::TexArray(&nor), B::Uniform(&info)]);
            cascade.push(b.group);
            cascade_layout = Some(b.layout);
        }
        let cascade_layout = cascade_layout.unwrap();

        let groups = [&group0.layout, &mats.layout, &group.layout, &cascade_layout];
        let main = Pipe { groups: &groups, targets, depth: Some((true, CompareFunction::Greater)), ..Pipe::new("", &m) };
        let shade = |label, vs, fs, buffers| {
            g.pipeline(Pipe {
                groups: &groups,
                vs,
                fs,
                buffers,
                cull: None,
                depth: Some((true, CompareFunction::LessEqual)),
                bias: SHADOW_BIAS,
                ..Pipe::new(label, &m)
            })
        };
        let strip = PrimitiveTopology::TriangleStrip;
        let pipes = Pipes {
            solid: g.pipeline(Pipe { label: "solid", vs: "vs_static", buffers: &buffers, ..main }),
            leafy: g.pipeline(Pipe { label: "leafy", vs: "vs_static", buffers: &buffers, cull: None, ..main }),
            imp: g.pipeline(Pipe { label: "impostor", vs: "vs_imp", fs: Some("fs_imp"), topology: strip, cull: None, ..main }),
            skin: g.pipeline(Pipe { label: "skin", vs: "vs_skin", buffers: &sbuffers, cull: None, ..main }),
            ink: g.pipeline(Pipe { label: "ink", vs: "vs_ink", fs: Some("fs_ink"), buffers: &sbuffers, cull: Some(Face::Front), ..main }),
            aura: g.pipeline(Pipe { label: "aura", vs: "vs_aura", fs: Some("fs_aura"), buffers: &sbuffers, cull: Some(Face::Front), ..main }),
            solid_s: shade("solid shadow", "vs_static_shadow", None, &buffers),
            leafy_s: shade("leafy shadow", "vs_static_shadow", Some("fs_leaf_shadow"), &buffers),
            imp_s: g.pipeline(Pipe {
                groups: &groups,
                vs: "vs_imp_shadow",
                fs: Some("fs_imp_shadow"),
                topology: strip,
                cull: None,
                depth: Some((true, CompareFunction::LessEqual)),
                bias: SHADOW_BIAS,
                ..Pipe::new("impostor shadow", &m)
            }),
            skin_s: shade("skin shadow", "vs_skin_shadow", None, &sbuffers),
        };
        Props {
            vb,
            ib,
            svb,
            sib,
            models,
            bodies,
            sketch: [0; VIEWS],
            faces,
            items,
            cells,
            buckets: (0..bucket).map(|_| Default::default()).collect(),
            ranges: vec![std::array::from_fn(|_| 0..0); bucket],
            insts,
            joints,
            actors,
            group,
            cascade,
            cascade_layout,
            pipes,
            prev: HashMap::new(),
            prev_joints: Vec::new(),
            drawn: Vec::new(),
            lod_scale: 1.0,
            shadow_lod: 1.0,
        }
    }

    fn group(g: &Gpu, i: &Grow, j: &Grow, a: &Grow) -> Bound {
        g.bind("scene", ShaderStages::VERTEX_FRAGMENT, &[B::Storage(&i.buf), B::Storage(&j.buf), B::Storage(&a.buf)])
    }

    /// Renders eight views of each tree into an atlas.
    #[allow(clippy::too_many_arguments)]
    fn photograph(
        g: &Gpu,
        m: &ShaderModule,
        buffers: &[VertexBufferLayout],
        vb: &Buffer,
        ib: &Buffer,
        models: &[ModelGpu],
        pictures: &[Picture],
        group0: &Bound,
        mats: &Bound,
    ) -> (TextureView, TextureView, Buffer) {
        let n = pictures.len().max(1) as u32;
        let use_ = TextureUsages::RENDER_ATTACHMENT | TextureUsages::STORAGE_BINDING;
        let arr = |label| g.texture(Tex { layers: n, mips: 7, ..Tex::new(label, PIC * 4, PIC * 2, RGBA8, use_) });
        let (alb, nor) = (arr("impostor albedo"), arr("impostor normal"));
        let depth = view(&g.texture(Tex::new("impostor depth", PIC * 4, PIC * 2, DEPTH, TextureUsages::RENDER_ATTACHMENT)));
        let mut info = [[0.0f32; 4]; 16];
        let mut pipe = None;
        for (l, pic) in pictures.iter().enumerate() {
            let (l, lo, hi) = (l as u32, pic.lo, pic.hi);
            let lod = &models[pic.model].lods[0];
            let c = Vec3::new(0.0, (lo.y + hi.y) * 0.5, 0.0);
            let hw = lo.x.abs().max(hi.x.abs()).max(lo.z.abs()).max(hi.z.abs()) * 1.12;
            let hh = (hi.y - lo.y) * 0.5 * 1.02;
            info[l as usize] = [hw, hh, c.y, 0.0];
            let one = |t: &Texture| {
                t.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: l,
                    array_layer_count: Some(1),
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            };
            let (va, vn) = (one(&alb), one(&nor));
            // Empty texels take the foliage's average colour, so edges do not go dark.
            let bg = if pic.pink { [0.88, 0.68, 0.74, 0.0] } else { [0.27, 0.36, 0.16, 0.0] };
            let mut sides = vec![];
            for k in 0..8u32 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let f = Vec3::new(a.sin(), 0.0, a.cos());
                let right = Vec3::Y.cross(f);
                let data = [right.extend(1.0 / hw), Vec3::Y.extend(1.0 / hh), f.extend(1.0 / (hw * 1.5)), c.extend(1.0)];
                let u = g.buffer_init("bake view", bytemuck::cast_slice(&data), BufferUsages::UNIFORM);
                let bg = g.bind("bake", ShaderStages::VERTEX, &[B::Uniform(&u)]);
                pipe.get_or_insert_with(|| {
                    g.pipeline(Pipe {
                        groups: &[&group0.layout, &mats.layout, &bg.layout],
                        vs: "vs_bake",
                        fs: Some("fs_bake"),
                        buffers,
                        targets: &[(RGBA8, None), (RGBA8, None)],
                        cull: None,
                        depth: Some((true, CompareFunction::Greater)),
                        ..Pipe::new("impostor bake", m)
                    })
                });
                sides.push(bg.group);
            }
            let pipe = pipe.clone().unwrap();
            let (g0, g1, vb, ib, depth) = (group0.group.clone(), mats.group.clone(), vb.clone(), ib.clone(), depth.clone());
            let parts: Vec<(Range<u32>, i32)> = [&lod.solid, &lod.leafy].into_iter().filter(|g| !g.idx.is_empty()).map(|g| (g.idx.clone(), g.base)).collect();
            g.later(move |enc| {
                let mut p = pass(enc, "impostor", &[color_attachment(&va, Some(bg)), color_attachment(&vn, Some([0.5, 0.8, 0.5, 0.6]))], depth_attachment(&depth, Some(0.0)));
                p.set_pipeline(&pipe);
                p.set_bind_group(0, &g0, &[]);
                p.set_bind_group(1, &g1, &[]);
                p.set_vertex_buffer(0, vb.slice(..));
                p.set_index_buffer(ib.slice(..), IndexFormat::Uint32);
                for (k, side) in sides.iter().enumerate() {
                    let (x, y) = (k as u32 % 4 * PIC, k as u32 / 4 * PIC);
                    p.set_bind_group(2, side, &[]);
                    p.set_viewport(x as f32, y as f32, PIC as f32, PIC as f32, 0.0, 1.0);
                    p.set_scissor_rect(x, y, PIC, PIC);
                    for (idx, base) in &parts {
                        p.draw_indexed(idx.clone(), *base, 0..1);
                    }
                }
            });
        }
        if !pictures.is_empty() {
            crate::bake::mipmap(g, &[&alb, &nor]);
        }
        let info = g.buffer_init("impostor info", bytemuck::cast_slice(&info), BufferUsages::UNIFORM);
        (view_array(&alb), view_array(&nor), info)
    }

    /// Sorts everything visible into per-model, per-detail buckets. `px` is how many pixels a
    /// metre has that is a metre away.
    pub fn prepare(&mut self, g: &Gpu, list: &DrawList, px: f32, view: &dyn Volume, beams: [Option<(&dyn Volume, f32)>; CASCADES]) {
        for b in &mut self.buckets {
            b.iter_mut().for_each(|v| v.clear());
        }
        let cam = list.view.pos;
        let k = self.lod_scale;
        let (models, buckets) = (&self.models, &mut self.buckets);

        // The camera's view, cross-fading between levels of detail.
        let mut add = |m: u16, i: &Inst| {
            let md = &models[m as usize];
            let p = Vec3::from(i.pos);
            let d = p.distance(cam);
            if d > md.far * k {
                return;
            }
            let c = p + Quat::from_array(i.rot) * md.center * i.scale;
            if !view.sphere(c, md.radius * i.scale) {
                return;
            }
            let n = md.lods.len();
            for (l, lod) in md.lods.iter().enumerate() {
                let end = lod.until * k;
                if d >= end {
                    continue;
                }
                let mut o = *i;
                let f = (end - d) / (end * 0.12);
                if f < 1.0 {
                    o.par[1] = f.max(0.004);
                    buckets[md.bucket + l][0].push(o);
                    if l + 1 < n || md.picture.is_some() {
                        o.par[1] = -f;
                        if l + 1 == n {
                            o.par[3] = md.picture.unwrap() as f32;
                        }
                        buckets[md.bucket + l + 1][0].push(o);
                    }
                } else {
                    buckets[md.bucket + l][0].push(o);
                }
                return;
            }
            if let Some(pic) = md.picture {
                let mut o = *i;
                o.par[3] = pic as f32;
                buckets[md.bucket + n][0].push(o);
            }
        };
        for c in &self.cells {
            let near = cam.clamp(c.lo, c.hi).distance(cam);
            if near > 3300.0 || !view.aabb(c.lo, c.hi) {
                continue;
            }
            for (m, i) in &self.items[c.items.clone()] {
                add(*m, i);
            }
        }
        for (m, i) in &list.props {
            add(*m, i);
        }

        // Shadow casters: hard cuts, nothing smaller than a few texels, and never more detail than on High.
        let k = self.shadow_lod;
        for (ci, b) in beams.iter().enumerate() {
            let Some((beam, texel)) = b else { continue };
            self.sketch[ci + 1] = SKETCH.iter().rposition(|cube| *cube < texel * 0.6).map_or(0, |n| n + 1);
            let mut add = |m: u16, i: &Inst| {
                let md = &models[m as usize];
                let r = md.radius * i.scale;
                if r < texel * 1.8 || md.shell {
                    return;
                }
                let p = Vec3::from(i.pos);
                let d = p.distance(cam);
                let c = p + Quat::from_array(i.rot) * md.center * i.scale;
                if !beam.sphere(c, r) {
                    return;
                }
                let mut o = *i;
                let n = md.lods.len();
                for (l, lod) in md.lods.iter().enumerate() {
                    if d < lod.until * k {
                        buckets[md.bucket + l][ci + 1].push(o);
                        return;
                    }
                }
                if let Some(pic) = md.picture {
                    o.par[3] = pic as f32;
                    buckets[md.bucket + n][ci + 1].push(o);
                }
            };
            for c in &self.cells {
                if beam.aabb(c.lo, c.hi) {
                    for (m, i) in &self.items[c.items.clone()] {
                        add(*m, i);
                    }
                }
            }
            for (m, i) in &list.props {
                add(*m, i);
            }
        }

        // Near things first: what they hide costs nothing.
        for b in &mut self.buckets {
            b[0].sort_unstable_by(|a, b| Vec3::from(a.pos).distance_squared(cam).total_cmp(&Vec3::from(b.pos).distance_squared(cam)));
        }
        let total: usize = self.buckets.iter().flat_map(|b| b.iter().map(|v| v.len())).sum();
        let mut all: Vec<Inst> = Vec::with_capacity(total);
        for (b, r) in self.buckets.iter().zip(&mut self.ranges) {
            for v in 0..VIEWS {
                let s = all.len() as u32;
                all.extend_from_slice(&b[v]);
                r[v] = s..all.len() as u32;
            }
        }
        let mut grew = self.insts.write(g, bytemuck::cast_slice(&all));

        // Characters. Last frame's joints follow this frame's, for motion vectors.
        let now = list.joints.len() as u32;
        let mut joints = list.joints.clone();
        joints.extend_from_slice(&self.prev_joints);
        let mut next = HashMap::new();
        let actors: Vec<ActorGpu> = list
            .actors
            .iter()
            .map(|a: &Actor| {
                next.insert(a.key, a.joints);
                let old = match self.prev.get(&a.key) {
                    Some((s, n)) if *n == a.joints.1 && !list.cut => now + s,
                    _ => a.joints.0,
                };
                ActorGpu {
                    root: [(a.joints.0 * 3) as f32, (old * 3) as f32, a.dissolve, a.flash],
                    tint: a.tint.extend(a.spectral).into(),
                    glow: a.glow.extend(a.rim).into(),
                    live: a.face,
                    face: self.faces[a.mesh as usize],
                    aura: a.aura.into(),
                }
            })
            .collect();
        self.prev = next;
        self.prev_joints.clone_from(&list.joints);
        grew |= self.joints.write(g, bytemuck::cast_slice(&joints));
        grew |= self.actors.write(g, bytemuck::cast_slice(&actors));
        self.drawn.clear();
        self.drawn.extend(list.actors.iter().map(|a| {
            let mut v = [false; VIEWS];
            v[0] = view.sphere(a.center, a.radius);
            for (i, b) in beams.iter().enumerate() {
                // Figures made of light cast no shadow.
                v[i + 1] = a.spectral < 0.5 && a.dissolve < 0.6 && b.is_some_and(|b| b.0.sphere(a.center, a.radius));
            }
            // Where a whole cube is smaller than a pixel, one corner in it is enough.
            let d = (a.center.distance(cam) - a.radius).max(0.1);
            let form = SKETCH.iter().rposition(|cube| cube * px < d * 0.7).map_or(0, |n| n + 1);
            (a.mesh, form, v, [a.spectral < 0.5 && a.center.distance(cam) < INK_FAR + a.radius, a.aura.w > 0.01])
        }));
        if grew {
            self.group = Self::group(g, &self.insts, &self.joints, &self.actors);
        }
    }

    /// `v` 0 is the camera, 1.. are shadow cascades.
    pub fn draw(&self, p: &mut RenderPass, v: usize) {
        p.set_bind_group(2, &self.group.group, &[]);
        p.set_bind_group(3, &self.cascade[v.saturating_sub(1)], &[]);
        p.set_vertex_buffer(0, self.vb.slice(..));
        p.set_index_buffer(self.ib.slice(..), IndexFormat::Uint32);
        let (solid, leafy, imp, skin) = if v == 0 {
            (&self.pipes.solid, &self.pipes.leafy, &self.pipes.imp, &self.pipes.skin)
        } else {
            (&self.pipes.solid_s, &self.pipes.leafy_s, &self.pipes.imp_s, &self.pipes.skin_s)
        };
        for (pipe, leaves) in [(solid, false), (leafy, true)] {
            p.set_pipeline(pipe);
            for m in &self.models {
                for (l, lod) in m.lods.iter().enumerate() {
                    let r = &self.ranges[m.bucket + l][v];
                    let geo = if leaves { &lod.leafy } else { &lod.solid };
                    if !r.is_empty() && !geo.idx.is_empty() {
                        p.draw_indexed(geo.idx.clone(), geo.base, r.clone());
                    }
                }
            }
        }
        p.set_pipeline(imp);
        for m in &self.models {
            let r = &self.ranges[m.bucket + m.lods.len()][v];
            if !r.is_empty() {
                p.draw(0..4, r.clone());
            }
        }
        p.set_pipeline(skin);
        p.set_vertex_buffer(0, self.svb.slice(..));
        p.set_index_buffer(self.sib.slice(..), IndexFormat::Uint32);
        // The bodies, their outlines, and what pours off them.
        for pass in 0..if v == 0 { 3 } else { 1 } {
            match pass {
                1 => p.set_pipeline(&self.pipes.ink),
                2 => p.set_pipeline(&self.pipes.aura),
                _ => {}
            }
            for (i, (mesh, form, vis, extra)) in self.drawn.iter().enumerate() {
                if vis[v] && (pass == 0 || extra[pass - 1]) {
                    let geo = &self.bodies[*mesh as usize][if v == 0 { *form } else { self.sketch[v] }];
                    p.draw_indexed(geo.idx.clone(), geo.base, i as u32..i as u32 + 1);
                }
            }
        }
    }

    pub fn stats(&self) -> (usize, usize) {
        let count = |v: usize| self.ranges.iter().map(|r| r[v].len()).sum::<usize>();
        (count(0), (1..VIEWS).map(count).sum())
    }
}
