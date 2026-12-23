//! Grass and flowers: scattered by compute shaders, drawn indirectly.

use crate::gpu::*;
use wgpu::*;

struct Ring {
    label: &'static str,
    cell: f32,
    inner: f32,
    outer: f32,
    width: f32,
    segs: u32,
    cap: u32,
    height: f32,
    flower: bool,
}

const RINGS: [Ring; 4] = [
    Ring { label: "grass near", cell: 0.105, inner: 0.0, outer: 15.0, width: 0.0085, segs: 5, cap: 60_000, height: 1.0, flower: false },
    Ring { label: "grass middle", cell: 0.19, inner: 15.0, outer: 42.0, width: 0.017, segs: 3, cap: 90_000, height: 1.04, flower: false },
    Ring { label: "grass far", cell: 0.46, inner: 42.0, outer: 118.0, width: 0.046, segs: 1, cap: 120_000, height: 1.10, flower: false },
    Ring { label: "flowers", cell: 0.30, inner: 0.0, outer: 62.0, width: 0.0, segs: 0, cap: 24_000, height: 1.0, flower: true },
];

struct RingGpu {
    args: Buffer,
    fill: BindGroup,
    draw: BindGroup,
    groups: u32,
    verts: u32,
    flower: bool,
}

pub struct Grass {
    rings: Vec<RingGpu>,
    fill: [ComputePipeline; 2],
    draw: [RenderPipeline; 2],
}

impl Grass {
    /// `density` scales how many blades are planted: 1 is the full amount.
    pub fn new(g: &Gpu, group0: &BindGroupLayout, mats: &BindGroupLayout, targets: &[(TextureFormat, Option<BlendState>)], density: f32) -> Self {
        let mc = g.shader("grass", crate::shaders::GRASS_FILL);
        let md = g.shader("grass draw", crate::shaders::GRASS_DRAW);
        let mut layouts = None;
        let rings = RINGS
            .iter()
            .map(|r| {
                let cell = r.cell / density.max(0.1).sqrt();
                let side = (r.outer * 2.0 / cell).ceil();
                let cap = (r.cap as f32 * density) as u32;
                let width = r.width * (1.0 / density.max(0.1)).powf(0.35);
                let data = [cell, side, r.inner, r.outer, width, r.segs as f32, cap as f32, r.height];
                let u = g.buffer_init(r.label, bytemuck::cast_slice(&data), BufferUsages::UNIFORM);
                let blades = g.buffer(r.label, cap as u64 * 32, BufferUsages::STORAGE);
                let args = g.buffer(r.label, 16, BufferUsages::STORAGE | BufferUsages::INDIRECT);
                let fill = g.bind(r.label, ShaderStages::COMPUTE, &[B::Uniform(&u), B::StorageRw(&blades), B::StorageRw(&args)]);
                let draw = g.bind(r.label, ShaderStages::VERTEX_FRAGMENT, &[B::Uniform(&u), B::Storage(&blades)]);
                layouts.get_or_insert((fill.layout, draw.layout));
                RingGpu {
                    args,
                    fill: fill.group,
                    draw: draw.group,
                    groups: (side as u32).div_ceil(8),
                    verts: if r.flower { 10 } else { r.segs * 2 + 2 },
                    flower: r.flower,
                }
            })
            .collect();
        let (lf, ld) = layouts.unwrap();
        let fill = ["cs_grass", "cs_flower"].map(|e| g.compute(e, &[group0, mats, &lf], &mc, e));
        let draw = [("vs", "fs"), ("vs_flower", "fs_flower")].map(|(vs, fs)| {
            g.pipeline(Pipe {
                groups: &[group0, mats, &ld],
                vs,
                fs: Some(fs),
                targets,
                topology: PrimitiveTopology::TriangleStrip,
                cull: None,
                depth: Some((true, CompareFunction::Greater)),
                ..Pipe::new("grass", &md)
            })
        });
        Grass { rings, fill, draw }
    }

    pub fn scatter(&self, g: &Gpu, enc: &mut CommandEncoder, group0: &BindGroup, mats: &BindGroup) {
        for r in &self.rings {
            g.queue.write_buffer(&r.args, 0, bytemuck::bytes_of(&[r.verts, 0u32, 0, 0]));
        }
        let mut c = compute_pass(enc, "grass");
        c.set_bind_group(0, group0, &[]);
        c.set_bind_group(1, mats, &[]);
        for r in &self.rings {
            c.set_pipeline(&self.fill[r.flower as usize]);
            c.set_bind_group(2, &r.fill, &[]);
            c.dispatch_workgroups(r.groups, r.groups, 1);
        }
    }

    pub fn draw(&self, p: &mut RenderPass) {
        for r in &self.rings {
            p.set_pipeline(&self.draw[r.flower as usize]);
            p.set_bind_group(2, &r.draw, &[]);
            p.draw_indirect(&r.args, 0);
        }
    }
}
