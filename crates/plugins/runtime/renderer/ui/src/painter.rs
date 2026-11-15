//! The painter: runs the draw list of an interface frame on the GPU, in one render pass over the target picture (spec/ui/render-stage.md G6, G7;
//! spec/ui/drawing.md D9, D30 to D34).

use pz_assets::{InterfaceTextures, PictureId, ResolvedTexture};
use pz_render_shared::gpu::{GpuContext, GpuError};
use pz_render_shared::output::Picture;
use pz_ui::{Quad, UiFrame, model_element};

use crate::pictures::GpuPictures;
use crate::pipelines::{COLOUR_FORMAT, PipelineKey, Pipelines, STENCIL_FORMAT};
use crate::plan::clip_shape::ClipShape;
use crate::plan::clip_state::ClipState;
use crate::plan::frame_plan::{FramePlan, plan_frame};
use crate::plan::step::{MarkChange, Step};
use crate::vertex::{Vertex, quad_vertices, vertex_bytes};

/// The picture whose alpha decides which pixels of a box a circle clip keeps (spec/ui/element-tree.md T25).
const CIRCLE_PICTURE: &str = "media/ui/circle.png";
/// The size of the window uniform: the window's width and height, and two unused floats.
const WINDOW_UNIFORM_BYTES: u64 = 16;
/// A vertex buffer never has zero size.
const LEAST_BUFFER_BYTES: u64 = 4;

/// What is under the interface frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Background {
	/// The target is cleared to this colour first (red, green, blue, alpha).
	Clear([f64; 4]),
	/// The target keeps what it holds: the frame is laid over it.
	KeepTarget,
}

/// Where the pictures of the model previews come from: the engine's 3D pass, which draws the character of a preview element into a picture of the
/// element's size (spec/ui/drawing.md D38).
pub trait ModelSource {
	/// The picture of the preview element `element`, `size` pixels, its colour multiplied by its alpha; none when the element shows nothing.
	fn model_picture(
		&mut self,
		element: pz_ui::ElementId,
		size: (u32, u32),
	) -> Option<wgpu::TextureView>;
}

/// A source with no model: the quads of the previews are left off.
pub struct NoModels;

impl ModelSource for NoModels {
	fn model_picture(
		&mut self,
		_element: pz_ui::ElementId,
		_size: (u32, u32),
	) -> Option<wgpu::TextureView> {
		None
	}
}

/// What a paint did, for tests and logs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PaintReport {
	/// Quads in the frame's list.
	pub quads: usize,
	/// Draw calls made for them (quads of one picture and clip state share one).
	pub batches: usize,
	/// Quads left off because their picture could not be read from the install.
	pub quads_without_picture: usize,
}

/// One draw call of the pass.
struct Command {
	key: PipelineKey,
	reference: u8,
	picture: Option<PictureId>,
	first: u32,
	count: u32,
}

/// The painter of the interface: the pipelines, the pictures uploaded so far and the clip the last frame left.
pub struct UiPainter {
	context: GpuContext,
	pipelines: Pipelines,
	pictures: GpuPictures,
	clip: ClipState,
	stencil: Option<(wgpu::Texture, (u32, u32))>,
	window_uniform: wgpu::Buffer,
	window_bindings: wgpu::BindGroup,
	circle: Option<Option<ResolvedTexture>>,
}

impl UiPainter {
	/// Builds the pipelines for pictures of `Rgba8Unorm`.
	pub fn new(context: &GpuContext) -> UiPainter {
		let pipelines = Pipelines::new(context);
		let pictures = GpuPictures::new(context, &pipelines);
		let window_uniform = context.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("interface window"),
			size: WINDOW_UNIFORM_BYTES,
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		let window_bindings = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("interface window"),
			layout: &pipelines.window_layout,
			entries: &[wgpu::BindGroupEntry {
				binding: 0,
				resource: window_uniform.as_entire_binding(),
			}],
		});
		UiPainter {
			context: context.clone(),
			pipelines,
			pictures,
			clip: ClipState::default(),
			stencil: None,
			window_uniform,
			window_bindings,
			circle: None,
		}
	}

	/// Draws the frame onto `target`, a view of a `Rgba8Unorm` texture of `size` pixels with render attachment usage. The clip a frame leaves
	/// on is kept for the next frame (spec/ui/drawing.md D30).
	pub fn paint(
		&mut self,
		frame: &UiFrame,
		textures: &InterfaceTextures,
		target: &wgpu::TextureView,
		size: (u32, u32),
		background: Background,
	) -> PaintReport {
		self.paint_with_models(frame, textures, target, size, background, &mut NoModels)
	}

	/// The same, with the pictures of the frame's model previews asked of `models`.
	pub fn paint_with_models(
		&mut self,
		frame: &UiFrame,
		textures: &InterfaceTextures,
		target: &wgpu::TextureView,
		size: (u32, u32),
		background: Background,
		models: &mut dyn ModelSource,
	) -> PaintReport {
		let plan = plan_frame(frame, &mut self.clip);
		self.take_model_pictures(&plan.quads, models);
		let mut vertices: Vec<Vertex> = Vec::new();
		let mut commands = Vec::new();
		let mut report = PaintReport {
			quads: plan.quads.len(),
			..PaintReport::default()
		};
		for step in &plan.steps {
			self.build_commands(step, &plan, textures, &mut vertices, &mut commands, &mut report);
		}
		self.run_pass(&vertices, &commands, target, size, background);
		report
	}

	/// Draws the frame onto a new picture of `size` pixels, cleared to `background` first, and reads it back (for tests and captures).
	pub fn paint_to_picture(
		&mut self,
		frame: &UiFrame,
		textures: &InterfaceTextures,
		size: (u32, u32),
		background: [f64; 4],
	) -> Result<Picture, GpuError> {
		let texture = self.context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("interface picture"),
			size: wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: COLOUR_FORMAT,
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
			view_formats: &[],
		});
		let view = texture.create_view(&Default::default());
		self.paint(frame, textures, &view, size, Background::Clear(background));
		self.context.read_texture_rgba(&texture, size)
	}

	/// Asks `models` for the picture of each model preview the frame draws; a quad whose preview has none is left off.
	fn take_model_pictures(
		&mut self,
		quads: &[Quad],
		models: &mut dyn ModelSource,
	) {
		self.pictures.clear_models();
		for quad in quads {
			let Some(id) = quad.picture else {
				continue;
			};
			let Some(element) = model_element(id) else {
				continue;
			};
			let size = (quad.uvs[2][0] as u32, quad.uvs[2][1] as u32);
			if let Some(view) = models.model_picture(element, size) {
				self.pictures.set_model(&self.context, &self.pipelines, id, &view, size);
			}
		}
	}

	fn build_commands(
		&mut self,
		step: &Step,
		plan: &FramePlan,
		textures: &InterfaceTextures,
		vertices: &mut Vec<Vertex>,
		commands: &mut Vec<Command>,
		report: &mut PaintReport,
	) {
		match step {
			Step::Quads {
				picture,
				state,
				quads,
			} => {
				let Some(size) = self.picture_size(*picture, textures) else {
					report.quads_without_picture += quads.len();
					return;
				};
				let first = vertices.len() as u32;
				for quad in &plan.quads[quads.clone()] {
					vertices.extend(quad_vertices(quad, size));
				}
				report.batches += 1;
				commands.push(Command {
					key: PipelineKey::Draw {
						clip_test: state.clip_test,
						alpha_test: state.alpha_test,
						premultiplied: picture.is_some_and(|id| model_element(id).is_some()),
					},
					reference: state.reference,
					picture: *picture,
					first,
					count: vertices.len() as u32 - first,
				});
			}
			Step::Mark {
				change,
				shape,
				reference,
			} => {
				let (quad, picture) = self.mark_quad(shape, textures);
				let Some(size) = self.picture_size(picture, textures) else {
					return;
				};
				let first = vertices.len() as u32;
				vertices.extend(quad_vertices(&quad, size));
				commands.push(Command {
					key: match change {
						MarkChange::Raise => PipelineKey::Raise,
						MarkChange::Lower => PipelineKey::Lower,
					},
					reference: *reference,
					picture,
					first,
					count: 6,
				});
			}
		}
	}

	/// The size to divide texture coordinates by for a picture: none for a flat quad; `None` outside when the picture cannot be had.
	fn picture_size(
		&mut self,
		picture: Option<PictureId>,
		textures: &InterfaceTextures,
	) -> Option<Option<(f32, f32)>> {
		match picture {
			None => Some(None),
			Some(id) => self
				.pictures
				.get(&self.context, &self.pipelines, textures, id)
				.map(|loaded| Some(loaded.size)),
		}
	}

	/// The quad that marks a shape and the picture it samples: white for a rectangle, the circle picture stretched over a circle's box.
	fn mark_quad(
		&mut self,
		shape: &ClipShape,
		textures: &InterfaceTextures,
	) -> (Quad, Option<PictureId>) {
		let area = shape.area();
		let (left, top) = (area.x as f32, area.y as f32);
		let (right, bottom) = ((area.x + area.width) as f32, (area.y + area.height) as f32);
		let circle = match shape {
			ClipShape::Circle(_) => {
				self.circle.get_or_insert_with(|| textures.resolve(CIRCLE_PICTURE)).clone()
			}
			ClipShape::Rectangle(_) => None,
		};
		let mut quad = Quad {
			corners: [[left, top], [right, top], [right, bottom], [left, bottom]],
			uvs: [[0.0; 2]; 4],
			colour: [255; 4],
			picture: None,
		};
		let Some(texture) = circle else {
			return (quad, None);
		};
		let region = texture.region;
		let (u0, v0) = (region.x as f32, region.y as f32);
		let (u1, v1) = ((region.x + region.width) as f32, (region.y + region.height) as f32);
		quad.uvs = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
		quad.picture = Some(region.picture);
		(quad, Some(region.picture))
	}

	/// The stencil texture of the size, made again when the size changes; its marks are cleared at the start of every pass.
	fn stencil_view(
		&mut self,
		size: (u32, u32),
	) -> wgpu::TextureView {
		if self.stencil.as_ref().is_none_or(|(_, have)| *have != size) {
			let texture = self.context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("interface clip"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: STENCIL_FORMAT,
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
				view_formats: &[],
			});
			self.stencil = Some((texture, size));
		}
		self.stencil.as_ref().expect("the stencil was just made").0.create_view(&Default::default())
	}

	fn run_pass(
		&mut self,
		vertices: &[Vertex],
		commands: &[Command],
		target: &wgpu::TextureView,
		size: (u32, u32),
		background: Background,
	) {
		let device = &self.context.device;
		let bytes = vertex_bytes(vertices);
		let buffer = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("interface vertices"),
			size: (bytes.len() as u64).max(LEAST_BUFFER_BYTES),
			usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		if !bytes.is_empty() {
			self.context.queue.write_buffer(&buffer, 0, &bytes);
		}
		let window: Vec<u8> =
			[size.0 as f32, size.1 as f32, 0.0, 0.0].iter().flat_map(|v| v.to_le_bytes()).collect();
		self.context.queue.write_buffer(&self.window_uniform, 0, &window);
		let stencil = self.stencil_view(size);
		let colour_load = match background {
			Background::Clear([red, green, blue, alpha]) => wgpu::LoadOp::Clear(wgpu::Color {
				r: red,
				g: green,
				b: blue,
				a: alpha,
			}),
			Background::KeepTarget => wgpu::LoadOp::Load,
		};
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		{
			let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
				label: Some("interface pass"),
				color_attachments: &[Some(wgpu::RenderPassColorAttachment {
					view: target,
					depth_slice: None,
					resolve_target: None,
					ops: wgpu::Operations {
						load: colour_load,
						store: wgpu::StoreOp::Store,
					},
				})],
				depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
					view: &stencil,
					depth_ops: None,
					stencil_ops: Some(wgpu::Operations {
						load: wgpu::LoadOp::Clear(0),
						store: wgpu::StoreOp::Discard,
					}),
				}),
				timestamp_writes: None,
				occlusion_query_set: None,
				multiview_mask: None,
			});
			pass.set_bind_group(0, &self.window_bindings, &[]);
			pass.set_vertex_buffer(0, buffer.slice(..));
			for command in commands {
				pass.set_pipeline(self.pipelines.get(command.key));
				pass.set_stencil_reference(u32::from(command.reference));
				let bindings = match command.picture {
					Some(id) => match self.pictures_loaded(id) {
						Some(loaded) => &loaded.bindings,
						None => continue,
					},
					None => &self.pictures.white().bindings,
				};
				pass.set_bind_group(1, bindings, &[]);
				pass.draw(command.first..command.first + command.count, 0..1);
			}
		}
		self.context.queue.submit([encoder.finish()]);
	}

	/// A picture uploaded earlier in this paint.
	fn pictures_loaded(
		&self,
		id: PictureId,
	) -> Option<&crate::pictures::GpuPicture> {
		self.pictures.loaded(id)
	}
}
