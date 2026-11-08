//! The vanilla view as a [`RenderView`]: what a program gets from [`create_view`].

use std::path::Path;
use std::sync::Arc;

use pz_render_shared::frame::Frame;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::{FrameMaker, RenderError, RenderTarget, RenderView, WorldPainter};

use crate::ecs::VanillaScenePlugin;
use crate::renderer::TileRenderer;

/// The name the `--renderer` option gives this view.
pub const VANILLA_NAME: &str = "vanilla";

/// The isometric view that reproduces the vanilla look.
pub struct VanillaView {
	renderer: Arc<TileRenderer>,
	frames: FrameMaker,
}

/// Creates only the GPU half of the vanilla view on a device: what a program that scrolls a cached world picture draws and shows with.
pub fn create_painter(context: &GpuContext) -> Arc<dyn WorldPainter> {
	Arc::new(TileRenderer::new(context))
}

/// Opens the renderer's app with the vanilla view's passes as systems: canvases it draws on the GPU it is given
/// ([`FrameMaker::give_gpu`] with no painter) are drawn by the world pass, not through a [`WorldPainter`].
pub fn create_frame_maker(install: &Path) -> FrameMaker {
	FrameMaker::open_with(install, VanillaScenePlugin)
}

/// Creates the vanilla view on a device, reading the tile tables and sprite packs of an install.
pub fn create_view<'a>(
	context: &'a GpuContext,
	install: &Path,
) -> Result<Box<dyn RenderView + 'a>, RenderError> {
	Ok(Box::new(VanillaView {
		renderer: Arc::new(TileRenderer::new(context)),
		frames: FrameMaker::open(install),
	}))
}

impl RenderView for VanillaView {
	fn name(&self) -> &'static str {
		VANILLA_NAME
	}

	fn frame_maker(&mut self) -> &mut FrameMaker {
		&mut self.frames
	}

	fn draw_frame(
		&mut self,
		frame: &Frame,
		target: RenderTarget<'_>,
	) -> Result<(), RenderError> {
		match target {
			RenderTarget::Texture(texture) => {
				self.renderer.render_into(frame, texture);
				Ok(())
			}
			RenderTarget::Picture(picture) => {
				*picture = self.renderer.render(frame).map_err(|e| RenderError(e.to_string()))?;
				Ok(())
			}
		}
	}
}
