//! Copies a part of a canvas's depth into a depth buffer of the part's size, so a pass over the part (the row fog) can test against what the
//! canvas's sprites left there. A copy of a part of a depth texture is not allowed by the device, so a pass writes it.

use pz_render_shared::gpu::GpuContext;

use crate::targets::depth_format;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/depth_copy.wgsl"));
const UNIFORM_FLOATS: usize = 4;

pub struct DepthCopyPass {
	layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
}

impl DepthCopyPass {
	pub fn new(context: &GpuContext) -> DepthCopyPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("depth copy shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("depth copy bindings"),
			entries: &[
				wgpu::BindGroupLayoutEntry {
					binding: 0,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Texture {
						sample_type: wgpu::TextureSampleType::Depth,
						view_dimension: wgpu::TextureViewDimension::D2,
						multisampled: false,
					},
					count: None,
				},
				wgpu::BindGroupLayoutEntry {
					binding: 1,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Buffer {
						ty: wgpu::BufferBindingType::Uniform,
						has_dynamic_offset: false,
						min_binding_size: None,
					},
					count: None,
				},
			],
		});
		let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("depth copy layout"),
			bind_group_layouts: &[Some(&layout)],
			immediate_size: 0,
		});
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("depth copy pipeline"),
			layout: Some(&pipeline_layout),
			vertex: wgpu::VertexState {
				module: &module,
				entry_point: Some("vertex_main"),
				compilation_options: Default::default(),
				buffers: &[],
			},
			primitive: wgpu::PrimitiveState::default(),
			depth_stencil: Some(wgpu::DepthStencilState {
				format: depth_format(),
				depth_write_enabled: Some(true),
				depth_compare: Some(wgpu::CompareFunction::Always),
				stencil: wgpu::StencilState::default(),
				bias: wgpu::DepthBiasState::default(),
			}),
			multisample: wgpu::MultisampleState::default(),
			fragment: Some(wgpu::FragmentState {
				module: &module,
				entry_point: Some("fragment_main"),
				compilation_options: Default::default(),
				targets: &[],
			}),
			multiview_mask: None,
			cache: None,
		});
		DepthCopyPass {
			layout,
			pipeline,
		}
	}

	/// Writes the depth of `canvas` from `origin` on into `into`, a depth buffer of the part's `size`.
	pub fn record(
		&self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		canvas: &wgpu::Texture,
		origin: (u32, u32),
		into: &wgpu::TextureView,
		size: (u32, u32),
	) {
		let depth_of_canvas = canvas.create_view(&wgpu::TextureViewDescriptor {
			aspect: wgpu::TextureAspect::DepthOnly,
			..Default::default()
		});
		let values: [f32; UNIFORM_FLOATS] = [origin.0 as f32, origin.1 as f32, 0.0, 0.0];
		let uniforms: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
		let uniform_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("depth copy uniforms"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&uniform_buffer, 0, &uniforms);
		let group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("depth copy bindings"),
			layout: &self.layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: wgpu::BindingResource::TextureView(&depth_of_canvas),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: uniform_buffer.as_entire_binding(),
				},
			],
		});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("depth copy"),
			color_attachments: &[],
			depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
				view: into,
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
		pass.set_viewport(0.0, 0.0, size.0 as f32, size.1 as f32, 0.0, 1.0);
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &group, &[]);
		pass.draw(0..3, 0..1);
	}
}
