//! The weather's particle pass: the streaks, flakes and cloud sprites of the weather layer laid over a world picture, before the final pass
//! (spec `render.weather.precip.001`; `spec/render/weather-draw.md` WD2 to WD7a).

use std::sync::Arc;
use std::time::Instant;

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::weather::{
	LayerRun, ParticleQuad, WeatherDraw, WeatherFrame, WeatherLayer, WeatherMask, WeatherSprite,
	WeatherTextures, update_multiplier,
};

use crate::fog_pass::{FogDepth, FogPass};
use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, upload_texture};

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/weather.wgsl"));
/// A vertex: the position (2), the atlas coordinates (2) and the colour (4), in floats.
const VERTEX_FLOATS: usize = 8;
const VERTICES_PER_QUAD: usize = 6;
const LIVE_SEED: u64 = 0x11FE;

struct UploadedAtlas {
	source: Arc<WeatherTextures>,
	view: wgpu::TextureView,
}

/// The pipeline, the atlas on the device and the layer of the client.
pub struct WeatherPass {
	bind_group_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	sampler: wgpu::Sampler,
	atlas: Option<UploadedAtlas>,
	fog: FogPass,
	live: Option<(WeatherLayer, Instant)>,
	/// The mask of the last picture on the device, kept while the same mask is asked for (a canvas holds one mask for many pictures).
	mask: Option<UploadedMask>,
}

struct UploadedMask {
	/// `None`: the one pixel that masks nothing.
	source: Option<Arc<WeatherMask>>,
	view: wgpu::TextureView,
}

impl WeatherPass {
	pub fn new(context: &GpuContext) -> WeatherPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("weather shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("weather bindings"),
			entries: &[
				wgpu::BindGroupLayoutEntry {
					binding: 0,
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
					binding: 1,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
					count: None,
				},
				wgpu::BindGroupLayoutEntry {
					binding: 2,
					visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Buffer {
						ty: wgpu::BufferBindingType::Uniform,
						has_dynamic_offset: false,
						min_binding_size: None,
					},
					count: None,
				},
				wgpu::BindGroupLayoutEntry {
					binding: 3,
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
			],
		});
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("weather layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("weather pipeline"),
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
			depth_stencil: None,
			multisample: wgpu::MultisampleState::default(),
			fragment: Some(wgpu::FragmentState {
				module: &module,
				entry_point: Some("fragment_main"),
				compilation_options: Default::default(),
				targets: &[Some(wgpu::ColorTargetState {
					format: COLOUR_FORMAT,
					blend: Some(colour_over_picture()),
					write_mask: wgpu::ColorWrites::ALL,
				})],
			}),
			multiview_mask: None,
			cache: None,
		});
		let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
			label: Some("weather filter"),
			mag_filter: wgpu::FilterMode::Linear,
			min_filter: wgpu::FilterMode::Linear,
			..Default::default()
		});
		WeatherPass {
			bind_group_layout,
			pipeline,
			sampler,
			atlas: None,
			fog: FogPass::new(context),
			live: None,
			mask: None,
		}
	}

	/// The quads of this frame's weather: a layer settled for a steady weather, or the client's own layer stepped by the time since its last picture.
	pub fn draw_of(
		&mut self,
		weather: &WeatherFrame,
	) -> WeatherDraw {
		match weather.run {
			LayerRun::Steady {
				seed,
			} => WeatherLayer::settled(seed, &weather.channels, &weather.view, &weather.options)
				.draw(&weather.view, &weather.options),
			LayerRun::Live => {
				let now = Instant::now();
				let (layer, last) =
					self.live.get_or_insert_with(|| (WeatherLayer::new(LIVE_SEED), now));
				let delta = update_multiplier(now.duration_since(*last).as_secs_f32());
				*last = now;
				layer.update(delta, &weather.channels, &weather.view, &weather.options);
				layer.draw(&weather.view, &weather.options)
			}
		}
	}

	/// Lays the frame's weather over `picture`, `size` pixels.
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		picture: &wgpu::TextureView,
		depth: FogDepth<'_>,
		size: (u32, u32),
		weather: &WeatherFrame,
	) {
		let draw = self.draw_of(weather);
		self.fog.record(context, encoder, picture, depth, size, weather, &draw);
		if draw.is_empty() {
			return;
		}
		let atlas = self.atlas_view(context, &weather.textures);
		let mask = self.mask_view(context, weather.world.mask.as_ref());
		let vertices = vertex_bytes(&draw, &weather.textures);
		let vertex_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("weather vertices"),
			size: vertices.len() as u64,
			usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&vertex_buffer, 0, &vertices);
		let origin = weather.world.mask_origin;
		let uniforms: Vec<u8> = [size.0 as f32, size.1 as f32, origin.0 as f32, origin.1 as f32]
			.iter()
			.flat_map(|v| v.to_le_bytes())
			.collect();
		let uniform_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("weather picture"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&uniform_buffer, 0, &uniforms);
		let group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("weather bindings"),
			layout: &self.bind_group_layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: wgpu::BindingResource::TextureView(&atlas),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::Sampler(&self.sampler),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: uniform_buffer.as_entire_binding(),
				},
				wgpu::BindGroupEntry {
					binding: 3,
					resource: wgpu::BindingResource::TextureView(&mask),
				},
			],
		});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("weather"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: picture,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: wgpu::LoadOp::Load,
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: None,
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &group, &[]);
		pass.set_vertex_buffer(0, vertex_buffer.slice(..));
		pass.draw(0..(draw.quads.len() * VERTICES_PER_QUAD) as u32, 0..1);
	}

	/// The mask of the player's building as a texture (255 where nothing is drawn); one pixel of 0 when there is none. The texture of the last picture
	/// is kept while the picture asks for the same mask.
	fn mask_view(
		&mut self,
		context: &GpuContext,
		mask: Option<&Arc<WeatherMask>>,
	) -> wgpu::TextureView {
		let held_fits = |held: &UploadedMask| match (&held.source, mask) {
			(Some(held), Some(asked)) => Arc::ptr_eq(held, asked),
			(None, None) => true,
			_ => false,
		};
		if !self.mask.as_ref().is_some_and(held_fits) {
			let (size, pixels): ((u32, u32), &[u8]) = match mask {
				Some(mask) => ((mask.width, mask.height), &mask.coverage),
				None => ((1, 1), &[0]),
			};
			let texture = upload_texture(
				context,
				"weather mask",
				wgpu::TextureFormat::R8Unorm,
				wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				pixels,
				1,
			);
			self.mask = Some(UploadedMask {
				source: mask.cloned(),
				view: texture.create_view(&Default::default()),
			});
		}
		self.mask.as_ref().expect("the mask was just uploaded").view.clone()
	}

	fn atlas_view(
		&mut self,
		context: &GpuContext,
		textures: &Arc<WeatherTextures>,
	) -> wgpu::TextureView {
		if self.atlas.as_ref().is_none_or(|held| !Arc::ptr_eq(&held.source, textures)) {
			let image = &textures.atlas;
			let texture = upload_texture(
				context,
				"weather atlas",
				COLOUR_FORMAT,
				wgpu::Extent3d {
					width: image.width,
					height: image.height,
					depth_or_array_layers: 1,
				},
				&image.pixels,
				RGBA_BYTES,
			);
			self.atlas = Some(UploadedAtlas {
				source: textures.clone(),
				view: texture.create_view(&Default::default()),
			});
		}
		self.atlas.as_ref().expect("the atlas was just uploaded").view.clone()
	}
}

/// Straight alpha over the picture, which keeps its own alpha.
fn colour_over_picture() -> wgpu::BlendState {
	wgpu::BlendState {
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
	}
}

/// The two triangles of every quad as vertex bytes.
fn vertex_bytes(
	draw: &WeatherDraw,
	textures: &WeatherTextures,
) -> Vec<u8> {
	let mut floats = Vec::with_capacity(draw.quads.len() * VERTICES_PER_QUAD * VERTEX_FLOATS);
	for quad in &draw.quads {
		push_quad(&mut floats, quad, textures);
	}
	floats.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn push_quad(
	floats: &mut Vec<f32>,
	quad: &ParticleQuad,
	textures: &WeatherTextures,
) {
	let Some(rect) = textures.rect_of(quad.sprite) else {
		return;
	};
	let (atlas_w, atlas_h) = (textures.atlas.width as f32, textures.atlas.height as f32);
	let (u0, v0, u1, v1) = if quad.sprite == WeatherSprite::White {
		// the one opaque pixel: every corner reads its centre, so the filter does not mix in the transparent texels round it
		let centre = ((rect.x as f32 + 0.5) / atlas_w, (rect.y as f32 + 0.5) / atlas_h);
		(centre.0, centre.1, centre.0, centre.1)
	} else {
		(
			rect.x as f32 / atlas_w,
			rect.y as f32 / atlas_h,
			(rect.x + rect.width) as f32 / atlas_w,
			(rect.y + rect.height) as f32 / atlas_h,
		)
	};
	let along = [quad.axis[0] * quad.half[0], quad.axis[1] * quad.half[0]];
	let across = [-quad.axis[1] * quad.half[1], quad.axis[0] * quad.half[1]];
	let corner = |sign_along: f32, sign_across: f32| {
		let position = [
			quad.centre[0] + sign_along * along[0] + sign_across * across[0],
			quad.centre[1] + sign_along * along[1] + sign_across * across[1],
		];
		let uv = [lerp(u0, u1, (sign_along + 1.0) * 0.5), lerp(v0, v1, (sign_across + 1.0) * 0.5)];
		[
			position[0],
			position[1],
			uv[0],
			uv[1],
			quad.colour[0],
			quad.colour[1],
			quad.colour[2],
			quad.colour[3],
		]
	};
	let (a, b, c, d) = (corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0));
	for vertex in [a, b, c, a, c, d] {
		floats.extend_from_slice(&vertex);
	}
}

fn lerp(
	from: f32,
	to: f32,
	t: f32,
) -> f32 {
	from + (to - from) * t
}
