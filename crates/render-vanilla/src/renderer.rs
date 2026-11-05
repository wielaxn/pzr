//! Drawing a [`Frame`] into an offscreen texture and reading the picture back.
//!
//! The world pass draws every sprite as two triangles. The fragment shader gives each pixel a depth from the sprite's
//! depth picture, so nearer pixels win (spec draw-order.md O2); a sprite of the same tile as earlier sprites is
//! painted over them (O5) with the stencil: sprite pixels over pixels the tile already holds are drawn first,
//! without a depth test, then the pixels elsewhere with it. Overlays are painted last, over everything. The
//! final pass then turns the scene picture into the picture the screen shows ([`crate::final_pass`]).

use pz_render_shared::frame::{Frame, KEY_RANGE, TileDraw};
use pz_render_shared::output::Picture;

use crate::device::{GpuContext, GpuError};
use crate::final_pass::FinalPass;
use crate::targets::{
	COLOUR_FORMAT, RGBA_BYTES, WorldTarget, copy_out, make_screen_target, make_world_target,
	read_back, upload_texture,
};
use crate::tile_pipelines::{DrawRule, bind_group_layout_description, make_pipeline};
use crate::vertices::{VERTEX_BYTES, VERTICES_PER_QUAD, push_quad};

const DEPTH_ATLAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Pixels with less alpha than this are not drawn (one 8-bit alpha step).
const ALPHA_CUTOFF: f32 = 1.0 / 255.0;
const UNIFORM_FLOATS: usize = 8;
const SHADER: &str = include_str!("shaders/tile.wgsl");
const BLACK: wgpu::Color = wgpu::Color::BLACK;

/// The pipelines and the resources that do not change from picture to picture.
pub struct TileRenderer<'a> {
	context: &'a GpuContext,
	bind_group_layout: wgpu::BindGroupLayout,
	/// Draws where the depth test passes and the tile does not already hold the pixel.
	nearer_pipeline: wgpu::RenderPipeline,
	/// Draws over the pixels the sprite's own tile already holds, whatever their depth.
	same_tile_pipeline: wgpu::RenderPipeline,
	/// Draws over the pixels the tile one step west holds, whatever their depth (draw-order.md O4b).
	west_tile_pipeline: wgpu::RenderPipeline,
	final_pass: FinalPass,
}

impl<'a> TileRenderer<'a> {
	/// Builds the pipelines on a device.
	pub fn new(context: &'a GpuContext) -> TileRenderer<'a> {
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
			context,
			nearer_pipeline: pipeline(DrawRule::TileIsAbsent),
			same_tile_pipeline: pipeline(DrawRule::TileIsPresent),
			west_tile_pipeline: pipeline(DrawRule::WestTileIsTop),
			bind_group_layout,
			final_pass: FinalPass::new(context, COLOUR_FORMAT),
		}
	}

	/// Draws the frame and reads the picture the screen shows back: the world pass, then the final pass.
	pub fn render(&self, frame: &Frame) -> Result<Picture, GpuError> {
		self.render_over(frame, [0.0, 0.0, 0.0])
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
		let screen = make_screen_target(self.context, window_width, window_height);
		let screen_view = screen.create_view(&Default::default());
		self.final_pass.record(
			self.context,
			&mut encoder,
			&world.colour_view,
			&screen_view,
			(window_width, window_height),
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
		let readback = copy_out(self.context, &mut encoder, picture, width, height);
		self.context.queue.submit([encoder.finish()]);
		read_back(self.context, readback, width, height)
	}

	fn record_world_pass(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		frame: &Frame,
		background: wgpu::Color,
	) -> WorldTarget {
		let device = &self.context.device;
		let atlas_size = wgpu::Extent3d {
			width: frame.atlas.width,
			height: frame.atlas.height,
			depth_or_array_layers: 1,
		};
		let colour_atlas = upload_texture(
			self.context,
			"colour atlas",
			COLOUR_FORMAT,
			atlas_size,
			&frame.atlas.rgba,
			RGBA_BYTES,
		);
		let depth_atlas = upload_texture(
			self.context,
			"depth atlas",
			DEPTH_ATLAS_FORMAT,
			atlas_size,
			&frame.atlas.depth,
			1,
		);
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
					resource: wgpu::BindingResource::TextureView(
						&colour_atlas.create_view(&Default::default()),
					),
				},
				wgpu::BindGroupEntry {
					binding: 2,
					resource: wgpu::BindingResource::TextureView(
						&depth_atlas.create_view(&Default::default()),
					),
				},
			],
		});
		let vertices = vertex_buffer(self.context, &frame.draws);
		let target = make_world_target(self.context, frame.width, frame.height);
		self.draw_sprites(
			encoder,
			&target,
			&bind_group,
			&vertices,
			&frame.draws,
			background,
		);
		target
	}

	fn draw_sprites(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		target: &WorldTarget,
		bindings: &wgpu::BindGroup,
		vertices: &wgpu::Buffer,
		draws: &[TileDraw],
		background: wgpu::Color,
	) {
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("world pass"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: &target.colour_view,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: wgpu::LoadOp::Clear(background),
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
				view: &target.depth_view,
				depth_ops: Some(wgpu::Operations {
					load: wgpu::LoadOp::Clear(1.0),
					store: wgpu::StoreOp::Store,
				}),
				stencil_ops: Some(wgpu::Operations {
					load: wgpu::LoadOp::Clear(0),
					store: wgpu::StoreOp::Store,
				}),
			}),
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_bind_group(0, bindings, &[]);
		pass.set_vertex_buffer(0, vertices.slice(..));
		for (index, draw) in draws.iter().enumerate() {
			let range = quad_vertices(index);
			pass.set_stencil_reference(u32::from(draw.tile_id));
			if !draw.first_in_tile {
				pass.set_pipeline(&self.same_tile_pipeline);
				pass.draw(range.clone(), 0..1);
			}
			pass.set_pipeline(&self.nearer_pipeline);
			pass.draw(range.clone(), 0..1);
			if let (Some(west), false) = (draw.west_tile_id, draw.quad.flat) {
				pass.set_stencil_reference(u32::from(west));
				pass.set_pipeline(&self.west_tile_pipeline);
				pass.draw(range, 0..1);
			}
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
