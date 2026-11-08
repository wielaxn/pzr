//! The scene plugin: the stages of one request and the systems that answer it.

use pz_entities::{Plugin, PluginCtx};

use crate::ecs::resources::late::Late;
use crate::ecs::scene::conditions::{can_draw_larger, can_redraw, must_draw_window};
use crate::ecs::scene::resources::{CheckLaps, SceneOutbox, SceneRequest};
use crate::ecs::scene::stages::SceneStage;
use crate::ecs::scene::systems::answer_request::answer_request;
use crate::ecs::scene::systems::check_canvas::check_canvas;
use crate::ecs::scene::systems::draw_larger_canvas::draw_larger_canvas;
use crate::ecs::scene::systems::draw_window_canvas::draw_window_canvas;
use crate::ecs::scene::systems::load_window_chunks::load_window_chunks;
use crate::ecs::scene::systems::redraw_canvas::redraw_canvas;
use pz_render_shared::stopwatch::Stopwatch;

/// Adds the systems of the five stages. The program inserts the world, the frames, the settings and the request first.
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(CheckLaps(Stopwatch::start()));
		ctx.resources.insert(SceneOutbox::default());
		ctx.resources.insert(Late::<SceneRequest>::default());
		ctx.add_system(SceneStage::Check, load_window_chunks);
		ctx.add_system(SceneStage::Check, check_canvas).after(load_window_chunks);
		ctx.add_system(SceneStage::Redraw, redraw_canvas).run_if(can_redraw);
		ctx.add_system(SceneStage::Larger, draw_larger_canvas).run_if(can_draw_larger);
		ctx.add_system(SceneStage::Window, draw_window_canvas).run_if(must_draw_window);
		ctx.add_system(SceneStage::Answer, answer_request);
	}
}
