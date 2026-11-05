//! The last full-screen pass: the world picture is scaled to the window, goes through the blend with its right and
//! upper neighbours and then the colour curve of the screen (spec render.colour.final.001, render.sampling.final.001;
//! `spec/render/final-pass.md` F1 to F3, S2).
//!
//! The blend is a quirk of the original (Q063). With the cargo feature `fix-final-pass-filter` the picture is
//! drawn with the colour curve alone.

use crate::device::GpuContext;

const SHADER: &str = include_str!("shaders/final_pass.wgsl");
/// The shader's switch for the quirk of F2: 1 blends with the neighbours, 0 does not.
const BLEND_NEIGHBOURS: f32 = if cfg!(feature = "fix-final-pass-filter") {
	0.0
} else {
	1.0
};
const SETTINGS_FLOATS: usize = 4;

/// The pipeline of the final pass.
pub struct FinalPass {
	bind_group_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	settings: wgpu::Buffer,
}

impl FinalPass {
	/// Builds the pipeline that writes pictures of `output_format`.
	pub fn new(context: &GpuContext, output_format: wgpu::TextureFormat) -> FinalPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("final pass shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("final pass bindings"),
			entries: &[
				wgpu::BindGroupLayoutEntry {
					binding: 0,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Texture {
						sample_type: wgpu::TextureSampleType::Float { filterable: false },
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
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("final pass layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("final pass pipeline"),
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
					format: output_format,
					blend: None,
					write_mask: wgpu::ColorWrites::ALL,
				})],
			}),
			multiview_mask: None,
			cache: None,
		});
		let settings = make_settings_buffer(context);
		FinalPass {
			bind_group_layout,
			pipeline,
			settings,
		}
	}

	/// Reads the world picture, scales it to the window, and draws the screen picture into `output`.
	pub fn record(
		&self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		scene: &wgpu::TextureView,
		output: &wgpu::TextureView,
		window: (u32, u32),
	) {
		write_settings(context, &self.settings, window);
		let bindings = context
			.device
			.create_bind_group(&wgpu::BindGroupDescriptor {
				label: Some("final pass bindings"),
				layout: &self.bind_group_layout,
				entries: &[
					wgpu::BindGroupEntry {
						binding: 0,
						resource: wgpu::BindingResource::TextureView(scene),
					},
					wgpu::BindGroupEntry {
						binding: 1,
						resource: self.settings.as_entire_binding(),
					},
				],
			});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("final pass"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: output,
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

fn make_settings_buffer(context: &GpuContext) -> wgpu::Buffer {
	context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("final pass settings"),
		size: (SETTINGS_FLOATS * 4) as u64,
		usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	})
}

/// The settings of one picture: the quirk switch and the window's size (the world picture's own size is read by
/// the shader).
fn write_settings(context: &GpuContext, buffer: &wgpu::Buffer, window: (u32, u32)) {
	let floats: [f32; SETTINGS_FLOATS] = [BLEND_NEIGHBOURS, window.0 as f32, window.1 as f32, 0.0];
	let bytes: Vec<u8> = floats.iter().flat_map(|v| v.to_le_bytes()).collect();
	context.queue.write_buffer(buffer, 0, &bytes);
}
