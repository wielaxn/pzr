//! The aim marker's pass: the pictures of the ring or the reticle laid over the picture the final pass made (spec render.aimring.order.001,
//! render.aimring.colour.001; `spec/render/aim-ring.md` AR9 to AR14).
//!
//! The ring's pixels are the screen blended with the opposite of the world picture (the copy the final pass read, before its colour curve), at
//! the option's alpha; the reticle's pixels are white. The window cuts every sprite (AR9).

use std::collections::HashMap;
use std::sync::Arc;

use pz_render_shared::aim_marker::{MarkerDraw, MarkerPicture, SpriteLook};
use pz_render_shared::character_model::RgbaImage;
use pz_render_shared::gpu::GpuContext;

use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, upload_texture};

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/aim_marker.wgsl"));
/// The look numbers the shader reads: the ring's colour rule, and white.
const LOOK_INVERSE: f32 = 1.0;
const LOOK_WHITE: f32 = 0.0;
/// The sprite uniform: the rectangle (four floats) and the look (four floats).
const SPRITE_FLOATS: usize = 8;
const SPRITE_CORNERS: u32 = 6;

/// A picture of the install on the GPU, with the image it was made from.
struct UploadedPicture {
	source: Arc<RgbaImage>,
	view: wgpu::TextureView,
}

/// The pipeline of the marker pass and the pictures it has uploaded.
pub struct AimMarkerPass {
	bind_group_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	/// The ring's filter, linear: the picture is stretched at a zoom other than 1.
	sampler: wgpu::Sampler,
	pictures: HashMap<MarkerPicture, UploadedPicture>,
}

/// What the pass reads and draws on: the world picture the final pass read, the final pass's settings (the window's size and the zoom
/// filter), and the picture the marker is blended onto.
pub struct MarkerTarget<'a> {
	pub world: &'a wgpu::TextureView,
	pub final_pass_settings: &'a wgpu::Buffer,
	pub output: &'a wgpu::TextureView,
}

impl AimMarkerPass {
	/// Builds the pipeline that blends onto pictures of `output_format`.
	pub fn new(
		context: &GpuContext,
		output_format: wgpu::TextureFormat,
	) -> AimMarkerPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("aim marker shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("aim marker bindings"),
			entries: &[
				fragment_binding(0, texture_binding(false)),
				both_stages_binding(1, uniform_binding()),
				fragment_binding(2, texture_binding(true)),
				fragment_binding(
					3,
					wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
				),
				both_stages_binding(4, uniform_binding()),
			],
		});
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("aim marker layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("aim marker pipeline"),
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
					blend: Some(wgpu::BlendState::ALPHA_BLENDING),
					write_mask: wgpu::ColorWrites::ALL,
				})],
			}),
			multiview_mask: None,
			cache: None,
		});
		let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
			label: Some("aim marker filter"),
			mag_filter: wgpu::FilterMode::Linear,
			min_filter: wgpu::FilterMode::Linear,
			..Default::default()
		});
		AimMarkerPass {
			bind_group_layout,
			pipeline,
			sampler,
			pictures: HashMap::new(),
		}
	}

	/// Records the marker's sprites onto `target.output`, in the order given, over what is there. Nothing is recorded for no sprites.
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		target: MarkerTarget<'_>,
		draws: &[MarkerDraw],
	) {
		if draws.is_empty() {
			return;
		}
		let bindings: Vec<wgpu::BindGroup> =
			draws.iter().map(|draw| self.bind_sprite(context, &target, draw)).collect();
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("aim marker pass"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: target.output,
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
		for group in &bindings {
			pass.set_bind_group(0, group, &[]);
			pass.draw(0..SPRITE_CORNERS, 0..1);
		}
	}

	fn bind_sprite(
		&mut self,
		context: &GpuContext,
		target: &MarkerTarget<'_>,
		draw: &MarkerDraw,
	) -> wgpu::BindGroup {
		let picture = self.picture_view(context, draw);
		let sprite = sprite_buffer(context, draw);
		context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("aim marker sprite"),
			layout: &self.bind_group_layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: wgpu::BindingResource::TextureView(target.world),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: target.final_pass_settings.as_entire_binding(),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: wgpu::BindingResource::TextureView(&picture),
				},
				wgpu::BindGroupEntry {
					binding: 3,
					resource: wgpu::BindingResource::Sampler(&self.sampler),
				},
				wgpu::BindGroupEntry {
					binding: 4,
					resource: sprite.as_entire_binding(),
				},
			],
		})
	}

	/// The GPU copy of the sprite's picture, uploaded the first time and again when the image it was made from is another.
	fn picture_view(
		&mut self,
		context: &GpuContext,
		draw: &MarkerDraw,
	) -> wgpu::TextureView {
		let held = self.pictures.get(&draw.sprite.picture);
		if let Some(held) = held.filter(|held| Arc::ptr_eq(&held.source, &draw.image)) {
			return held.view.clone();
		}
		let view = upload_picture(context, &draw.image);
		self.pictures.insert(
			draw.sprite.picture,
			UploadedPicture {
				source: draw.image.clone(),
				view: view.clone(),
			},
		);
		view
	}
}

fn upload_picture(
	context: &GpuContext,
	image: &RgbaImage,
) -> wgpu::TextureView {
	let texture = upload_texture(
		context,
		"aim marker picture",
		COLOUR_FORMAT,
		wgpu::Extent3d {
			width: image.width,
			height: image.height,
			depth_or_array_layers: 1,
		},
		&image.pixels,
		RGBA_BYTES,
	);
	texture.create_view(&Default::default())
}

/// The sprite's uniform: its rectangle in window pixels and its look.
fn sprite_buffer(
	context: &GpuContext,
	draw: &MarkerDraw,
) -> wgpu::Buffer {
	let rect = draw.sprite.rect;
	let (look, alpha) = match draw.sprite.look {
		SpriteLook::Inverse {
			alpha,
		} => (LOOK_INVERSE, alpha),
		SpriteLook::White => (LOOK_WHITE, 1.0),
	};
	let floats: [f32; SPRITE_FLOATS] = [
		rect.left as f32,
		rect.top as f32,
		rect.width as f32,
		rect.height as f32,
		look,
		alpha,
		0.0,
		0.0,
	];
	let bytes: Vec<u8> = floats.iter().flat_map(|v| v.to_le_bytes()).collect();
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("aim marker sprite"),
		size: bytes.len() as u64,
		usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	context.queue.write_buffer(&buffer, 0, &bytes);
	buffer
}

fn texture_binding(filterable: bool) -> wgpu::BindingType {
	wgpu::BindingType::Texture {
		sample_type: wgpu::TextureSampleType::Float {
			filterable,
		},
		view_dimension: wgpu::TextureViewDimension::D2,
		multisampled: false,
	}
}

fn uniform_binding() -> wgpu::BindingType {
	wgpu::BindingType::Buffer {
		ty: wgpu::BufferBindingType::Uniform,
		has_dynamic_offset: false,
		min_binding_size: None,
	}
}

fn fragment_binding(
	binding: u32,
	ty: wgpu::BindingType,
) -> wgpu::BindGroupLayoutEntry {
	wgpu::BindGroupLayoutEntry {
		binding,
		visibility: wgpu::ShaderStages::FRAGMENT,
		ty,
		count: None,
	}
}

fn both_stages_binding(
	binding: u32,
	ty: wgpu::BindingType,
) -> wgpu::BindGroupLayoutEntry {
	wgpu::BindGroupLayoutEntry {
		visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
		..fragment_binding(binding, ty)
	}
}
