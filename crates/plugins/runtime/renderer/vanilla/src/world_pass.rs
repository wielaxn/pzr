//! The world pass: every sprite of a frame drawn into a colour picture with its depth and stencil buffer.
//!
//! The pass draws every sprite as two triangles. The fragment shader gives each pixel a depth from the sprite's
//! depth picture, so nearer pixels win (spec draw-order.md O2); a sprite of the same tile as earlier sprites is
//! painted over them (O5) with the stencil: sprite pixels over pixels the tile already holds are drawn first,
//! without a depth test, then the pixels elsewhere with it. The sprites of the late pass (furniture, windows, doors and
//! curtains, objects.md T1) come after the ordinary sprites of their level and are tested the same way but write no
//! depth, so a later sprite of the pass covers them. A canvas that a body is shown over later also keeps the late sprites that cover a pixel in two
//! layers of its own (their colour and their depth), which the body meets.
//!
//! [`WorldPipelines`] is what does not change from picture to picture and [`GpuAtlasSlot`] the atlas that lasts for the run. The caller
//! keeps both and gives them to [`WorldPipelines::record`] with the views to draw into.

use pz_render_shared::frame::{
	ATLAS_PADDING, Atlas, AtlasDelta, AtlasUpload, DEPTH_TEXEL_BYTES, Frame, KEY_RANGE,
	OUTLINE_GREY, OUTLINE_STRENGTH, TileDraw,
};
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::PixelRegion;
use pz_render_shared::world::trees::mask::MASK_SIDE;

use crate::outline_layer::OutlineLayerPass;
use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, upload_texture};
use crate::tile_pipelines::{
	DrawRule, bind_group_layout_description, make_clear_pipeline, make_late_clear_pipeline,
	make_pipeline,
};
use crate::vertices::{VERTEX_BYTES, VERTICES_PER_QUAD, push_quad};

/// The depth atlas holds a level and a drawn mark per texel (red and green).
const DEPTH_ATLAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;
/// Pixels with less alpha than this are not drawn (one 8-bit alpha step).
const ALPHA_CUTOFF: f32 = 1.0 / 255.0;
const UNIFORM_FLOATS: usize = 12;
// pzr:dev D224 the tile shader rounds the place of a pixel over its sprite's light shape to a 4096th, so the light is the same in a canvas and in the window over it
const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/tile.wgsl"));
const CLEAR_SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/clear_region.wgsl"));

/// How the world pass starts: with every pixel cleared, or with a canvas that is kept outside a region that is cleared and drawn again.
#[derive(Clone, Copy)]
pub enum WorldPass {
	Whole(wgpu::Color),
	Region(PixelRegion),
}

/// What the world pass draws into: the colour picture, the picture of what the floors the polygon darkens contributed to it (the host takes the
/// polygon's share of it away when it shows the picture), the depth and stencil buffer, and for a canvas the layers of its late sprites.
#[derive(Clone, Copy)]
pub struct WorldViews<'a> {
	pub colour: &'a wgpu::TextureView,
	pub floor: &'a wgpu::TextureView,
	pub depth: &'a wgpu::TextureView,
	/// The late sprites' layers of a canvas (none for a picture no body is shown over later).
	pub late: Option<LateViews<'a>>,
	/// The layer of a canvas that holds the silhouettes of the objects with an outline (none for a picture that is not a canvas).
	pub outline: Option<&'a wgpu::TextureView>,
}

/// The two pictures a canvas keeps of the late sprites that cover a pixel: their colour, premultiplied by their alpha and blended in drawing order,
/// and the depth of the last of them packed into the red, green and blue channels.
#[derive(Clone, Copy)]
pub struct LateViews<'a> {
	pub colour: &'a wgpu::TextureView,
	pub depth: &'a wgpu::TextureView,
}

/// What the render passes of one picture's sprites share.
struct SpritePasses<'a> {
	views: WorldViews<'a>,
	bindings: &'a [(usize, wgpu::BindGroup)],
	vertices: &'a wgpu::Buffer,
	draws: &'a [TileDraw],
	world_pass: WorldPass,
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
	/// After the picture: the late sprites that cover, into the late layers.
	late_cover_pipeline: wgpu::RenderPipeline,
	/// Ground cover of the cosmetic rule: the two tile rules of the ordinary pass, without depth writes.
	cover_nearer_pipeline: wgpu::RenderPipeline,
	cover_same_tile_pipeline: wgpu::RenderPipeline,
	/// Clears a region of a canvas that is drawn again.
	clear_region_pipeline: wgpu::RenderPipeline,
	/// Clears a region of the late layers of a canvas that is drawn again.
	clear_late_pipeline: wgpu::RenderPipeline,
	/// Draws the silhouettes of the objects with an outline into a canvas's outline layer.
	outline_layer: OutlineLayerPass,
}

/// The atlas that lasts for the run, for frames that carry only new sprites: its textures and the generation of the atlas they hold.
#[derive(Default)]
pub struct GpuAtlasSlot {
	held: Option<GpuAtlas>,
	/// The tree fade's see-through picture on the device, with the address of the shared picture it was made from.
	mask: Option<(usize, wgpu::Texture)>,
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
		let clear_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("region clear shader"),
			source: wgpu::ShaderSource::Wgsl(CLEAR_SHADER.into()),
		});
		let bind_group_layout = device.create_bind_group_layout(&bind_group_layout_description());
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("tile pipeline layout"),
			bind_group_layouts: &[Some(&bind_group_layout)],
			immediate_size: 0,
		});
		let no_bindings = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("late layers clear layout"),
			bind_group_layouts: &[],
			immediate_size: 0,
		});
		let pipeline = |rule| make_pipeline(device, &module, &layout, rule);
		WorldPipelines {
			nearer_pipeline: pipeline(DrawRule::TileIsAbsent),
			same_tile_pipeline: pipeline(DrawRule::TileIsPresent),
			late_own_tile_pipeline: pipeline(DrawRule::LateOverOwnTile),
			late_nearer_pipeline: pipeline(DrawRule::LateWhereNearer),
			late_cover_pipeline: pipeline(DrawRule::LateCover),
			cover_nearer_pipeline: pipeline(DrawRule::CoverIsAbsent),
			cover_same_tile_pipeline: pipeline(DrawRule::CoverIsPresent),
			clear_region_pipeline: make_clear_pipeline(device, &clear_module, &layout),
			clear_late_pipeline: make_late_clear_pipeline(device, &clear_module, &no_bindings),
			outline_layer: OutlineLayerPass::new(context, &layout),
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
		views: WorldViews<'_>,
		pass: WorldPass,
	) {
		self.record_between(context, atlas, encoder, frame, views, pass, &mut |_| {});
	}

	/// Like [`WorldPipelines::record`], and where the frame says the 3D bodies belong (`Frame::body_after_draw`: after the ordinary sprites of the
	/// body's level, before its late pass) the sprites are cut in two render passes and `between` records what goes between them: the bodies, which
	/// then stand in the depth the late sprites are tested against, as the stock's models do. Without such a place `between` is never called.
	#[allow(clippy::too_many_arguments)]
	pub fn record_between(
		&self,
		context: &GpuContext,
		atlas: &mut GpuAtlasSlot,
		encoder: &mut wgpu::CommandEncoder,
		frame: &Frame,
		views: WorldViews<'_>,
		pass: WorldPass,
		between: &mut dyn FnMut(&mut wgpu::CommandEncoder),
	) {
		let mask = atlas.mask_view(context, frame);
		let mut bindings = vec![(
			0,
			self.bind_group(
				context,
				frame,
				(frame.atlas.width, frame.atlas.height),
				(atlas.views(context, frame), mask.clone()),
			),
		)];
		for run in &frame.later_atlases {
			let views = whole_views(context, &run.atlas);
			let size = (run.atlas.width, run.atlas.height);
			bindings.push((
				run.first_draw,
				self.bind_group(context, frame, size, (views, mask.clone())),
			));
		}
		let vertices = vertex_buffer(context, &frame.draws);
		let cut = frame.body_after_draw.map(|at| at.min(frame.draws.len()));
		let first_part = 0..cut.unwrap_or(frame.draws.len());
		let sprites = SpritePasses {
			views,
			bindings: &bindings,
			vertices: &vertices,
			draws: &frame.draws,
			world_pass: pass,
		};
		self.clear_late_layers(encoder, &sprites);
		self.draw_sprites(encoder, &sprites, first_part, true);
		if let Some(at) = cut {
			between(encoder);
			self.draw_sprites(encoder, &sprites, at..frame.draws.len(), false);
		}
		self.lay_late_layers(encoder, &sprites);
		self.lay_outline_layer(context, encoder, &sprites);
	}

	/// Records the silhouettes of the objects with an outline into the canvas's outline layer once the picture is drawn.
	// pzr:dev D1553 a canvas keeps one more layer holding the silhouettes of the objects with an outline, so the window can thicken them at its own resolution when it shows the canvas
	fn lay_outline_layer(
		&self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		sprites: &SpritePasses<'_>,
	) {
		let Some(layer) = sprites.views.outline else {
			return;
		};
		let region = match sprites.world_pass {
			WorldPass::Whole(_) => None,
			WorldPass::Region(region) => Some(region),
		};
		self.outline_layer.record(context, encoder, layer, region, sprites.draws, sprites.bindings);
	}

	/// Resets the late layers of the canvas to what no late sprite covers: the whole of them, or the pixels of the region that is drawn again.
	fn clear_late_layers(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		sprites: &SpritePasses<'_>,
	) {
		let Some(late) = sprites.views.late else {
			return;
		};
		let whole = matches!(sprites.world_pass, WorldPass::Whole(_));
		let load = |cleared: wgpu::Color| {
			if whole {
				wgpu::LoadOp::Clear(cleared)
			} else {
				wgpu::LoadOp::Load
			}
		};
		let mut pass = begin_late_pass(
			encoder,
			late,
			(load(wgpu::Color::TRANSPARENT), load(wgpu::Color::WHITE)),
			None,
		);
		if let WorldPass::Region(region) = sprites.world_pass {
			pass.set_scissor_rect(region.x, region.y, region.width, region.height);
			pass.set_pipeline(&self.clear_late_pipeline);
			pass.draw(0..3, 0..1);
		}
	}

	/// Records the late sprites that cover into the canvas's late layers once the picture is drawn: for every pixel their colour (blended in drawing
	/// order) and the depth of the last, where the depth the ordinary sprites left lets them through. A body drawn over the canvas later meets them:
	/// the ordinary sprites hide it by the canvas's depth, a late sprite in front of it hides it or, when it is faint, lets it show through blended
	/// under it, as the late pass of the stock does to a body drawn in the picture.
	fn lay_late_layers(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		sprites: &SpritePasses<'_>,
	) {
		let Some(late) = sprites.views.late else {
			return;
		};
		if !sprites.draws.iter().any(records_in_late_layers) {
			return;
		}
		// pzr:dev D221 the late sprites that cover are recorded after the picture so a body drawn over it later meets them; the stock's late pass draws over the body in the picture
		let mut pass = begin_late_pass(
			encoder,
			late,
			(wgpu::LoadOp::Load, wgpu::LoadOp::Load),
			Some(sprites.views.depth),
		);
		let bindings = sprites.bindings;
		pass.set_bind_group(0, &bindings[0].1, &[]);
		if let WorldPass::Region(region) = sprites.world_pass {
			pass.set_scissor_rect(region.x, region.y, region.width, region.height);
		}
		pass.set_vertex_buffer(0, sprites.vertices.slice(..));
		pass.set_pipeline(&self.late_cover_pipeline);
		let mut next_atlas = 1;
		let recorded = sprites.draws.iter().enumerate().filter(|(_, draw)| records_in_late_layers(draw));
		for (index, _) in recorded {
			while next_atlas < bindings.len() && bindings[next_atlas].0 <= index {
				pass.set_bind_group(0, &bindings[next_atlas].1, &[]);
				next_atlas += 1;
			}
			pass.draw(quad_vertices(index), 0..1);
		}
	}

	/// The bindings of the draws that read one atlas: the frame's uniforms with that atlas's size, and the atlas's two pictures.
	fn bind_group(
		&self,
		context: &GpuContext,
		frame: &Frame,
		atlas_size: (u32, u32),
		((colour_atlas, depth_atlas), mask): (
			(wgpu::TextureView, wgpu::TextureView),
			wgpu::TextureView,
		),
	) -> wgpu::BindGroup {
		let device = &context.device;
		let uniforms = uniform_bytes(frame, atlas_size);
		let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("frame uniforms"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&uniform_buffer, 0, &uniforms);
		device.create_bind_group(&wgpu::BindGroupDescriptor {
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
				wgpu::BindGroupEntry {
					binding: 3,
					resource: wgpu::BindingResource::TextureView(&mask),
				},
			],
		})
	}

	/// The render pass the sprites are drawn in. The first pass of a picture starts as the world pass says (cleared, or the kept canvas with its
	/// region cleared); a pass that continues it loads everything.
	fn begin_world_pass<'e>(
		&self,
		encoder: &'e mut wgpu::CommandEncoder,
		sprites: &SpritePasses<'_>,
		starts_the_picture: bool,
	) -> wgpu::RenderPass<'e> {
		let WorldViews {
			colour: colour_view,
			floor: floor_view,
			depth: depth_view,
			late: _,
			outline: _,
		} = sprites.views;
		let (colour_load, floor_load, depth_load, stencil_load) = match sprites.world_pass {
			WorldPass::Whole(background) if starts_the_picture => (
				wgpu::LoadOp::Clear(background),
				wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
				wgpu::LoadOp::Clear(1.0),
				wgpu::LoadOp::Clear(0),
			),
			_ => (wgpu::LoadOp::Load, wgpu::LoadOp::Load, wgpu::LoadOp::Load, wgpu::LoadOp::Load),
		};
		encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("world pass"),
			color_attachments: &[
				Some(wgpu::RenderPassColorAttachment {
					view: colour_view,
					depth_slice: None,
					resolve_target: None,
					ops: wgpu::Operations {
						load: colour_load,
						store: wgpu::StoreOp::Store,
					},
				}),
				Some(wgpu::RenderPassColorAttachment {
					view: floor_view,
					depth_slice: None,
					resolve_target: None,
					ops: wgpu::Operations {
						load: floor_load,
						store: wgpu::StoreOp::Store,
					},
				}),
			],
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
		})
	}

	/// One render pass over `range` of the draws.
	fn draw_sprites(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		sprites: &SpritePasses<'_>,
		range: std::ops::Range<usize>,
		starts_the_picture: bool,
	) {
		let mut pass = self.begin_world_pass(encoder, sprites, starts_the_picture);
		let bindings = sprites.bindings;
		// the atlas the first draw of the range reads
		let mut next_atlas = 1;
		while next_atlas < bindings.len() && bindings[next_atlas].0 <= range.start {
			next_atlas += 1;
		}
		pass.set_bind_group(0, &bindings[next_atlas - 1].1, &[]);
		if let WorldPass::Region(region) = sprites.world_pass {
			pass.set_scissor_rect(region.x, region.y, region.width, region.height);
			if starts_the_picture {
				pass.set_pipeline(&self.clear_region_pipeline);
				pass.set_stencil_reference(0);
				pass.draw(0..3, 0..1);
			}
		}
		pass.set_vertex_buffer(0, sprites.vertices.slice(..));
		for index in range {
			let draw = &sprites.draws[index];
			while next_atlas < bindings.len() && bindings[next_atlas].0 <= index {
				pass.set_bind_group(0, &bindings[next_atlas].1, &[]);
				next_atlas += 1;
			}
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
	/// The tree fade's see-through picture as a texture: the frame's picture uploaded once and kept while the frames carry the same one; a
	/// one-texel empty picture (no zone anywhere) when the frame has none.
	fn mask_view(
		&mut self,
		context: &GpuContext,
		frame: &Frame,
	) -> wgpu::TextureView {
		let wanted = frame.tree_mask.as_ref().map(|mask| std::sync::Arc::as_ptr(mask) as usize);
		if self.mask.as_ref().map(|(address, _)| *address) != wanted || self.mask.is_none() {
			self.mask = Some((wanted.unwrap_or(0), make_mask_texture(context, frame)));
		}
		let (_, texture) = self.mask.as_ref().expect("the picture was just made");
		texture.create_view(&Default::default())
	}

	/// The atlas views a frame draws with: a new atlas holding the frame's whole atlas, or the persistent one with the frame's new
	/// sprites written in.
	fn views(
		&mut self,
		context: &GpuContext,
		frame: &Frame,
	) -> (wgpu::TextureView, wgpu::TextureView) {
		match &frame.atlas_delta {
			Some(delta) => self.persistent_views(context, delta),
			None => whole_views(context, &frame.atlas),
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
			write_sprite(context, &atlas.depth, upload, DEPTH_TEXEL_BYTES as u32, &upload.depth);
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

/// Whether a draw leaves its covering pixels in the late layers: the late pass, and the sprites the stock draws one by one in whatever pass they
/// are painted here (the window reads these at its own resolution when it is zoomed in).
fn records_in_late_layers(draw: &TileDraw) -> bool {
	draw.late_pass || draw.drawn_one_by_one
}

/// A render pass over the late layers of a canvas, with the depth and stencil buffer the sprites are tested against (read only) when there is one.
fn begin_late_pass<'e>(
	encoder: &'e mut wgpu::CommandEncoder,
	late: LateViews<'_>,
	(colour_load, depth_load): (wgpu::LoadOp<wgpu::Color>, wgpu::LoadOp<wgpu::Color>),
	tested_against: Option<&wgpu::TextureView>,
) -> wgpu::RenderPass<'e> {
	let attachment = |view, load| {
		Some(wgpu::RenderPassColorAttachment {
			view,
			depth_slice: None,
			resolve_target: None,
			ops: wgpu::Operations {
				load,
				store: wgpu::StoreOp::Store,
			},
		})
	};
	encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
		label: Some("late layers pass"),
		color_attachments: &[
			attachment(late.colour, colour_load),
			attachment(late.depth, depth_load),
		],
		depth_stencil_attachment: tested_against.map(|view| {
			wgpu::RenderPassDepthStencilAttachment {
				view,
				depth_ops: None,
				stencil_ops: None,
			}
		}),
		timestamp_writes: None,
		occlusion_query_set: None,
		multiview_mask: None,
	})
}

/// The views of an atlas that belongs to the picture alone: its pixels uploaded into new textures.
fn whole_views(
	context: &GpuContext,
	atlas: &Atlas,
) -> (wgpu::TextureView, wgpu::TextureView) {
	let size = wgpu::Extent3d {
		width: atlas.width,
		height: atlas.height,
		depth_or_array_layers: 1,
	};
	let colour =
		upload_texture(context, "colour atlas", COLOUR_FORMAT, size, &atlas.rgba, RGBA_BYTES);
	let depth = upload_texture(
		context,
		"depth atlas",
		DEPTH_ATLAS_FORMAT,
		size,
		&atlas.depth,
		DEPTH_TEXEL_BYTES as u32,
	);
	(colour.create_view(&Default::default()), depth.create_view(&Default::default()))
}

fn uniform_bytes(
	frame: &Frame,
	(atlas_width, atlas_height): (u32, u32),
) -> Vec<u8> {
	let values: [f32; UNIFORM_FLOATS] = [
		frame.width as f32,
		frame.height as f32,
		atlas_width as f32,
		atlas_height as f32,
		KEY_RANGE,
		ALPHA_CUTOFF,
		0.0,
		0.0,
		OUTLINE_STRENGTH,
		OUTLINE_GREY,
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

/// The see-through picture of the trees on the device (R8: 255 where set), or one empty texel for a frame without it.
fn make_mask_texture(
	context: &GpuContext,
	frame: &Frame,
) -> wgpu::Texture {
	let (side, data): (u32, Vec<u8>) = match &frame.tree_mask {
		Some(mask) => (MASK_SIDE as u32, mask.alpha.clone()),
		None => (1, vec![0]),
	};
	let texture = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("tree see-through picture"),
		size: wgpu::Extent3d {
			width: side,
			height: side,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: wgpu::TextureFormat::R8Unorm,
		usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
		view_formats: &[],
	});
	context.queue.write_texture(
		wgpu::TexelCopyTextureInfo {
			texture: &texture,
			mip_level: 0,
			origin: wgpu::Origin3d::ZERO,
			aspect: wgpu::TextureAspect::All,
		},
		&data,
		wgpu::TexelCopyBufferLayout {
			offset: 0,
			bytes_per_row: Some(side),
			rows_per_image: Some(side),
		},
		wgpu::Extent3d {
			width: side,
			height: side,
			depth_or_array_layers: 1,
		},
	);
	texture
}
