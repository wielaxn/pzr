//! When a stage of a request runs. A condition is read once at the start of its stage, after the stages before it have run.

use pz_entities::{Handoff, Resources};

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, LargerCanvas, RedrawnCanvas};
use crate::ecs::scene::resources::{SceneFrames, SceneRequest, SceneSettings};
use crate::logic::canvas_move::window_is_near_the_canvas_edge;
use crate::logic::texture_fit::larger_area;

/// The check was made and the held canvas does not hold the picture.
fn needs_a_canvas(resources: &Resources) -> bool {
	resources
		.handoff::<CheckOutcome>()
		.is_some_and(|check| check.0.as_ref().is_some_and(|(_, holds)| !holds))
}

fn made<T: Handoff>(
	resources: &Resources,
	is_made: impl Fn(&T) -> bool,
) -> bool {
	resources.handoff::<T>().is_some_and(|handoff| is_made(&handoff))
}

/// The held canvas may be drawn again where it changed: it is allowed, and the canvas holds the window.
pub fn can_redraw(resources: &Resources) -> bool {
	if !needs_a_canvas(resources) {
		return false;
	}
	let settings =
		resources.read::<SceneSettings>().expect("the scene plugin inserts the settings");
	let request = resources.read::<Late<SceneRequest>>().expect("the thread puts the request in");
	let frames = resources.read::<SceneFrames>().expect("the scene plugin inserts the frames");
	let window = request.get().view.picture_area();
	let larger = larger_area(&window, &settings.budget, settings.texture_limit);
	// pzr:opt D222 a canvas the window nears the edge of is not drawn again in part: a canvas centred on the camera replaces it (moving_exact.py)
	!settings.whole_canvases
		&& frames.0.held_canvas().is_some_and(|held| {
			held.canvas.area.contains(&window)
				&& !window_is_near_the_canvas_edge(&held.canvas.area, &window, &larger)
		})
}

/// No part was drawn again, and the canvas around the window is larger than the window.
pub fn can_draw_larger(resources: &Resources) -> bool {
	if !needs_a_canvas(resources) || made::<RedrawnCanvas>(resources, |redrawn| redrawn.0.is_some())
	{
		return false;
	}
	let settings =
		resources.read::<SceneSettings>().expect("the scene plugin inserts the settings");
	let request = resources.read::<Late<SceneRequest>>().expect("the thread puts the request in");
	let window = request.get().view.picture_area();
	larger_area(&window, &settings.budget, settings.texture_limit) != window
}

/// Neither a part nor a larger canvas was drawn.
pub fn must_draw_window(resources: &Resources) -> bool {
	needs_a_canvas(resources)
		&& !made::<RedrawnCanvas>(resources, |redrawn| redrawn.0.is_some())
		&& !made::<LargerCanvas>(resources, |larger| larger.0.is_some())
}
