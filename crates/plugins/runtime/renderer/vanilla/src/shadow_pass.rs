//! The ground shadow under a character: one quad of the install's soft disc laid over the picture before the body (`spec/render/models-scene.md` MS13).
//!
//! The quad is tested against the depth the tiles left in the canvas, as the body's pixels are, so the grass and objects nearer than the floor
//! point cover it; it writes no depth and no stencil. Its black takes a share of the colour and of the picture of the floors' share of it, like a body does.

use std::collections::HashMap;
use std::sync::Arc;

use pz_render_shared::character_model::{RgbaImage, ShadowCorner};
use pz_render_shared::frame::KEY_RANGE;
use pz_render_shared::gpu::GpuContext;

use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, upload_texture};
use crate::world_pass::LateViews;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/shadow.wgsl"));
/// The uniform: the picture's size, the key range and the darkness; the depth's origin and the late-layer mark; the map to the canvas. Four floats each.
const UNIFORM_FLOATS: usize = 12;
/// A corner as the shader reads it: pixel x, pixel y, depth key, texel u, texel v.
const CORNER_FLOATS: usize = 5;
/// The quad is two triangles over its four corners.
const QUAD_INDICES: [u32; 6] = [0, 1, 2, 2, 1, 3];

/// A shadow to lay: the picture, the corners of its quad in the world picture and the darkness of its centre.
pub struct ShadowDraw<'a> {
	pub texture: &'a Arc<RgbaImage>,
	pub corners: [ShadowCorner; 4],
	pub strength: f32,
	/// What the picture is to the world picture the depth is read in.
	pub scale: crate::model_pass::PictureScale,
}

/// What a shadow is laid on: the views of the picture and the depth it is tested against.
pub struct ShadowTarget<'a> {
	pub colour: &'a wgpu::TextureView,
	pub floor: &'a wgpu::TextureView,
	pub size: (u32, u32),
	/// The depth the shadow meets, and where the picture's top-left pixel lies in it.
	pub depth: &'a wgpu::TextureView,
	pub depth_origin: (u32, u32),
	/// The canvas's late layers the shadow meets (`None`: it meets none).
	pub late: Option<LateViews<'a>>,
	/// The pixels of the picture the shadow may change: left, top, width, height.
	pub rect: (u32, u32, u32, u32),
}

/// The pipeline of the shadow and the pictures it has uploaded.
pub struct ShadowPass {
	layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	sampler: wgpu::Sampler,
	/// The uploaded pictures by the address of the shared image (kept alive here, so the address is never reused).
	uploaded: HashMap<usize, (Arc<RgbaImage>, wgpu::TextureView)>,
	/// What the late bindings hold for a shadow that meets none: one texel of nothing.
	no_late_layer: wgpu::TextureView,
}

impl ShadowPass {
	/// Builds the pipeline that blends onto pictures of the world picture's format.
	pub fn new(context: &GpuContext) -> ShadowPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("shadow shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("shadow bindings"),
			entries: &layout_entries(),
		});
		let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("shadow pipeline layout"),
			bind_group_layouts: &[Some(&layout)],
			immediate_size: 0,
		});
		ShadowPass {
			pipeline: make_pipeline(device, &module, &pipeline_layout),
			sampler: device.create_sampler(&wgpu::SamplerDescriptor {
				label: Some("shadow sampler"),
				mag_filter: wgpu::FilterMode::Linear,
				min_filter: wgpu::FilterMode::Linear,
				..Default::default()
			}),
			layout,
			uploaded: HashMap::new(),
			no_late_layer: upload_texture(
				context,
				"no late layer for the shadow",
				COLOUR_FORMAT,
				wgpu::Extent3d {
					width: 1,
					height: 1,
					depth_or_array_layers: 1,
				},
				&[0; RGBA_BYTES as usize],
				RGBA_BYTES,
			)
			.create_view(&Default::default()),
		}
	}

	/// Lays the shadow over the picture, inside `target.rect`.
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		shadow: &ShadowDraw<'_>,
		target: &ShadowTarget<'_>,
	) {
		let picture = self.upload(context, shadow.texture);
		let uniform = uniform_bytes(shadow, target);
		let uniform_buffer = buffer_with(context, "shadow uniform", wgpu::BufferUsages::UNIFORM, &uniform);
		let vertex_buffer = buffer_with(
			context,
			"shadow quad",
			wgpu::BufferUsages::VERTEX,
			&quad_bytes(&shadow.corners),
		);
		let (late_colour, late_depth) =
			target.late.map_or((&self.no_late_layer, &self.no_late_layer), |late| (late.colour, late.depth));
		let group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("shadow bindings"),
			layout: &self.layout,
			entries: &[
				entry(0, uniform_buffer.as_entire_binding()),
				entry(1, wgpu::BindingResource::TextureView(&picture)),
				entry(2, wgpu::BindingResource::Sampler(&self.sampler)),
				entry(3, wgpu::BindingResource::TextureView(target.depth)),
				entry(4, wgpu::BindingResource::TextureView(late_colour)),
				entry(5, wgpu::BindingResource::TextureView(late_depth)),
			],
		});
		let index_buffer = buffer_with(
			context,
			"shadow indices",
			wgpu::BufferUsages::INDEX,
			&QUAD_INDICES.iter().flat_map(|i| i.to_le_bytes()).collect::<Vec<u8>>(),
		);
		let keep = wgpu::Operations {
			load: wgpu::LoadOp::Load,
			store: wgpu::StoreOp::Store,
		};
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("character shadow"),
			color_attachments: &[
				Some(wgpu::RenderPassColorAttachment {
					view: target.colour,
					depth_slice: None,
					resolve_target: None,
					ops: keep,
				}),
				Some(wgpu::RenderPassColorAttachment {
					view: target.floor,
					depth_slice: None,
					resolve_target: None,
					ops: keep,
				}),
			],
			depth_stencil_attachment: None,
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		let (left, top, width, height) = target.rect;
		pass.set_scissor_rect(left, top, width, height);
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &group, &[]);
		pass.set_vertex_buffer(0, vertex_buffer.slice(..));
		pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
		pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, 0..1);
	}

	/// Uploads the picture the first time it is drawn.
	fn upload(
		&mut self,
		context: &GpuContext,
		image: &Arc<RgbaImage>,
	) -> wgpu::TextureView {
		let key = Arc::as_ptr(image) as usize;
		self.uploaded
			.entry(key)
			.or_insert_with(|| {
				let texture = upload_texture(
					context,
					"shadow picture",
					wgpu::TextureFormat::Rgba8Unorm,
					wgpu::Extent3d {
						width: image.width,
						height: image.height,
						depth_or_array_layers: 1,
					},
					&image.pixels,
					RGBA_BYTES,
				);
				(image.clone(), texture.create_view(&Default::default()))
			})
			.1
			.clone()
	}
}

fn buffer_with(
	context: &GpuContext,
	label: &str,
	usage: wgpu::BufferUsages,
	bytes: &[u8],
) -> wgpu::Buffer {
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some(label),
		size: bytes.len() as u64,
		usage: usage | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	context.queue.write_buffer(&buffer, 0, bytes);
	buffer
}

fn uniform_bytes(
	shadow: &ShadowDraw<'_>,
	target: &ShadowTarget<'_>,
) -> Vec<u8> {
	let floats: [f32; UNIFORM_FLOATS] = [
		target.size.0 as f32,
		target.size.1 as f32,
		KEY_RANGE,
		shadow.strength,
		target.depth_origin.0 as f32,
		target.depth_origin.1 as f32,
		f32::from(u8::from(target.late.is_some())),
		0.0,
		1.0 / shadow.scale.magnification,
		1.0 / shadow.scale.magnification,
		shadow.scale.phase.0,
		shadow.scale.phase.1,
	];
	floats.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn quad_bytes(corners: &[ShadowCorner; 4]) -> Vec<u8> {
	let mut floats: Vec<f32> = Vec::with_capacity(4 * CORNER_FLOATS);
	for corner in corners {
		floats.extend_from_slice(&[
			corner.place.x,
			corner.place.y,
			corner.place.key,
			corner.texel.0,
			corner.texel.1,
		]);
	}
	floats.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn entry(
	binding: u32,
	resource: wgpu::BindingResource<'_>,
) -> wgpu::BindGroupEntry<'_> {
	wgpu::BindGroupEntry {
		binding,
		resource,
	}
}

fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 6] {
	let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
		binding,
		visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
		ty,
		count: None,
	};
	let texture = |sample_type| wgpu::BindingType::Texture {
		sample_type,
		view_dimension: wgpu::TextureViewDimension::D2,
		multisampled: false,
	};
	let unfiltered = wgpu::TextureSampleType::Float {
		filterable: false,
	};
	[
		entry(
			0,
			wgpu::BindingType::Buffer {
				ty: wgpu::BufferBindingType::Uniform,
				has_dynamic_offset: false,
				min_binding_size: None,
			},
		),
		entry(
			1,
			texture(wgpu::TextureSampleType::Float {
				filterable: true,
			}),
		),
		entry(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
		entry(3, texture(wgpu::TextureSampleType::Depth)),
		entry(4, texture(unfiltered)),
		entry(5, texture(unfiltered)),
	]
}

/// A premultiplied colour over what is there: the colour as it is plus what is there by one minus the alpha.
const PREMULTIPLIED_OVER: wgpu::BlendComponent = wgpu::BlendComponent {
	src_factor: wgpu::BlendFactor::One,
	dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
	operation: wgpu::BlendOperation::Add,
};

fn make_pipeline(
	device: &wgpu::Device,
	module: &wgpu::ShaderModule,
	layout: &wgpu::PipelineLayout,
) -> wgpu::RenderPipeline {
	let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2];
	let target = || {
		Some(wgpu::ColorTargetState {
			format: COLOUR_FORMAT,
			blend: Some(wgpu::BlendState {
				color: PREMULTIPLIED_OVER,
				alpha: PREMULTIPLIED_OVER,
			}),
			write_mask: wgpu::ColorWrites::ALL,
		})
	};
	device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("shadow pipeline"),
		layout: Some(layout),
		vertex: wgpu::VertexState {
			module,
			entry_point: Some("vertex_main"),
			compilation_options: Default::default(),
			buffers: &[Some(wgpu::VertexBufferLayout {
				array_stride: (CORNER_FLOATS * 4) as u64,
				step_mode: wgpu::VertexStepMode::Vertex,
				attributes: &attributes,
			})],
		},
		primitive: wgpu::PrimitiveState::default(),
		depth_stencil: None,
		multisample: wgpu::MultisampleState::default(),
		fragment: Some(wgpu::FragmentState {
			module,
			entry_point: Some("fragment_main"),
			compilation_options: Default::default(),
			targets: &[target(), target()],
		}),
		multiview_mask: None,
		cache: None,
	})
}
