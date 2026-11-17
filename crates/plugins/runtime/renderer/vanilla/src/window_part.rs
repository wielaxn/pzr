//! The final pass of a canvas: the window's part of the canvas is copied out, then put through the final pass into the picture shown.

use std::sync::atomic::Ordering;

use pz_render_shared::aim_marker::MarkerDraw;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::lighting::vision_shadow::VisionShadow;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{canvas_floor_view, canvas_late_colour_view, canvas_late_depth_view};
use pz_render_shared::weather::WeatherFrame;

use crate::aim_marker_pass::{AimMarkerPass, MarkerTarget};
use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::fog_pass::FogDepth;
use crate::gpu_timer::GpuTimer;
use crate::model_pass::{BodyPlace, ModelPass, TileDepth, draw_bodies};
use crate::smooth_late_pass::{SmoothLatePass, SmoothLateTarget};
use crate::targets::{COLOUR_FORMAT, depth_format};
use crate::vision_polygon_pass::{PolygonTarget, VisionPolygonPass};
use crate::weather_pass::WeatherPass;
use crate::world_pass::{LateViews, WorldViews};

/// The texture the window's part of a canvas is copied into, with a view of it and its size.
struct PartTexture {
	view: wgpu::TextureView,
	texture: wgpu::Texture,
	/// The depth and stencil the bodies drawn over the part leave their depth in: cleared to the far plane (the bodies meet the canvas's own depth).
	depth: wgpu::TextureView,
	/// Where the bodies drawn over the part leave their share of the floor picture: the polygon has been laid by then, so nothing reads it.
	floor: wgpu::TextureView,
	size: (u32, u32),
}

/// The copy of the window's part of a canvas the final pass reads, kept for the next one of the same size.
#[derive(Default)]
pub struct WindowPart {
	held: Option<PartTexture>,
	/// The aim marker's pipeline and pictures, built when the first marker is drawn.
	marker: Option<AimMarkerPass>,
	/// The 3D pass of the bodies drawn over the part, built when the first body is drawn.
	bodies: Option<ModelPass>,
	/// Lays the vision polygon over the copied part, built when the first polygon is laid.
	polygon: Option<VisionPolygonPass>,
	/// Reads the late sprites smoothly when the part is shown zoomed in by a whole number, built when the first such part is shown.
	smooth_late: Option<SmoothLatePass>,
	/// The pictures that pass needs, kept for the next part of the same size.
	smooth_textures: Option<SmoothTextures>,
	/// Lays the weather over the copied part and keeps the layer's particles from picture to picture, built when the first weather is laid.
	weather: Option<WeatherPass>,
}

/// The pictures of the pass that reads the late sprites smoothly: the part before its bodies were drawn, the part of the late layer, and the picture
/// of the window's size the pass writes.
#[derive(Clone)]
struct SmoothTextures {
	picture: (u32, u32),
	window: (u32, u32),
	before_bodies: wgpu::Texture,
	late: wgpu::Texture,
	scaled: wgpu::Texture,
}

/// Where the part is in the canvas and where it goes.
pub struct PartToShow<'a> {
	pub canvas: &'a wgpu::Texture,
	/// The depth of the canvas's sprites: what the bodies drawn over the part meet.
	pub depth: &'a CanvasDepth,
	pub origin: (u32, u32),
	pub picture: (u32, u32),
	pub window: (u32, u32),
	/// The window pixels the picture sits right of its whole pixel (`Show::phase`).
	pub phase: (i32, i32),
	pub rules: &'a RenderRules,
	pub target: &'a wgpu::Texture,
	/// The vision polygon cast for the camera of the part: laid over the part's floors before the bodies are drawn (none: no polygon).
	pub polygon: Option<&'a VisionShadow>,
	/// The aim marker laid over the picture after the final pass, in drawing order.
	pub marker: &'a [MarkerDraw],
	/// The bodies drawn over the copied part, before the final pass (the canvas leaves them out), each hidden by the canvas's sprites that are nearer.
	pub bodies: &'a [PosedBody],
	/// The weather laid over the copied part, after the polygon and before the bodies (none: clear weather).
	pub weather: Option<&'a WeatherFrame>,
}

impl PartToShow<'_> {
	/// Whether the late sprites of the canvas are read smoothly at the window's resolution: the picture is enlarged by a whole number with square
	/// pixels (the part is smaller than the window and the zoom filter is not the stock's smooth one) and the rules ask for it.
	fn reads_late_sprites_smoothly(&self) -> bool {
		self.rules.late_objects_are_smooth_when_zoomed_in
			&& !self.rules.zoom_filter_is_the_stocks
			&& self.picture.0 < self.window.0
			&& self.picture.1 < self.window.1
	}
}

impl WindowPart {
	/// Copies the part out of the canvas and draws the final pass from the copy into the target; the pass is timed on the GPU when `timer`
	/// is switched on.
	pub fn show(
		&mut self,
		context: &GpuContext,
		final_pass: &FinalPass,
		timer: Option<&GpuTimer>,
		part: PartToShow<'_>,
	) {
		let (view, texture, depth, floor) = self.texture_for(context, part.picture);
		let timer = timer.filter(|t| t.enabled.load(Ordering::Relaxed));
		let mut encoder = context.device.create_command_encoder(&Default::default());
		encoder.copy_texture_to_texture(
			wgpu::TexelCopyTextureInfo {
				texture: part.canvas,
				mip_level: 0,
				origin: wgpu::Origin3d {
					x: part.origin.0,
					y: part.origin.1,
					z: 0,
				},
				aspect: wgpu::TextureAspect::All,
			},
			texture.as_image_copy(),
			wgpu::Extent3d {
				width: part.picture.0,
				height: part.picture.1,
				depth_or_array_layers: 1,
			},
		);
		if let Some(shadow) = part.polygon {
			self.lay_polygon(context, &mut encoder, &view, &part, shadow);
		}
		// pzr:dev D1002 the weather is laid over the copied part before the bodies the window draws while the camera moves, so those bodies stand over it
		if let Some(weather) = part.weather {
			self.lay_weather(context, &mut encoder, &view, &depth, &part, weather);
		}
		let smooth = part
			.reads_late_sprites_smoothly()
			.then(|| self.smooth_textures_for(context, part.picture, part.window));
		if let Some(smooth) = smooth.as_ref().filter(|_| !part.bodies.is_empty()) {
			copy_part(&mut encoder, &texture, &smooth.before_bodies, part.picture);
		}
		let views = WorldViews {
			colour: &view,
			floor: &floor,
			depth: &depth,
			late: None,
		};
		self.lay_bodies(context, &mut encoder, views, &part);
		let scaled =
			smooth.map(|smooth| self.lay_smooth_late(context, &mut encoder, &part, &texture, smooth));
		let output = part.target.create_view(&Default::default());
		final_pass.record(
			context,
			&mut encoder,
			scaled.as_ref().unwrap_or(&view),
			FinalPassTarget {
				output: &output,
				window: part.window,
				phase: if scaled.is_some() { (0, 0) } else { part.phase },
				timestamps: timer.map(GpuTimer::writes),
			},
			part.rules,
		);
		self.lay_marker(
			context,
			&mut encoder,
			MarkerTarget {
				world: &view,
				final_pass_settings: final_pass.settings(),
				output: &output,
			},
			part.marker,
		);
		if let Some(timer) = timer {
			timer.resolve(&mut encoder);
		}
		context.queue.submit([encoder.finish()]);
	}

	/// The pictures of the smooth pass for a part of `picture` pixels shown in a window of `window` pixels, made when the last ones were of other sizes.
	fn smooth_textures_for(
		&mut self,
		context: &GpuContext,
		picture: (u32, u32),
		window: (u32, u32),
	) -> SmoothTextures {
		let held_fits = |held: &SmoothTextures| held.picture == picture && held.window == window;
		if !self.smooth_textures.as_ref().is_some_and(held_fits) {
			let make = |label: &'static str, size: (u32, u32), usage: wgpu::TextureUsages| {
				context.device.create_texture(&wgpu::TextureDescriptor {
					label: Some(label),
					size: wgpu::Extent3d {
						width: size.0,
						height: size.1,
						depth_or_array_layers: 1,
					},
					mip_level_count: 1,
					sample_count: 1,
					dimension: wgpu::TextureDimension::D2,
					format: COLOUR_FORMAT,
					usage,
					view_formats: &[],
				})
			};
			let copied_to = wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING;
			self.smooth_textures = Some(SmoothTextures {
				picture,
				window,
				before_bodies: make("part before its bodies", picture, copied_to),
				late: make("late layer of the part", picture, copied_to),
				scaled: make(
					"part scaled to the window",
					window,
					wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
				),
			});
		}
		self.smooth_textures.clone().expect("the textures were just made")
	}

	/// Scales the part to the window with the late sprites smooth, and returns the picture the final pass takes in place of the part. A part with
	/// no body is its own picture before the bodies.
	fn lay_smooth_late(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		part: &PartToShow<'_>,
		world: &wgpu::Texture,
		smooth: SmoothTextures,
	) -> wgpu::TextureView {
		encoder.copy_texture_to_texture(
			wgpu::TexelCopyTextureInfo {
				texture: part.canvas,
				mip_level: 0,
				origin: wgpu::Origin3d {
					x: part.origin.0,
					y: part.origin.1,
					z: LATE_COLOUR_LAYER,
				},
				aspect: wgpu::TextureAspect::All,
			},
			smooth.late.as_image_copy(),
			wgpu::Extent3d {
				width: part.picture.0,
				height: part.picture.1,
				depth_or_array_layers: 1,
			},
		);
		// pzr:dev D900 the late sprites are read smoothly from the canvas's late layer over the ground recovered from the zoom-1 picture, where the stock redraws them at the window's scale
		let before_bodies = if part.bodies.is_empty() { world } else { &smooth.before_bodies };
		let scaled = smooth.scaled.create_view(&Default::default());
		self.smooth_late.get_or_insert_with(|| SmoothLatePass::new(context)).record(
			context,
			encoder,
			SmoothLateTarget {
				world: &world.create_view(&Default::default()),
				before_bodies: &before_bodies.create_view(&Default::default()),
				late: &smooth.late.create_view(&Default::default()),
				output: &scaled,
				window: part.window,
				phase: part.phase,
			},
		);
		scaled
	}

	/// Lays the weather over the copied part: its fog rows are tested against the part of the canvas's depth the part shows, and the layer keeps its
	/// particles from the part shown before.
	fn lay_weather(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		part_view: &wgpu::TextureView,
		part_depth: &wgpu::TextureView,
		part: &PartToShow<'_>,
		weather: &WeatherFrame,
	) {
		self.weather.get_or_insert_with(|| WeatherPass::new(context)).record(
			context,
			encoder,
			part_view,
			FogDepth::OfCanvas {
				canvas: &part.depth.texture,
				origin: part.origin,
				into: part_depth,
			},
			part.picture,
			weather,
		);
	}

	/// Lays the polygon over the copied part: the floors the canvas holds in it lose the polygon's share of their colour.
	fn lay_polygon(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		part_view: &wgpu::TextureView,
		part: &PartToShow<'_>,
		shadow: &VisionShadow,
	) {
		let floor = canvas_floor_view(part.canvas);
		self.polygon.get_or_insert_with(|| VisionPolygonPass::new(context)).record(
			context,
			encoder,
			&PolygonTarget {
				picture: part_view,
				floor: &floor,
				origin: part.origin,
				size: part.picture,
			},
			shadow,
		);
	}

	/// Draws the bodies over the copied part of the canvas, each at the place of its own placement and hidden by the sprites of the canvas that are
	/// nearer: the bodies' depth is counted from the key of the canvas and tested against the canvas's own depth at the pixels of the part, then
	/// against the late sprites the canvas holds in its late layers (hidden by one that is opaque, shown blended under one that is faint), so a
	/// body drawn here is the picture a canvas that held it would show.
	fn lay_bodies(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		views: WorldViews<'_>,
		part: &PartToShow<'_>,
	) {
		if part.bodies.is_empty() {
			return;
		}
		clear_depth(encoder, views.depth);
		let late_colour = canvas_late_colour_view(part.canvas);
		let late_depth = canvas_late_depth_view(part.canvas);
		let models = self.bodies.get_or_insert_with(|| ModelPass::new(context));
		draw_bodies(
			models,
			context,
			encoder,
			part.bodies,
			views,
			part.picture,
			BodyPlace {
				smallest_key: part.depth.smallest_key,
				tile_id: 0,
				region: None,
				tiles: Some(TileDepth {
					texture: &part.depth.texture,
					origin: part.origin,
					late: Some(LateViews {
						colour: &late_colour,
						depth: &late_depth,
					}),
				}),
			},
		);
	}

	/// Lays the aim marker over the final pass's picture: after the world's last pass and before anything of the interface (AR14).
	fn lay_marker(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		target: MarkerTarget<'_>,
		draws: &[MarkerDraw],
	) {
		if draws.is_empty() {
			return;
		}
		self.marker
			.get_or_insert_with(|| AimMarkerPass::new(context, COLOUR_FORMAT))
			.record(context, encoder, target, draws);
	}

	/// The texture the part is copied into (and a view of it), made when the last one was of another size.
	fn texture_for(
		&mut self,
		context: &GpuContext,
		size: (u32, u32),
	) -> (wgpu::TextureView, wgpu::Texture, wgpu::TextureView, wgpu::TextureView) {
		if self.held.as_ref().is_none_or(|part| part.size != size) {
			let texture = context.device.create_texture(&wgpu::TextureDescriptor {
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
				usage: wgpu::TextureUsages::COPY_DST
					| wgpu::TextureUsages::COPY_SRC
					| wgpu::TextureUsages::TEXTURE_BINDING
					| wgpu::TextureUsages::RENDER_ATTACHMENT,
				view_formats: &[],
			});
			let depth = context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("depth of the window part"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: depth_format(),
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT
					| wgpu::TextureUsages::TEXTURE_BINDING,
				view_formats: &[],
			});
			let floor = context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("floors of the window part"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: COLOUR_FORMAT,
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
				view_formats: &[],
			});
			self.held = Some(PartTexture {
				view: texture.create_view(&Default::default()),
				texture,
				depth: depth.create_view(&Default::default()),
				floor: floor.create_view(&Default::default()),
				size,
			});
		}
		let part = self.held.as_ref().expect("the texture was just made");
		(part.view.clone(), part.texture.clone(), part.depth.clone(), part.floor.clone())
	}
}

/// The layer of a canvas texture that holds the colour of the late sprites that cover a pixel (`pz_render_shared::view`).
const LATE_COLOUR_LAYER: u32 = 2;

/// Copies a whole part picture from one texture of its size to another.
fn copy_part(
	encoder: &mut wgpu::CommandEncoder,
	from: &wgpu::Texture,
	to: &wgpu::Texture,
	size: (u32, u32),
) {
	encoder.copy_texture_to_texture(
		from.as_image_copy(),
		to.as_image_copy(),
		wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
	);
}

/// A pass that sets the depth to the far plane and the stencil to nothing.
fn clear_depth(
	encoder: &mut wgpu::CommandEncoder,
	depth: &wgpu::TextureView,
) {
	let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
		label: Some("clear the depth of the window part"),
		color_attachments: &[],
		depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
			view: depth,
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
}
