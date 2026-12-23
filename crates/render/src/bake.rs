//! Resources made once at start-up: atmosphere tables, noise, surface textures
//! and the terrain maps.

use crate::gpu::*;
use crate::shaders as src;
use otherwake_core::foliage::LeafAtlas;
use otherwake_core::mesh::layer;
use otherwake_core::terrain::{Terrain, BIOME, GRID};
use wgpu::*;

const CS: ShaderStages = ShaderStages::COMPUTE;
const RGBA8: TextureFormat = TextureFormat::Rgba8Unorm;

pub struct Atmosphere {
    pub uniform: Buffer,
    pub env: Buffer,
    pub trans: TextureView,
    pub sky: TextureView,
    sky_pipe: ComputePipeline,
    env_pipe: ComputePipeline,
    sky_groups: [BindGroup; 2],
    env_groups: [BindGroup; 2],
}

const SKY_SIZE: (u32, u32) = (192, 144);

impl Atmosphere {
    pub fn new(g: &Gpu, samp: &Sampler) -> Self {
        let m = g.shader("atmo", src::ATMO);
        let uniform = g.buffer("atmo", 80, BufferUsages::UNIFORM);
        let env = g.buffer("env", 160, BufferUsages::STORAGE | BufferUsages::COPY_SRC);
        let lut = |label, w, h| view(&g.texture(Tex::new(label, w, h, HDR, TextureUsages::STORAGE_BINDING)));
        let trans = lut("transmittance", 256, 64);
        let multi = lut("multiple scattering", 32, 32);
        let sky = lut("sky", SKY_SIZE.0, SKY_SIZE.1);
        let (d0, d1) = (lut("dummy", 1, 1), lut("dummy out", 1, 1));
        // A table cannot be read while it is being written: dummies stand in.
        let inputs = |t: &TextureView, m: &TextureView, s: &TextureView| {
            g.bind("atmo in", CS, &[B::Uniform(&uniform), B::Samp(samp), B::Tex(t), B::Tex(m), B::Tex(s)])
        };
        let out = |v: &TextureView| g.bind("atmo out", CS, &[B::Write(v, HDR)]);
        let (i0, o0) = (inputs(&d0, &d0, &d0), out(&trans));
        let (i1, o1) = (inputs(&trans, &d0, &d0), out(&multi));
        let (i2, o2) = (inputs(&trans, &multi, &d0), out(&sky));
        let i3 = inputs(&trans, &multi, &sky);
        let o3 = g.bind("atmo env", CS, &[B::Write(&d1, HDR), B::StorageRw(&env)]);
        let p = |e| g.compute(e, &[&i0.layout, &o0.layout], &m, e);
        let (trans_pipe, multi_pipe, sky_pipe) = (p("cs_trans"), p("cs_multi"), p("cs_sky"));
        g.later(move |enc| {
            let mut c = compute_pass(enc, "atmosphere tables");
            c.set_pipeline(&trans_pipe);
            c.set_bind_group(0, &i0.group, &[]);
            c.set_bind_group(1, &o0.group, &[]);
            c.dispatch_workgroups(32, 8, 1);
            c.set_pipeline(&multi_pipe);
            c.set_bind_group(0, &i1.group, &[]);
            c.set_bind_group(1, &o1.group, &[]);
            c.dispatch_workgroups(4, 4, 1);
        });
        let env_pipe = g.compute("cs_env", &[&i3.layout, &o3.layout], &m, "cs_env");
        Atmosphere {
            sky_pipe,
            env_pipe,
            sky_groups: [i2.group, o2.group],
            env_groups: [i3.group, o3.group],
            uniform,
            env,
            trans,
            sky,
        }
    }

    pub fn update(&self, enc: &mut CommandEncoder) {
        let mut c = compute_pass(enc, "sky");
        c.set_pipeline(&self.sky_pipe);
        c.set_bind_group(0, &self.sky_groups[0], &[]);
        c.set_bind_group(1, &self.sky_groups[1], &[]);
        c.dispatch_workgroups(SKY_SIZE.0 / 8, SKY_SIZE.1 / 8, 1);
        c.set_pipeline(&self.env_pipe);
        c.set_bind_group(0, &self.env_groups[0], &[]);
        c.set_bind_group(1, &self.env_groups[1], &[]);
        c.dispatch_workgroups(1, 1, 1);
    }
}

pub struct Noise {
    pub tex2: TextureView,
    /// Six pictures of clouds.
    pub clouds: TextureView,
}

/// Fills mips 1.. of some rgba8 texture arrays on the GPU, later.
pub fn mipmap(g: &Gpu, all: &[&Texture]) {
    let m = g.shader("mips", src::MIPS);
    let mut pipe = None;
    let mut steps = vec![];
    for tex in all {
        for i in 1..tex.mip_level_count() {
            let (a, b) = (view_mip_array(tex, i - 1), view_mip_array(tex, i));
            let bg = g.bind("mip", CS, &[B::TexArray(&a), B::WriteArray(&b, RGBA8)]);
            pipe.get_or_insert_with(|| g.compute("mip", &[&bg.layout], &m, "cs_mip"));
            let (w, h) = ((tex.width() >> i).max(1), (tex.height() >> i).max(1));
            steps.push((bg.group, [w.div_ceil(8), h.div_ceil(8), tex.depth_or_array_layers()]));
        }
    }
    let Some(pipe) = pipe else { return };
    g.later(move |enc| {
        for (group, [x, y, z]) in &steps {
            let mut c = compute_pass(enc, "mip");
            c.set_pipeline(&pipe);
            c.set_bind_group(0, group, &[]);
            c.dispatch_workgroups(*x, *y, *z);
        }
    });
}

impl Noise {
    pub fn new(g: &Gpu) -> Self {
        let m = g.shader("noise", src::NOISE);
        let n2 = 1024;
        let t2 = g.texture(Tex { mips: 11, ..Tex::new("noise 2d", n2, n2, RGBA8, TextureUsages::STORAGE_BINDING) });
        let (cw, ch, kinds) = (1024, 512, 6);
        let t3 = g.texture(Tex { layers: kinds, mips: 10, ..Tex::new("clouds", cw, ch, RGBA8, TextureUsages::STORAGE_BINDING) });
        let bg = g.bind("noise", CS, &[B::Write(&view_mip(&t2, 0), RGBA8)]);
        let cg = g.bind("clouds", CS, &[B::WriteArray(&view_mip_array(&t3, 0), RGBA8)]);
        let flat = g.compute("noise 2d", &[&bg.layout], &m, "cs_2d");
        let heap = g.compute("clouds", &[&cg.layout], &g.shader("clouds", src::CUMULUS), "cs");
        g.later(move |enc| {
            let mut c = compute_pass(enc, "noise");
            c.set_bind_group(0, &bg.group, &[]);
            c.set_pipeline(&flat);
            c.dispatch_workgroups(n2 / 8, n2 / 8, 1);
            c.set_bind_group(0, &cg.group, &[]);
            c.set_pipeline(&heap);
            c.dispatch_workgroups(cw / 8, ch / 8, kinds);
        });
        mipmap(g, &[&t2, &t3]);
        Noise { tex2: view(&t2), clouds: view_array(&t3) }
    }
}

/// Group 1 of everything drawn into the G-buffer.
pub fn materials(g: &Gpu, terrain: &Terrain, leaves: &LeafAtlas, tex_size: u32) -> Bound {
    // Surface textures, synthesised on the GPU.
    let m = g.shader("texsynth", src::TEXSYNTH);
    let mips = tex_size.ilog2() + 1;
    let arr = |label| {
        g.texture(Tex { layers: layer::COUNT, mips, ..Tex::new(label, tex_size, tex_size, RGBA8, TextureUsages::STORAGE_BINDING) })
    };
    let (alb, nor) = (arr("surface albedo"), arr("surface normal"));
    let (wa, wn) = (view_mip_array(&alb, 0), view_mip_array(&nor, 0));
    let relief = view(&g.texture(Tex::new("relief", tex_size, tex_size, HDR, TextureUsages::STORAGE_BINDING)));
    let rm = g.shader("relief", src::RELIEF);
    let mut to_normal = None;
    for i in 0..layer::COUNT {
        let p = g.buffer_init("layer", bytemuck::bytes_of(&[i, tex_size, 0, 0]), BufferUsages::UNIFORM);
        let a = g.bind("texsynth", CS, &[B::Uniform(&p), B::WriteArray(&wa, RGBA8), B::Write(&relief, HDR)]);
        let b = g.bind("relief", CS, &[B::Uniform(&p), B::Tex(&relief), B::WriteArray(&wn, RGBA8)]);
        let pa = g.compute_with("texsynth", &[&a.layout], &m, "cs_surface", &[("LAYER", i as f64)]);
        let pb = to_normal.get_or_insert_with(|| g.compute("relief", &[&b.layout], &rm, "cs_normal")).clone();
        // One at a time keeps the browser responsive.
        g.later(move |enc| {
            for (pipe, group) in [(&pa, &a.group), (&pb, &b.group)] {
                let mut c = compute_pass(enc, "surface");
                c.set_pipeline(pipe);
                c.set_bind_group(0, group, &[]);
                c.dispatch_workgroups(tex_size / 8, tex_size / 8, 1);
            }
        });
    }
    mipmap(g, &[&alb, &nor]);

    // Leaf cut-outs come with their own mips, which preserve coverage.
    let n = leaves.size;
    let leaf = |label, data: &Vec<Vec<Vec<u8>>>| {
        let t = g.texture(Tex {
            layers: data.len() as u32,
            mips: data[0].len() as u32,
            ..Tex::new(label, n, n, RGBA8, TextureUsages::COPY_DST)
        });
        for (l, mips) in data.iter().enumerate() {
            for (i, d) in mips.iter().enumerate() {
                g.upload(&t, i as u32, l as u32, n >> i, n >> i, 4, d);
            }
        }
        view_array(&t)
    };
    let (la, ln) = (leaf("leaf albedo", &leaves.albedo), leaf("leaf normal", &leaves.normal));

    let size = GRID as u32;
    let height = g.texture(Tex::new("height", size, size, TextureFormat::R32Float, TextureUsages::COPY_DST));
    g.upload(&height, 0, 0, size, size, 4, bytemuck::cast_slice(&terrain.h));
    let normal = g.texture(Tex::new("terrain normal", size, size, TextureFormat::Rg16Float, TextureUsages::COPY_DST));
    g.upload(&normal, 0, 0, size, size, 4, bytemuck::cast_slice(&terrain.normal_map()));
    let b = BIOME as u32;
    let biome = g.texture(Tex::new("biome", b, b, RGBA8, TextureUsages::COPY_DST));
    g.upload(&biome, 0, 0, b, b, 4, bytemuck::cast_slice(&terrain.biome));

    g.bind(
        "materials",
        ShaderStages::VERTEX_FRAGMENT | CS,
        &[
            B::TexArray(&view_array(&alb)),
            B::TexArray(&view_array(&nor)),
            B::TexArray(&la),
            B::TexArray(&ln),
            B::TexRaw(&view(&height)),
            B::Tex(&view(&normal)),
            B::Tex(&view(&biome)),
        ],
    )
}
