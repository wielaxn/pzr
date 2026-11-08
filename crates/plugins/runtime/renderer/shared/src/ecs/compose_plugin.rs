//! The compose plugin: the app of the thread that owns the swapchain puts a canvas on the window.

use pz_entities::{Plugin, PluginCtx};

use crate::ecs::conditions::has_show_request;
use crate::ecs::resources::gpu::{Gpu, ShowRequest};
use crate::ecs::stages::RenderStage;
use crate::ecs::systems::show_canvas::show_canvas;

/// Adds the Compose stage's system. The program makes an app of that one stage, gives its [`Gpu`] the device and painter, puts a
/// [`ShowRequest`] in and ticks when it has a canvas to show.
pub struct ComposePlugin;

impl Plugin for ComposePlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if !ctx.resources.contains::<Gpu>() {
			ctx.resources.insert(Gpu::default());
		}
		ctx.resources.insert(ShowRequest::default());
		ctx.add_system(RenderStage::Compose, show_canvas).run_if(has_show_request);
	}
}
