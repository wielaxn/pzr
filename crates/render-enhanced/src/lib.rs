//! The far-future enhanced (3D) view. A placeholder that currently does nothing: its factory exists so the client's one place
//! that names renderers (`choose_view`) has the same shape for every view, and says plainly that this view is not built.

use std::path::Path;

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::{RenderError, RenderView};

/// The factory of the enhanced view. It is not built yet, so it always says so.
pub fn create_view<'a>(
	_context: &'a GpuContext,
	_install: &Path,
) -> Result<Box<dyn RenderView + 'a>, RenderError> {
	Err(RenderError("the enhanced view is not built yet".to_owned()))
}

/// The GPU half of the enhanced view. It is not built yet, so it always says so.
pub fn create_painter(
	_context: &GpuContext,
) -> Result<std::sync::Arc<dyn pz_render_shared::view::WorldPainter>, RenderError> {
	Err(RenderError("the enhanced view is not built yet".to_owned()))
}
