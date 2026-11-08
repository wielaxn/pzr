//! Choosing the view that draws: the one place the client names a renderer.

use std::path::Path;
use std::sync::Arc;

use pz_entities::{App, Runner};
use pz_render_shared::ecs::resources::gpu::{Gpu, PaintDevice};
use pz_render_shared::ecs::{ComposePlugin, RenderStage};
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::view::{FrameMaker, RenderError, RenderView, WorldPainter};

use crate::logic::renderer_kind::RendererKind;

const NO_ENHANCED_VIEW: &str = "this tree has no enhanced view yet (it is a placeholder)";

/// Creates the chosen view on a device.
pub fn choose_view<'a>(
	kind: RendererKind,
	context: &'a GpuContext,
	install: &Path,
) -> Result<Box<dyn RenderView + 'a>, RenderError> {
	match kind {
		RendererKind::Vanilla => pz_render_vanilla::create_view(context, install),
		RendererKind::Enhanced => Err(RenderError(NO_ENHANCED_VIEW.to_owned())),
	}
}

/// Opens the renderer's app with the chosen view's passes in it.
pub fn open_frames(
	kind: RendererKind,
	install: &Path,
) -> FrameMaker {
	match kind {
		RendererKind::Vanilla => pz_render_vanilla::create_frame_maker(install),
		RendererKind::Enhanced => FrameMaker::open(install),
	}
}

/// Creates the GPU half of the chosen view as a painter, for the programs that draw through one (the check against the exact picture).
pub fn choose_painter(
	kind: RendererKind,
	context: &GpuContext,
) -> Result<Arc<dyn WorldPainter>, RenderError> {
	match kind {
		RendererKind::Vanilla => Ok(pz_render_vanilla::create_painter(context)),
		RendererKind::Enhanced => Err(RenderError(NO_ENHANCED_VIEW.to_owned())),
	}
}

/// The painter the scene app draws with: none for a view whose passes are systems of the app, and an error for a view that is not built.
pub fn scene_painter(
	kind: RendererKind,
	context: &GpuContext,
) -> Result<Option<Arc<dyn WorldPainter>>, RenderError> {
	match kind {
		RendererKind::Vanilla => Ok(None),
		RendererKind::Enhanced => choose_painter(kind, context).map(Some),
	}
}

/// Passes of the chosen view built ahead on the thread that opened the GPU, while the scene thread loads the world.
pub type WarmedScene = pz_render_vanilla::WarmedPasses;

/// Builds the scene app's pipelines now; none for a view that draws through a painter.
pub fn warm_scene(
	kind: RendererKind,
	context: &GpuContext,
) -> Option<WarmedScene> {
	match kind {
		RendererKind::Vanilla => Some(WarmedScene::build(context)),
		RendererKind::Enhanced => None,
	}
}

/// The app of the Compose stage with the chosen view's final pass, on the device the window presents with.
pub fn open_composer(
	kind: RendererKind,
	context: &GpuContext,
	painter: Option<Arc<dyn WorldPainter>>,
) -> Result<Runner, String> {
	let mut app = App::new(&[RenderStage::Compose]);
	app.add_plugin(ComposePlugin);
	match kind {
		RendererKind::Vanilla => {
			app.add_plugin(pz_render_vanilla::VanillaComposePlugin);
		}
		RendererKind::Enhanced => return Err(NO_ENHANCED_VIEW.to_owned()),
	}
	let runner = app.finish().map_err(|e| format!("{e:?}"))?;
	if let Some(mut final_gpu) = runner.resources.write::<pz_render_vanilla::FinalGpu>() {
		final_gpu.open(context);
	}
	runner.resources.write::<Gpu>().expect("the compose plugin inserts the GPU slot").device =
		Some(PaintDevice {
			context: context.clone(),
			painter,
		});
	Ok(runner)
}

/// Starts or stops timing the final pass on the GPU, for `--timing`.
pub fn measure_gpu_time(
	composer: &Runner,
	on: bool,
) {
	if let Some(mut gpu) = composer.resources.write::<pz_render_vanilla::FinalGpu>() {
		gpu.measure_gpu_time(on);
	}
}

/// The GPU time in nanoseconds of the last final pass drawn while measuring; waits for the GPU.
pub fn last_gpu_nanoseconds(
	composer: &Runner,
	context: &GpuContext,
) -> Option<u64> {
	composer.resources.read::<pz_render_vanilla::FinalGpu>()?.last_gpu_nanoseconds(context)
}
