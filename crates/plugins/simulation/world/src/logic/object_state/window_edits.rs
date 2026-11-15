//! The edits a window toggle makes to the world (spec world-interaction WI11): the window's new state and the picture it shows then.

use super::ObjectState;
use super::window::WindowState;
use super::window_site::{WindowFound, picture_after_flip};
use super::window_toggle::WindowToggle;
use crate::edit::WorldEdit;
use crate::view::WorldView;

/// The edits that turn `window` into what `result` says: nothing for a toggle that did nothing, the state alone for one that changed only the lock,
/// and the state and the picture for one that opened or shut the sash.
pub fn toggle_window_edits(
	world: &dyn WorldView,
	window: &WindowFound,
	result: &WindowToggle,
) -> Vec<WorldEdit> {
	let mut edits = Vec::new();
	if result.window != window.state {
		edits.push(set_state(window, result.window));
	}
	if result.flipped {
		edits.extend(picture_edit(world, window, result.window.open));
	}
	edits
}

/// The edit of a window's state alone (a lock set by a script).
pub fn set_window_state_edit(
	window: &WindowFound,
	state: WindowState,
) -> WorldEdit {
	set_state(window, state)
}

fn set_state(
	window: &WindowFound,
	state: WindowState,
) -> WorldEdit {
	WorldEdit::SetObjectState {
		pos: window.site.square,
		index: window.site.index,
		state: ObjectState::Window(state),
	}
}

/// The picture of the window in its new state, when its sprite has one for it.
fn picture_edit(
	world: &dyn WorldView,
	window: &WindowFound,
	opens: bool,
) -> Option<WorldEdit> {
	let sprite = picture_after_flip(world, window, opens)?;
	Some(WorldEdit::ReplaceSprite {
		pos: window.site.square,
		index: window.site.index,
		sprite,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
	use crate::object_state::window_site::window_on_edge;
	use crate::object_state::window_toggle::{WindowToggleFacts, toggle_window};
	use crate::objects::ObjectKind;
	use crate::view::SquarePos;

	fn world(open_step: &'static [(&'static str, &'static str)]) -> FlatWorld {
		let catalog = flat_catalog_with_values(&[
			("floor_0", &["solidfloor"], &[]),
			("win_w_0", &["WindowW"], open_step),
			("win_w_2", &["WindowW"], open_step),
		]);
		FlatWorld::new(catalog).with_square(
			(3, 3, 0),
			&[FlatObject::plain("floor_0"), FlatObject::of_kind("win_w_0", ObjectKind::Window)],
		)
	}

	fn toggled(world: &FlatWorld) -> Vec<WorldEdit> {
		let window = window_on_edge(world, SquarePos::new(3, 3, 0), false).unwrap();
		let result = toggle_window(&WindowToggleFacts {
			window: window.state,
			by_zombie: false,
			zombies_trigger_alarms: false,
		});
		toggle_window_edits(world, &window, &result)
	}

	// spec: WI11: opening sets the state and swaps the picture to the open one.
	#[test]
	fn opening_a_window_sets_its_state_and_swaps_its_picture() {
		let edits = toggled(&world(&[("OpenTileOffset", "2")]));
		assert_eq!(edits.len(), 2);
		assert!(matches!(
			&edits[0],
			WorldEdit::SetObjectState {
				state: ObjectState::Window(WindowState {
					open: true,
					..
				}),
				..
			}
		));
		assert!(matches!(&edits[1], WorldEdit::ReplaceSprite { .. }));
	}

	// spec: WI11: a window with no open picture opens in its state alone.
	#[test]
	fn a_window_with_no_open_picture_keeps_its_picture() {
		let edits = toggled(&world(&[]));
		assert_eq!(edits.len(), 1);
	}

	#[test]
	fn a_toggle_that_did_nothing_makes_no_edit() {
		let world = world(&[("OpenTileOffset", "2")]);
		let window = window_on_edge(&world, SquarePos::new(3, 3, 0), false).unwrap();
		let fixed = WindowToggle {
			window: window.state,
			flipped: false,
			alarm_check: false,
		};
		assert!(toggle_window_edits(&world, &window, &fixed).is_empty());
	}
}
