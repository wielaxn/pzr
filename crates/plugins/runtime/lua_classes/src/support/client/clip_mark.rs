//! Where the clip stood when an element began to draw, so what a failed drawing call left open can be closed (registry row Q345).

use pz_ui::{ClipEdit, ElementId};

use super::ClientState;

/// The clip state an element's drawing began with.
pub struct ClipMark {
	/// The element that is drawing.
	pub element: ElementId,
	/// Whether a drawing call of the element (`prerender` or `render`) has raised an error.
	pub failed: bool,
	/// How many clips were open.
	level: u32,
	/// Whether the clip test was suspended.
	suspended: bool,
	/// Whether an outline was on.
	outline: bool,
}

impl ClipMark {
	/// The mark of the clip as it stands now, for `element`.
	pub fn here(
		state: &ClientState,
		element: ElementId,
	) -> ClipMark {
		ClipMark {
			element,
			failed: false,
			level: state.clip_level.get(),
			suspended: state.clip_suspended.get(),
			outline: state.outline_started.get(),
		}
	}

	/// Closes the clips opened since the mark and not closed, turns the clip test on again when the drawing suspended it, and ends an outline it started.
	pub fn close_what_is_left_open(
		&self,
		state: &ClientState,
	) {
		let mut frame = state.frame.borrow_mut();
		while state.clip_level.get() > self.level {
			frame.push_clip(ClipEdit::Clear);
			state.clip_level.set(state.clip_level.get() - 1);
		}
		if state.clip_suspended.get() && !self.suspended {
			frame.push_clip(ClipEdit::Resume);
			state.clip_suspended.set(false);
		}
		state.outline_started.set(self.outline);
	}
}
