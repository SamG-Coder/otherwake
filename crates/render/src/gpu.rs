//! Thin helpers over wgpu, so passes read as a list of what they bind and draw.

use std::cell::RefCell;
use std::collections::VecDeque;
use wgpu::*;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

type Chore = Box<dyn FnOnce(&mut CommandEncoder)>;

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    /// Work to be done once, before the first picture. It waits in a line, so
    /// that a browser can compile all the pipelines side by side beforehand.
    chores: RefCell<VecDeque<Chore>>,
}

/// A resource to bind. The bind group layout is derived from the variant.
pub enum B<'a> {
    Uniform(&'a Buffer),
    /// Read-only storage.
    Storage(&'a Buffer),
    StorageRw(&'a Buffer),
    Tex(&'a TextureView),
    /// 32-bit float textures, which cannot be filtered.
    TexRaw(&'a TextureView),
    TexArray(&'a TextureView),
    Depth(&'a TextureView),
    DepthArray(&'a TextureView),
    Write(&'a TextureView, TextureFormat),
    WriteArray(&'a TextureView, TextureFormat),
    Samp(&'a Sampler),
    SampCmp(&'a Sampler),
}

pub struct Bound {
    pub layout: BindGroupLayout,
    pub group: BindGroup,
}

impl Gpu {
    pub fn new(device: Device, queue: Queue) -> Gpu {
        Gpu { device, queue, chores: RefCell::default() }
    }
    pub(crate) fn later(&self, f: impl FnOnce(&mut CommandEncoder) + 'static) {
        self.chores.borrow_mut().push_back(Box::new(f));
    }
    /// Does the next piece of work in the line. False if there was none.
    pub fn chore(&self) -> bool {
        let Some(f) = self.chores.borrow_mut().pop_front() else { return false };
        let mut enc = self.device.create_command_encoder(&Default::default());
        f(&mut enc);
        self.queue.submit([enc.finish()]);
        true
    }

    pub fn bind(&self, label: &str, vis: ShaderStages, items: &[B]) -> Bound {
        let tex = |sample_type, view_dimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let float = TextureSampleType::Float { filterable: true };
        let raw = TextureSampleType::Float { filterable: false };
        let buf = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let write = |format, view_dimension| BindingType::StorageTexture {
            access: StorageTextureAccess::WriteOnly,
            format,
            view_dimension,
        };
        let entries: Vec<BindGroupLayoutEntry> = items
            .iter()
            .enumerate()
            .map(|(i, b)| BindGroupLayoutEntry {
                binding: i as u32,
                visibility: vis,
                ty: match b {
                    B::Uniform(_) => buf(BufferBindingType::Uniform),
                    B::Storage(_) => buf(BufferBindingType::Storage { read_only: true }),
                    B::StorageRw(_) => buf(BufferBindingType::Storage { read_only: false }),
                    B::Tex(_) => tex(float, TextureViewDimension::D2),
                    B::TexRaw(_) => tex(raw, TextureViewDimension::D2),
                    B::TexArray(_) => tex(float, TextureViewDimension::D2Array),
                    B::Depth(_) => tex(TextureSampleType::Depth, TextureViewDimension::D2),
                    B::DepthArray(_) => tex(TextureSampleType::Depth, TextureViewDimension::D2Array),
                    B::Write(_, f) => write(*f, TextureViewDimension::D2),
                    B::WriteArray(_, f) => write(*f, TextureViewDimension::D2Array),
                    B::Samp(_) => BindingType::Sampler(SamplerBindingType::Filtering),
                    B::SampCmp(_) => BindingType::Sampler(SamplerBindingType::Comparison),
                },
                count: None,
            })
            .collect();
        let layout = self
            .device
            .create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries });
        let group = self.group(label, &layout, items);
        Bound { layout, group }
    }

    pub fn group(&self, label: &str, layout: &BindGroupLayout, items: &[B]) -> BindGroup {
        let entries: Vec<BindGroupEntry> = items
            .iter()
            .enumerate()
            .map(|(i, b)| BindGroupEntry {
                binding: i as u32,
                resource: match b {
                    B::Uniform(b) | B::Storage(b) | B::StorageRw(b) => b.as_entire_binding(),
                    B::Tex(v) | B::TexRaw(v) | B::TexArray(v) | B::Depth(v) | B::DepthArray(v) => {
                        BindingResource::TextureView(v)
                    }
                    B::Write(v, _) | B::WriteArray(v, _) => BindingResource::TextureView(v),
                    B::Samp(s) | B::SampCmp(s) => BindingResource::Sampler(s),
                },
            })
            .collect();
        self.device
            .create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    pub fn shader(&self, label: &str, parts: &[&str]) -> ShaderModule {
        let src = crate::shaders::join(parts);
        self.device
            .create_shader_module(ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(src.into()) })
    }

    pub fn layout(&self, groups: &[&BindGroupLayout]) -> PipelineLayout {
        let g: Vec<Option<&BindGroupLayout>> = groups.iter().map(|g| Some(*g)).collect();
        self.device
            .create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &g, immediate_size: 0 })
    }

    pub fn compute(&self, label: &str, groups: &[&BindGroupLayout], module: &ShaderModule, entry: &str) -> ComputePipeline {
        self.compute_with(label, groups, module, entry, &[])
    }

    /// A compute pipeline with values for the shader's `override` constants.
    pub fn compute_with(&self, label: &str, groups: &[&BindGroupLayout], module: &ShaderModule, entry: &str, constants: &[(&str, f64)]) -> ComputePipeline {
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&self.layout(groups)),
            module,
            entry_point: Some(entry),
            compilation_options: PipelineCompilationOptions { constants, ..Default::default() },
            cache: None,
        })
    }

    pub fn pipeline(&self, d: Pipe) -> RenderPipeline {
        let targets: Vec<Option<ColorTargetState>> = d
            .targets
            .iter()
            .map(|(format, blend)| {
                Some(ColorTargetState { format: *format, blend: *blend, write_mask: ColorWrites::ALL })
            })
            .collect();
        let buffers: Vec<Option<VertexBufferLayout>> = d.buffers.iter().map(|b| Some(b.clone())).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(d.label),
            layout: Some(&self.layout(d.groups)),
            vertex: VertexState {
                module: d.module,
                entry_point: Some(d.vs),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: PrimitiveState {
                topology: d.topology,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: d.cull,
                ..Default::default()
            },
            depth_stencil: d.depth.map(|(write, cmp)| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(cmp),
                stencil: Default::default(),
                bias: d.bias,
            }),
            multisample: Default::default(),
            fragment: d.fs.map(|fs| FragmentState {
                module: d.module,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Fullscreen-triangle pipeline; the module must define `vs_full`.
    pub fn fullscreen(
        &self,
        label: &str,
        groups: &[&BindGroupLayout],
        module: &ShaderModule,
        fs: &str,
        targets: &[(TextureFormat, Option<BlendState>)],
    ) -> RenderPipeline {
        self.pipeline(Pipe { groups, module, vs: "vs_full", fs: Some(fs), targets, cull: None, ..Pipe::new(label, module) })
    }

    pub fn buffer(&self, label: &str, size: u64, usage: BufferUsages) -> Buffer {
        self.device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size: size.max(16).next_multiple_of(16),
            usage: usage | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn buffer_init(&self, label: &str, data: &[u8], usage: BufferUsages) -> Buffer {
        let b = self.buffer(label, data.len() as u64, usage);
        if !data.is_empty() {
            // Writes must be a multiple of four bytes.
            let whole = data.len() & !3;
            self.queue.write_buffer(&b, 0, &data[..whole]);
            if whole < data.len() {
                let mut tail = [0u8; 4];
                tail[..data.len() - whole].copy_from_slice(&data[whole..]);
                self.queue.write_buffer(&b, whole as u64, &tail);
            }
        }
        b
    }

    pub fn texture(&self, d: Tex) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some(d.label),
            size: Extent3d { width: d.w.max(1), height: d.h.max(1), depth_or_array_layers: d.layers.max(1) },
            mip_level_count: d.mips.max(1),
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: d.format,
            usage: d.usage | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    pub fn upload(&self, tex: &Texture, mip: u32, layer: u32, w: u32, h: u32, bytes_per_texel: u32, data: &[u8]) {
        self.queue.write_texture(
            TexelCopyTextureInfo {
                texture: tex,
                mip_level: mip,
                origin: Origin3d { x: 0, y: 0, z: layer },
                aspect: TextureAspect::All,
            },
            data,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * bytes_per_texel), rows_per_image: Some(h) },
            Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }
}

pub struct Tex<'a> {
    pub label: &'a str,
    pub w: u32,
    pub h: u32,
    pub layers: u32,
    pub mips: u32,
    pub format: TextureFormat,
    pub usage: TextureUsages,
}

impl<'a> Tex<'a> {
    pub fn new(label: &'a str, w: u32, h: u32, format: TextureFormat, usage: TextureUsages) -> Self {
        Tex { label, w, h, layers: 1, mips: 1, format, usage }
    }
}

pub struct Pipe<'a> {
    pub label: &'a str,
    pub groups: &'a [&'a BindGroupLayout],
    pub module: &'a ShaderModule,
    pub vs: &'a str,
    pub fs: Option<&'a str>,
    pub buffers: &'a [VertexBufferLayout<'a>],
    pub targets: &'a [(TextureFormat, Option<BlendState>)],
    pub topology: PrimitiveTopology,
    pub cull: Option<Face>,
    /// (write, compare). Depth is reversed: nearer is greater.
    pub depth: Option<(bool, CompareFunction)>,
    pub bias: DepthBiasState,
}

impl<'a> Pipe<'a> {
    pub fn new(label: &'a str, module: &'a ShaderModule) -> Self {
        Pipe {
            label,
            groups: &[],
            module,
            vs: "vs",
            fs: Some("fs"),
            buffers: &[],
            targets: &[],
            topology: PrimitiveTopology::TriangleList,
            cull: Some(Face::Back),
            depth: None,
            bias: DepthBiasState { constant: 0, slope_scale: 0.0, clamp: 0.0 },
        }
    }
}

/// Premultiplied alpha; writing alpha 0 makes a fragment purely additive.
pub const PREMUL: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
    alpha: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
};

pub const ADD: BlendState = BlendState {
    color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
    alpha: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
};

pub fn view(t: &Texture) -> TextureView {
    t.create_view(&TextureViewDescriptor::default())
}

pub fn view_array(t: &Texture) -> TextureView {
    t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
}

pub fn view_mip(t: &Texture, mip: u32) -> TextureView {
    t.create_view(&TextureViewDescriptor { base_mip_level: mip, mip_level_count: Some(1), ..Default::default() })
}

pub fn view_mip_array(t: &Texture, mip: u32) -> TextureView {
    t.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        base_mip_level: mip,
        mip_level_count: Some(1),
        ..Default::default()
    })
}

pub fn view_layer(t: &Texture, layer: u32) -> TextureView {
    t.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

pub fn color_attachment(view: &TextureView, clear: Option<[f64; 4]>) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load: match clear {
                Some([r, g, b, a]) => LoadOp::Clear(Color { r, g, b, a }),
                None => LoadOp::Load,
            },
            store: StoreOp::Store,
        },
    })
}

/// `clear` is Some(0.0) to start a reversed-Z pass; None keeps what is there.
pub fn depth_attachment(view: &TextureView, clear: Option<f32>) -> Option<RenderPassDepthStencilAttachment<'_>> {
    Some(RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations {
            load: clear.map_or(LoadOp::Load, LoadOp::Clear),
            store: StoreOp::Store,
        }),
        stencil_ops: None,
    })
}

pub fn depth_read_only(view: &TextureView) -> Option<RenderPassDepthStencilAttachment<'_>> {
    Some(RenderPassDepthStencilAttachment { view, depth_ops: None, stencil_ops: None })
}

pub fn pass<'e>(
    enc: &'e mut CommandEncoder,
    label: &str,
    colors: &[Option<RenderPassColorAttachment>],
    depth: Option<RenderPassDepthStencilAttachment>,
) -> RenderPass<'e> {
    enc.begin_render_pass(&RenderPassDescriptor {
        label: Some(label),
        color_attachments: colors,
        depth_stencil_attachment: depth,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

pub fn compute_pass<'e>(enc: &'e mut CommandEncoder, label: &str) -> ComputePass<'e> {
    enc.begin_compute_pass(&ComputePassDescriptor { label: Some(label), timestamp_writes: None })
}
