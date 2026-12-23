//! The renderer: deferred shading with cascaded shadows, volumetric clouds and
//! light shafts, screen-space reflections, temporal anti-aliasing and bloom.

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

mod bake;
mod frame;
mod fx;
mod gpu;
mod grass;
mod ground;
mod props;
mod shaders;

use bake::{Atmosphere, Noise};
use frame::*;
use fx::Fx;
use glam::{Mat4, Vec2, Vec3, Vec4};
use gpu::*;
pub use gpu::Gpu;
use shaders as src;
use grass::Grass;
use ground::Ground;
use otherwake_core::foliage::LeafAtlas;
use otherwake_core::scene::{DrawList, Library, Light};
use otherwake_core::terrain::Terrain;
use props::Props;
use wgpu::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// Fraction of the output resolution that the scene is rendered at.
    pub scale: f32,
    pub shadow_size: u32,
    pub texture_size: u32,
    pub grass: f32,
    pub lod: f32,
}

impl Quality {
    pub const LOW: Quality = Quality { scale: 0.62, shadow_size: 1024, texture_size: 512, grass: 0.35, lod: 0.65 };
    pub const MEDIUM: Quality = Quality { scale: 0.8, shadow_size: 1536, texture_size: 512, grass: 0.65, lod: 0.85 };
    pub const HIGH: Quality = Quality { scale: 1.0, shadow_size: 2048, texture_size: 1024, grass: 1.0, lod: 1.0 };
    pub const ULTRA: Quality = Quality { scale: 1.0, shadow_size: 3072, texture_size: 1024, grass: 1.5, lod: 1.25 };
}

const GBUF: [(TextureFormat, Option<BlendState>); 4] = [
    (TextureFormat::Rgba8UnormSrgb, None),
    (TextureFormat::Rgb10a2Unorm, None),
    (TextureFormat::Rgba8Unorm, None),
    (TextureFormat::Rg16Float, None),
];
const AO_FORMAT: TextureFormat = TextureFormat::Rg16Float;
const TILES: (u32, u32) = (16, 9);
const BLOOM_MIPS: u32 = 6;

/// Everything that depends on the output size.
struct Targets {
    w: u32,
    h: u32,
    gbuf: [TextureView; 4],
    depth: TextureView,
    ao: [TextureView; 2],
    vol: TextureView,
    hdr: (Texture, TextureView),
    copy: Texture,
    hist: [(Texture, TextureView); 2],
    resolved: (Texture, TextureView),
    bloom: Vec<TextureView>,
    g_ssao: BindGroup,
    g_blur: BindGroup,
    g_light: BindGroup,
    g_water: BindGroup,
    g_vol: BindGroup,
    g_vol_apply: BindGroup,
    g_taa: [BindGroup; 2],
    g_lens: [BindGroup; 2],
    g_fx: BindGroup,
    g_down: Vec<BindGroup>,
    g_up: Vec<BindGroup>,
    g_final: BindGroup,
    g_exposure: BindGroup,
}

struct Layouts {
    ssao: BindGroupLayout,
    blur: BindGroupLayout,
    light: BindGroupLayout,
    water: BindGroupLayout,
    vol: BindGroupLayout,
    vol_apply: BindGroupLayout,
    fx: BindGroupLayout,
    post: BindGroupLayout,
    exposure: BindGroupLayout,
}

struct Passes {
    ssao: RenderPipeline,
    blur: RenderPipeline,
    light: RenderPipeline,
    water: RenderPipeline,
    wet: RenderPipeline,
    rain: RenderPipeline,
    vol: RenderPipeline,
    vol_apply: RenderPipeline,
    taa: RenderPipeline,
    lens: RenderPipeline,
    down: RenderPipeline,
    up: RenderPipeline,
    finish: RenderPipeline,
    exposure: ComputePipeline,
}

/// Fixed inputs of the size-dependent bind groups.
struct Shared {
    samp_cmp: Sampler,
    shadow_array: TextureView,
    lights: Buffer,
    tiles: Buffer,
    exposure: Buffer,
    black: TextureView,
    white_depth: TextureView,
}

pub struct Renderer {
    pub gpu: Gpu,
    pub quality: Quality,
    out: (u32, u32),
    frame_buf: Buffer,
    group0: Bound,
    mats: Bound,
    atmosphere: Atmosphere,
    ground: Ground,
    props: Props,
    grass: Grass,
    fx: Fx,
    shared: Shared,
    shadow_layers: Vec<TextureView>,
    layouts: Layouts,
    passes: Passes,
    targets: Targets,
    cascades: Cascades,
    prev_view_proj: Mat4,
    frame: u32,
    age: u32,
}

/// Creates bind groups for a list of resources, making the layout on first use.
fn vf(g: &Gpu, label: &str, items: &[B]) -> Bound {
    g.bind(label, ShaderStages::VERTEX_FRAGMENT, items)
}

impl Drop for Targets {
    /// The browser would tidy them away some day. A phone needs the room at once.
    fn drop(&mut self) {
        let all = self.gbuf.iter().chain(&self.ao).chain([&self.depth, &self.vol, &self.hdr.1, &self.hist[0].1, &self.hist[1].1, &self.resolved.1, &self.bloom[0]]);
        all.for_each(|v| v.texture().destroy());
        self.copy.destroy();
    }
}

impl Targets {
    fn new(g: &Gpu, s: &Shared, env: &Buffer, w: u32, h: u32) -> (Targets, Layouts) {
        let ra = TextureUsages::RENDER_ATTACHMENT;
        let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
        let t = |label, w, h, f| view(&g.texture(Tex::new(label, w, h, f, ra)));
        let full = |label, extra| {
            let t = g.texture(Tex::new(label, w, h, HDR, ra | extra));
            let v = view(&t);
            (t, v)
        };
        let gbuf = [0, 1, 2, 3].map(|i| t(["albedo", "normal", "surface", "velocity"][i], w, h, GBUF[i].0));
        let depth = t("depth", w, h, DEPTH);
        let ao = [t("ao raw", hw, hh, AO_FORMAT), t("ao", hw, hh, AO_FORMAT)];
        let vol = t("shafts", hw, hh, HDR);
        let hdr = full("hdr", TextureUsages::COPY_SRC);
        let copy = full("hdr copy", TextureUsages::COPY_DST);
        let hist = [full("history a", TextureUsages::COPY_SRC), full("history b", TextureUsages::COPY_SRC)];
        let resolved = full("resolved", TextureUsages::COPY_DST);
        let mips = BLOOM_MIPS.min(hw.min(hh).max(1).ilog2().max(1));
        let bt = g.texture(Tex { mips, ..Tex::new("bloom", hw, hh, HDR, ra) });
        let bloom: Vec<TextureView> = (0..mips).map(|m| view_mip(&bt, m)).collect();

        let ssao = vf(g, "ssao", &[B::Depth(&depth), B::Tex(&gbuf[1])]);
        let blur = vf(g, "blur", &[B::Tex(&ao[0])]);
        let light = vf(
            g,
            "lighting",
            &[
                B::Tex(&gbuf[0]),
                B::Tex(&gbuf[1]),
                B::Tex(&gbuf[2]),
                B::Depth(&depth),
                B::DepthArray(&s.shadow_array),
                B::SampCmp(&s.samp_cmp),
                B::Tex(&ao[1]),
                B::Storage(&s.lights),
                B::Storage(&s.tiles),
            ],
        );
        let water = vf(g, "water", &[B::Depth(&depth), B::Tex(&copy.1), B::DepthArray(&s.shadow_array), B::SampCmp(&s.samp_cmp), B::Tex(&gbuf[1]), B::Tex(&gbuf[2])]);
        let volume = vf(g, "volume", &[B::Depth(&depth), B::DepthArray(&s.shadow_array), B::SampCmp(&s.samp_cmp), B::Storage(&s.lights)]);
        let vol_apply = vf(g, "volume apply", &[B::Tex(&vol)]);
        let post = |a: &TextureView, b: &TextureView, c: &TextureView, d: &TextureView| vf(g, "post", &[B::Tex(a), B::Tex(b), B::Tex(c), B::Depth(d)]);
        let taa = [1, 0].map(|old: usize| post(&hdr.1, &hist[old].1, &gbuf[3], &depth));
        let simple = |a: &TextureView, b: &TextureView| post(a, b, &s.black, &s.white_depth);
        let g_lens = [0, 1].map(|new: usize| post(&hist[new].1, &s.black, &s.black, &depth).group);
        let g_down = (0..mips as usize).map(|i| simple(if i == 0 { &resolved.1 } else { &bloom[i - 1] }, &s.black).group).collect();
        let g_up = (0..mips as usize - 1).map(|i| simple(&bloom[i + 1], &s.black).group).collect();
        let fin = simple(&resolved.1, &bloom[0]);
        let exposure = g.bind(
            "exposure",
            ShaderStages::COMPUTE,
            &[B::Tex(&bloom[mips as usize - 1]), B::StorageRw(env), B::Uniform(&s.exposure)],
        );
        let fx = vf(g, "fx depth", &[B::Depth(&depth), B::Tex(&gbuf[2])]);
        let [t0, t1] = taa;
        let layouts = Layouts {
            ssao: ssao.layout,
            blur: blur.layout,
            light: light.layout,
            water: water.layout,
            vol: volume.layout,
            vol_apply: vol_apply.layout,
            fx: fx.layout,
            post: fin.layout,
            exposure: exposure.layout,
        };
        let targets = Targets {
            w,
            h,
            gbuf,
            depth,
            ao,
            vol,
            hdr,
            copy: copy.0,
            hist,
            resolved,
            bloom,
            g_ssao: ssao.group,
            g_blur: blur.group,
            g_light: light.group,
            g_water: water.group,
            g_vol: volume.group,
            g_vol_apply: vol_apply.group,
            g_taa: [t0.group, t1.group],
            g_lens,
            g_fx: fx.group,
            g_down,
            g_up,
            g_final: fin.group,
            g_exposure: exposure.group,
        };
        (targets, layouts)
    }
}

impl Renderer {
    /// Limits the renderer needs beyond WebGPU's defaults: none.
    pub fn limits() -> Limits {
        Limits::default()
    }

    pub fn new(gpu: Gpu, format: TextureFormat, size: (u32, u32), quality: Quality, terrain: &Terrain, leaves: &LeafAtlas, lib: &mut Library) -> Self {
        let g = &gpu;
        let sampler = |mode, compare| {
            g.device.create_sampler(&SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                address_mode_w: mode,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                anisotropy_clamp: if compare { 1 } else { 8 },
                compare: compare.then_some(CompareFunction::LessEqual),
                ..Default::default()
            })
        };
        let samp = sampler(AddressMode::Repeat, false);
        let samp_clamp = sampler(AddressMode::ClampToEdge, false);
        let samp_cmp = sampler(AddressMode::ClampToEdge, true);

        let atmosphere = Atmosphere::new(g, &samp_clamp);
        let noise = Noise::new(g);
        let frame_buf = g.buffer("frame", std::mem::size_of::<Frame>() as u64, BufferUsages::UNIFORM);
        let group0 = g.bind(
            "frame",
            ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE,
            &[
                B::Uniform(&frame_buf),
                B::Samp(&samp),
                B::Samp(&samp_clamp),
                B::Tex(&atmosphere.trans),
                B::Tex(&atmosphere.sky),
                B::Storage(&atmosphere.env),
                B::Tex(&noise.tex2),
                B::TexArray(&noise.clouds),
            ],
        );
        let mats = bake::materials(g, terrain, leaves, quality.texture_size);

        let sm = g.texture(Tex { layers: CASCADES as u32, ..Tex::new("shadow map", quality.shadow_size, quality.shadow_size, DEPTH, TextureUsages::RENDER_ATTACHMENT) });
        let shadow_layers = (0..CASCADES as u32).map(|i| view_layer(&sm, i)).collect();
        let black = g.texture(Tex::new("black", 1, 1, TextureFormat::Rgba8Unorm, TextureUsages::COPY_DST));
        g.upload(&black, 0, 0, 1, 1, 4, &[0; 4]);
        let shared = Shared {
            samp_cmp,
            shadow_array: view_array(&sm),
            lights: g.buffer("lights", 64 * 32, BufferUsages::STORAGE),
            tiles: g.buffer("light tiles", (TILES.0 * TILES.1 * 8) as u64, BufferUsages::STORAGE),
            exposure: g.buffer("exposure", 16, BufferUsages::UNIFORM),
            black: view(&black),
            white_depth: view(&g.texture(Tex::new("dummy depth", 1, 1, DEPTH, TextureUsages::RENDER_ATTACHMENT))),
        };
        let (w, h) = scaled(size, quality.scale);
        let (targets, layouts) = Targets::new(g, &shared, &atmosphere.env, w, h);

        let mut props = Props::new(g, lib, &group0, &mats, &GBUF);
        props.lod_scale = quality.lod;
        // Fewer texels show less.
        props.shadow_lod = quality.lod.min(1.0) * (quality.shadow_size as f32 / 2048.0).min(1.0);
        let ground = Ground::new(g, terrain, &group0.layout, &mats.layout, &props.cascade_layout, &GBUF);
        let grass = Grass::new(g, &group0.layout, &mats.layout, &GBUF, quality.grass);
        let fx = Fx::new(g, &group0.layout, &layouts.fx);
        let passes = Self::pipelines(g, &group0.layout, &layouts, format);
        Renderer {
            quality,
            out: size,
            frame_buf,
            group0,
            mats,
            atmosphere,
            ground,
            props,
            grass,
            fx,
            shared,
            shadow_layers,
            layouts,
            passes,
            targets,
            cascades: Cascades::default(),
            prev_view_proj: Mat4::IDENTITY,
            frame: 0,
            age: 0,
            gpu,
        }
    }

    fn pipelines(g: &Gpu, g0: &BindGroupLayout, l: &Layouts, format: TextureFormat) -> Passes {
        let ssao = g.shader("ssao", src::SSAO);
        let light = g.shader("lighting", src::LIGHTING);
        let water = g.shader("water", src::WATER);
        let volume = g.shader("volume", src::VOLUME);
        let post = g.shader("post", src::POST);
        let exposure = g.shader("exposure", src::EXPOSURE);
        Passes {
            ssao: g.fullscreen("ssao", &[g0, &l.ssao], &ssao, "fs", &[(AO_FORMAT, None)]),
            blur: g.fullscreen("ao blur", &[g0, &l.ssao, &l.blur], &ssao, "fs_blur", &[(AO_FORMAT, None)]),
            light: g.fullscreen("lighting", &[g0, &l.light], &light, "fs", &[(HDR, None)]),
            water: g.pipeline(Pipe {
                groups: &[g0, &l.water],
                targets: &[(HDR, None)],
                cull: None,
                depth: Some((false, CompareFunction::Greater)),
                ..Pipe::new("water", &water)
            }),
            wet: g.fullscreen("wet floor", &[g0, &l.water], &water, "fs_wet", &[(HDR, None)]),
            rain: g.fullscreen("rain", &[g0, &l.water], &water, "fs_rain", &[(HDR, Some(ADD))]),
            vol: g.fullscreen("shafts", &[g0, &l.vol], &volume, "fs", &[(HDR, None)]),
            vol_apply: g.fullscreen("shafts apply", &[g0, &l.vol, &l.vol_apply], &volume, "fs_apply", &[(HDR, Some(ADD))]),
            taa: g.fullscreen("taa", &[g0, &l.post], &post, "fs_taa", &[(HDR, None)]),
            lens: g.fullscreen("lens", &[g0, &l.post], &post, "fs_lens", &[(HDR, None)]),
            down: g.fullscreen("bloom down", &[g0, &l.post], &post, "fs_down", &[(HDR, None)]),
            up: g.fullscreen("bloom up", &[g0, &l.post], &post, "fs_up", &[(HDR, Some(ADD))]),
            finish: g.fullscreen("final", &[g0, &l.post], &post, "fs_final", &[(format, None)]),
            exposure: g.compute("exposure", &[&l.exposure], &exposure, "cs"),
        }
    }

    pub fn resize(&mut self, size: (u32, u32)) {
        let (w, h) = scaled(size, self.quality.scale);
        self.out = size;
        if (w, h) != (self.targets.w, self.targets.h) {
            let (t, l) = Targets::new(&self.gpu, &self.shared, &self.atmosphere.env, w, h);
            self.targets = t;
            self.layouts = l;
            self.age = 0;
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        if (scale - self.quality.scale).abs() > 1e-3 {
            self.quality.scale = scale;
            self.resize(self.out);
        }
    }

    /// Visible instances and shadow-casting instances in the last frame.
    pub fn stats(&self) -> (usize, usize) {
        self.props.stats()
    }

    fn tiles(&self, cam: &Cam, list: &DrawList) -> (Vec<Light>, Vec<[u32; 2]>) {
        // Keep the 64 lights that matter most from here.
        let mut lights: Vec<(f32, Light)> = list
            .lights
            .iter()
            .filter_map(|l| {
                let q = Vec3::from(l.pos) - cam.pos;
                let z = q.dot(cam.fwd);
                (z > -l.radius && z < 420.0).then(|| (q.length() - l.radius, *l))
            })
            .collect();
        lights.sort_by(|a, b| a.0.total_cmp(&b.0));
        lights.truncate(64);
        let mut mask = vec![[0u32; 2]; (TILES.0 * TILES.1) as usize];
        for (n, (_, l)) in lights.iter().enumerate() {
            let q = Vec3::from(l.pos) - cam.pos;
            let (z, r) = (q.dot(cam.fwd), l.radius);
            // Columns and rows whose bounding planes the sphere touches.
            let span = |x: f32, tan: f32, count: u32| {
                let edge = |i: u32| {
                    let t = (i as f32 / count as f32 * 2.0 - 1.0) * tan;
                    (x - t * z) / (1.0 + t * t).sqrt()
                };
                let mut lo = 0;
                let mut hi = count;
                while lo < count && edge(lo + 1) > r {
                    lo += 1;
                }
                while hi > lo && edge(hi - 1) < -r {
                    hi -= 1;
                }
                lo..hi
            };
            let (cols, rows) = if z < r {
                (0..TILES.0, 0..TILES.1)
            } else {
                (span(q.dot(cam.right), cam.tan.x, TILES.0), span(-q.dot(cam.up), cam.tan.y, TILES.1))
            };
            for y in rows {
                for x in cols.clone() {
                    mask[(y * TILES.0 + x) as usize][n / 32] |= 1 << (n % 32);
                }
            }
        }
        (lights.into_iter().map(|l| l.1).collect(), mask)
    }

    pub fn render(&mut self, list: &DrawList, target: &TextureView) {
        while self.gpu.chore() {}
        let (w, h) = (self.targets.w, self.targets.h);
        if list.cut {
            self.age = 0;
        }
        let e = &list.env;
        let cam = Cam::new(&list.view, w as f32 / h as f32);
        let k = self.frame % 16 + 1;
        let jitter = Vec2::new(halton(k, 2) - 0.5, halton(k, 3) - 0.5) * 2.0 / Vec2::new(w as f32, h as f32);
        let clean = cam.view_proj(Vec2::ZERO);
        let mut sky = sky_light(e, list.view.pos.y);
        if e.indoor {
            sky.dir = e.key.normalize();
        }
        let (light_col, sun_power) = if e.indoor { (e.key_color, 0.0) } else { (sky.color, SUN_POWER) };

        // Near cascades every frame, distant ones in turn. On Low only the nearest is always fresh.
        let low = self.quality.shadow_size <= 1024;
        let redraw: [bool; CASCADES] = std::array::from_fn(|i| {
            light_col.max_element() > 1e-3
                && (self.age < 2
                    || match i {
                        0 => true,
                        1 => !low || self.frame % 2 == 1,
                        2 => self.frame.is_multiple_of(if low { 4 } else { 2 }),
                        _ => self.frame % 4 == if low { 2 } else { 1 },
                    })
        });
        for i in 0..CASCADES {
            if redraw[i] {
                self.cascades.fit(i, &cam, sky.dir, self.quality.shadow_size);
            }
        }
        let (lights, tiles) = self.tiles(&cam, list);

        let mut push = [Vec4::ZERO; 8];
        push.iter_mut().zip(&list.push).for_each(|(a, b)| *a = *b);
        let frame = Frame {
            view_proj: cam.view_proj(jitter),
            view_proj_clean: clean,
            prev_view_proj: if self.age == 0 { clean } else { self.prev_view_proj },
            view: cam.view,
            cam: cam.pos.extend(list.time),
            cam_right: cam.right.extend(cam.tan.x),
            cam_up: cam.up.extend(cam.tan.y),
            cam_fwd: cam.fwd.extend(NEAR),
            size: Vec4::new(w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32),
            jitter: Vec4::new(jitter.x, jitter.y, self.age as f32, list.dt),
            light_dir: sky.dir.extend(e.rain),
            light_col: light_col.extend(0.028),
            sun_dir: e.sun.normalize().extend(sky.night),
            moon_dir: e.moon.normalize().extend(e.clouds),
            ambient: e.ambient.extend(e.indoor as u32 as f32),
            fog: Vec4::new(e.fog_density, e.fog_falloff, e.fog_base, e.shafts),
            fog_col: e.fog_color.extend(e.exposure),
            wind: {
                let d = e.wind.normalize_or(Vec2::X);
                Vec4::new(d.x, d.y, e.wind.length(), e.wetness)
            },
            mood: Vec4::new(e.focus, e.hurt, e.low_health, e.saturation),
            scan: e.scan,
            scan_col: e.scan_color,
            shadow_mat: self.cascades.mat,
            shadow_far: SPLITS.into(),
            shadow_texel: self.cascades.texel.into(),
            push,
            tiles: Vec4::new(TILES.0 as f32, TILES.1 as f32, lights.len() as f32, 0.6),
            window: e.window,
            dial: e.dial,
            impact: {
                // Behind the lens there is nothing to aim at: then the strokes come from the middle.
                let c = clean * e.impact.truncate().extend(1.0);
                let at = if c.w > 0.1 { Vec2::new(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5) } else { Vec2::splat(0.5) };
                Vec4::new(at.x, at.y, e.impact.w, e.ink)
            },
            impact_col: (e.impact_color / e.impact_color.max_element().max(1e-3)).extend(e.light),
            lens: e.lens,
            hero: e.hero,
        };
        let atmo = Atmo {
            sun: e.sun.normalize().extend(sun_power),
            night: Vec3::splat(sky.night + 0.02).extend((list.view.pos.y / 1000.0).max(0.05)),
            light: sky.dir.extend(0.0),
            light_col: if e.indoor { Vec4::ZERO } else { light_col.extend(0.0) },
            indoor: e.ambient.extend(e.indoor as u32 as f32),
        };
        let q = &self.gpu.queue;
        q.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&frame));
        q.write_buffer(&self.atmosphere.uniform, 0, bytemuck::bytes_of(&atmo));
        if !lights.is_empty() {
            q.write_buffer(&self.shared.lights, 0, bytemuck::cast_slice(&lights));
        }
        q.write_buffer(&self.shared.tiles, 0, bytemuck::cast_slice(&tiles));
        // By day the paint is what it is: the eye opens a little in the shade of a wood, no more.
        let day = otherwake_core::math::smoothstep(0.08, 0.30, e.sun.normalize().y) * !e.indoor as u32 as f32;
        let noon = 4.2 / light_col.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(0.5);
        let (lo, hi) = if e.indoor { (0.92, 1.35) } else { (0.06 + (0.88 * noon - 0.06) * day, 4.2 + (1.35 * noon - 4.2) * day) };
        // Night may look like night, but shade under trees still opens the eye all the way.
        let grey = if e.indoor { 0.11 } else { 0.27 - 0.09 * sky.night };
        q.write_buffer(&self.shared.exposure, 0, bytemuck::bytes_of(&[list.dt, lo, hi, if self.age < 3 { -grey } else { grey }]));

        let frustum = cam.frustum();
        let beams = self.cascades.beam;
        let vol: [Option<&dyn Volume>; CASCADES] = std::array::from_fn(|i| redraw[i].then_some(&beams[i] as &dyn Volume));
        if !e.indoor {
            self.ground.prepare(&self.gpu, cam.pos, &frustum, vol);
        }
        let texel = self.cascades.texel;
        self.props.prepare(&self.gpu, list, h as f32 * 0.5 / cam.tan.y, &frustum, std::array::from_fn(|i| vol[i].map(|v| (v, texel[i]))));
        self.fx.prepare(&self.gpu, list);

        let g = &self.gpu;
        let t = &self.targets;
        let p = &self.passes;
        let cur = (self.frame % 2) as usize;
        let mut enc = g.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("frame") });
        self.atmosphere.update(&mut enc);
        if !e.indoor {
            self.grass.scatter(g, &mut enc, &self.group0.group, &self.mats.group);
        }

        for i in 0..CASCADES {
            if !redraw[i] {
                continue;
            }
            let mut r = pass(&mut enc, "shadow", &[], depth_attachment(&self.shadow_layers[i], Some(1.0)));
            r.set_bind_group(0, &self.group0.group, &[]);
            r.set_bind_group(1, &self.mats.group, &[]);
            r.set_bind_group(2, &self.props.cascade[i], &[]);
            if !e.indoor {
                self.ground.draw_shadow(&mut r, i);
            }
            self.props.draw(&mut r, i + 1);
        }

        {
            let c = |i: usize| color_attachment(&t.gbuf[i], Some([0.0; 4]));
            let mut r = pass(&mut enc, "g-buffer", &[c(0), c(1), c(2), c(3)], depth_attachment(&t.depth, Some(0.0)));
            r.set_bind_group(0, &self.group0.group, &[]);
            r.set_bind_group(1, &self.mats.group, &[]);
            self.props.draw(&mut r, 0);
            if !e.indoor {
                self.grass.draw(&mut r);
                self.ground.draw(&mut r);
            }
        }

        let full = |enc: &mut CommandEncoder, label: &str, target: &TextureView, load: bool, pipe: &RenderPipeline, groups: &[&BindGroup]| {
            let clear = if load { None } else { Some([0.0; 4]) };
            let mut r = pass(enc, label, &[color_attachment(target, clear)], None);
            r.set_pipeline(pipe);
            r.set_bind_group(0, &self.group0.group, &[]);
            for (i, b) in groups.iter().enumerate() {
                r.set_bind_group(i as u32 + 1, *b, &[]);
            }
            r.draw(0..3, 0..1);
        };
        full(&mut enc, "ssao", &t.ao[0], false, &p.ssao, &[&t.g_ssao]);
        full(&mut enc, "ao blur", &t.ao[1], false, &p.blur, &[&t.g_ssao, &t.g_blur]);
        full(&mut enc, "lighting", &t.hdr.1, false, &p.light, &[&t.g_light]);

        if !e.indoor {
            enc.copy_texture_to_texture(t.hdr.0.as_image_copy(), t.copy.as_image_copy(), t.copy.size());
            let mut r = pass(&mut enc, "water", &[color_attachment(&t.hdr.1, None)], depth_read_only(&t.depth));
            r.set_pipeline(&p.water);
            r.set_bind_group(0, &self.group0.group, &[]);
            r.set_bind_group(1, &t.g_water, &[]);
            r.draw(0..6, 0..1);
        } else if e.wetness > 0.0 {
            enc.copy_texture_to_texture(t.hdr.0.as_image_copy(), t.copy.as_image_copy(), t.copy.size());
            full(&mut enc, "wet floor", &t.hdr.1, true, &p.wet, &[&t.g_water]);
        }
        full(&mut enc, "shafts", &t.vol, false, &p.vol, &[&t.g_vol]);
        full(&mut enc, "shafts apply", &t.hdr.1, true, &p.vol_apply, &[&t.g_vol, &t.g_vol_apply]);
        full(&mut enc, "taa", &t.hist[cur].1, false, &p.taa, &[&t.g_taa[cur]]);
        if e.lens.y > 1e-4 && self.quality.lod > 0.7 {
            full(&mut enc, "lens", &t.resolved.1, false, &p.lens, &[&t.g_lens[cur]]);
        } else {
            enc.copy_texture_to_texture(t.hist[cur].0.as_image_copy(), t.resolved.0.as_image_copy(), t.resolved.0.size());
        }
        if e.rain > 0.0 && e.indoor {
            full(&mut enc, "rain", &t.resolved.1, true, &p.rain, &[&t.g_water]);
        }
        {
            let mut r = pass(&mut enc, "effects", &[color_attachment(&t.resolved.1, None)], depth_read_only(&t.depth));
            r.set_bind_group(0, &self.group0.group, &[]);
            r.set_bind_group(1, &t.g_fx, &[]);
            self.fx.draw(&mut r);
        }
        for i in 0..t.bloom.len() {
            full(&mut enc, "bloom down", &t.bloom[i], false, &p.down, &[&t.g_down[i]]);
        }
        {
            // Before the way back up, the smallest level is a clean picture of the scene.
            let mut c = compute_pass(&mut enc, "exposure");
            c.set_pipeline(&p.exposure);
            c.set_bind_group(0, &t.g_exposure, &[]);
            c.dispatch_workgroups(1, 1, 1);
        }
        for i in (0..t.bloom.len() - 1).rev() {
            full(&mut enc, "bloom up", &t.bloom[i], true, &p.up, &[&t.g_up[i]]);
        }
        full(&mut enc, "final", target, false, &p.finish, &[&t.g_final]);
        g.queue.submit([enc.finish()]);

        self.prev_view_proj = clean;
        self.frame = self.frame.wrapping_add(1);
        self.age += 1;
    }
}

fn scaled(size: (u32, u32), k: f32) -> (u32, u32) {
    let s = |v: u32| ((v as f32 * k).round() as u32).max(16);
    (s(size.0), s(size.1))
}
