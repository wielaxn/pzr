//! The vanilla view's part of the compose app: the final pass.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_render_shared::ecs::ComposePlugin;
use pz_render_shared::ecs::conditions::has_show_request;
use pz_render_shared::ecs::stages::RenderStage;
use pz_render_shared::ecs::systems::show_canvas::show_canvas;

use crate::ecs::resources::final_gpu::FinalGpu;
use crate::ecs::systems::final_pass::final_pass;

/// Adds the final pass to the Compose stage, in place of the system that shows through a painter.
pub struct VanillaComposePlugin;

impl Plugin for VanillaComposePlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ComposePlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(FinalGpu::default());
		ctx.add_system(RenderStage::Compose, final_pass)
			.replaces(show_canvas)
			.run_if(has_show_request);
	}
}
