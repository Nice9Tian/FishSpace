use anyhow::{Context, Result};
use wgpu::{util::DeviceExt, *};

pub(super) const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub(super) const DISPLAY: TextureFormat = TextureFormat::Rgba8Unorm;
pub(super) const DEPTH: TextureFormat = TextureFormat::Depth32Float;
pub(super) const ADD: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    },
    alpha: BlendComponent::OVER,
};

pub(super) fn open() -> Result<(Device, Queue)> {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::VULKAN,
        ..Default::default()
    });
    let a = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .context("headless Vulkan adapter")?;
    eprintln!("Vulkan · {}", a.get_info().name);
    let (device, queue) = pollster::block_on(a.request_device(&DeviceDescriptor {
        required_limits: Limits::default().using_resolution(a.limits()),
        ..Default::default()
    }))?;
    Ok((device, queue))
}

pub(super) fn texture(d: &Device, w: u32, h: u32, format: TextureFormat) -> TextureView {
    d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_SRC,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

pub(super) fn buffer<T: bytemuck::Pod>(d: &Device, data: &[T], usage: BufferUsages) -> Buffer {
    d.create_buffer_init(&util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(data),
        usage,
    })
}

pub(super) struct Program {
    pub pipe: RenderPipeline,
    pub group: BindGroup,
}

pub(super) fn group(d: &Device, p: &RenderPipeline, resources: &[BindingResource]) -> BindGroup {
    d.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &p.get_bind_group_layout(0),
        entries: &resources
            .iter()
            .enumerate()
            .map(|(binding, r)| BindGroupEntry {
                binding: binding as u32,
                resource: r.clone(),
            })
            .collect::<Vec<_>>(),
    })
}

/// Each WGSL module has one vertex and fragment entry point. Infer only the
/// bindings it actually uses; shaders are validated in CPU-only tests as well.
pub(super) struct Shader<'a> {
    pub name: &'a str,
    pub code: &'a str,
    pub depth: Option<bool>,
    pub blend: Option<BlendState>,
    pub attributes: &'a [VertexAttribute],
    pub format: TextureFormat,
    pub step_mode: VertexStepMode,
}
impl Default for Shader<'_> {
    fn default() -> Self {
        Self {
            name: "",
            code: "",
            depth: None,
            blend: None,
            attributes: &[],
            format: HDR,
            step_mode: VertexStepMode::Vertex,
        }
    }
}
impl Shader<'_> {
    pub fn build(&self, d: &Device, resources: &[BindingResource]) -> Program {
        let pipe = self.pipeline(d);
        Program {
            group: group(d, &pipe, resources),
            pipe,
        }
    }
    pub fn pipeline(&self, d: &Device) -> RenderPipeline {
        let label = Some(self.name);
        let module = d.create_shader_module(ShaderModuleDescriptor {
            label,
            source: ShaderSource::Wgsl([super::COMMON, self.code].concat().into()),
        });
        let mut bufs = Vec::new();
        if !self.attributes.is_empty() {
            bufs.push(VertexBufferLayout {
                array_stride: self.attributes.iter().map(|a| a.format.size()).sum(),
                step_mode: self.step_mode,
                attributes: self.attributes,
            });
        }
        d.create_render_pipeline(&RenderPipelineDescriptor {
            label,
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &bufs,
            },
            primitive: Default::default(),
            depth_stencil: self.depth.map(|write| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: write,
                depth_compare: CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: self.format,
                    blend: self.blend,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        })
    }
}

impl Program {
    pub fn bind(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.group, &[]);
    }
}

pub(super) fn begin<'a>(
    encoder: &'a mut CommandEncoder,
    view: &TextureView,
    depth: Option<&TextureView>,
) -> RenderPass<'a> {
    encoder.begin_render_pass(&RenderPassDescriptor {
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Color::BLACK),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: depth.map(|view| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}

pub(super) fn grid(indices: &mut Vec<u32>, base: u32, x: u32, y: u32) {
    for b in 0..y {
        for a in 0..x {
            let i = base + b * (x + 1) + a;
            let j = i + x + 1;
            indices.extend([i, i + 1, j, j, i + 1, j + 1]);
        }
    }
}
