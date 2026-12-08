//! Where the four moodle panels stand and which are shown (spec/ui/windows-and-widgets.md W9, spec/ui/body-and-moodles.md BM8). One local player: every panel sits
//! at the right edge, the third at the middle of the width and the third and fourth at the lower half.

use pz_ui::ElementId;

use super::ClientState;
use super::moodle_panel_state::{SLOT_GAP, icon_size_of_option};

/// The gap between a panel and the right edge of its screen quarter (W9).
const EDGE_GAP: f32 = 10.0;
/// The top of a panel the engine does not place (a one-player game: the first and second panels), measured: 120 (spec P6.1).
const FIRST_PANEL_TOP: f32 = 120.0;
/// The top of the lower panels is below the middle of the screen by this much while the clock is hidden (W9).
const LOWER_PANEL_OFFSET: f32 = 24.0;
/// How many panels there are, and the first lower one.
pub const PANEL_COUNT: usize = 4;
const FIRST_LOWER_PANEL: usize = 2;
/// The panel that sits at the middle of the width.
const MIDDLE_PANEL: usize = 2;

/// The icon size the option `moodleSize` gives now.
pub fn icon_size(state: &ClientState) -> u32 {
	icon_size_of_option(state.options.borrow().whole("moodleSize"))
}

/// The distance between two slots at the icon size now.
pub fn slot_step(state: &ClientState) -> f32 {
	SLOT_GAP + icon_size(state) as f32
}

/// Makes the four panels, once, as elements with the places of a screen not yet resized; the first is shown, as the stock's is when its player exists (W9).
pub fn ensure_panels(state: &ClientState) -> Vec<ElementId> {
	let mut panels = state.moodle_panels.borrow_mut();
	if panels.len() < PANEL_COUNT {
		for slot in panels.len()..PANEL_COUNT {
			let id = state.tree.borrow_mut().create("MoodlesUI", None);
			if let Some(element) = state.tree.borrow_mut().get_mut(id) {
				element.y = FIRST_PANEL_TOP;
				// pzr:dev D1714 a moodle panel takes no pointer events: the stock's consumption over its strip was not measured, and a strip that takes them would block the world under it
				element.consume_mouse_events = false;
				element.visible = slot == 0;
			}
			panels.push(id);
		}
	}
	let ids = panels.clone();
	drop(panels);
	for (slot, id) in ids.iter().enumerate() {
		place_panel(state, *id, slot);
	}
	ids
}

/// The panel's place for the screen and the icon size (W9): the right edge of its quarter, the full screen height, and for the lower two the middle of the height
/// plus the offset. The first two keep the top they have.
pub fn place_panel(
	state: &ClientState,
	id: ElementId,
	slot: usize,
) {
	let (screen_width, screen_height) = state.screen.get();
	let width = icon_size(state) as f32;
	let quarter_right = if slot == MIDDLE_PANEL {
		(screen_width / 2) as f32
	} else {
		screen_width as f32
	};
	if let Some(element) = state.tree.borrow_mut().get_mut(id) {
		element.width = width;
		element.height = screen_height as f32;
		element.x = quarter_right - (EDGE_GAP + width);
		if slot >= FIRST_LOWER_PANEL {
			element.y = (screen_height / 2) as f32 + LOWER_PANEL_OFFSET;
		}
	}
}

/// The slot of local player the panel `id` belongs to.
pub fn slot_of(
	state: &ClientState,
	id: ElementId,
) -> Option<usize> {
	state.moodle_panels.borrow().iter().position(|panel| *panel == id)
}
