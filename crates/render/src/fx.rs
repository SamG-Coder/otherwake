//! Particles, ribbons, ground marks and glowing shapes.

use crate::gpu::*;
use otherwake_core::math::{Rng, TAU};
use otherwake_core::mesh::{layer, Builder, Mat, Vertex};
use otherwake_core::scene::{DrawList, Mark, Particle, RibbonVert, Shape, ShapeMesh};
use glam::{Vec2, Vec3};
use std::ops::Range;
use wgpu::*;

const MAX_PARTICLES: usize = 6000;
const MAX_RIBBON: usize = 24_000;
const MAX_MARKS: usize = 96;
const MAX_SHAPES: usize = 160;

pub struct Fx {
    parts: Buffer,
    ribbons: Buffer,
    marks: Buffer,
    shapes: Buffer,
    group: BindGroup,
    vb: Buffer,
    ib: Buffer,
    meshes: Vec<(Range<u32>, i32)>,
    pipes: [RenderPipeline; 4],
    counts: [u32; 3],
    draws: Vec<(usize, Range<u32>)>,
}

/// A flat face that knows, in its uv, how far away its edges are.
fn facet(b: &mut Builder, p0: Vec3, p1: Vec3, p2: Vec3) {
    let n = (p1 - p0).cross(p2 - p0).normalize_or(Vec3::Y);
    let v = [b.vert(p0, n, Vec2::ZERO), b.vert(p1, n, Vec2::X), b.vert(p2, n, Vec2::Y)];
    b.tri(v[0], v[1], v[2]);
}

fn shape_mesh(which: ShapeMesh) -> otherwake_core::mesh::Mesh {
    let mut b = Builder::new();
    b.with(Mat::new(Vec3::ONE, layer::NONE, 0.5));
    match which {
        ShapeMesh::Sphere => b.blob(4, |d| d),
        ShapeMesh::Disc => {
            // Upright, facing +Z, with uv running -1..1.
            let c = b.vert(Vec3::ZERO, Vec3::Z, Vec2::ZERO);
            let n = 64;
            let v: Vec<u32> = (0..=n)
                .map(|i| {
                    let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
                    b.vert(Vec3::new(c, s, 0.0), Vec3::Z, Vec2::new(c, s))
                })
                .collect();
            for w in v.windows(2) {
                b.tri(c, w[0], w[1]);
            }
        }
        ShapeMesh::Column => {
            let n = 32;
            let v: Vec<[u32; 2]> = (0..=n)
                .map(|i| {
                    let u = i as f32 / n as f32;
                    let (s, c) = (u * TAU).sin_cos();
                    let nn = Vec3::new(c, 0.0, s);
                    [b.vert(nn, nn, Vec2::new(u, 0.0)), b.vert(nn + Vec3::Y, nn, Vec2::new(u, 1.0))]
                })
                .collect();
            for w in v.windows(2) {
                b.quad_idx(w[0][0], w[0][1], w[1][1], w[1][0]);
            }
        }
        ShapeMesh::Spike => {
            let mut r = Rng::new(4);
            let ring: Vec<Vec3> = (0..6)
                .map(|i| {
                    let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
                    Vec3::new(c, s, 0.0) * (0.16 + 0.04 * r.f()) + Vec3::Z * -0.25
                })
                .collect();
            for i in 0..6 {
                let (a, c) = (ring[i], ring[(i + 1) % 6]);
                facet(&mut b, a, c, Vec3::Z);
                facet(&mut b, c, a, Vec3::Z * -0.8);
            }
        }
        ShapeMesh::Rock => {
            // A ball of eighty faces, dented.
            let mut ball = Builder::new();
            ball.blob(1, |d| d * (0.82 + 0.30 * otherwake_core::math::hash01((d.x * 9.0) as i32, (d.y * 9.0) as i32, (d.z * 9.0) as u32)));
            let m = ball.finish();
            for t in m.idx.chunks(3) {
                let p = |k: usize| Vec3::from(m.verts[t[k] as usize].pos);
                facet(&mut b, p(0), p(1), p(2));
            }
        }
    }
    b.finish()
}

impl Fx {
    pub fn new(g: &Gpu, group0: &BindGroupLayout, depth: &BindGroupLayout) -> Self {
        let st = BufferUsages::STORAGE;
        let parts = g.buffer("particles", (MAX_PARTICLES * 64) as u64, st);
        let ribbons = g.buffer("ribbons", (MAX_RIBBON * 52) as u64, BufferUsages::VERTEX);
        let marks = g.buffer("marks", (MAX_MARKS * 48) as u64, st);
        let shapes = g.buffer("shapes", (MAX_SHAPES * 80) as u64, st);
        let bound = g.bind("fx", ShaderStages::VERTEX_FRAGMENT, &[B::Storage(&parts), B::Storage(&marks), B::Storage(&shapes)]);

        let mut verts: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        let mut meshes = Vec::new();
        for s in [ShapeMesh::Sphere, ShapeMesh::Disc, ShapeMesh::Column, ShapeMesh::Spike, ShapeMesh::Rock] {
            let m = shape_mesh(s);
            meshes.push((idx.len() as u32..(idx.len() + m.idx.len()) as u32, verts.len() as i32));
            verts.extend(m.verts);
            idx.extend(m.idx);
        }

        let m = g.shader("fx", crate::shaders::FX);
        let ra = [
            VertexAttribute { format: VertexFormat::Float32x3, offset: 0, shader_location: 0 },
            VertexAttribute { format: VertexFormat::Float32x2, offset: 12, shader_location: 1 },
            VertexAttribute { format: VertexFormat::Float32x4, offset: 20, shader_location: 2 },
            VertexAttribute { format: VertexFormat::Float32x4, offset: 36, shader_location: 3 },
        ];
        let sa = [
            VertexAttribute { format: VertexFormat::Float32x3, offset: 0, shader_location: 0 },
            VertexAttribute { format: VertexFormat::Float32x2, offset: 12, shader_location: 1 },
            VertexAttribute { format: VertexFormat::Snorm16x4, offset: 20, shader_location: 2 },
        ];
        let rb = [VertexBufferLayout { array_stride: 52, step_mode: VertexStepMode::Vertex, attributes: &ra }];
        let sb = [VertexBufferLayout { array_stride: 36, step_mode: VertexStepMode::Vertex, attributes: &sa }];
        let groups = [group0, depth, &bound.layout];
        let targets = [(HDR, Some(PREMUL))];
        let base = Pipe { groups: &groups, targets: &targets, cull: None, depth: Some((false, CompareFunction::Greater)), ..Pipe::new("fx", &m) };
        let strip = PrimitiveTopology::TriangleStrip;
        let pipes = [
            // Marks are boxes: draw the inside, so standing in one is fine.
            g.pipeline(Pipe { vs: "vs_mark", fs: Some("fs_mark"), topology: strip, cull: Some(Face::Front), depth: Some((false, CompareFunction::Always)), ..base }),
            g.pipeline(Pipe { vs: "vs_shape", fs: Some("fs_shape"), buffers: &sb, ..base }),
            g.pipeline(Pipe { vs: "vs_ribbon", fs: Some("fs_ribbon"), buffers: &rb, ..base }),
            g.pipeline(Pipe { vs: "vs_part", fs: Some("fs_part"), topology: strip, ..base }),
        ];
        Fx {
            parts,
            ribbons,
            marks,
            shapes,
            group: bound.group,
            vb: g.buffer_init("shape verts", bytemuck::cast_slice(&verts), BufferUsages::VERTEX),
            ib: g.buffer_init("shape idx", bytemuck::cast_slice(&idx), BufferUsages::INDEX),
            meshes,
            pipes,
            counts: [0; 3],
            draws: Vec::new(),
        }
    }

    pub fn prepare(&mut self, g: &Gpu, l: &DrawList) {
        fn put<T: bytemuck::Pod>(g: &Gpu, b: &Buffer, d: &[T], max: usize) -> u32 {
            let n = d.len().min(max);
            if n > 0 {
                g.queue.write_buffer(b, 0, bytemuck::cast_slice(&d[..n]));
            }
            n as u32
        }
        // Covering particles must be drawn back to front; glows can go in any order.
        let mut parts: Vec<Particle> = l.particles.clone();
        let cam = l.view.pos;
        let fwd = l.view.rot * Vec3::NEG_Z;
        parts.sort_by(|a, b| {
            let d = |p: &Particle| (Vec3::from(p.pos) - cam).dot(fwd);
            d(b).total_cmp(&d(a))
        });
        let ribbons: &[RibbonVert] = &l.ribbons;
        let marks: &[Mark] = &l.marks;
        self.counts = [
            put(g, &self.marks, marks, MAX_MARKS),
            put(g, &self.ribbons, &ribbons[..ribbons.len() / 3 * 3], MAX_RIBBON),
            put(g, &self.parts, &parts, MAX_PARTICLES),
        ];
        let mut shapes: Vec<(ShapeMesh, Shape)> = l.shapes.clone();
        shapes.sort_by(|a, b| Vec3::from(b.1.pos).distance(cam).total_cmp(&Vec3::from(a.1.pos).distance(cam)));
        shapes.truncate(MAX_SHAPES);
        self.draws = shapes.iter().enumerate().map(|(i, s)| (s.0 as usize, i as u32..i as u32 + 1)).collect();
        let flat: Vec<Shape> = shapes.iter().map(|s| s.1).collect();
        put(g, &self.shapes, &flat, MAX_SHAPES);
    }

    /// Expects groups 0 and 1 to be set.
    pub fn draw(&self, p: &mut RenderPass) {
        p.set_bind_group(2, &self.group, &[]);
        if self.counts[0] > 0 {
            p.set_pipeline(&self.pipes[0]);
            p.draw(0..14, 0..self.counts[0]);
        }
        if !self.draws.is_empty() {
            p.set_pipeline(&self.pipes[1]);
            p.set_vertex_buffer(0, self.vb.slice(..));
            p.set_index_buffer(self.ib.slice(..), IndexFormat::Uint32);
            for (m, r) in &self.draws {
                let (idx, base) = &self.meshes[*m];
                p.draw_indexed(idx.clone(), *base, r.clone());
            }
        }
        if self.counts[1] > 0 {
            p.set_pipeline(&self.pipes[2]);
            p.set_vertex_buffer(0, self.ribbons.slice(..));
            p.draw(0..self.counts[1], 0..1);
        }
        if self.counts[2] > 0 {
            p.set_pipeline(&self.pipes[3]);
            p.draw(0..4, 0..self.counts[2]);
        }
    }
}
