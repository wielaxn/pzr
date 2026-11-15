//! Turning a model preview with the pointer: pressing the left button on the preview and dragging sideways turns the character a step of an eighth of a
//! circle each time the pointer has travelled far enough along x since the press or the last step (measured on the stock's creation screen, run
//! `createdrag`: the direction changes in whole compass steps, never part of one; a drag to the right turns to the left of the compass, S to SE to E; at most one
//! step for each move event; vertical travel, the right button and a press outside the preview do nothing; the direction stays after the button is released).

use pz_ui::ElementId;
use pz_ui::logic::input::callbacks::names;

use super::ClientState;
use super::compass::turned;
use super::model_preview_state::ModelPreviewState;

/// The callbacks of the preview that the drag uses, which the preview answers itself when its table has no function of the name.
pub const DRAG_CALLBACKS: [&str; 5] = [
	names::MOUSE_DOWN,
	names::MOUSE_MOVE,
	names::MOUSE_MOVE_OUTSIDE,
	names::MOUSE_UP,
	names::MOUSE_UP_OUTSIDE,
];

/// The travel along x, in pixels, that must be passed (not just reached) to turn the character one step (measured on the stock, run `createdrag2`: a move of 41 pixels
/// turns it and 40 does not, five moves of 10 turn it at the fifth, a travel after a step counts from zero).
const PIXELS_PER_STEP: f32 = 40.0;

/// Whether the name is one of the drag's callbacks.
pub fn is_drag_callback(name: &str) -> bool {
	DRAG_CALLBACKS.contains(&name)
}

/// Runs a drag callback on the preview; whether the event is consumed (the press and the release are).
pub fn handle(
	state: &ClientState,
	id: ElementId,
	name: &str,
	arguments: &[f64],
) -> bool {
	let mut previews = state.model_previews.borrow_mut();
	let preview = previews.entry(id).or_default();
	match name {
		names::MOUSE_DOWN => {
			preview.drag_travel = Some(0.0);
			true
		}
		names::MOUSE_UP | names::MOUSE_UP_OUTSIDE => {
			preview.drag_travel = None;
			true
		}
		_ => {
			let across = arguments.first().copied().unwrap_or(0.0) as f32;
			move_by(preview, across);
			false
		}
	}
}

/// Adds the pointer's travel along x to a pressed preview, and turns it one step when the travel reaches a step's worth.
fn move_by(
	preview: &mut ModelPreviewState,
	across: f32,
) {
	let Some(travel) = preview.drag_travel else {
		return;
	};
	let travel = travel + across;
	if travel.abs() <= PIXELS_PER_STEP {
		preview.drag_travel = Some(travel);
		return;
	}
	let steps = if travel > 0.0 {
		1
	} else {
		-1
	};
	preview.direction = turned(&preview.direction, steps).to_owned();
	preview.drag_travel = Some(0.0);
}

#[cfg(test)]
mod tests {
	use super::*;

	fn pressed() -> ModelPreviewState {
		ModelPreviewState {
			drag_travel: Some(0.0),
			..ModelPreviewState::default()
		}
	}

	#[test]
	fn a_drag_to_the_right_turns_south_to_south_east_and_then_east() {
		let mut preview = pressed();
		move_by(&mut preview, 100.0);
		assert_eq!(preview.direction, "SE");
		move_by(&mut preview, 100.0);
		assert_eq!(preview.direction, "E");
	}

	#[test]
	fn small_moves_add_up_and_one_move_turns_at_most_one_step() {
		let mut preview = pressed();
		for _ in 0..4 {
			move_by(&mut preview, 10.0);
		}
		assert_eq!(preview.direction, "S", "40 pixels do not turn it");
		move_by(&mut preview, 10.0);
		assert_eq!(preview.direction, "SE");
		move_by(&mut preview, 30.0);
		assert_eq!(preview.direction, "SE", "the travel after a step counts from zero");
		let mut jump = pressed();
		move_by(&mut jump, 360.0);
		assert_eq!(jump.direction, "SE");
	}

	#[test]
	fn a_preview_that_is_not_pressed_does_not_turn() {
		let mut preview = ModelPreviewState::default();
		move_by(&mut preview, 500.0);
		assert_eq!(preview.direction, "S");
	}
}
