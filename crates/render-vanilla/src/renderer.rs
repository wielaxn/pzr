//! Drawing a [`Frame`] into an offscreen texture and reading the picture back.
//!
//! Every sprite is two triangles. The fragment shader gives each pixel a depth from the sprite's depth picture, so
//! nearer pixels win (spec draw-order.md O2); a sprite of the same tile as earlier sprites is painted over them
//! (O5) with the stencil: sprite pixels over pixels the tile already holds are drawn first, without a depth test,
//! then the pixels elsewhere with it.

use pz_render_shared::frame::{Frame, KEY_RANGE, TileDraw};
use pz_render_shared::output::Picture;

use crate::device::{GpuContext, GpuError};
use crate::vertices::{VERTEX_BYTES, VERTICES_PER_QUAD, push_quad};

const COLOUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;
const DEPTH_ATLAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Pixels with less alpha than this are not drawn (one 8-bit alpha step).
const ALPHA_CUTOFF: f32 = 1.0 / 255.0;
const UNIFORM_FLOATS: usize = 8;
const RGBA_BYTES: u32 = 4;
const SHADER: &str = include_str!("shaders/tile.wgsl");

/// The pipelines and the resources that do not change from picture to picture.
pub struct TileRenderer<'a> {
    context: &'a GpuContext,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// Draws where the depth test passes and the tile does not already hold the pixel.
    nearer_pipeline: wgpu::RenderPipeline,
    /// Draws over the pixels the sprite's own tile already holds, whatever their depth.
    same_tile_pipeline: wgpu::RenderPipeline,
}

impl<'a> TileRenderer<'a> {
    /// Builds the pipelines on a device.
    pub fn new(context: &'a GpuContext) -> TileRenderer<'a> {
        let device = &context.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("tile shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let bind_group_layout = device.create_bind_group_layout(&bind_group_layout_description());
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("tile pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let nearer_pipeline =
            make_pipeline(device, &module, &layout, StencilRule::DrawWhereTileIsAbsent);
        let same_tile_pipeline = make_pipeline(
            device,
            &module,
            &layout,
            StencilRule::DrawWhereTileIsPresent,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sprite sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        TileRenderer {
            context,
            bind_group_layout,
            sampler,
            nearer_pipeline,
            same_tile_pipeline,
        }
    }

    /// Draws the frame and reads the picture back.
    pub fn render(&self, frame: &Frame) -> Result<Picture, GpuError> {
        let device = &self.context.device;
        let queue = &self.context.queue;
        let atlas_size = wgpu::Extent3d {
            width: frame.atlas.width,
            height: frame.atlas.height,
            depth_or_array_layers: 1,
        };
        let colour_atlas = upload_texture(
            self.context,
            "colour atlas",
            COLOUR_FORMAT,
            atlas_size,
            &frame.atlas.rgba,
            RGBA_BYTES,
        );
        let depth_atlas = upload_texture(
            self.context,
            "depth atlas",
            DEPTH_ATLAS_FORMAT,
            atlas_size,
            &frame.atlas.depth,
            1,
        );
        let uniforms = uniform_bytes(frame);
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame uniforms"),
            size: uniforms.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&uniform_buffer, 0, &uniforms);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame bindings"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(
                        &colour_atlas.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(
                        &depth_atlas.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let vertices = vertex_buffer(self.context, &frame.draws);
        let target = make_target(self.context, frame.width, frame.height);
        let mut encoder = device.create_command_encoder(&Default::default());
        self.draw_sprites(&mut encoder, &target, &bind_group, &vertices, &frame.draws);
        let readback = copy_out(
            self.context,
            &mut encoder,
            &target.colour,
            frame.width,
            frame.height,
        );
        queue.submit([encoder.finish()]);
        read_back(self.context, readback, frame.width, frame.height)
    }

    fn draw_sprites(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &Target,
        bindings: &wgpu::BindGroup,
        vertices: &wgpu::Buffer,
        draws: &[TileDraw],
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tile pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.colour_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0),
                    store: wgpu::StoreOp::Store,
                }),
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, bindings, &[]);
        pass.set_vertex_buffer(0, vertices.slice(..));
        for (index, draw) in draws.iter().enumerate() {
            let first = index as u32 * VERTICES_PER_QUAD;
            let range = first..first + VERTICES_PER_QUAD;
            pass.set_stencil_reference(u32::from(draw.tile_id));
            if !draw.first_in_tile {
                pass.set_pipeline(&self.same_tile_pipeline);
                pass.draw(range.clone(), 0..1);
            }
            pass.set_pipeline(&self.nearer_pipeline);
            pass.draw(range, 0..1);
        }
    }
}

/// The colour target and its depth and stencil buffer.
struct Target {
    colour: wgpu::Texture,
    colour_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
}

fn make_target(context: &GpuContext, width: u32, height: u32) -> Target {
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let describe = |label, format, usage| wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    };
    let colour = context.device.create_texture(&describe(
        "picture",
        COLOUR_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    ));
    let depth = context.device.create_texture(&describe(
        "depth and stencil",
        DEPTH_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    ));
    Target {
        colour_view: colour.create_view(&Default::default()),
        depth_view: depth.create_view(&Default::default()),
        colour,
    }
}

fn upload_texture(
    context: &GpuContext,
    label: &str,
    format: wgpu::TextureFormat,
    size: wgpu::Extent3d,
    data: &[u8],
    bytes_per_texel: u32,
) -> wgpu::Texture {
    let texture = context.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    context.queue.write_texture(
        texture.as_image_copy(),
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size.width * bytes_per_texel),
            rows_per_image: Some(size.height),
        },
        size,
    );
    texture
}

fn uniform_bytes(frame: &Frame) -> Vec<u8> {
    let values: [f32; UNIFORM_FLOATS] = [
        frame.width as f32,
        frame.height as f32,
        frame.atlas.width as f32,
        frame.atlas.height as f32,
        KEY_RANGE,
        ALPHA_CUTOFF,
        0.0,
        0.0,
    ];
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn vertex_buffer(context: &GpuContext, draws: &[TileDraw]) -> wgpu::Buffer {
    let mut bytes = Vec::with_capacity(draws.len() * VERTICES_PER_QUAD as usize * VERTEX_BYTES);
    for draw in draws {
        push_quad(&mut bytes, &draw.quad);
    }
    let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sprite vertices"),
        size: bytes.len().max(VERTEX_BYTES) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    context.queue.write_buffer(&buffer, 0, &bytes);
    buffer
}

/// A buffer the picture is copied into, with the padded row length the copy needs.
struct Readback {
    buffer: wgpu::Buffer,
    padded_row_bytes: u32,
}

fn copy_out(
    context: &GpuContext,
    encoder: &mut wgpu::CommandEncoder,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Readback {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded_row_bytes = (width * RGBA_BYTES).div_ceil(align) * align;
    let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("picture readback"),
        size: u64::from(padded_row_bytes) * u64::from(height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row_bytes),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    Readback {
        buffer,
        padded_row_bytes,
    }
}

fn read_back(
    context: &GpuContext,
    readback: Readback,
    width: u32,
    height: u32,
) -> Result<Picture, GpuError> {
    let slice = readback.buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    context
        .device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| GpuError(format!("waiting for the GPU failed: {e}")))?;
    receiver
        .recv()
        .map_err(|e| GpuError(format!("the readback callback never ran: {e}")))?
        .map_err(|e| GpuError(format!("cannot map the picture: {e}")))?;
    let mapped = slice
        .get_mapped_range()
        .map_err(|e| GpuError(format!("cannot read the picture: {e}")))?;
    let row_bytes = (width * RGBA_BYTES) as usize;
    let mut rgba = Vec::with_capacity(row_bytes * height as usize);
    for row in mapped
        .chunks_exact(readback.padded_row_bytes as usize)
        .take(height as usize)
    {
        rgba.extend_from_slice(&row[..row_bytes]);
    }
    drop(mapped);
    readback.buffer.unmap();
    Ok(Picture {
        width,
        height,
        rgba,
    })
}

fn bind_group_layout_description() -> wgpu::BindGroupLayoutDescriptor<'static> {
    const ENTRIES: [wgpu::BindGroupLayoutEntry; 4] = [
        layout_entry(
            0,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        ),
        layout_entry(1, texture_binding()),
        layout_entry(2, texture_binding()),
        layout_entry(
            3,
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        ),
    ];
    wgpu::BindGroupLayoutDescriptor {
        label: Some("tile bindings"),
        entries: &ENTRIES,
    }
}

const fn texture_binding() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

const fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    }
}

/// Which pixels a pipeline may draw, by what the stencil says about the sprite's own tile.
#[derive(Clone, Copy)]
enum StencilRule {
    /// Pixels the tile has not drawn on: they need the nearer depth, and now belong to the tile.
    DrawWhereTileIsAbsent,
    /// Pixels the tile has drawn on: always, over whatever is there.
    DrawWhereTileIsPresent,
}

fn make_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    rule: StencilRule,
) -> wgpu::RenderPipeline {
    let (compare, pass_op, depth_compare) = match rule {
        StencilRule::DrawWhereTileIsAbsent => (
            wgpu::CompareFunction::NotEqual,
            wgpu::StencilOperation::Replace,
            wgpu::CompareFunction::LessEqual,
        ),
        StencilRule::DrawWhereTileIsPresent => (
            wgpu::CompareFunction::Equal,
            wgpu::StencilOperation::Keep,
            wgpu::CompareFunction::Always,
        ),
    };
    let face = wgpu::StencilFaceState {
        compare,
        fail_op: wgpu::StencilOperation::Keep,
        depth_fail_op: wgpu::StencilOperation::Keep,
        pass_op,
    };
    let attributes = wgpu::vertex_attr_array![
        0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Float32, 4 => Float32, 5 => Float32
    ];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("tile pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vertex_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: VERTEX_BYTES as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &attributes,
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(depth_compare),
            stencil: wgpu::StencilState {
                front: face,
                back: face,
                read_mask: 0xFF,
                write_mask: 0xFF,
            },
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fragment_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: COLOUR_FORMAT,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::OVER,
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
