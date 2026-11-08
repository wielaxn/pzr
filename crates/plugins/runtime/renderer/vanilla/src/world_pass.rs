//! The world pass: every sprite of a frame drawn into a colour picture with its depth and stencil buffer.
//!
//! The pass draws every sprite as two triangles. The fragment shader gives each pixel a depth from the sprite's
//! depth picture, so nearer pixels win (spec draw-order.md O2); a sprite of the same tile as earlier sprites is
//! painted over them (O5) with the stencil: sprite pixels over pixels the tile already holds are drawn first,
//! without a depth test, then the pixels elsewhere with it. The sprites of the late pass (furniture, windows, doors and
//! curtains, objects.md T1) come after the ordinary sprites of their level and are tested the same way but write no
//! depth, so a later sprite of the pass covers them.
//!
//! [`WorldPipelines`] is what does not change from picture to picture and [`GpuAtlasSlot`] the atlas that lasts for the run. The caller
//! keeps both and gives them to [`WorldPipelines::record`] with the views to draw into.

use pz_render_shared::frame::{ATLAS_PADDING, AtlasDelta, AtlasUpload, Frame, KEY_RANGE, TileDraw};
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::PixelRegion;

use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, upload_texture};
use crate::tile_pipelines::{
	DrawRule, bind_group_layout_description, make_clear_pipeline, make_pipeline,
};
use crate::vertices::{VERTEX_BYTES, VERTICES_PER_QUAD, push_quad};

const DEPTH_ATLAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Pixels with less alpha than this are not drawn (one 8-bit alpha step).
const ALPHA_CUTOFF: f32 = 1.0 / 255.0;
const UNIFORM_FLOATS: usize = 8;
const SHADER: &str = include_str!("shaders/tile.wgsl");

/// How the world pass starts: with every pixel cleared, or with a canvas that is kept outside a region that is cleared and drawn again.
#[derive(Clone, Copy)]
pub enum WorldPass {
	Whole(wgpu::Color),
	Region(PixelRegion),
}

/// The pipelines of the world pass.
pub struct WorldPipelines {
	bind_group_layout: wgpu::BindGroupLayout,
	/// Draws where the depth test passes and the tile does not already hold the pixel.
	nearer_pipeline: wgpu::RenderPipeline,
	/// Draws over the pixels the sprite's own tile already holds, whatever their depth.
	same_tile_pipeline: wgpu::RenderPipeline,
	/// The late pass: over the pixels the sprite's own tile holds, whatever their depth, writing no depth.
	late_own_tile_pipeline: wgpu::RenderPipeline,
	/// The late pass: elsewhere, where the depth lets the sprite through, writing no depth.
	late_nearer_pipeline: wgpu::RenderPipeline,
	/// Ground cover of the cosmetic rule: the two tile rules of the ordinary pass, without depth writes.
	cover_nearer_pipeline: wgpu::RenderPipeline,
	cover_same_tile_pipeline: wgpu::RenderPipeline,
	/// Clears a region of a canvas that is drawn again.
	clear_region_pipeline: wgpu::RenderPipeline,
}

/// The atlas that lasts for the run, for frames that carry only new sprites: its textures and the generation of the atlas they hold.
#[derive(Default)]
pub struct GpuAtlasSlot {
	held: Option<GpuAtlas>,
}

struct GpuAtlas {
	generation: u64,
	colour: wgpu::Texture,
	depth: wgpu::Texture,
}

impl WorldPipelines {
	/// Builds the pipelines on a device.
	pub fn new(context: &GpuContext) -> WorldPipelines {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("tile shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let bind_group_layout = device.create_bind_group_layout(&bind_group_layout_description());
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("tile pipeline layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let pipeline = |rule| make_pipeline(device, &module, &layout, rule);
		WorldPipelines {
			nearer_pipeline: pipeline(DrawRule::TileIsAbsent),
			same_tile_pipeline: pipeline(DrawRule::TileIsPresent),
			late_own_tile_pipeline: pipeline(DrawRule::LateOverOwnTile),
			late_nearer_pipeline: pipeline(DrawRule::LateWhereNearer),
			cover_nearer_pipeline: pipeline(DrawRule::CoverIsAbsent),
			cover_same_tile_pipeline: pipeline(DrawRule::CoverIsPresent),
			clear_region_pipeline: make_clear_pipeline(device, &module, &layout),
			bind_group_layout,
		}
	}

	/// Records the world pass of a frame into a colour view and a depth and stencil view of the frame's size.
	pub fn record(
		&self,
		context: &GpuContext,
		atlas: &mut GpuAtlasSlot,
		encoder: &mut wgpu::CommandEncoder,
		frame: &Frame,
		(colour_view, depth_view): (&wgpu::TextureView, &wgpu::TextureView),
		pass: WorldPass,
	) {
		let device = &context.device;
		let (colour_atlas, depth_atlas) = atlas.views(context, frame);
		let uniforms = uniform_bytes(frame);
		let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("frame uniforms"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&uniform_buffer, 0, &uniforms);
		let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("frame bindings"),
			layout: &self.bind_group_layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: uniform_buffer.as_entire_binding(),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::TextureView(&colour_atlas),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: wgpu::BindingResource::TextureView(&depth_atlas),
				},
			],
		});
		let vertices = vertex_buffer(context, &frame.draws);
		self.draw_sprites(
			encoder,
			(colour_view, depth_view),
			&bind_group,
			&vertices,
			&frame.draws,
			pass,
		);
	}

	fn draw_sprites(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		(colour_view, depth_view): (&wgpu::TextureView, &wgpu::TextureView),
		bindings: &wgpu::BindGroup,
		vertices: &wgpu::Buffer,
		draws: &[TileDraw],
		world_pass: WorldPass,
	) {
		let (colour_load, depth_load, stencil_load) = match world_pass {
			WorldPass::Whole(background) => {
				(wgpu::LoadOp::Clear(background), wgpu::LoadOp::Clear(1.0), wgpu::LoadOp::Clear(0))
			}
			WorldPass::Region(_) => (wgpu::LoadOp::Load, wgpu::LoadOp::Load, wgpu::LoadOp::Load),
		};
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("world pass"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: colour_view,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: colour_load,
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
				view: depth_view,
				depth_ops: Some(wgpu::Operations {
					load: depth_load,
					store: wgpu::StoreOp::Store,
				}),
				stencil_ops: Some(wgpu::Operations {
					load: stencil_load,
					store: wgpu::StoreOp::Store,
				}),
			}),
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_bind_group(0, bindings, &[]);
		if let WorldPass::Region(region) = world_pass {
			pass.set_scissor_rect(region.x, region.y, region.width, region.height);
			pass.set_pipeline(&self.clear_region_pipeline);
			pass.set_stencil_reference(0);
			pass.draw(0..3, 0..1);
		}
		pass.set_vertex_buffer(0, vertices.slice(..));
		for (index, draw) in draws.iter().enumerate() {
			let range = quad_vertices(index);
			pass.set_stencil_reference(u32::from(draw.tile_id));
			let (over_own_tile, elsewhere) = self.pipelines_of(draw);
			if draw.late_pass || !draw.first_in_tile {
				pass.set_pipeline(over_own_tile);
				pass.draw(range.clone(), 0..1);
			}
			pass.set_pipeline(elsewhere);
			pass.draw(range, 0..1);
		}
	}

	/// The pipeline for the pixels a sprite's own tile holds, and the one for the others.
	fn pipelines_of(
		&self,
		draw: &TileDraw,
	) -> (&wgpu::RenderPipeline, &wgpu::RenderPipeline) {
		if draw.late_pass {
			(&self.late_own_tile_pipeline, &self.late_nearer_pipeline)
		} else if draw.ground_cover_writes_no_depth {
			(&self.cover_same_tile_pipeline, &self.cover_nearer_pipeline)
		} else {
			(&self.same_tile_pipeline, &self.nearer_pipeline)
		}
	}
}

impl GpuAtlasSlot {
	/// The atlas views a frame draws with: a new atlas holding the frame's whole atlas, or the persistent one with the frame's new
	/// sprites written in.
	fn views(
		&mut self,
		context: &GpuContext,
		frame: &Frame,
	) -> (wgpu::TextureView, wgpu::TextureView) {
		match &frame.atlas_delta {
			Some(delta) => self.persistent_views(context, delta),
			None => {
				let size = wgpu::Extent3d {
					width: frame.atlas.width,
					height: frame.atlas.height,
					depth_or_array_layers: 1,
				};
				let colour = upload_texture(
					context,
					"colour atlas",
					COLOUR_FORMAT,
					size,
					&frame.atlas.rgba,
					RGBA_BYTES,
				);
				let depth = upload_texture(
					context,
					"depth atlas",
					DEPTH_ATLAS_FORMAT,
					size,
					&frame.atlas.depth,
					1,
				);
				(colour.create_view(&Default::default()), depth.create_view(&Default::default()))
			}
		}
	}

	fn persistent_views(
		&mut self,
		context: &GpuContext,
		delta: &AtlasDelta,
	) -> (wgpu::TextureView, wgpu::TextureView) {
		if self.held.as_ref().is_none_or(|a| a.generation != delta.generation) {
			self.held = Some(GpuAtlas::new(context, delta));
		}
		let atlas = self.held.as_ref().expect("the atlas was just made");
		for upload in &delta.uploads {
			write_sprite(context, &atlas.colour, upload, RGBA_BYTES, &upload.rgba);
			write_sprite(context, &atlas.depth, upload, 1, &upload.depth);
		}
		(
			atlas.colour.create_view(&Default::default()),
			atlas.depth.create_view(&Default::default()),
		)
	}
}

impl GpuAtlas {
	fn new(
		context: &GpuContext,
		delta: &AtlasDelta,
	) -> GpuAtlas {
		let size = wgpu::Extent3d {
			width: delta.width,
			height: delta.height,
			depth_or_array_layers: 1,
		};
		let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
		let make = |label: &str, format| {
			context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some(label),
				size,
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format,
				usage,
				view_formats: &[],
			})
		};
		GpuAtlas {
			generation: delta.generation,
			colour: make("persistent colour atlas", COLOUR_FORMAT),
			depth: make("persistent depth atlas", DEPTH_ATLAS_FORMAT),
		}
	}
}

/// Writes the padded block of one sprite into an atlas texture.
fn write_sprite(
	context: &GpuContext,
	texture: &wgpu::Texture,
	upload: &AtlasUpload,
	bytes_per_texel: u32,
	data: &[u8],
) {
	let block_width = upload.rect.width + 2 * ATLAS_PADDING;
	let block_height = upload.rect.height + 2 * ATLAS_PADDING;
	context.queue.write_texture(
		wgpu::TexelCopyTextureInfo {
			texture,
			mip_level: 0,
			origin: wgpu::Origin3d {
				x: upload.rect.x - ATLAS_PADDING,
				y: upload.rect.y - ATLAS_PADDING,
				z: 0,
			},
			aspect: wgpu::TextureAspect::All,
		},
		data,
		wgpu::TexelCopyBufferLayout {
			offset: 0,
			bytes_per_row: Some(block_width * bytes_per_texel),
			rows_per_image: Some(block_height),
		},
		wgpu::Extent3d {
			width: block_width,
			height: block_height,
			depth_or_array_layers: 1,
		},
	);
}

fn quad_vertices(index: usize) -> std::ops::Range<u32> {
	let first = index as u32 * VERTICES_PER_QUAD;
	first..first + VERTICES_PER_QUAD
}

fn uniform_bytes(frame: &Frame) -> Vec<u8> {
	let values: [f32; UNIFORM_FLOATS] = [
		frame.width as f32,
		frame.height as f32,
		frame.atlas.width as f32,
		frame.atlas.height as f32,
		KEY_RANGE,
		ALPHA_CUTOFF,
		0.0,
		0.0,
	];
	values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn vertex_buffer(
	context: &GpuContext,
	draws: &[TileDraw],
) -> wgpu::Buffer {
	let mut bytes = Vec::with_capacity(draws.len() * VERTICES_PER_QUAD as usize * VERTEX_BYTES);
	for draw in draws {
		push_quad(&mut bytes, &draw.quad);
	}
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("sprite vertices"),
		size: bytes.len().max(VERTEX_BYTES) as u64,
		usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	context.queue.write_buffer(&buffer, 0, &bytes);
	buffer
}
