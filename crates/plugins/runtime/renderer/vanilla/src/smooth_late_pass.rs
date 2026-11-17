//! Scaling a part of a canvas up to the window by a whole number with square pixels, except the sprites the stock draws one by one, which are read
//! with a smooth filter at the window's resolution (spec `spec/render/edges-and-shadows.md` E3a, E4; rule `late_objects_are_smooth_when_zoomed_in`).
//!
//! The pass reads the part's world picture, the same picture before the bodies were drawn over it, and the part of the canvas's late layer, and
//! writes a picture of the window's size that the final pass then takes as it is (its scale is 1).

use pz_render_shared::gpu::GpuContext;

use crate::targets::COLOUR_FORMAT;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/smooth_late.wgsl"));
const SETTINGS_FLOATS: usize = 4;
const TEXTURE_BINDINGS: u32 = 3;

/// What the pass reads and where it writes.
pub struct SmoothLateTarget<'a> {
	/// The part's world picture with its bodies.
	pub world: &'a wgpu::TextureView,
	/// The part's world picture before the bodies were drawn over it.
	pub before_bodies: &'a wgpu::TextureView,
	/// The late layer of the canvas, cut to the part.
	pub late: &'a wgpu::TextureView,
	/// The window-sized picture the pass writes.
	pub output: &'a wgpu::TextureView,
	pub window: (u32, u32),
	/// The window pixels the part sits right of its whole pixel.
	pub phase: (i32, i32),
}

/// The pipeline of the pass.
pub struct SmoothLatePass {
	bind_group_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	settings: wgpu::Buffer,
}

impl SmoothLatePass {
	pub fn new(context: &GpuContext) -> SmoothLatePass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("smooth late shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let mut entries: Vec<wgpu::BindGroupLayoutEntry> = (0..TEXTURE_BINDINGS)
			.map(|binding| wgpu::BindGroupLayoutEntry {
				binding,
				visibility: wgpu::ShaderStages::FRAGMENT,
				ty: wgpu::BindingType::Texture {
					sample_type: wgpu::TextureSampleType::Float {
						filterable: false,
					},
					view_dimension: wgpu::TextureViewDimension::D2,
					multisampled: false,
				},
				count: None,
			})
			.collect();
		entries.push(wgpu::BindGroupLayoutEntry {
			binding: TEXTURE_BINDINGS,
			visibility: wgpu::ShaderStages::FRAGMENT,
			ty: wgpu::BindingType::Buffer {
				ty: wgpu::BufferBindingType::Uniform,
				has_dynamic_offset: false,
				min_binding_size: None,
			},
			count: None,
		});
		let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("smooth late bindings"),
			entries: &entries,
		});
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("smooth late layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("smooth late pipeline"),
			layout: Some(&layout),
			vertex: wgpu::VertexState {
				module: &module,
				entry_point: Some("vertex_main"),
				compilation_options: Default::default(),
				buffers: &[],
			},
			primitive: wgpu::PrimitiveState::default(),
			depth_stencil: None,
			multisample: wgpu::MultisampleState::default(),
			fragment: Some(wgpu::FragmentState {
				module: &module,
				entry_point: Some("fragment_main"),
				compilation_options: Default::default(),
				targets: &[Some(wgpu::ColorTargetState {
					format: COLOUR_FORMAT,
					blend: None,
					write_mask: wgpu::ColorWrites::ALL,
				})],
			}),
			multiview_mask: None,
			cache: None,
		});
		let settings = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("smooth late settings"),
			size: (SETTINGS_FLOATS * 4) as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		SmoothLatePass {
			bind_group_layout,
			pipeline,
			settings,
		}
	}

	/// Records the pass: the part scaled to the window, the late sprites smooth.
	pub fn record(
		&self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		target: SmoothLateTarget<'_>,
	) {
		let floats: [f32; SETTINGS_FLOATS] = [
			target.window.0 as f32,
			target.window.1 as f32,
			target.phase.0 as f32,
			target.phase.1 as f32,
		];
		let bytes: Vec<u8> = floats.iter().flat_map(|v| v.to_le_bytes()).collect();
		context.queue.write_buffer(&self.settings, 0, &bytes);
		let bindings = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("smooth late bindings"),
			layout: &self.bind_group_layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: wgpu::BindingResource::TextureView(target.world),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::TextureView(target.before_bodies),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: wgpu::BindingResource::TextureView(target.late),
				},
				wgpu::BindGroupEntry {
					binding: TEXTURE_BINDINGS,
					resource: self.settings.as_entire_binding(),
				},
			],
		});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("smooth late pass"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: target.output,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: None,
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &bindings, &[]);
		pass.draw(0..3, 0..1);
	}
}
