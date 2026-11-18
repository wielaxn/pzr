//! The 3D pass: the characters drawn into the world picture after the tiles, with the depth the tiles left.
//!
//! The pass is a render pass of its own that loads the colour, depth and stencil the world pass stored and draws each character as a list of meshes
//! (the body, then its garments, beard and hair: `spec/render/models-assembly.md` MA8) through one camera and one depth rule
//! (`spec/render/models-scene.md` MS1, MS6 to MS9): a model pixel passes when it is strictly nearer than what the buffer holds, writes depth, is alpha
//! tested at 0.01 and blends by its alpha. It has a pipeline and a shader of its own (`shaders/character.wesl`). The meshes and textures are
//! uploaded once per model; the skin palette, the tint and the hue are uniforms of each mesh's draw, the placement is the character's.
//!
//! [`ModelPass::record`] draws a list of posed bodies into the colour and depth views of one picture, all of it or one region of it (a canvas that
//! draws a part again).

use std::collections::HashMap;
use std::sync::Arc;

use pz_render_shared::character_model::{BodyModel, ShadowCorner, SkinPalette, shadow_corners};
use pz_render_shared::frame::KEY_RANGE;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::PixelRegion;

use crate::shadow_pass::{ShadowDraw, ShadowPass, ShadowTarget};
use crate::targets::{COLOUR_FORMAT, RGBA_BYTES, depth_format};
use crate::world_pass::{LateViews, WorldViews};

const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/character.wgsl"));
/// Floats of a vertex as the shader reads it: position (3), normal (3), texture coordinate (2), four bone numbers (as u32) and four weights.
const VERTEX_BYTES: u64 = 64;
/// The skin palette of the shader (`pz-skeleton::SKIN_PALETTE_SIZE` matrices of 16 floats).
const PALETTE_BYTES: u64 = 60 * 64;
/// The body uniform: seven vectors, ten for the lights, the offscreen origin and the map to the canvas, four floats each.
const BODY_FLOATS: usize = (7 + 10 + 2) * 4;
/// The character's alpha when it is not fading (`models-scene.md` MS16 fades it; the fade is a later task).
const OPAQUE: f32 = 1.0;
/// The light on a body until the character lighting exists (`models-materials.md` MM15): ambient 1, no lamps, so every surface shows its texture's colour.
const FULL_AMBIENT: f32 = 1.0;
/// A light with no colour and radius 0 points up (MM15).
const NO_LIGHT_DIRECTION: [f32; 4] = [0.0, 1.0, 0.0, 0.0];

/// The depth the bodies are tested against when it is not the depth of the picture they are drawn into: the depth a canvas's sprites left, read
/// at the pixels of the part of the canvas the picture shows.
#[derive(Clone, Copy)]
pub struct TileDepth<'a> {
	/// The depth and stencil buffer of the canvas.
	pub texture: &'a wgpu::Texture,
	/// Where the picture's top-left pixel lies in it.
	pub origin: (u32, u32),
	/// The layers of the late sprites the canvas holds, which the body meets after the canvas's depth (`None`: the canvas has none, and only its
	/// depth hides the body).
	pub late: Option<LateViews<'a>>,
}

/// What the 3D pass draws into: the views of the picture, its size, the key the picture's depths are counted from, and the part to draw.
pub struct ModelTarget<'a> {
	pub colour: &'a wgpu::TextureView,
	/// The picture of what the floors contributed to the colour: a body covers the floor under it, so its share is taken out of it.
	pub floor: &'a wgpu::TextureView,
	/// The depth and stencil buffer the bodies leave their depth in.
	pub depth: &'a wgpu::TextureView,
	/// Where the bodies meet the sprites' depth: `None` in the depth the picture is drawn with, the sprites' own.
	pub tiles: Option<TileDepth<'a>>,
	pub size: (u32, u32),
	pub smallest_key: i32,
	/// The stencil number the body's pixels leave: the tile number of the body's footprint, as the capsule's sprite left it. A later sprite of
	/// another tile then meets the body by depth, not by the same-tile rule of the tile whose pixels were there before.
	pub tile_id: u32,
	/// `Some`: only the pixels of this region are drawn.
	pub region: Option<PixelRegion>,
}

/// One mesh of a character: its model, the palette of the pose, and the colour factors it is drawn with.
pub struct MeshDraw<'a> {
	pub model: &'a Arc<BodyModel>,
	pub palette: &'a SkinPalette,
	pub tint: [f32; 3],
	pub hue: f32,
}

/// How the picture a body is drawn into maps to the world picture its depth and late layers are read in, when the picture is the window's and the world
/// picture is smaller (zoomed in): the body is drawn at the window's resolution and still hidden by the sprites of the world picture under each pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureScale {
	/// Pixels of the target picture to a pixel of the world picture: the reciprocal of the zoom (1: the body is drawn into the world picture itself).
	pub magnification: f32,
	/// The target pixels the world picture sits right of its whole pixel: a target pixel reads the world pixel under it once the picture is moved by this.
	pub phase: (f32, f32),
}

impl PictureScale {
	/// The body is drawn into the world picture itself.
	pub const NONE: PictureScale = PictureScale {
		magnification: 1.0,
		phase: (0.0, 0.0),
	};
}

/// The light on a body: the ambient colour and the five lights, each a direction in the model's frame and a colour (`models-materials.md` MM14, MM15).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyLighting {
	pub ambient: [f32; 3],
	pub direction: [[f32; 4]; 5],
	pub colour: [[f32; 4]; 5],
}

impl BodyLighting {
	/// Every surface shows its texture's colour (ambient 1, no lamps), as the world picture draws the played character until its lighting exists.
	pub const FULL_AMBIENT: BodyLighting = BodyLighting {
		ambient: [FULL_AMBIENT; 3],
		direction: [NO_LIGHT_DIRECTION; 5],
		colour: [[0.0; 4]; 5],
	};
}

/// A character of the picture: its meshes in drawing order and where and how it stands.
pub struct BodyDraw<'a> {
	pub meshes: Vec<MeshDraw<'a>>,
	pub rows: [[f32; 4]; 3],
	/// The rectangle of the canvas the body can reach (its footprint): x and y of the top-left corner, which may lie outside the canvas, and the size.
	pub area: (i32, i32, u32, u32),
	/// Where the picture's top-left pixel lies in the depth the body is tested against.
	pub depth_origin: (u32, u32),
	/// Whether the body meets the late sprites' layers of a canvas.
	pub meets_late_layers: bool,
	pub lighting: BodyLighting,
	/// How a pixel of the picture maps to the pixel of the canvas its depth is read at.
	pub scale: PictureScale,
	/// The shadow on the ground, laid before the body; `None`: none.
	pub shadow: Option<ShadowDraw<'a>>,
}

impl<'a> BodyDraw<'a> {
	/// The draw of a posed body in a picture whose depths are counted from `smallest_key`, tested against the depth that starts at `depth_origin`,
	/// at the place `scale` says the picture is to the world picture.
	pub fn of(
		body: &'a PosedBody,
		smallest_key: i32,
		depth_origin: (u32, u32),
		meets_late_layers: bool,
		scale: PictureScale,
	) -> BodyDraw<'a> {
		BodyDraw {
			meshes: body
				.meshes
				.iter()
				.map(|mesh| MeshDraw {
					model: &mesh.model,
					palette: &mesh.palette,
					tint: mesh.tint,
					hue: mesh.hue,
				})
				.collect(),
			rows: scaled_rows(body.placement.rows(smallest_key), scale),
			area: scaled_area(body, scale),
			depth_origin,
			meets_late_layers,
			lighting: BodyLighting::FULL_AMBIENT,
			scale,
			shadow: body.shadow.as_ref().map(|shadow| ShadowDraw {
				texture: &shadow.texture,
				corners: scaled_corners(
					shadow_corners(&body.placement, shadow.reach, shadow.height_levels, smallest_key),
					scale,
				),
				strength: shadow.strength,
				scale,
			}),
		}
	}
}

/// The map from a body point to (pixel x, pixel y, key) with the pixels counted in the target picture: the pixels of the world picture times the magnification.
fn scaled_rows(
	mut rows: [[f32; 4]; 3],
	scale: PictureScale,
) -> [[f32; 4]; 3] {
	for row in &mut rows[..2] {
		for value in row.iter_mut() {
			*value *= scale.magnification;
		}
	}
	rows
}

/// The rectangle of the target picture the body can reach: its footprint's, which is given in world pixels, times the magnification (a pixel wider each way).
fn scaled_area(
	body: &PosedBody,
	scale: PictureScale,
) -> (i32, i32, u32, u32) {
	let extent = &body.footprint.extent;
	let m = scale.magnification;
	if m == 1.0 {
		return (
			(body.placement.feet_pixel.0 - extent.half_width as f32) as i32,
			(body.placement.feet_pixel.1 - extent.above_feet as f32) as i32,
			2 * extent.half_width,
			extent.above_feet + extent.below_feet,
		);
	}
	let left = ((body.placement.feet_pixel.0 - extent.half_width as f32) * m).floor() as i32 - 1;
	let top = ((body.placement.feet_pixel.1 - extent.above_feet as f32) * m).floor() as i32 - 1;
	let width = (2.0 * extent.half_width as f32 * m).ceil() as u32 + 3;
	let height = ((extent.above_feet + extent.below_feet) as f32 * m).ceil() as u32 + 3;
	(left, top, width, height)
}

fn scaled_corners(
	mut corners: [ShadowCorner; 4],
	scale: PictureScale,
) -> [ShadowCorner; 4] {
	for corner in &mut corners {
		corner.place.x *= scale.magnification;
		corner.place.y *= scale.magnification;
	}
	corners
}

/// Where and against what a list of bodies is drawn into a picture.
#[derive(Clone, Copy)]
pub struct BodyPlace<'a> {
	/// The key the picture's depths are counted from (`DepthReferences::smallest_key`).
	pub smallest_key: i32,
	/// The stencil number the bodies' pixels leave.
	pub tile_id: u32,
	/// `Some`: only this region of the picture is drawn.
	pub region: Option<PixelRegion>,
	/// `None`: the bodies meet the depth the picture was drawn with; `Some`: another depth, the sprites' of the canvas the picture is a part of.
	pub tiles: Option<TileDepth<'a>>,
	/// What the picture is to the world picture the bodies' depth is read in.
	pub scale: PictureScale,
}

/// Draws posed bodies into a picture of `size`, all of it or its region: the step between the two halves of the world pass, or the bodies a window
/// lays over the part of a canvas.
pub fn draw_bodies(
	pass: &mut ModelPass,
	context: &GpuContext,
	encoder: &mut wgpu::CommandEncoder,
	bodies: &[PosedBody],
	views: WorldViews<'_>,
	size: (u32, u32),
	place: BodyPlace<'_>,
) {
	let depth_origin = place.tiles.map_or((0, 0), |tiles| tiles.origin);
	let meets_late_layers = place.tiles.is_some_and(|tiles| tiles.late.is_some());
	let draws: Vec<BodyDraw<'_>> = bodies
		.iter()
		.map(|body| BodyDraw::of(body, place.smallest_key, depth_origin, meets_late_layers, place.scale))
		.collect();
	pass.record(
		context,
		encoder,
		&draws,
		&ModelTarget {
			colour: views.colour,
			floor: views.floor,
			depth: views.depth,
			tiles: place.tiles,
			size,
			smallest_key: place.smallest_key,
			tile_id: place.tile_id,
			region: place.region,
		},
	);
}

/// The pixels of the picture the body can change: its footprint's rectangle, cut to the picture and to the region drawn again.
fn body_rect(
	body: &BodyDraw<'_>,
	target: &ModelTarget<'_>,
) -> Option<(u32, u32, u32, u32)> {
	let (x, y, w, h) = body.area;
	let left = x.max(0);
	let top = y.max(0);
	let right = (x + w as i32).min(target.size.0 as i32);
	let bottom = (y + h as i32).min(target.size.1 as i32);
	if right <= left || bottom <= top {
		return None;
	}
	let mut rect = (left as u32, top as u32, (right - left) as u32, (bottom - top) as u32);
	if let Some(region) = target.region {
		let (rl, rt) = (rect.0.max(region.x), rect.1.max(region.y));
		let (rr, rb) = (
			(rect.0 + rect.2).min(region.x + region.width),
			(rect.1 + rect.3).min(region.y + region.height),
		);
		if rr <= rl || rb <= rt {
			return None;
		}
		rect = (rl, rt, rr - rl, rb - rt);
	}
	Some(rect)
}

/// Samples a pixel the body is drawn with before they are resolved: the inside of the body is smooth where meshes overlap, and the silhouette is cut at half
/// covered (`character/composite.wesl`), hard as the stock's is.
// pzr:dev D1291 the body's silhouette is cut where half of four samples cover a pixel and its inside is resolved from the four, where the stock's way of drawing a hard silhouette is not known
const SAMPLES: u32 = 4;
/// The format of the body's samples: premultiplied colour, and the depth key relative to the feet with the share of samples covered (16-bit floats resolve).
const KEY_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const BODY_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The pipelines of the 3D pass and the models on the GPU.
pub struct ModelPass {
	layout: wgpu::BindGroupLayout,
	composite_layout: wgpu::BindGroupLayout,
	pipeline: wgpu::RenderPipeline,
	composite_pipeline: wgpu::RenderPipeline,
	sampler: wgpu::Sampler,
	/// The uploaded models, by the address of the shared model (kept alive here, so the address is never reused).
	uploaded: HashMap<usize, GpuBody>,
	/// The samples and resolved pictures of the last body size drawn.
	offscreen: Option<Offscreen>,
	/// What the late layers' bindings hold for a body that meets none: one texel of nothing.
	no_late_layer: wgpu::TextureView,
	/// The shadows on the ground, laid before each body.
	shadows: ShadowPass,
}

struct GpuBody {
	/// Keeps the model alive for as long as its address is a key.
	_model: Arc<BodyModel>,
	vertices: wgpu::Buffer,
	indices: wgpu::Buffer,
	index_count: u32,
	texture: wgpu::TextureView,
}

/// The pictures a body is drawn into before it joins the canvas: its samples, and what the samples resolve to.
struct Offscreen {
	size: (u32, u32),
	colour_samples: wgpu::TextureView,
	colour: wgpu::TextureView,
	key_samples: wgpu::TextureView,
	key: wgpu::TextureView,
	depth_samples: wgpu::TextureView,
}

impl ModelPass {
	/// Builds the pipelines on a device.
	pub fn new(context: &GpuContext) -> ModelPass {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("character shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let layout = device.create_bind_group_layout(&bind_group_layout_description());
		let composite_layout = device.create_bind_group_layout(&composite_layout_description());
		let layout_of = |label, bind_group: &wgpu::BindGroupLayout| {
			device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
				label: Some(label),
				bind_group_layouts: &[Some(bind_group)],
				immediate_size: 0,
			})
		};
		ModelPass {
			shadows: ShadowPass::new(context),
			pipeline: make_pipeline(
				device,
				&module,
				&layout_of("character pipeline layout", &layout),
			),
			composite_pipeline: make_composite_pipeline(
				device,
				&module,
				&layout_of("character composite layout", &composite_layout),
			),
			sampler: device.create_sampler(&wgpu::SamplerDescriptor {
				label: Some("skin sampler"),
				mag_filter: wgpu::FilterMode::Linear,
				min_filter: wgpu::FilterMode::Linear,
				..Default::default()
			}),
			layout,
			composite_layout,
			uploaded: HashMap::new(),
			offscreen: None,
			no_late_layer: crate::targets::upload_texture(
				context,
				"no late layer",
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

	/// Draws the bodies into the target, in the order given: each into samples of its own, resolved, then over the canvas.
	pub fn record(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		bodies: &[BodyDraw<'_>],
		target: &ModelTarget<'_>,
	) {
		let tile_depth = target.tiles.map_or_else(|| target.depth.texture(), |tiles| tiles.texture);
		let canvas_depth = tile_depth.create_view(&wgpu::TextureViewDescriptor {
			aspect: wgpu::TextureAspect::DepthOnly,
			..Default::default()
		});
		let late = target.tiles.and_then(|tiles| tiles.late);
		for body in bodies {
			if body.meshes.is_empty() {
				continue;
			}
			self.lay_shadow(context, encoder, body, target, &canvas_depth, late);
			// pzr:dev D125 all meshes of a character go into one picture of samples composed once over the world picture, with each mesh's tint and hue applied by the shader to its texture file
			let size = (body.area.2, body.area.3);
			if self.offscreen.as_ref().is_none_or(|have| have.size != size) {
				self.offscreen = Some(Offscreen::new(&context.device, size));
			}
			let keys: Vec<usize> =
				body.meshes.iter().map(|mesh| self.upload(context, mesh.model)).collect();
			let (mesh_groups, composite_group) =
				self.bind_groups(context, body, (&canvas_depth, late), &keys);
			let offscreen = self.offscreen.as_ref().expect("the offscreen pictures were just made");
			let drawn: Vec<(&wgpu::BindGroup, &GpuBody)> = mesh_groups
				.iter()
				.zip(&keys)
				.map(|(group, key)| (group, &self.uploaded[key]))
				.collect();
			self.draw_samples(encoder, offscreen, &drawn);
			self.composite(encoder, &composite_group, body, target);
		}
	}

	/// The meshes of the body into its samples in the order given, resolved into the offscreen pictures: cleared to nothing, tested against the
	/// canvas's depth by the shader and against each other's depth by the samples' own buffer.
	fn draw_samples(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		offscreen: &Offscreen,
		meshes: &[(&wgpu::BindGroup, &GpuBody)],
	) {
		let clear = wgpu::Operations {
			load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
			store: wgpu::StoreOp::Discard,
		};
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("character samples"),
			color_attachments: &[
				Some(wgpu::RenderPassColorAttachment {
					view: &offscreen.colour_samples,
					depth_slice: None,
					resolve_target: Some(&offscreen.colour),
					ops: clear,
				}),
				Some(wgpu::RenderPassColorAttachment {
					view: &offscreen.key_samples,
					depth_slice: None,
					resolve_target: Some(&offscreen.key),
					ops: clear,
				}),
			],
			depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
				view: &offscreen.depth_samples,
				depth_ops: Some(wgpu::Operations {
					load: wgpu::LoadOp::Clear(1.0),
					store: wgpu::StoreOp::Discard,
				}),
				stencil_ops: None,
			}),
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_pipeline(&self.pipeline);
		for (group, model) in meshes {
			pass.set_bind_group(0, *group, &[]);
			pass.set_vertex_buffer(0, model.vertices.slice(..));
			pass.set_index_buffer(model.indices.slice(..), wgpu::IndexFormat::Uint32);
			pass.draw_indexed(0..model.index_count, 0, 0..1);
		}
	}

	/// The body's shadow over the picture, in the rectangle the body's footprint covers.
	fn lay_shadow(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		body: &BodyDraw<'_>,
		target: &ModelTarget<'_>,
		canvas_depth: &wgpu::TextureView,
		late: Option<LateViews<'_>>,
	) {
		let (Some(shadow), Some(rect)) = (&body.shadow, body_rect(body, target)) else {
			return;
		};
		self.shadows.record(
			context,
			encoder,
			shadow,
			&ShadowTarget {
				colour: target.colour,
				floor: target.floor,
				size: target.size,
				depth: canvas_depth,
				depth_origin: body.depth_origin,
				late,
				rect,
			},
		);
	}

	/// The resolved body over the canvas, in the rectangle of the body (and the region, when only a part is drawn again): its depth and the stencil
	/// number of its footprint where any sample was covered.
	fn composite(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		group: &wgpu::BindGroup,
		body: &BodyDraw<'_>,
		target: &ModelTarget<'_>,
	) {
		let Some(rect) = body_rect(body, target) else {
			return;
		};
		let (x, y, w, h) = body.area;
		let (left, top) = (x.max(0), y.max(0));
		let (right, bottom) = ((x + w as i32).min(target.size.0 as i32), (y + h as i32).min(target.size.1 as i32));
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("character composite"),
			color_attachments: &[
				Some(wgpu::RenderPassColorAttachment {
					view: target.colour,
					depth_slice: None,
					resolve_target: None,
					ops: wgpu::Operations {
						load: wgpu::LoadOp::Load,
						store: wgpu::StoreOp::Store,
					},
				}),
				Some(wgpu::RenderPassColorAttachment {
					view: target.floor,
					depth_slice: None,
					resolve_target: None,
					ops: wgpu::Operations {
						load: wgpu::LoadOp::Load,
						store: wgpu::StoreOp::Store,
					},
				}),
			],
			depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
				view: target.depth,
				depth_ops: Some(wgpu::Operations {
					load: wgpu::LoadOp::Load,
					store: wgpu::StoreOp::Store,
				}),
				stencil_ops: Some(wgpu::Operations {
					load: wgpu::LoadOp::Load,
					store: wgpu::StoreOp::Store,
				}),
			}),
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_viewport(
			left as f32,
			top as f32,
			(right - left) as f32,
			(bottom - top) as f32,
			0.0,
			1.0,
		);
		pass.set_scissor_rect(rect.0, rect.1, rect.2, rect.3);
		pass.set_pipeline(&self.composite_pipeline);
		pass.set_stencil_reference(target.tile_id);
		pass.set_bind_group(0, group, &[]);
		pass.draw(0..3, 0..1);
	}

	/// Uploads the model the first time it is drawn; the key it is kept under.
	fn upload(
		&mut self,
		context: &GpuContext,
		model: &Arc<BodyModel>,
	) -> usize {
		let key = Arc::as_ptr(model) as usize;
		self.uploaded.entry(key).or_insert_with(|| upload_model(context, model));
		key
	}

	/// The bindings of each mesh's samples and of the body's composite: the uniform of the body (its placement) is the same in all of them, with the
	/// mesh's tint and hue in the mesh's own.
	fn bind_groups(
		&self,
		context: &GpuContext,
		body: &BodyDraw<'_>,
		(canvas_depth, late): (&wgpu::TextureView, Option<LateViews<'_>>),
		keys: &[usize],
	) -> (Vec<wgpu::BindGroup>, wgpu::BindGroup) {
		let device = &context.device;
		let uniform = |label: &str, bytes: &[u8]| {
			let buffer = device.create_buffer(&wgpu::BufferDescriptor {
				label: Some(label),
				size: bytes.len() as u64,
				usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
				mapped_at_creation: false,
			});
			context.queue.write_buffer(&buffer, 0, bytes);
			buffer
		};
		let offscreen = self.offscreen.as_ref().expect("the offscreen pictures exist");
		let late_colour = late.map_or(&self.no_late_layer, |late| late.colour);
		let late_depth = late.map_or(&self.no_late_layer, |late| late.depth);
		let mut groups = Vec::with_capacity(body.meshes.len());
		for (mesh, key) in body.meshes.iter().zip(keys) {
			let body_buffer = uniform("body uniforms", &body_bytes(body, mesh));
			let palette_buffer = uniform("skin palette", &palette_bytes(mesh.palette));
			groups.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
				label: Some("character bindings"),
				layout: &self.layout,
				entries: &[
					entry(0, body_buffer.as_entire_binding()),
					entry(1, palette_buffer.as_entire_binding()),
					entry(2, wgpu::BindingResource::TextureView(&self.uploaded[key].texture)),
					entry(3, wgpu::BindingResource::Sampler(&self.sampler)),
					entry(4, wgpu::BindingResource::TextureView(canvas_depth)),
					entry(7, wgpu::BindingResource::TextureView(late_colour)),
					entry(8, wgpu::BindingResource::TextureView(late_depth)),
				],
			}));
		}
		// the composite reads only the placement, which every mesh's uniform holds alike
		let composite_buffer = uniform("composite uniforms", &body_bytes(body, &body.meshes[0]));
		let composite = device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("character composite bindings"),
			layout: &self.composite_layout,
			entries: &[
				entry(0, composite_buffer.as_entire_binding()),
				entry(5, wgpu::BindingResource::TextureView(&offscreen.colour)),
				entry(6, wgpu::BindingResource::TextureView(&offscreen.key)),
			],
		});
		(groups, composite)
	}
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

impl Offscreen {
	fn new(
		device: &wgpu::Device,
		size: (u32, u32),
	) -> Offscreen {
		let make = |label: &str, format, samples, usage| {
			device
				.create_texture(&wgpu::TextureDescriptor {
					label: Some(label),
					size: wgpu::Extent3d {
						width: size.0,
						height: size.1,
						depth_or_array_layers: 1,
					},
					mip_level_count: 1,
					sample_count: samples,
					dimension: wgpu::TextureDimension::D2,
					format,
					usage,
					view_formats: &[],
				})
				.create_view(&Default::default())
		};
		let target = wgpu::TextureUsages::RENDER_ATTACHMENT;
		let resolved = target | wgpu::TextureUsages::TEXTURE_BINDING;
		Offscreen {
			size,
			colour_samples: make("body colour samples", COLOUR_FORMAT, SAMPLES, target),
			colour: make("body colour", COLOUR_FORMAT, 1, resolved),
			key_samples: make("body key samples", KEY_FORMAT, SAMPLES, target),
			key: make("body key", KEY_FORMAT, 1, resolved),
			depth_samples: make("body depth samples", BODY_DEPTH_FORMAT, SAMPLES, target),
		}
	}
}

fn layout_entry(
	binding: u32,
	visibility: wgpu::ShaderStages,
	ty: wgpu::BindingType,
) -> wgpu::BindGroupLayoutEntry {
	wgpu::BindGroupLayoutEntry {
		binding,
		visibility,
		ty,
		count: None,
	}
}

fn uniform_binding() -> wgpu::BindingType {
	wgpu::BindingType::Buffer {
		ty: wgpu::BufferBindingType::Uniform,
		has_dynamic_offset: false,
		min_binding_size: None,
	}
}

fn texture_binding(sample_type: wgpu::TextureSampleType) -> wgpu::BindingType {
	wgpu::BindingType::Texture {
		sample_type,
		view_dimension: wgpu::TextureViewDimension::D2,
		multisampled: false,
	}
}

fn bind_group_layout_description() -> wgpu::BindGroupLayoutDescriptor<'static> {
	let entries: &'static [wgpu::BindGroupLayoutEntry] = Box::leak(Box::new([
		layout_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, uniform_binding()),
		layout_entry(1, wgpu::ShaderStages::VERTEX, uniform_binding()),
		layout_entry(
			2,
			wgpu::ShaderStages::FRAGMENT,
			texture_binding(wgpu::TextureSampleType::Float {
				filterable: true,
			}),
		),
		layout_entry(
			3,
			wgpu::ShaderStages::FRAGMENT,
			wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
		),
		layout_entry(
			4,
			wgpu::ShaderStages::FRAGMENT,
			texture_binding(wgpu::TextureSampleType::Depth),
		),
		layout_entry(
			7,
			wgpu::ShaderStages::FRAGMENT,
			texture_binding(wgpu::TextureSampleType::Float {
				filterable: false,
			}),
		),
		layout_entry(
			8,
			wgpu::ShaderStages::FRAGMENT,
			texture_binding(wgpu::TextureSampleType::Float {
				filterable: false,
			}),
		),
	]));
	wgpu::BindGroupLayoutDescriptor {
		label: Some("character bindings"),
		entries,
	}
}

fn composite_layout_description() -> wgpu::BindGroupLayoutDescriptor<'static> {
	let unfiltered = wgpu::TextureSampleType::Float {
		filterable: false,
	};
	let entries: &'static [wgpu::BindGroupLayoutEntry] = Box::leak(Box::new([
		layout_entry(0, wgpu::ShaderStages::FRAGMENT, uniform_binding()),
		layout_entry(5, wgpu::ShaderStages::FRAGMENT, texture_binding(unfiltered)),
		layout_entry(6, wgpu::ShaderStages::FRAGMENT, texture_binding(unfiltered)),
	]));
	wgpu::BindGroupLayoutDescriptor {
		label: Some("character composite bindings"),
		entries,
	}
}

/// The body's samples: depth test against its own samples (`Less`, the canvas's depth is tested in the shader). The colour is premultiplied and
/// blends over what a mesh drawn before it left in the sample (`models-scene.md` MS9; the order of the meshes matters where a texture is translucent);
/// the depth key is the nearest surface's.
fn make_pipeline(
	device: &wgpu::Device,
	module: &wgpu::ShaderModule,
	layout: &wgpu::PipelineLayout,
) -> wgpu::RenderPipeline {
	let attributes = wgpu::vertex_attr_array![
		0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32x4, 4 => Float32x4
	];
	device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("character pipeline"),
		layout: Some(layout),
		vertex: wgpu::VertexState {
			module,
			entry_point: Some("vertex_main"),
			compilation_options: Default::default(),
			buffers: &[Some(wgpu::VertexBufferLayout {
				array_stride: VERTEX_BYTES,
				step_mode: wgpu::VertexStepMode::Vertex,
				attributes: &attributes,
			})],
		},
		primitive: wgpu::PrimitiveState {
			front_face: FRONT_FACE,
			cull_mode: Some(wgpu::Face::Back),
			..Default::default()
		},
		depth_stencil: Some(wgpu::DepthStencilState {
			format: BODY_DEPTH_FORMAT,
			depth_write_enabled: Some(true),
			depth_compare: Some(wgpu::CompareFunction::Less),
			stencil: wgpu::StencilState::default(),
			bias: wgpu::DepthBiasState::default(),
		}),
		multisample: wgpu::MultisampleState {
			count: SAMPLES,
			..Default::default()
		},
		fragment: Some(wgpu::FragmentState {
			module,
			entry_point: Some("fragment_main"),
			compilation_options: Default::default(),
			targets: &[
				Some(wgpu::ColorTargetState {
					format: COLOUR_FORMAT,
					blend: Some(wgpu::BlendState {
						color: PREMULTIPLIED_OVER,
						alpha: PREMULTIPLIED_OVER,
					}),
					write_mask: wgpu::ColorWrites::ALL,
				}),
				Some(wgpu::ColorTargetState {
					format: KEY_FORMAT,
					blend: None,
					write_mask: wgpu::ColorWrites::ALL,
				}),
			],
		}),
		multiview_mask: None,
		cache: None,
	})
}

/// The composite: the resolved body over the canvas (premultiplied blend), writing the body's depth and leaving the stencil number of its footprint.
fn make_composite_pipeline(
	device: &wgpu::Device,
	module: &wgpu::ShaderModule,
	layout: &wgpu::PipelineLayout,
) -> wgpu::RenderPipeline {
	let replace = wgpu::StencilFaceState {
		compare: wgpu::CompareFunction::Always,
		fail_op: wgpu::StencilOperation::Keep,
		depth_fail_op: wgpu::StencilOperation::Keep,
		pass_op: wgpu::StencilOperation::Replace,
	};
	let over = PREMULTIPLIED_OVER;
	device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("character composite pipeline"),
		layout: Some(layout),
		vertex: wgpu::VertexState {
			module,
			entry_point: Some("vertex_composite"),
			compilation_options: Default::default(),
			buffers: &[],
		},
		primitive: wgpu::PrimitiveState::default(),
		depth_stencil: Some(wgpu::DepthStencilState {
			format: depth_format(),
			depth_write_enabled: Some(true),
			depth_compare: Some(wgpu::CompareFunction::Always),
			stencil: wgpu::StencilState {
				front: replace,
				back: replace,
				read_mask: 0xFF,
				write_mask: 0xFF,
			},
			bias: wgpu::DepthBiasState::default(),
		}),
		multisample: wgpu::MultisampleState::default(),
		fragment: Some(wgpu::FragmentState {
			module,
			entry_point: Some("fragment_composite"),
			compilation_options: Default::default(),
			// the colour picture and the picture of the floors' contribution to it
			targets: &[Some(composite_target(over)), Some(composite_target(over))],
		}),
		multiview_mask: None,
		cache: None,
	})
}

fn composite_target(over: wgpu::BlendComponent) -> wgpu::ColorTargetState {
	wgpu::ColorTargetState {
		format: COLOUR_FORMAT,
		blend: Some(wgpu::BlendState {
			color: over,
			alpha: over,
		}),
		write_mask: wgpu::ColorWrites::ALL,
	}
}

/// A premultiplied colour over what is there: the colour as it is plus what is there by one minus the alpha.
const PREMULTIPLIED_OVER: wgpu::BlendComponent = wgpu::BlendComponent {
	src_factor: wgpu::BlendFactor::One,
	dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
	operation: wgpu::BlendOperation::Add,
};

/// Which winding is the front of a triangle on screen: the file's triangles are clockwise seen from the front, and the camera mirrors x.
const FRONT_FACE: wgpu::FrontFace = wgpu::FrontFace::Cw;

fn upload_model(
	context: &GpuContext,
	model: &Arc<BodyModel>,
) -> GpuBody {
	let device = &context.device;
	let mut vertex_bytes = Vec::with_capacity(model.vertices.len() * VERTEX_BYTES as usize);
	for vertex in &model.vertices {
		for value in vertex.position.iter().chain(&vertex.normal).chain(&vertex.uv) {
			vertex_bytes.extend_from_slice(&value.to_le_bytes());
		}
		for bone in vertex.bones {
			vertex_bytes.extend_from_slice(&bone.to_le_bytes());
		}
		for weight in vertex.weights {
			vertex_bytes.extend_from_slice(&weight.to_le_bytes());
		}
	}
	let index_bytes: Vec<u8> = model.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
	let make = |label: &str, usage, bytes: &[u8]| {
		let buffer = device.create_buffer(&wgpu::BufferDescriptor {
			label: Some(label),
			size: bytes.len() as u64,
			usage: usage | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		context.queue.write_buffer(&buffer, 0, bytes);
		buffer
	};
	let size = wgpu::Extent3d {
		width: model.texture.width,
		height: model.texture.height,
		depth_or_array_layers: 1,
	};
	let texture = crate::targets::upload_texture(
		context,
		"skin texture",
		wgpu::TextureFormat::Rgba8Unorm,
		size,
		&model.texture.pixels,
		RGBA_BYTES,
	);
	GpuBody {
		_model: model.clone(),
		vertices: make("body vertices", wgpu::BufferUsages::VERTEX, &vertex_bytes),
		indices: make("body indices", wgpu::BufferUsages::INDEX, &index_bytes),
		index_count: model.indices.len() as u32,
		texture: texture.create_view(&Default::default()),
	}
}

/// The uniform of one mesh of a body in the order of the shader's `Body` struct: the body's placement, the mesh's tint and hue.
fn body_bytes(
	body: &BodyDraw<'_>,
	mesh: &MeshDraw<'_>,
) -> Vec<u8> {
	let mut floats: Vec<f32> = Vec::with_capacity(BODY_FLOATS);
	for row in body.rows {
		floats.extend_from_slice(&row);
	}
	floats.extend_from_slice(&[body.area.2 as f32, body.area.3 as f32, KEY_RANGE, 0.0]);
	floats.extend_from_slice(&[OPAQUE, mesh.hue, f32::from(u8::from(body.meets_late_layers)), 0.0]);
	floats.extend_from_slice(&[mesh.tint[0], mesh.tint[1], mesh.tint[2], 1.0]);
	let lighting = &body.lighting;
	floats.extend_from_slice(&[lighting.ambient[0], lighting.ambient[1], lighting.ambient[2], 0.0]);
	for direction in &lighting.direction {
		floats.extend_from_slice(direction);
	}
	for colour in &lighting.colour {
		floats.extend_from_slice(colour);
	}
	floats.extend_from_slice(&[
		body.area.0 as f32,
		body.area.1 as f32,
		body.depth_origin.0 as f32,
		body.depth_origin.1 as f32,
	]);
	floats.extend_from_slice(&[1.0 / body.scale.magnification, 1.0 / body.scale.magnification, body.scale.phase.0, body.scale.phase.1]);
	floats.iter().flat_map(|f| f.to_le_bytes()).collect()
}

/// The palette padded to the shader's 60 matrices with identities.
fn palette_bytes(palette: &SkinPalette) -> Vec<u8> {
	let identity = pz_render_shared::character_model::SkinPalette::identity(1).matrices[0];
	let mut bytes = Vec::with_capacity(PALETTE_BYTES as usize);
	for index in 0..60 {
		let matrix = palette.matrices.get(index).unwrap_or(&identity);
		bytes.extend(matrix.iter().flat_map(|f| f.to_le_bytes()));
	}
	bytes
}
