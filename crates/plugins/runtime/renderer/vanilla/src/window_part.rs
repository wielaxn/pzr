//! The final pass of a canvas: the window's part of the canvas is copied out, then put through the final pass into the picture shown.

use std::sync::atomic::Ordering;

use pz_render_shared::aim_marker::MarkerDraw;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::lighting::vision_shadow::VisionShadow;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::types::canvas::CanvasOutlines;
use pz_render_shared::view::{
	canvas_floor_view, canvas_late_colour_view, canvas_late_depth_view, canvas_outline_view,
};
use pz_render_shared::weather::WeatherFrame;

use crate::aim_marker_pass::{AimMarkerPass, MarkerTarget};
use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::fog_pass::FogDepth;
use crate::gpu_timer::GpuTimer;
use crate::model_pass::{BodyPlace, ModelPass, PictureScale, TileDepth, draw_bodies};
use crate::outline_pass::{OutlinePass, OutlineTarget};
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
	/// The pictures the bodies are drawn with over a part scaled by the final pass's filter, kept for the next one of the same window.
	window_scale_textures: Option<WindowScaleTextures>,
	/// Lays the weather over the copied part and keeps the layer's particles from picture to picture, built when the first weather is laid.
	weather: Option<WeatherPass>,
	/// Thickens the silhouettes of the canvas's outlines and lays them over the picture, built when the first outline is laid.
	outline: Option<OutlinePass>,
	/// The picture of the bodies the outlines of objects behind the character are cut by, kept for the next one of the same window.
	cut_textures: Option<WindowScaleTextures>,
}

/// The pictures the bodies are drawn at the window's resolution with: the part scaled to the window, and the depth and floor pictures of that size the bodies are
/// drawn over it with.
#[derive(Clone)]
struct WindowScaleTextures {
	window: (u32, u32),
	scaled: wgpu::Texture,
	bodies_depth: wgpu::Texture,
	bodies_floor: wgpu::Texture,
}

/// The pictures of the pass that reads the late sprites smoothly: the part of the late layer and the pictures of the window's size the bodies are drawn with.
#[derive(Clone)]
struct SmoothTextures {
	picture: (u32, u32),
	late: wgpu::Texture,
	window_scale: WindowScaleTextures,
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
	/// How far the picture is moved toward its own luminance after the colour curve (`Show::season_tint`).
	pub season_tint: f32,
	/// What the canvas holds of outlines (`Show::outlines`) and the zoom the picture is shown at.
	pub outlines: CanvasOutlines,
	pub zoom: f32,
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

impl PartToShow<'_> {
	/// Whether the bodies are drawn over the part after the final pass's filter has scaled it to the window (at every level the stock's averaging filter scales: 0.75
	/// and zoomed out), not into the part before: the rule of `rules_for_zoom` of the window, for a picture that is not the window's size.
	fn draws_bodies_at_the_windows_scale(&self) -> bool {
		self.rules.bodies_are_drawn_at_the_windows_scale
			&& !self.bodies.is_empty()
			&& self.picture != self.window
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
		let views = WorldViews {
			colour: &view,
			floor: &floor,
			depth: &depth,
			late: None,
			outline: None,
		};
		// pzr:dev D1290 zoomed in the bodies and their shadows are drawn at the window's resolution over the enlarged picture, where the stock draws them at the window's scale, not into the zoom-1 picture
		let scaled_by_the_final_pass = smooth.is_none() && part.draws_bodies_at_the_windows_scale();
		let scaled = match smooth {
			Some(smooth) => {
				let scaled = self.lay_smooth_late(context, &mut encoder, &part, &texture, &smooth);
				self.lay_bodies_at_window_scale(
					context,
					&mut encoder,
					&scaled,
					&smooth.window_scale,
					&part,
				);
				Some(scaled)
			}
			None if part.draws_bodies_at_the_windows_scale() => Some(
				self.lay_bodies_over_scaled_part(context, final_pass, &mut encoder, &view, &part),
			),
			None => {
				self.lay_bodies(context, &mut encoder, views, &part);
				None
			}
		};
		let output = part.target.create_view(&Default::default());
		final_pass.record(
			context,
			&mut encoder,
			scaled.as_ref().unwrap_or(&view),
			FinalPassTarget {
				output: &output,
				window: part.window,
				phase: if scaled.is_some() {
					(0, 0)
				} else {
					part.phase
				},
				season_tint: part.season_tint,
				timestamps: timer.map(GpuTimer::writes),
			},
			part.rules,
		);
		if part.outlines.any {
			self.lay_outline(
				context,
				&mut encoder,
				&output,
				&part,
				if scaled_by_the_final_pass {
					(0, 0)
				} else {
					part.phase
				},
			);
		}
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

	/// Lays the outlines round the objects that have one over the picture the final pass made: the silhouettes in the canvas's outline layer, thickened at the window's
	/// resolution after everything else of the world, the fog and the vision's black included. The outline of an object behind the character is cut by the bodies.
	// pzr:dev D1553 the outline is drawn from a layer of silhouettes the canvas keeps and thickened by whole window pixels after the final pass, where the stock's own mechanism is not known
	fn lay_outline(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		output: &wgpu::TextureView,
		part: &PartToShow<'_>,
		phase: (i32, i32),
	) {
		let cut = self.lay_cut_bodies(context, encoder, part);
		let layer = canvas_outline_view(part.canvas);
		self.outline.get_or_insert_with(|| OutlinePass::new(context)).record(
			context,
			encoder,
			OutlineTarget {
				layer: &layer,
				bodies: cut.as_ref(),
				output,
				window: part.window,
				picture: part.picture,
				origin: part.origin,
				phase,
				zoom: part.zoom,
			},
		);
	}

	/// The bodies drawn over a clear picture of the window's size, without their shadows, when an outline lies behind the character: what the outline of such an
	/// object is cut by.
	fn lay_cut_bodies(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		part: &PartToShow<'_>,
	) -> Option<wgpu::TextureView> {
		if !part.outlines.behind_character || part.bodies.is_empty() {
			return None;
		}
		if !self.cut_textures.as_ref().is_some_and(|held| held.window == part.window) {
			self.cut_textures = Some(make_window_scale_textures(context, part.window));
		}
		let textures = self.cut_textures.clone().expect("the textures were just made");
		let picture = textures.scaled.create_view(&Default::default());
		clear_colour(encoder, &picture);
		let bodies: Vec<PosedBody> =
			part.bodies.iter().map(|body| PosedBody { shadow: None, ..body.clone() }).collect();
		let alone = PartToShow {
			bodies: &bodies,
			..*part
		};
		self.lay_bodies_at_window_scale(context, encoder, &picture, &textures, &alone);
		Some(picture)
	}

	/// The pictures of the smooth pass for a part of `picture` pixels shown in a window of `window` pixels, made when the last ones were of other sizes.
	fn smooth_textures_for(
		&mut self,
		context: &GpuContext,
		picture: (u32, u32),
		window: (u32, u32),
	) -> SmoothTextures {
		let held_fits =
			|held: &SmoothTextures| held.picture == picture && held.window_scale.window == window;
		if !self.smooth_textures.as_ref().is_some_and(held_fits) {
			self.smooth_textures = Some(SmoothTextures {
				picture,
				late: make_texture(
					context,
					"late layer of the part",
					picture,
					wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
				),
				window_scale: make_window_scale_textures(context, window),
			});
		}
		self.smooth_textures.clone().expect("the textures were just made")
	}

	/// The pictures the bodies are drawn with over a part scaled to `window`, made when the last ones were of another window.
	fn window_scale_textures_for(
		&mut self,
		context: &GpuContext,
		window: (u32, u32),
	) -> WindowScaleTextures {
		if !self.window_scale_textures.as_ref().is_some_and(|held| held.window == window) {
			self.window_scale_textures = Some(make_window_scale_textures(context, window));
		}
		self.window_scale_textures.clone().expect("the textures were just made")
	}

	/// Scales the part to the window by the final pass's filter with no blend and no curve, draws the bodies over it at the window's resolution, and returns the
	/// picture the final pass takes in place of the part.
	// pzr:dev D1440 at the levels the stock's averaging filter scales (0.75 and zoomed out) the bodies and their shadows are drawn at the window's resolution over the scaled picture, where the stock draws its 3D bodies at the window's scale and not into the picture that is scaled
	fn lay_bodies_over_scaled_part(
		&mut self,
		context: &GpuContext,
		final_pass: &FinalPass,
		encoder: &mut wgpu::CommandEncoder,
		part_view: &wgpu::TextureView,
		part: &PartToShow<'_>,
	) -> wgpu::TextureView {
		let textures = self.window_scale_textures_for(context, part.window);
		let scaled = textures.scaled.create_view(&Default::default());
		final_pass.record_scale(
			context,
			encoder,
			part_view,
			FinalPassTarget {
				output: &scaled,
				window: part.window,
				phase: (0, 0),
				season_tint: part.season_tint,
				timestamps: None,
			},
			part.rules,
		);
		self.lay_bodies_at_window_scale(context, encoder, &scaled, &textures, part);
		scaled
	}

	/// Scales the part to the window with the late sprites smooth, and returns the picture the final pass takes in place of the part.
	fn lay_smooth_late(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		part: &PartToShow<'_>,
		world: &wgpu::Texture,
		smooth: &SmoothTextures,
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
		let scaled = smooth.window_scale.scaled.create_view(&Default::default());
		self.smooth_late.get_or_insert_with(|| SmoothLatePass::new(context)).record(
			context,
			encoder,
			SmoothLateTarget {
				world: &world.create_view(&Default::default()),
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

	/// Draws the bodies over the enlarged picture at the window's resolution: each at the exact place of its own placement and hidden by the sprites of the canvas
	/// that are nearer, the canvas's depth and late layers read at the pixel of the part under each window pixel.
	fn lay_bodies_at_window_scale(
		&mut self,
		context: &GpuContext,
		encoder: &mut wgpu::CommandEncoder,
		scaled: &wgpu::TextureView,
		textures: &WindowScaleTextures,
		part: &PartToShow<'_>,
	) {
		if part.bodies.is_empty() {
			return;
		}
		let depth = textures.bodies_depth.create_view(&Default::default());
		let floor = textures.bodies_floor.create_view(&Default::default());
		clear_depth(encoder, &depth);
		let late_colour = canvas_late_colour_view(part.canvas);
		let late_depth = canvas_late_depth_view(part.canvas);
		let models = self.bodies.get_or_insert_with(|| ModelPass::new(context));
		draw_bodies(
			models,
			context,
			encoder,
			part.bodies,
			WorldViews {
				colour: scaled,
				floor: &floor,
				depth: &depth,
				late: None,
				outline: None,
			},
			part.window,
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
				scale: PictureScale {
					magnification: part.window.0 as f32 / part.picture.0 as f32,
					phase: (part.phase.0 as f32, part.phase.1 as f32),
				},
			},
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
				scale: PictureScale::NONE,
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

/// A pass that sets a picture to nothing: transparent black.
fn clear_colour(
	encoder: &mut wgpu::CommandEncoder,
	picture: &wgpu::TextureView,
) {
	let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
		label: Some("clear the picture of the bodies an outline is cut by"),
		color_attachments: &[Some(wgpu::RenderPassColorAttachment {
			view: picture,
			depth_slice: None,
			resolve_target: None,
			ops: wgpu::Operations {
				load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
				store: wgpu::StoreOp::Store,
			},
		})],
		depth_stencil_attachment: None,
		timestamp_writes: None,
		occlusion_query_set: None,
		multiview_mask: None,
	});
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

/// A texture of `size` in the part's colour format.
fn make_texture(
	context: &GpuContext,
	label: &'static str,
	size: (u32, u32),
	usage: wgpu::TextureUsages,
) -> wgpu::Texture {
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
}

/// A depth and stencil texture of `size`.
fn make_depth_texture(
	context: &GpuContext,
	label: &'static str,
	size: (u32, u32),
) -> wgpu::Texture {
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
		format: depth_format(),
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
		view_formats: &[],
	})
}

fn make_window_scale_textures(
	context: &GpuContext,
	window: (u32, u32),
) -> WindowScaleTextures {
	WindowScaleTextures {
		window,
		scaled: make_texture(
			context,
			"part scaled to the window",
			window,
			wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
		),
		bodies_depth: make_depth_texture(
			context,
			"depth of the bodies at the window's scale",
			window,
		),
		bodies_floor: make_texture(
			context,
			"floors of the bodies at the window's scale",
			window,
			wgpu::TextureUsages::RENDER_ATTACHMENT,
		),
	}
}
