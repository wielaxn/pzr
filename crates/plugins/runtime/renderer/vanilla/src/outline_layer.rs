//! The silhouettes of the objects that have an outline, drawn into the outline layer of a canvas (spec `spec/render/object-highlight.md` OH12, OH15).
//!
//! After the picture is drawn, every sprite of an object that has an outline is drawn once more into the canvas's outline layer: each pixel whose alpha is at least a
//! half leaves the outline's drawn colour and its mark (`silhouette_mark`). The depth is not consulted, so the layer holds the object's whole shape. The window
//! thickens the layer into the outline when it shows the canvas (`outline_pass`).

use pz_render_shared::frame::TileDraw;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::PixelRegion;

use crate::targets::COLOUR_FORMAT;
use crate::vertices::VERTICES_PER_QUAD;

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/outline_layer.wgsl"));
/// Floats per vertex of a silhouette: the position (2), the atlas texel (2) and the look (4).
const FLOATS_PER_VERTEX: usize = 8;
const VERTEX_BYTES: usize = FLOATS_PER_VERTEX * 4;
/// The corners of a quad in the order its two triangles use them.
const CORNERS: [(f32, f32); 6] =
	[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The pipelines that draw the silhouettes and empty a region of the layer.
pub struct OutlineLayerPass {
	sprites: wgpu::RenderPipeline,
	clear: wgpu::RenderPipeline,
}

impl OutlineLayerPass {
	/// Builds the pipelines; `layout` is the tile pipelines' layout (the frame's uniforms and the atlases).
	pub fn new(
		context: &GpuContext,
		layout: &wgpu::PipelineLayout,
	) -> OutlineLayerPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("outline layer shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
		let target = [Some(wgpu::ColorTargetState {
			format: COLOUR_FORMAT,
			blend: None,
			write_mask: wgpu::ColorWrites::ALL,
		})];
		let sprites = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("outline silhouettes"),
			layout: Some(layout),
			vertex: wgpu::VertexState {
				module: &module,
				entry_point: Some("vertex_silhouette"),
				compilation_options: Default::default(),
				buffers: &[Some(wgpu::VertexBufferLayout {
					array_stride: VERTEX_BYTES as u64,
					step_mode: wgpu::VertexStepMode::Vertex,
					attributes: &attributes,
				})],
			},
			primitive: wgpu::PrimitiveState::default(),
			depth_stencil: None,
			multisample: wgpu::MultisampleState::default(),
			fragment: Some(wgpu::FragmentState {
				module: &module,
				entry_point: Some("fragment_silhouette"),
				compilation_options: Default::default(),
				targets: &target,
			}),
			multiview_mask: None,
			cache: None,
		});
		let no_bindings = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("outline layer clear layout"),
			bind_group_layouts: &[],
			immediate_size: 0,
		});
		let clear = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
			label: Some("outline layer clear"),
			layout: Some(&no_bindings),
			vertex: wgpu::VertexState {
				module: &module,
				entry_point: Some("vertex_clear"),
				compilation_options: Default::default(),
				buffers: &[],
			},
			primitive: wgpu::PrimitiveState::default(),
			depth_stencil: None,
			multisample: wgpu::MultisampleState::default(),
			fragment: Some(wgpu::FragmentState {
				module: &module,
				entry_point: Some("fragment_clear"),
				compilation_options: Default::default(),
				targets: &target,
			}),
			multiview_mask: None,
			cache: None,
		});
		OutlineLayerPass {
			sprites,
			clear,
		}
	}

	/// Records the layer's pass: a whole canvas is emptied and its silhouettes drawn, a region is emptied and the silhouettes that meet it drawn.
	/// `bindings` are the frame's atlas bindings by the first draw that reads each.
	pub fn record(
		&self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		layer: &wgpu::TextureView,
		region: Option<PixelRegion>,
		draws: &[TileDraw],
		bindings: &[(usize, wgpu::BindGroup)],
	) {
		let silhouettes: Vec<usize> =
			draws.iter().enumerate().filter(|(_, draw)| draw.has_outline()).map(|(at, _)| at).collect();
		// a whole canvas is a new texture, which holds nothing: with no silhouette there is nothing to record
		if silhouettes.is_empty() && region.is_none() {
			return;
		}
		let vertices = silhouette_buffer(context, draws, &silhouettes);
		let load = match region {
			None => wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
			Some(_) => wgpu::LoadOp::Load,
		};
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("outline silhouettes pass"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: layer,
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
		if let Some(region) = region {
			pass.set_scissor_rect(region.x, region.y, region.width, region.height);
			pass.set_pipeline(&self.clear);
			pass.draw(0..3, 0..1);
		}
		if silhouettes.is_empty() {
			return;
		}
		pass.set_pipeline(&self.sprites);
		pass.set_vertex_buffer(0, vertices.slice(..));
		let mut next_atlas = 1;
		pass.set_bind_group(0, &bindings[0].1, &[]);
		for (ordinal, &draw_at) in silhouettes.iter().enumerate() {
			while next_atlas < bindings.len() && bindings[next_atlas].0 <= draw_at {
				pass.set_bind_group(0, &bindings[next_atlas].1, &[]);
				next_atlas += 1;
			}
			let first = ordinal as u32 * VERTICES_PER_QUAD;
			pass.draw(first..first + VERTICES_PER_QUAD, 0..1);
		}
	}
}

/// The vertices of the silhouettes, one quad for each listed draw.
fn silhouette_buffer(
	context: &GpuContext,
	draws: &[TileDraw],
	silhouettes: &[usize],
) -> wgpu::Buffer {
	let mut bytes = Vec::with_capacity(silhouettes.len() * VERTICES_PER_QUAD as usize * VERTEX_BYTES);
	for &at in silhouettes {
		push_silhouette(&mut bytes, &draws[at]);
	}
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("outline silhouette vertices"),
		size: bytes.len().max(VERTEX_BYTES) as u64,
		usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	context.queue.write_buffer(&buffer, 0, &bytes);
	buffer
}

/// Appends the six vertices of a draw's silhouette: where its sprite lies, which texels it reads (as the sprite's own quad does) and the outline's look.
fn push_silhouette(
	bytes: &mut Vec<u8>,
	draw: &TileDraw,
) {
	let quad = &draw.quad;
	let outline = quad
		.light
		.tint
		.and_then(|tint| tint.outline)
		.expect("only draws with an outline are listed");
	let look = outline.as_floats();
	let extra_rows = if quad.shift_down_pixels > 0.0 {
		1.0
	} else {
		0.0
	};
	let height = quad.rect.height as f32 + extra_rows;
	let atlas_height = quad.atlas.height as f32 + extra_rows;
	for (column, row) in CORNERS {
		let position = [
			quad.rect.left as f32 + column * quad.rect.width as f32,
			quad.rect.top as f32 + row * height,
		];
		let texel = [
			quad.atlas.x as f32 + column * quad.atlas.width as f32,
			quad.atlas.y as f32 + row * atlas_height - quad.shift_down_pixels,
		];
		for number in position.into_iter().chain(texel).chain(look) {
			bytes.extend_from_slice(&number.to_le_bytes());
		}
	}
}
