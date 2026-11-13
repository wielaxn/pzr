//! The vanilla view's part of the scene app: the passes that draw a canvas.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_render_shared::ecs::RendererPlugin;
use pz_render_shared::ecs::stages::RenderStage;
use pz_render_shared::ecs::systems::draw_with_painter::draw_with_painter;

use crate::ecs::resources::world_gpu::WorldGpu;
use crate::ecs::systems::world_pass::world_pass;

/// Adds the world pass to the Canvas stage, in place of the system that draws through a painter. The world pass draws the 3D bodies of
/// characters between the ordinary sprites and the late pass.
pub struct VanillaScenePlugin;

impl Plugin for VanillaScenePlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![RendererPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(WorldGpu::default());
		ctx.add_system(RenderStage::Canvas, world_pass).replaces(draw_with_painter);
	}
}
