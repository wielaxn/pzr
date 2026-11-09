//! The fallback of the stages: a larger canvas that cannot be made does not end the request, the window's own canvas is drawn instead.

use std::sync::Arc;

use pz_entities::{App, In, Out, Plugin, PluginCtx, ResMut};
use pz_render_shared::frame::{DepthReferences, PictureMap, WorldRect};
use pz_render_shared::types::canvas::ExactPicture;

use crate::ecs::scene::conditions::must_draw_window;
use crate::ecs::scene::handoffs::{CheckOutcome, LargerCanvas};
use crate::ecs::scene::resources::SceneOutbox;
use crate::ecs::scene::stages::SceneStage;

const WINDOW: WorldRect = WorldRect {
	left: 0,
	top: 0,
	width: 640,
	height: 360,
};

/// What the test stages did.
#[derive(Default)]
struct Steps {
	window_canvas_drawn: bool,
	larger_told: Option<String>,
}

fn check_that_does_not_hold(mut outcome: Out<CheckOutcome>) {
	let exact = ExactPicture {
		window: WINDOW,
		map: PictureMap {
			area: WINDOW,
			references: DepthReferences {
				smallest_key: 0,
				northmost_row: 0,
			},
			placements: Vec::new(),
			phases: Vec::new(),
		},
	};
	outcome.0 = Some((Arc::new(exact), false));
}

/// The larger canvas step, with the canvas error injected: what `draw_larger_canvas` does with the result of the paint call.
fn larger_canvas_with_an_error(
	_check: In<CheckOutcome>,
	mut outbox: ResMut<SceneOutbox>,
	mut steps: ResMut<Steps>,
	_larger: Out<LargerCanvas>,
) {
	let painted = Err::<Option<()>, _>("the texture is larger than the device allows".to_owned());
	assert!(outbox.settle("the larger canvas", painted).is_none());
	steps.larger_told = outbox.degrade("another step", "another reason");
}

fn window_canvas(mut steps: ResMut<Steps>) {
	steps.window_canvas_drawn = true;
}

struct Ladder {
	larger_fails: bool,
}

impl Plugin for Ladder {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(SceneOutbox::default());
		ctx.resources.insert(Steps::default());
		ctx.add_system(SceneStage::Check, check_that_does_not_hold);
		if self.larger_fails {
			ctx.add_system(SceneStage::Larger, larger_canvas_with_an_error);
		}
		ctx.add_system(SceneStage::Window, window_canvas).run_if(must_draw_window);
	}
}

fn run(larger_fails: bool) -> Steps {
	let mut app = App::new(&SceneStage::ALL);
	app.add_plugin(Ladder {
		larger_fails,
	});
	let mut runner = app.finish().expect("the stages form a plan");
	runner.tick();
	let mut steps = runner.resources.write::<Steps>().expect("the plugin inserts the steps");
	std::mem::take(&mut *steps)
}

#[test]
fn a_larger_canvas_that_fails_leaves_the_window_canvas_to_be_drawn() {
	let steps = run(true);
	assert!(steps.window_canvas_drawn, "the window's own canvas was not drawn after the error");
	assert!(steps.larger_told.is_some());
}

#[test]
fn when_nothing_larger_was_made_the_window_canvas_is_drawn() {
	assert!(run(false).window_canvas_drawn);
}
