use pz_ui::ParentedRoot;

use crate::logic::boot::StartKind;
use crate::logic::flow::{ProcessExit, Screen};
use crate::logic::host::EventError;

/// What one frame did that its caller may want to know: whether the `update` callbacks ran (a tick frame), the engine error of a root that has
/// a parent, the listeners that failed, the screen the machine is on, and what the Lua asked that the program must carry out.
#[derive(Debug)]
pub struct FrameReport {
	/// Whether this was a tick frame: the elements' `update` callbacks were due (spec/ui/element-tree.md T20).
	pub ticked: bool,
	/// The root that had a parent and ended the interface update (T14).
	pub parented_root: Option<ParentedRoot>,
	/// The event listeners that raised an error during the frame.
	pub event_errors: Vec<EventError>,
	/// The screen the machine is on after the frame.
	pub screen: Screen,
	/// The process must end (`quit`, `quitToDesktop`).
	pub exit: Option<ProcessExit>,
	/// The Lua world must be made again: after a game, or on a reset the Lua asked for.
	pub reset: Option<StartKind>,
}

impl Default for FrameReport {
	fn default() -> Self {
		FrameReport {
			ticked: false,
			parented_root: None,
			event_errors: Vec::new(),
			screen: Screen::MainMenu,
			exit: None,
			reset: None,
		}
	}
}
