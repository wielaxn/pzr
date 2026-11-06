//! Drawing a [`Frame`] into an offscreen texture and reading the picture back.
//!
//! The world pass draws every sprite as two triangles. The fragment shader gives each pixel a depth from the sprite's
//! depth picture, so nearer pixels win (spec draw-order.md O2); a sprite of the same tile as earlier sprites is
//! painted over them (O5) with the stencil: sprite pixels over pixels the tile already holds are drawn first,
//! without a depth test, then the pixels elsewhere with it. The sprites of the late pass (furniture, windows, doors and
//! curtains, objects.md T1) come after the ordinary sprites of their level and are tested the same way but write no
//! depth, so a later sprite of the pass covers them. The final pass then turns the scene picture into the picture the screen shows ([`crate::final_pass`]).

use std::sync::Mutex;
use std::sync::atomic::Ordering;

use pz_render_shared::frame::{ATLAS_PADDING, AtlasDelta, Frame, KEY_RANGE, TileDraw};
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::{PixelRegion, RenderError, WorldPainter};

use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::targets::{
	COLOUR_FORMAT, RGBA_BYTES, WorldTarget, copy_out, make_screen_target, make_world_target,
	read_back, upload_texture,
};
use crate::tile_pipelines::{
	DrawRule, bind_group_layout_description, make_clear_pipeline, make_pipeline,
};
use crate::vertices::{VERTEX_BYTES, VERTICES_PER_QUAD, push_quad};
use pz_render_shared::gpu::{GpuContext, GpuError};

const DEPTH_ATLAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Pixels with less alpha than this are not drawn (one 8-bit alpha step).
const ALPHA_CUTOFF: f32 = 1.0 / 255.0;
const UNIFORM_FLOATS: usize = 8;
const SHADER: &str = include_str!("shaders/tile.wgsl");
const BLACK: wgpu::Color = wgpu::Color::BLACK;

/// How the world pass starts: with every pixel cleared, or with a canvas that is kept outside a region that is cleared and drawn again.
#[derive(Clone, Copy)]
enum WorldPass {
	Whole(wgpu::Color),
	Region(PixelRegion),
}

/// The pipelines and the resources that do not change from picture to picture.
pub struct TileRenderer {
	context: GpuContext,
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
	final_pass: FinalPass,
	/// The atlas that lasts for the run, for frames that carry only new sprites.
	persistent_atlas: Mutex<Option<GpuAtlas>>,
	/// The depth and stencil buffer of the last canvas size drawn.
	canvas_depth: Mutex<Option<(wgpu::TextureView, (u32, u32))>>,
	/// The copy of the window's part of a canvas the final pass reads.
	region: Mutex<Option<RegionTexture>>,
	timer: Option<GpuTimer>,
}

/// The texture the window's part of a canvas is copied into, with a view of it and its size.
struct RegionTexture {
	view: wgpu::TextureView,
	texture: wgpu::Texture,
	size: (u32, u32),
}

/// The persistent atlas's textures and the generation of the atlas they hold.
struct GpuAtlas {
	generation: u64,
	colour: wgpu::Texture,
	depth: wgpu::Texture,
}

impl TileRenderer {
	/// Builds the pipelines on a device.
	pub fn new(context: &GpuContext) -> TileRenderer {
		let context = context.clone();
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
		TileRenderer {
			nearer_pipeline: pipeline(DrawRule::TileIsAbsent),
			same_tile_pipeline: pipeline(DrawRule::TileIsPresent),
			late_own_tile_pipeline: pipeline(DrawRule::LateOverOwnTile),
			late_nearer_pipeline: pipeline(DrawRule::LateWhereNearer),
			cover_nearer_pipeline: pipeline(DrawRule::CoverIsAbsent),
			cover_same_tile_pipeline: pipeline(DrawRule::CoverIsPresent),
			clear_region_pipeline: make_clear_pipeline(device, &module, &layout),
			bind_group_layout,
			final_pass: FinalPass::new(&context, COLOUR_FORMAT),
			persistent_atlas: Mutex::new(None),
			canvas_depth: Mutex::new(None),
			region: Mutex::new(None),
			timer: GpuTimer::new(&context),
			context,
		}
	}

	/// Draws the frame and reads the picture the screen shows back: the world pass, then the final pass.
	pub fn render(&self, frame: &Frame) -> Result<Picture, GpuError> {
		self.render_over(frame, [0.0, 0.0, 0.0])
	}

	/// Draws the frame into a texture the caller owns, with no copy to the CPU: the world pass, then the final pass writes the
	/// picture the screen shows. The texture is `Rgba8Unorm` with `RENDER_ATTACHMENT` usage and as large as the frame's window.
	pub fn render_into(&self, frame: &Frame, target: &wgpu::Texture) {
		let mut encoder = self
			.context
			.device
			.create_command_encoder(&Default::default());
		let world = self.record_world_pass(&mut encoder, frame, BLACK);
		self.final_pass.record(
			&self.context,
			&mut encoder,
			&world.colour_view,
			FinalPassTarget {
				output: &target.create_view(&Default::default()),
				window: frame.window,
				timestamps: None,
			},
			&frame.rules,
		);
		self.context.queue.submit([encoder.finish()]);
	}

	/// Like [`TileRenderer::render`] with the world pass cleared to another colour, so a test can tell which pixels
	/// no sprite covers completely: they change with the background.
	pub fn render_over(&self, frame: &Frame, background: [f64; 3]) -> Result<Picture, GpuError> {
		let [r, g, b] = background;
		let background = wgpu::Color { r, g, b, a: 1.0 };
		let mut encoder = self
			.context
			.device
			.create_command_encoder(&Default::default());
		let world = self.record_world_pass(&mut encoder, frame, background);
		let (window_width, window_height) = frame.window;
		let screen = make_screen_target(&self.context, window_width, window_height);
		let screen_view = screen.create_view(&Default::default());
		self.final_pass.record(
			&self.context,
			&mut encoder,
			&world.colour_view,
			FinalPassTarget {
				output: &screen_view,
				window: (window_width, window_height),
				timestamps: None,
			},
			&frame.rules,
		);
		self.finish(encoder, &screen, window_width, window_height)
	}

	/// Draws the frame and reads the scene picture back before the final pass (for tests of the world pass).
	pub fn render_world_pass(&self, frame: &Frame) -> Result<Picture, GpuError> {
		let mut encoder = self
			.context
			.device
			.create_command_encoder(&Default::default());
		let world = self.record_world_pass(&mut encoder, frame, BLACK);
		self.finish(encoder, &world.colour, frame.width, frame.height)
	}

	fn finish(
		&self,
		mut encoder: wgpu::CommandEncoder,
		picture: &wgpu::Texture,
		width: u32,
		height: u32,
	) -> Result<Picture, GpuError> {
		let readback = copy_out(&self.context, &mut encoder, picture, width, height);
		self.context.queue.submit([encoder.finish()]);
		read_back(&self.context, readback, width, height)
	}

	fn record_world_pass(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		frame: &Frame,
		background: wgpu::Color,
	) -> WorldTarget {
		let target = make_world_target(&self.context, frame.width, frame.height);
		self.record_world_pass_into(
			encoder,
			frame,
			&target.colour_view,
			&target.depth_view,
			WorldPass::Whole(background),
		);
		target
	}

	/// Records the world pass of a frame into a colour view and a depth and stencil view of the frame's size.
	fn record_world_pass_into(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		frame: &Frame,
		colour_view: &wgpu::TextureView,
		depth_view: &wgpu::TextureView,
		pass: WorldPass,
	) {
		let device = &self.context.device;
		let (colour_atlas, depth_atlas) = self.atlas_views(frame);
		let uniforms = uniform_bytes(frame);
		let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("frame uniforms"),
			size: uniforms.len() as u64,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		self.context
			.queue
			.write_buffer(&uniform_buffer, 0, &uniforms);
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
		let vertices = vertex_buffer(&self.context, &frame.draws);
		self.draw_sprites(
			encoder,
			(colour_view, depth_view),
			&bind_group,
			&vertices,
			&frame.draws,
			pass,
		);
	}

	/// The atlas views a frame draws with: a new atlas holding the frame's whole atlas, or the persistent one with the frame's new
	/// sprites written in.
	fn atlas_views(&self, frame: &Frame) -> (wgpu::TextureView, wgpu::TextureView) {
		match &frame.atlas_delta {
			Some(delta) => self.persistent_atlas_views(delta),
			None => {
				let size = wgpu::Extent3d {
					width: frame.atlas.width,
					height: frame.atlas.height,
					depth_or_array_layers: 1,
				};
				let colour = upload_texture(
					&self.context,
					"colour atlas",
					COLOUR_FORMAT,
					size,
					&frame.atlas.rgba,
					RGBA_BYTES,
				);
				let depth = upload_texture(
					&self.context,
					"depth atlas",
					DEPTH_ATLAS_FORMAT,
					size,
					&frame.atlas.depth,
					1,
				);
				(
					colour.create_view(&Default::default()),
					depth.create_view(&Default::default()),
				)
			}
		}
	}

	fn persistent_atlas_views(&self, delta: &AtlasDelta) -> (wgpu::TextureView, wgpu::TextureView) {
		let mut held = self
			.persistent_atlas
			.lock()
			.unwrap_or_else(|poisoned| poisoned.into_inner());
		if held
			.as_ref()
			.is_none_or(|a| a.generation != delta.generation)
		{
			*held = Some(self.new_gpu_atlas(delta));
		}
		let atlas = held.as_ref().expect("the atlas was just made");
		for upload in &delta.uploads {
			self.write_sprite(&atlas.colour, upload, RGBA_BYTES, &upload.rgba);
			self.write_sprite(&atlas.depth, upload, 1, &upload.depth);
		}
		(
			atlas.colour.create_view(&Default::default()),
			atlas.depth.create_view(&Default::default()),
		)
	}

	fn new_gpu_atlas(&self, delta: &AtlasDelta) -> GpuAtlas {
		let size = wgpu::Extent3d {
			width: delta.width,
			height: delta.height,
			depth_or_array_layers: 1,
		};
		let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
		let make = |label: &str, format| {
			self.context
				.device
				.create_texture(&wgpu::TextureDescriptor {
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

	/// Writes the padded block of one sprite into an atlas texture.
	fn write_sprite(
		&self,
		texture: &wgpu::Texture,
		upload: &pz_render_shared::frame::AtlasUpload,
		bytes_per_texel: u32,
		data: &[u8],
	) {
		let block_width = upload.rect.width + 2 * ATLAS_PADDING;
		let block_height = upload.rect.height + 2 * ATLAS_PADDING;
		self.context.queue.write_texture(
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
			WorldPass::Whole(background) => (
				wgpu::LoadOp::Clear(background),
				wgpu::LoadOp::Clear(1.0),
				wgpu::LoadOp::Clear(0),
			),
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
}

impl TileRenderer {
	/// The pipeline for the pixels a sprite's own tile holds, and the one for the others.
	fn pipelines_of(&self, draw: &TileDraw) -> (&wgpu::RenderPipeline, &wgpu::RenderPipeline) {
		if draw.late_pass {
			(&self.late_own_tile_pipeline, &self.late_nearer_pipeline)
		} else if draw.ground_cover_writes_no_depth {
			(&self.cover_same_tile_pipeline, &self.cover_nearer_pipeline)
		} else {
			(&self.same_tile_pipeline, &self.nearer_pipeline)
		}
	}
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

fn vertex_buffer(context: &GpuContext, draws: &[TileDraw]) -> wgpu::Buffer {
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

impl WorldPainter for TileRenderer {
	fn paint(&self, frame: &Frame, canvas: &wgpu::Texture) -> Result<(), RenderError> {
		let colour_view = canvas.create_view(&Default::default());
		let depth_view = self.canvas_depth_view((frame.width, frame.height));
		let mut encoder = self
			.context
			.device
			.create_command_encoder(&Default::default());
		self.record_world_pass_into(
			&mut encoder,
			frame,
			&colour_view,
			&depth_view,
			WorldPass::Whole(BLACK),
		);
		self.context.queue.submit([encoder.finish()]);
		Ok(())
	}

	fn repaint(
		&self,
		frame: &Frame,
		previous: &wgpu::Texture,
		canvas: &wgpu::Texture,
		region: PixelRegion,
	) -> Result<(), RenderError> {
		let size = (frame.width, frame.height);
		let Some(depth_view) = self.kept_canvas_depth_view(size) else {
			return Err(RenderError(
				"no depth and stencil buffer of this size is kept".to_owned(),
			));
		};
		let colour_view = canvas.create_view(&Default::default());
		let mut encoder = self
			.context
			.device
			.create_command_encoder(&Default::default());
		encoder.copy_texture_to_texture(
			previous.as_image_copy(),
			canvas.as_image_copy(),
			wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
		);
		self.record_world_pass_into(
			&mut encoder,
			frame,
			&colour_view,
			&depth_view,
			WorldPass::Region(region),
		);
		self.context.queue.submit([encoder.finish()]);
		Ok(())
	}

	fn show(
		&self,
		canvas: &wgpu::Texture,
		origin: (u32, u32),
		picture: (u32, u32),
		window: (u32, u32),
		rules: &RenderRules,
		target: &wgpu::Texture,
	) {
		let region = self.region_view(picture);
		let timer = self
			.timer
			.as_ref()
			.filter(|t| t.enabled.load(Ordering::Relaxed));
		let mut encoder = self
			.context
			.device
			.create_command_encoder(&Default::default());
		encoder.copy_texture_to_texture(
			wgpu::TexelCopyTextureInfo {
				texture: canvas,
				mip_level: 0,
				origin: wgpu::Origin3d {
					x: origin.0,
					y: origin.1,
					z: 0,
				},
				aspect: wgpu::TextureAspect::All,
			},
			region.1.as_image_copy(),
			wgpu::Extent3d {
				width: picture.0,
				height: picture.1,
				depth_or_array_layers: 1,
			},
		);
		self.final_pass.record(
			&self.context,
			&mut encoder,
			&region.0,
			FinalPassTarget {
				output: &target.create_view(&Default::default()),
				window,
				timestamps: timer.map(GpuTimer::writes),
			},
			rules,
		);
		if let Some(timer) = timer {
			timer.resolve(&mut encoder);
		}
		self.context.queue.submit([encoder.finish()]);
	}

	fn measure_gpu_time(&self, on: bool) {
		if let Some(timer) = &self.timer {
			timer.enabled.store(on, Ordering::Relaxed);
		}
	}

	fn last_gpu_nanoseconds(&self) -> Option<u64> {
		self.timer.as_ref()?.read(&self.context)
	}
}

/// Measures how long the final pass takes on the GPU with timestamp queries, when the device has them.
struct GpuTimer {
	enabled: std::sync::atomic::AtomicBool,
	query_set: wgpu::QuerySet,
	resolved: wgpu::Buffer,
	readback: wgpu::Buffer,
	period_ns: f32,
}

const TIMESTAMP_BYTES: u64 = 16;

impl GpuTimer {
	fn new(context: &GpuContext) -> Option<GpuTimer> {
		if !context
			.device
			.features()
			.contains(wgpu::Features::TIMESTAMP_QUERY)
		{
			return None;
		}
		let buffer = |label, usage| {
			context.device.create_buffer(&wgpu::BufferDescriptor {
				label: Some(label),
				size: TIMESTAMP_BYTES,
				usage,
				mapped_at_creation: false,
			})
		};
		Some(GpuTimer {
			enabled: std::sync::atomic::AtomicBool::new(false),
			query_set: context.device.create_query_set(&wgpu::QuerySetDescriptor {
				label: Some("final pass time"),
				ty: wgpu::QueryType::Timestamp,
				count: 2,
			}),
			resolved: buffer(
				"timestamps",
				wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
			),
			readback: buffer(
				"timestamps readback",
				wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
			),
			period_ns: context.queue.get_timestamp_period(),
		})
	}

	fn writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
		wgpu::RenderPassTimestampWrites {
			query_set: &self.query_set,
			beginning_of_pass_write_index: Some(0),
			end_of_pass_write_index: Some(1),
		}
	}

	fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
		encoder.resolve_query_set(&self.query_set, 0..2, &self.resolved, 0);
		encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.readback, 0, TIMESTAMP_BYTES);
	}

	/// The time of the last measured pass; waits for the GPU.
	fn read(&self, context: &GpuContext) -> Option<u64> {
		let slice = self.readback.slice(..);
		let (sender, receiver) = std::sync::mpsc::channel();
		slice.map_async(wgpu::MapMode::Read, move |result| {
			let _ = sender.send(result);
		});
		context.wait_until_idle();
		receiver.recv().ok()?.ok()?;
		let nanoseconds = {
			let mapped = slice.get_mapped_range().ok()?;
			let at = |index: usize| {
				u64::from_le_bytes(
					mapped[index * 8..index * 8 + 8]
						.try_into()
						.expect("8 bytes"),
				)
			};
			(at(1).saturating_sub(at(0)) as f64 * f64::from(self.period_ns)) as u64
		};
		self.readback.unmap();
		Some(nanoseconds)
	}
}

impl TileRenderer {
	/// The depth and stencil view for canvases of `size`, kept for the next one of the same size.
	fn canvas_depth_view(&self, size: (u32, u32)) -> wgpu::TextureView {
		let mut held = self
			.canvas_depth
			.lock()
			.unwrap_or_else(|poisoned| poisoned.into_inner());
		if held.as_ref().is_none_or(|(_, have)| *have != size) {
			let target = make_world_target(&self.context, size.0, size.1);
			*held = Some((target.depth_view, size));
		}
		held.as_ref().expect("the view was just made").0.clone()
	}

	/// The depth and stencil buffer of the last canvas drawn, when it is of this size.
	fn kept_canvas_depth_view(&self, size: (u32, u32)) -> Option<wgpu::TextureView> {
		let held = self
			.canvas_depth
			.lock()
			.unwrap_or_else(|poisoned| poisoned.into_inner());
		held.as_ref()
			.filter(|(_, have)| *have == size)
			.map(|(view, _)| view.clone())
	}

	/// The texture the window's part of a canvas is copied into (and a view of it), kept for the next one of the same size.
	fn region_view(&self, size: (u32, u32)) -> (wgpu::TextureView, wgpu::Texture) {
		let mut held = self
			.region
			.lock()
			.unwrap_or_else(|poisoned| poisoned.into_inner());
		if held.as_ref().is_none_or(|region| region.size != size) {
			let texture = self
				.context
				.device
				.create_texture(&wgpu::TextureDescriptor {
					label: Some("window part of the canvas"),
					size: wgpu::Extent3d {
						width: size.0,
						height: size.1,
						depth_or_array_layers: 1,
					},
					mip_level_count: 1,
					sample_count: 1,
					dimension: wgpu::TextureDimension::D2,
					format: COLOUR_FORMAT,
					usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
					view_formats: &[],
				});
			*held = Some(RegionTexture {
				view: texture.create_view(&Default::default()),
				texture,
				size,
			});
		}
		let region = held.as_ref().expect("the texture was just made");
		(region.view.clone(), region.texture.clone())
	}
}
