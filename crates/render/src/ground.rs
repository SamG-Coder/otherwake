//! Terrain: a quadtree of identical patches whose vertices slide between levels
//! of detail, so nothing pops.

use crate::frame::{Volume, CASCADES};
use crate::gpu::*;
use glam::{Vec2, Vec3};
use otherwake_core::terrain::{Terrain, CELL, GRID, WORLD};
use std::ops::Range;
use wgpu::*;

const PATCH: u32 = 32;
const LEVELS: usize = 6;
/// Distance covered by the finest level; every level doubles it.
const RANGE0: f32 = 310.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Node {
    origin: [f32; 2],
    cell: f32,
    pad: f32,
    morph: [f32; 4],
}

pub struct Ground {
    grid: Buffer,
    idx: Buffer,
    count: u32,
    nodes: Buffer,
    /// Lowest and highest point of every node, per level.
    minmax: Vec<Vec<[f32; 2]>>,
    pipe: RenderPipeline,
    shadow: RenderPipeline,
    picked: Vec<(Node, Vec3, Vec3)>,
    ranges: [Range<u32>; CASCADES + 1],
}

const MAX_NODES: usize = 6000;

impl Ground {
    pub fn new(g: &Gpu, terrain: &Terrain, group0: &BindGroupLayout, mats: &BindGroupLayout, cascade: &BindGroupLayout, targets: &[(TextureFormat, Option<BlendState>)]) -> Self {
        let n = PATCH + 1;
        let verts: Vec<[f32; 2]> = (0..n * n).map(|i| [(i % n) as f32, (i / n) as f32]).collect();
        let mut idx: Vec<u16> = Vec::new();
        for y in 0..PATCH {
            for x in 0..PATCH {
                let a = (y * n + x) as u16;
                let (b, c, d) = (a + 1, a + n as u16, a + n as u16 + 1);
                // Alternate diagonals: no visible grain. Counter-clockwise from above.
                if (x + y) % 2 == 0 {
                    idx.extend([a, c, d, a, d, b]);
                } else {
                    idx.extend([a, c, b, b, c, d]);
                }
            }
        }
        let mut minmax = Vec::new();
        for l in 0..LEVELS {
            let span = (PATCH as usize) << l;
            let k = GRID / span;
            let level: Vec<[f32; 2]> = if l == 0 {
                (0..k * k)
                    .map(|i| {
                        let (x0, y0) = (i % k * span, i / k * span);
                        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                        for y in y0..=(y0 + span).min(GRID - 1) {
                            for x in x0..=(x0 + span).min(GRID - 1) {
                                let h = terrain.h[y * GRID + x];
                                lo = lo.min(h);
                                hi = hi.max(h);
                            }
                        }
                        [lo, hi]
                    })
                    .collect()
            } else {
                let prev: &Vec<[f32; 2]> = &minmax[l - 1];
                let pk = k * 2;
                (0..k * k)
                    .map(|i| {
                        let (x, y) = (i % k * 2, i / k * 2);
                        let q = [prev[y * pk + x], prev[y * pk + x + 1], prev[(y + 1) * pk + x], prev[(y + 1) * pk + x + 1]];
                        [q.iter().map(|m| m[0]).fold(f32::MAX, f32::min), q.iter().map(|m| m[1]).fold(f32::MIN, f32::max)]
                    })
                    .collect()
            };
            minmax.push(level);
        }
        let m = g.shader("terrain", crate::shaders::TERRAIN);
        let ga = [VertexAttribute { format: VertexFormat::Float32x2, offset: 0, shader_location: 0 }];
        let na = [
            VertexAttribute { format: VertexFormat::Float32x4, offset: 0, shader_location: 1 },
            VertexAttribute { format: VertexFormat::Float32x4, offset: 16, shader_location: 2 },
        ];
        let buffers = [
            VertexBufferLayout { array_stride: 8, step_mode: VertexStepMode::Vertex, attributes: &ga },
            VertexBufferLayout { array_stride: 32, step_mode: VertexStepMode::Instance, attributes: &na },
        ];
        let pipe = g.pipeline(Pipe {
            groups: &[group0, mats],
            buffers: &buffers,
            targets,
            depth: Some((true, CompareFunction::Greater)),
            ..Pipe::new("terrain", &m)
        });
        let shadow = g.pipeline(Pipe {
            groups: &[group0, mats, cascade],
            buffers: &buffers,
            vs: "vs_shadow",
            fs: None,
            cull: None,
            depth: Some((true, CompareFunction::LessEqual)),
            bias: SHADOW_BIAS,
            ..Pipe::new("terrain shadow", &m)
        });
        Ground {
            grid: g.buffer_init("patch", bytemuck::cast_slice(&verts), BufferUsages::VERTEX),
            count: idx.len() as u32,
            idx: g.buffer_init("patch idx", bytemuck::cast_slice(&idx), BufferUsages::INDEX),
            nodes: g.buffer("nodes", (MAX_NODES * 32) as u64, BufferUsages::VERTEX),
            minmax,
            pipe,
            shadow,
            picked: Vec::new(),
            ranges: std::array::from_fn(|_| 0..0),
        }
    }

    fn pick(&mut self, level: usize, x: usize, y: usize, cam: Vec2) {
        let cell = CELL * (1 << level) as f32;
        let size = cell * PATCH as f32;
        let lo = Vec2::new(x as f32, y as f32) * size - WORLD * 0.5;
        let near = cam.clamp(lo, lo + size);
        if level > 0 && near.distance(cam) < RANGE0 * (1 << (level - 1)) as f32 {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                self.pick(level - 1, x * 2 + dx, y * 2 + dy, cam);
            }
            return;
        }
        let k = GRID / ((PATCH as usize) << level);
        let [h0, h1] = self.minmax[level][y * k + x];
        let end = RANGE0 * (1 << level) as f32;
        self.picked.push((
            Node { origin: lo.into(), cell, pad: 0.0, morph: [end * 0.82, end, 0.0, 0.0] },
            Vec3::new(lo.x, h0 - 1.0, lo.y),
            Vec3::new(lo.x + size, h1 + 1.0, lo.y + size),
        ));
    }

    /// Chooses patches for the camera and for every cascade that will be redrawn.
    pub fn prepare(&mut self, g: &Gpu, cam: Vec3, view: &dyn Volume, beams: [Option<&dyn Volume>; CASCADES]) {
        self.picked.clear();
        let k = GRID / ((PATCH as usize) << (LEVELS - 1));
        for y in 0..k {
            for x in 0..k {
                self.pick(LEVELS - 1, x, y, Vec2::new(cam.x, cam.z));
            }
        }
        let mut out: Vec<Node> = Vec::with_capacity(1024);
        for (i, v) in std::iter::once(Some(view)).chain(beams).enumerate() {
            let start = out.len() as u32;
            if let Some(v) = v {
                out.extend(self.picked.iter().filter(|(_, lo, hi)| v.aabb(*lo, *hi)).map(|p| p.0));
            }
            self.ranges[i] = start..out.len().min(MAX_NODES) as u32;
        }
        out.truncate(MAX_NODES);
        g.queue.write_buffer(&self.nodes, 0, bytemuck::cast_slice(&out));
    }

    fn bind(&self, p: &mut RenderPass) {
        p.set_vertex_buffer(0, self.grid.slice(..));
        p.set_vertex_buffer(1, self.nodes.slice(..));
        p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint16);
    }

    pub fn draw(&self, p: &mut RenderPass) {
        p.set_pipeline(&self.pipe);
        self.bind(p);
        p.draw_indexed(0..self.count, 0, self.ranges[0].clone());
    }

    /// Expects the cascade's bind group to be set as group 2 already.
    pub fn draw_shadow(&self, p: &mut RenderPass, cascade: usize) {
        p.set_pipeline(&self.shadow);
        self.bind(p);
        p.draw_indexed(0..self.count, 0, self.ranges[cascade + 1].clone());
    }
}

pub const SHADOW_BIAS: DepthBiasState = DepthBiasState { constant: 2, slope_scale: 1.8, clamp: 0.0 };
