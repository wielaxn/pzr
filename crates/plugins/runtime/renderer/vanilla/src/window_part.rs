//! The final pass of a canvas: the window's part of the canvas is copied out, then put through the final pass into the picture shown.

use std::sync::atomic::Ordering;

use pz_render_shared::aim_marker::MarkerDraw;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::rules::RenderRules;

use crate::aim_marker_pass::{AimMarkerPass, MarkerTarget};
use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::gpu_timer::GpuTimer;
use crate::targets::COLOUR_FORMAT;

/// The texture the window's part of a canvas is copied into, with a view of it and its size.
struct PartTexture {
	view: wgpu::TextureView,
	texture: wgpu::Texture,
	size: (u32, u32),
}

/// The copy of the window's part of a canvas the final pass reads, kept for the next one of the same size.
#[derive(Default)]
pub struct WindowPart {
	held: Option<PartTexture>,
	/// The aim marker's pipeline and pictures, built when the first marker is drawn.
	marker: Option<AimMarkerPass>,
}

/// Where the part is in the canvas and where it goes.
pub struct PartToShow<'a> {
	pub canvas: &'a wgpu::Texture,
	pub origin: (u32, u32),
	pub picture: (u32, u32),
	pub window: (u32, u32),
	pub rules: &'a RenderRules,
	pub target: &'a wgpu::Texture,
	/// The aim marker laid over the picture after the final pass, in drawing order.
	pub marker: &'a [MarkerDraw],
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
		let (view, texture) = self.texture_for(context, part.picture);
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
	) -> (wgpu::TextureView, wgpu::Texture) {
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
				usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
				view_formats: &[],
			});
			self.held = Some(PartTexture {
				view: texture.create_view(&Default::default()),
				texture,
				size,
			});
		}
		let part = self.held.as_ref().expect("the texture was just made");
		(part.view.clone(), part.texture.clone())
	}
}
