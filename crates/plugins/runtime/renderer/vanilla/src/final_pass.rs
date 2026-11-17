//! The last full-screen pass: the world picture is scaled to the window, goes through the blend with its right and
//! upper neighbours and then the colour curve of the screen (spec render.colour.final.001, render.sampling.final.001;
//! `spec/render/final-pass.md` F1 to F3, S2).
//!
//! The blend is a quirk of the original (Q063) and the smooth scaling of a zoomed picture is the original's too (Q113). Both are run-time
//! rules of the frame ([`RenderRules`]): without the blend the picture is drawn with the colour curve alone, and without the stock's zoom
//! filter every window pixel takes one pixel of the zoom-1 picture (nearest).

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::rules::RenderRules;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/final_pass.wgsl"));
const SETTINGS_FLOATS: usize = 6;

/// Where the final pass draws: the picture, the window's size, and where to put timestamps when its time is measured.
pub struct FinalPassTarget<'a> {
	pub output: &'a wgpu::TextureView,
	pub window: (u32, u32),
	/// The window pixels the world picture sits right of its whole pixel when it is read by nearest (zero otherwise).
	pub phase: (i32, i32),
	pub timestamps: Option<wgpu::RenderPassTimestampWrites<'a>>,
}

/// The pipeline of the final pass.
pub struct FinalPass {
	bind_group_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	settings: wgpu::Buffer,
}

impl FinalPass {
	/// Builds the pipeline that writes pictures of `output_format`.
	pub fn new(
		context: &GpuContext,
		output_format: wgpu::TextureFormat,
	) -> FinalPass {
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
						sample_type: wgpu::TextureSampleType::Float {
							filterable: false,
						},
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

	/// The buffer of the last picture's settings (the window's size and the zoom filter), for the passes that read the world picture as this
	/// pass did.
	pub fn settings(&self) -> &wgpu::Buffer {
		&self.settings
	}

	/// Reads the world picture, scales it to the window, and draws the screen picture into `output`.
	pub fn record(
		&self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		scene: &wgpu::TextureView,
		target: FinalPassTarget<'_>,
		rules: &RenderRules,
	) {
		let FinalPassTarget {
			output,
			window,
			phase,
			timestamps,
		} = target;
		write_settings(context, &self.settings, window, phase, rules);
		let bindings = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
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
			timestamp_writes: timestamps,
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

/// The settings of one picture: the two switches (1 on, 0 off) and the window's size (the world picture's own size is read by
/// the shader). The first is the blend with the neighbours of F2, the last is the stock's smooth zoom filter of S2.
fn write_settings(
	context: &GpuContext,
	buffer: &wgpu::Buffer,
	window: (u32, u32),
	phase: (i32, i32),
	rules: &RenderRules,
) {
	let flag = |on: bool| {
		if on {
			1.0
		} else {
			0.0
		}
	};
	let floats: [f32; SETTINGS_FLOATS] = [
		flag(rules.final_pass_blends_neighbours),
		window.0 as f32,
		window.1 as f32,
		flag(rules.zoom_filter_is_the_stocks),
		phase.0 as f32,
		phase.1 as f32,
	];
	let bytes: Vec<u8> = floats.iter().flat_map(|v| v.to_le_bytes()).collect();
	context.queue.write_buffer(buffer, 0, &bytes);
}
