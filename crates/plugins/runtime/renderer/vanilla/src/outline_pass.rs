//! The outline round the objects that have one, laid over the finished picture of the window (spec `spec/render/object-highlight.md` OH12, OH15).
//!
//! Two passes at the window's resolution: the canvas's outline layer (the silhouettes) is read at the window's pixels, then thickened by the pixel profile of the
//! zoom and blended over the picture, outside the silhouettes. The outlines of objects behind the character are cut by the picture of the bodies.

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::lighting::{OUTLINE_REACH, outline_profile};

use crate::targets::COLOUR_FORMAT;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/outline_pass.wgsl"));
/// The uniform block: the profile (4), the window (2), the scale (2), the origin (2), the phase (2) and four more numbers.
const UNIFORM_FLOATS: usize = 16;

/// What the outline pass reads and draws on.
pub struct OutlineTarget<'a> {
	/// The canvas's outline layer.
	pub layer: &'a wgpu::TextureView,
	/// The bodies drawn over a clear picture of the window's size, when the outlines of objects behind the character are cut by them.
	pub bodies: Option<&'a wgpu::TextureView>,
	/// The picture the outline is blended onto.
	pub output: &'a wgpu::TextureView,
	pub window: (u32, u32),
	/// The size of the world picture and where it starts in the canvas.
	pub picture: (u32, u32),
	pub origin: (u32, u32),
	/// The window pixels the picture sits right of its whole pixel, as the scene the window shows was made (zero where the scene is at the window's scale).
	pub phase: (i32, i32),
	/// The zoom the picture is shown at (the picture is this many times smaller than the window).
	pub zoom: f32,
}

/// The silhouettes at the window's resolution, kept for the next picture of the same size.
struct SilhouetteTexture {
	size: (u32, u32),
	texture: wgpu::Texture,
}

/// The pipelines of the outline pass.
pub struct OutlinePass {
	layout: wgpu::BindGroupLayout,
	silhouette_pipeline: wgpu::RenderPipeline,
	outline_pipeline: wgpu::RenderPipeline,
	uniforms: wgpu::Buffer,
	silhouettes: Option<SilhouetteTexture>,
	/// What the bodies' binding holds when there are none.
	no_bodies: wgpu::TextureView,
}

impl OutlinePass {
	/// Builds the pipelines.
	pub fn new(context: &GpuContext) -> OutlinePass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("outline pass shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("outline pass bindings"),
			entries: &[
				wgpu::BindGroupLayoutEntry {
					binding: 0,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Buffer {
						ty: wgpu::BufferBindingType::Uniform,
						has_dynamic_offset: false,
						min_binding_size: None,
					},
					count: None,
				},
				texture_entry(1),
				texture_entry(2),
			],
		});
		let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("outline pass layout"),
			bind_group_layouts: &[Some(&layout)],
			immediate_size: 0,
		});
		let make = |label: &'static str, entry: &'static str, blend: Option<wgpu::BlendState>| {
			device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
				label: Some(label),
				layout: Some(&pipeline_layout),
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
					entry_point: Some(entry),
					compilation_options: Default::default(),
					targets: &[Some(wgpu::ColorTargetState {
						format: COLOUR_FORMAT,
						blend,
						write_mask: wgpu::ColorWrites::ALL,
					})],
				}),
				multiview_mask: None,
				cache: None,
			})
		};
		let silhouette_pipeline = make("outline silhouettes at the window", "fragment_silhouette", None);
		let outline_pipeline =
			make("outline over the picture", "fragment_outline", Some(wgpu::BlendState::ALPHA_BLENDING));
		let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("outline pass uniforms"),
			size: (UNIFORM_FLOATS * 4) as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		let no_bodies = device
			.create_texture(&wgpu::TextureDescriptor {
				label: Some("no bodies"),
				size: wgpu::Extent3d {
					width: 1,
					height: 1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: COLOUR_FORMAT,
				usage: wgpu::TextureUsages::TEXTURE_BINDING,
				view_formats: &[],
			})
			.create_view(&Default::default());
		OutlinePass {
			layout,
			silhouette_pipeline,
			outline_pipeline,
			uniforms,
			silhouettes: None,
			no_bodies,
		}
	}

	/// Records both passes: the silhouettes at the window's resolution, then the outline over `target.output`.
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		target: OutlineTarget<'_>,
	) {
		let silhouettes = self.silhouette_view(context, target.window);
		self.write_uniforms(context, &target);
		let silhouette_bindings = self.bind_group(context, target.layer, &self.no_bodies);
		draw_triangle(
			encoder,
			"outline silhouettes",
			&self.silhouette_pipeline,
			&silhouette_bindings,
			&silhouettes,
			wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
		);
		let bodies = target.bodies.unwrap_or(&self.no_bodies);
		let outline_bindings = self.bind_group(context, &silhouettes, bodies);
		draw_triangle(
			encoder,
			"outline over the picture",
			&self.outline_pipeline,
			&outline_bindings,
			target.output,
			wgpu::LoadOp::Load,
		);
	}

	fn write_uniforms(
		&self,
		context: &GpuContext,
		target: &OutlineTarget<'_>,
	) {
		let profile = outline_profile(target.zoom);
		let mut values = [0.0f32; UNIFORM_FLOATS];
		values[..OUTLINE_REACH].copy_from_slice(&profile);
		values[4] = target.window.0 as f32;
		values[5] = target.window.1 as f32;
		values[6] = target.picture.0 as f32 / target.window.0 as f32;
		values[7] = target.picture.1 as f32 / target.window.1 as f32;
		values[8] = target.origin.0 as f32;
		values[9] = target.origin.1 as f32;
		values[10] = target.phase.0 as f32;
		values[11] = target.phase.1 as f32;
		values[12] = if target.bodies.is_some() {
			1.0
		} else {
			0.0
		};
		let bytes: Vec<u8> = values.iter().flat_map(|value| value.to_le_bytes()).collect();
		context.queue.write_buffer(&self.uniforms, 0, &bytes);
	}

	fn bind_group(
		&self,
		context: &GpuContext,
		layer: &wgpu::TextureView,
		bodies: &wgpu::TextureView,
	) -> wgpu::BindGroup {
		context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("outline pass bindings"),
			layout: &self.layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: self.uniforms.as_entire_binding(),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::TextureView(layer),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: wgpu::BindingResource::TextureView(bodies),
				},
			],
		})
	}

	/// The picture of the silhouettes at the window's resolution, made when the last one was of another size.
	fn silhouette_view(
		&mut self,
		context: &GpuContext,
		size: (u32, u32),
	) -> wgpu::TextureView {
		if self.silhouettes.as_ref().is_none_or(|held| held.size != size) {
			let texture = context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("outline silhouettes at the window's resolution"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: COLOUR_FORMAT,
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
				view_formats: &[],
			});
			self.silhouettes = Some(SilhouetteTexture {
				size,
				texture,
			});
		}
		let held = self.silhouettes.as_ref().expect("the picture was just made");
		held.texture.create_view(&Default::default())
	}
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
	wgpu::BindGroupLayoutEntry {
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
	}
}

/// One full-screen triangle drawn with a pipeline into a picture.
fn draw_triangle(
	encoder: &mut wgpu::CommandEncoder,
	label: &'static str,
	pipeline: &wgpu::RenderPipeline,
	bindings: &wgpu::BindGroup,
	output: &wgpu::TextureView,
	load: wgpu::LoadOp<wgpu::Color>,
) {
	let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
		label: Some(label),
		color_attachments: &[Some(wgpu::RenderPassColorAttachment {
			view: output,
			depth_slice: None,
			resolve_target: None,
			ops: wgpu::Operations {
				load,
				store: wgpu::StoreOp::Store,
			},
		})],
		depth_stencil_attachment: None,
		timestamp_writes: None,
		occlusion_query_set: None,
		multiview_mask: None,
	});
	pass.set_pipeline(pipeline);
	pass.set_bind_group(0, bindings, &[]);
	pass.draw(0..3, 0..1);
}
