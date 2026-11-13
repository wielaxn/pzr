//! The vision polygon laid over a finished world picture: the floors it darkens lose the polygon's share of the colour they contributed
//! (`spec/render/vision-darkening.md` VD7). The world pass keeps that contribution in a picture of its own beside the colour; this pass reads it and
//! the polygon's mask and subtracts. A held canvas holds no polygon, so the polygon can be cast for the camera of every pass and put over the part
//! the pass shows (`window_part`); a whole picture is darkened the same way (`renderer`).

use pz_render_shared::frame::Frame;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::lighting::vision_shadow::VisionShadow;

use crate::targets::COLOUR_FORMAT;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/vision_polygon.wgsl"));
const UNIFORM_FLOATS: usize = 8;

/// The picture the polygon is laid over and the floor picture it takes its share from.
pub struct PolygonTarget<'a> {
	/// The colour picture, drawn into with a subtracting blend.
	pub picture: &'a wgpu::TextureView,
	/// What the floors contributed to the picture, sampled from `origin` in its pixels.
	pub floor: &'a wgpu::TextureView,
	pub origin: (u32, u32),
	pub size: (u32, u32),
}

struct MaskTexture {
	texture: wgpu::Texture,
	size: (u32, u32),
}

/// The pipeline of the polygon pass and the mask texture kept for the next picture of the same size.
pub struct VisionPolygonPass {
	layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	mask: Option<MaskTexture>,
}

impl VisionPolygonPass {
	pub fn new(context: &GpuContext) -> VisionPolygonPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("vision polygon shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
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
		};
		let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("vision polygon bindings"),
			entries: &[
				texture_entry(0),
				texture_entry(1),
				wgpu::BindGroupLayoutEntry {
					binding: 2,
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
			label: Some("vision polygon layout"),
			bind_group_layouts: &[Some(&layout)],
			immediate_size: 0,
		});
		let subtract = wgpu::BlendComponent {
			src_factor: wgpu::BlendFactor::One,
			dst_factor: wgpu::BlendFactor::One,
			operation: wgpu::BlendOperation::ReverseSubtract,
		};
		let keep_alpha = wgpu::BlendComponent {
			src_factor: wgpu::BlendFactor::Zero,
			dst_factor: wgpu::BlendFactor::One,
			operation: wgpu::BlendOperation::Add,
		};
		let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("vision polygon pipeline"),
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
				entry_point: Some("fragment_main"),
				compilation_options: Default::default(),
				targets: &[Some(wgpu::ColorTargetState {
					format: COLOUR_FORMAT,
					blend: Some(wgpu::BlendState {
						color: subtract,
						alpha: keep_alpha,
					}),
					write_mask: wgpu::ColorWrites::ALL,
				})],
			}),
			multiview_mask: None,
			cache: None,
		});
		VisionPolygonPass {
			layout,
			pipeline,
			mask: None,
		}
	}

	/// Records the polygon over the picture: the mask is uploaded and the floors' share of the polygon's black is subtracted.
	// pzr:dev D223 the polygon is laid over the finished picture by subtracting its share of what the floors contributed, not multiplied into each floor sprite as it is drawn: the same picture to one level of 8, and a canvas holds no polygon
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		target: &PolygonTarget<'_>,
		shadow: &VisionShadow,
	) {
		let mask = self.mask_view(context, shadow);
		let uniforms = uniform_bytes(shadow, target.origin);
		let uniform_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("vision polygon uniforms"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&uniform_buffer, 0, &uniforms);
		let group = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("vision polygon bindings"),
			layout: &self.layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: wgpu::BindingResource::TextureView(target.floor),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::TextureView(&mask),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: uniform_buffer.as_entire_binding(),
				},
			],
		});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("vision polygon"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: target.picture,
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
		pass.set_viewport(0.0, 0.0, target.size.0 as f32, target.size.1 as f32, 0.0, 1.0);
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &group, &[]);
		pass.draw(0..3, 0..1);
	}

	/// The mask on the device (R8, 255 inside the shadow): the texture of the last mask's size, written again.
	fn mask_view(
		&mut self,
		context: &GpuContext,
		shadow: &VisionShadow,
	) -> wgpu::TextureView {
		let size = (shadow.width.max(1), shadow.height.max(1));
		if self.mask.as_ref().is_none_or(|held| held.size != size) {
			let texture = context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("vision polygon mask"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: wgpu::TextureFormat::R8Unorm,
				usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
				view_formats: &[],
			});
			self.mask = Some(MaskTexture {
				texture,
				size,
			});
		}
		let held = self.mask.as_ref().expect("the mask texture was just made");
		if !shadow.coverage.is_empty() {
			context.queue.write_texture(
				held.texture.as_image_copy(),
				&shadow.coverage,
				wgpu::TexelCopyBufferLayout {
					offset: 0,
					bytes_per_row: Some(shadow.width),
					rows_per_image: Some(shadow.height),
				},
				wgpu::Extent3d {
					width: shadow.width,
					height: shadow.height,
					depth_or_array_layers: 1,
				},
			);
		}
		held.texture.create_view(&Default::default())
	}
}

/// What the shader reads besides the textures: world picture pixels to a texel, the picture's shift into its first texel, the black's strength and
/// where the picture starts in the floor picture.
fn uniform_bytes(
	shadow: &VisionShadow,
	origin: (u32, u32),
) -> Vec<u8> {
	let values: [f32; UNIFORM_FLOATS] = [
		shadow.picture_pixels_per_texel,
		shadow.grid_shift.0,
		shadow.grid_shift.1,
		shadow.alpha,
		origin.0 as f32,
		origin.1 as f32,
		0.0,
		0.0,
	];
	values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The polygon of a whole frame, when it has one.
pub fn polygon_of(frame: &Frame) -> Option<&VisionShadow> {
	frame.vision_shadow.as_deref()
}
