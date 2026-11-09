//! The pipelines and the atlas of the world pass.

use pz_entities::Resources;
use pz_render_shared::gpu::GpuContext;

use crate::model_pass::ModelPass;
use crate::world_pass::{GpuAtlasSlot, WorldPipelines};

/// What the world pass keeps. The pipelines are built when the first canvas is drawn, because the GPU is given to the app after it is made.
#[derive(Default)]
pub struct WorldGpu {
	pub pipelines: Option<WorldPipelines>,
	pub atlas: GpuAtlasSlot,
	/// The pipeline and the models of the 3D pass, built when the first body is drawn.
	pub models: Option<ModelPass>,
}

/// The pipelines of the world pass, built ahead on another thread (while the world loads) to be given to the scene app.
pub struct WarmedPasses(WorldPipelines);

impl WarmedPasses {
	/// Builds the pipelines on a device.
	pub fn build(context: &GpuContext) -> WarmedPasses {
		WarmedPasses(WorldPipelines::new(context))
	}

	/// Gives them to the app's [`WorldGpu`] (the vanilla scene plugin inserted it).
	pub fn install(
		self,
		resources: &Resources,
	) {
		if let Some(mut world) = resources.write::<WorldGpu>() {
			world.pipelines = Some(self.0);
		}
	}
}
