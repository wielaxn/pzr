//! The update of a moodle panel: it takes its place and follows the levels the frame shares (spec/ui/body-and-moodles.md BM1, BM8).

use pz_ui::ElementId;

use super::ClientState;
use super::moodle_levels::MoodleLevels;
use super::moodle_panel_place::{icon_size, place_panel, slot_of};

/// The slot of the player the shared levels belong to: the one local player.
const LOCAL_PLAYER_SLOT: usize = 0;

/// One update of the panel `id`: it takes its place and its slots follow the levels of its player.
pub fn update(
	state: &ClientState,
	id: ElementId,
) {
	let Some(slot) = slot_of(state, id) else {
		return;
	};
	place_panel(state, id, slot);
	let levels = match slot {
		LOCAL_PLAYER_SLOT => state.moodle_levels.get().unwrap_or_default(),
		_ => MoodleLevels::default(),
	};
	let lock = state.performance.frame_rate.get() as f32;
	state.moodle_panel_states.borrow_mut().entry(id).or_default().update(
		&levels,
		icon_size(state),
		lock,
	);
}
