//! The row fog's pass: the rectangles of the fog rows drawn with the fog shader over a world picture, each at the depth of its row so a nearer
//! object stays in front of it (spec `render.weather.fog.001`; `spec/render/weather-draw.md` WD7).

use std::sync::Arc;

use pz_render_shared::frame::KEY_RANGE;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::weather::{FogLook, FogRect, WeatherDraw, WeatherFrame, WeatherTextures};

use crate::depth_copy_pass::DepthCopyPass;
use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, depth_format, upload_texture};

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/fog.wgsl"));
/// A vertex: the position (2), the rectangle (4) and the row's noise offset, layer alpha and depth (3), in floats.
const VERTEX_FLOATS: usize = 9;
const VERTICES_PER_RECT: usize = 6;
const UNIFORM_FLOATS: usize = 20;
/// One step of a depth key in the world pass's depth levels (the tile shader's `LEVELS_PER_KEY`).
const LEVELS_PER_KEY: f32 = 64.0;
/// Where the fog of a row lies in the depth of its row, in levels above the row's first (spec WD7: a nearer object draws over it and it draws
/// over farther ones).
// pzr:dev D782 the fog of a row lies 128 depth levels (two keys) above the row's first, the end of its floor diamonds, where the stock's value is not specified
const ROW_DEPTH_LEVELS: f32 = 128.0;

struct UploadedNoise {
	source: Arc<WeatherTextures>,
	view: wgpu::TextureView,
}

/// Where the fog finds the depth of what the picture holds.
pub enum FogDepth<'a> {
	/// The picture's own depth buffer.
	Held(&'a wgpu::TextureView),
	/// The depth of a canvas's sprites, from `origin` on, written into `into` (a depth buffer of the picture's size) when the fog draws.
	OfCanvas {
		canvas: &'a wgpu::Texture,
		origin: (u32, u32),
		into: &'a wgpu::TextureView,
	},
}

pub struct FogPass {
	bind_group_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	sampler: wgpu::Sampler,
	noise: Option<UploadedNoise>,
	/// Writes a part of a canvas's depth, built when the first fog over a canvas is drawn.
	depth_copy: Option<DepthCopyPass>,
}

impl FogPass {
	pub fn new(context: &GpuContext) -> FogPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("fog shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("fog bindings"),
			entries: &[
				wgpu::BindGroupLayoutEntry {
					binding: 0,
					visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Buffer {
						ty: wgpu::BufferBindingType::Uniform,
						has_dynamic_offset: false,
						min_binding_size: None,
					},
					count: None,
				},
				wgpu::BindGroupLayoutEntry {
					binding: 1,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Texture {
						sample_type: wgpu::TextureSampleType::Float {
							filterable: true,
						},
						view_dimension: wgpu::TextureViewDimension::D2,
						multisampled: false,
					},
					count: None,
				},
				wgpu::BindGroupLayoutEntry {
					binding: 2,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
					count: None,
				},
			],
		});
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("fog layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x3];
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("fog pipeline"),
			layout: Some(&layout),
			vertex: wgpu::VertexState {
				module: &module,
				entry_point: Some("vertex_main"),
				compilation_options: Default::default(),
				buffers: &[Some(wgpu::VertexBufferLayout {
					array_stride: (VERTEX_FLOATS * 4) as u64,
					step_mode: wgpu::VertexStepMode::Vertex,
					attributes: &attributes,
				})],
			},
			primitive: wgpu::PrimitiveState::default(),
			depth_stencil: Some(wgpu::DepthStencilState {
				format: depth_format(),
				depth_write_enabled: Some(false),
				depth_compare: Some(wgpu::CompareFunction::LessEqual),
				stencil: wgpu::StencilState::default(),
				bias: wgpu::DepthBiasState::default(),
			}),
			multisample: wgpu::MultisampleState::default(),
			fragment: Some(wgpu::FragmentState {
				module: &module,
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
						alpha: wgpu::BlendComponent {
							src_factor: wgpu::BlendFactor::Zero,
							dst_factor: wgpu::BlendFactor::One,
							operation: wgpu::BlendOperation::Add,
						},
					}),
					write_mask: wgpu::ColorWrites::ALL,
				})],
			}),
			multiview_mask: None,
			cache: None,
		});
		let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
			label: Some("fog noise filter"),
			address_mode_u: wgpu::AddressMode::Repeat,
			address_mode_v: wgpu::AddressMode::Repeat,
			mag_filter: wgpu::FilterMode::Linear,
			min_filter: wgpu::FilterMode::Linear,
			..Default::default()
		});
		FogPass {
			bind_group_layout,
			pipeline,
			sampler,
			noise: None,
			depth_copy: None,
		}
	}

	/// Draws the rows of fog over `picture`, hidden where the depth holds something nearer than the row.
	// the pass takes the context, the encoder, the target, the depth and the draw as the other passes' recorders do
	#[allow(clippy::too_many_arguments)]
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		picture: &wgpu::TextureView,
		depth: FogDepth<'_>,
		size: (u32, u32),
		weather: &WeatherFrame,
		draw: &WeatherDraw,
	) {
		if weather.world.fog_rects.is_empty() || draw.fog_intensity <= 0.0 {
			return;
		}
		let depth = self.depth_view(context, encoder, depth, size);
		let noise = self.noise_view(context, &weather.textures);
		let vertices = vertex_bytes(&weather.world.fog_rects);
		let vertex_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("fog vertices"),
			size: vertices.len() as u64,
			usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&vertex_buffer, 0, &vertices);
		let uniforms = uniform_bytes(size, weather, draw);
		let uniform_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("fog uniforms"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&uniform_buffer, 0, &uniforms);
		let group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("fog bindings"),
			layout: &self.bind_group_layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: uniform_buffer.as_entire_binding(),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::TextureView(&noise),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: wgpu::BindingResource::Sampler(&self.sampler),
				},
			],
		});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("fog"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: picture,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: wgpu::LoadOp::Load,
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
				view: &depth,
				depth_ops: None,
				stencil_ops: None,
			}),
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &group, &[]);
		pass.set_vertex_buffer(0, vertex_buffer.slice(..));
		pass.draw(0..(weather.world.fog_rects.len() * VERTICES_PER_RECT) as u32, 0..1);
	}

	/// The depth buffer the rows are tested against: the picture's own, or the part of the canvas's depth the picture shows.
	fn depth_view(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		depth: FogDepth<'_>,
		size: (u32, u32),
	) -> wgpu::TextureView {
		match depth {
			FogDepth::Held(view) => view.clone(),
			FogDepth::OfCanvas {
				canvas,
				origin,
				into,
			} => {
				self.depth_copy.get_or_insert_with(|| DepthCopyPass::new(context)).record(
					context, encoder, canvas, origin, into, size,
				);
				into.clone()
			}
		}
	}

	fn noise_view(
		&mut self,
		context: &GpuContext,
		textures: &Arc<WeatherTextures>,
	) -> wgpu::TextureView {
		if self.noise.as_ref().is_none_or(|held| !Arc::ptr_eq(&held.source, textures)) {
			let image = &textures.fog_noise;
			let texture = upload_texture(
				context,
				"fog noise",
				COLOUR_FORMAT,
				wgpu::Extent3d {
					width: image.width,
					height: image.height,
					depth_or_array_layers: 1,
				},
				&image.pixels,
				RGBA_BYTES,
			);
			self.noise = Some(UploadedNoise {
				source: textures.clone(),
				view: texture.create_view(&Default::default()),
			});
		}
		self.noise.as_ref().expect("the noise was just uploaded").view.clone()
	}
}

/// The depth of a row in the depth buffer's units: 1 at the far plane, less the nearer (the tile shader's `1 - levels / (key_range 64)`).
fn row_depth(depth_key: f32) -> f32 {
	(1.0 - (depth_key * LEVELS_PER_KEY + ROW_DEPTH_LEVELS) / (KEY_RANGE * LEVELS_PER_KEY))
		.clamp(0.0, 1.0)
}

fn vertex_bytes(rects: &[FogRect]) -> Vec<u8> {
	let mut floats = Vec::with_capacity(rects.len() * VERTICES_PER_RECT * VERTEX_FLOATS);
	for rect in rects {
		let (left, top, right, bottom) =
			(rect.left, rect.top, rect.left + rect.width, rect.top + rect.height);
		let depth = row_depth(rect.depth_key);
		let vertex = |x: f32, y: f32| {
			[
				x,
				y,
				rect.left,
				rect.top,
				rect.width,
				rect.height,
				rect.row_offset,
				rect.layer_alpha,
				depth,
			]
		};
		let (a, b, c, d) =
			(vertex(left, top), vertex(right, top), vertex(right, bottom), vertex(left, bottom));
		for corner in [a, b, c, a, c, d] {
			floats.extend_from_slice(&corner);
		}
	}
	floats.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The shader's uniforms: the picture, the world offset and drift, the colour, the border and ellipse, the pan and the intensity.
fn uniform_bytes(
	size: (u32, u32),
	weather: &WeatherFrame,
	draw: &WeatherDraw,
) -> Vec<u8> {
	let look = FogLook::of(weather.options.fog_quality, weather.view.indoors);
	let colour = weather.channels.fog_colour;
	let floats: [f32; UNIFORM_FLOATS] = [
		size.0 as f32,
		size.1 as f32,
		weather.view.zoom,
		1.0,
		weather.view.camera_offset.0,
		weather.view.camera_offset.1,
		draw.fog_drift.0,
		draw.fog_drift.1,
		colour[0],
		colour[1],
		colour[2],
		1.0,
		look.top_height,
		look.bottom_height,
		look.circle_alpha,
		look.circle_radius,
		0.0,
		0.0,
		draw.fog_intensity,
		0.0,
	];
	floats.iter().flat_map(|v| v.to_le_bytes()).collect()
}
