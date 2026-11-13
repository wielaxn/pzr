//! The final pass of a canvas: the window's part of the canvas is copied out, then put through the final pass into the picture shown.

use std::sync::atomic::Ordering;

use pz_render_shared::aim_marker::MarkerDraw;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::lighting::vision_shadow::VisionShadow;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{canvas_floor_view, canvas_late_colour_view, canvas_late_depth_view};

use crate::aim_marker_pass::{AimMarkerPass, MarkerTarget};
use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::gpu_timer::GpuTimer;
use crate::model_pass::{BodyPlace, ModelPass, TileDepth, draw_bodies};
use crate::targets::{COLOUR_FORMAT, depth_format};
use crate::vision_polygon_pass::{PolygonTarget, VisionPolygonPass};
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
}

/// Where the part is in the canvas and where it goes.
pub struct PartToShow<'a> {
	pub canvas: &'a wgpu::Texture,
	/// The depth of the canvas's sprites: what the bodies drawn over the part meet.
	pub depth: &'a CanvasDepth,
	pub origin: (u32, u32),
	pub picture: (u32, u32),
	pub window: (u32, u32),
	pub rules: &'a RenderRules,
	pub target: &'a wgpu::Texture,
	/// The vision polygon cast for the camera of the part: laid over the part's floors before the bodies are drawn (none: no polygon).
	pub polygon: Option<&'a VisionShadow>,
	/// The aim marker laid over the picture after the final pass, in drawing order.
	pub marker: &'a [MarkerDraw],
	/// The bodies drawn over the copied part, before the final pass (the canvas leaves them out), each hidden by the canvas's sprites that are nearer.
	pub bodies: &'a [PosedBody],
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
		let views = WorldViews {
			colour: &view,
			floor: &floor,
			depth: &depth,
			late: None,
		};
		self.lay_bodies(context, &mut encoder, views, &part);
		let output = part.target.create_view(&Default::default());
		final_pass.record(
			context,
			&mut encoder,
			&view,
			FinalPassTarget {
				output: &output,
				window: part.window,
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
