use pz_ui::ParentedRoot;

use crate::logic::host::EventError;

/// What one frame did that its caller may want to know: whether the `update` callbacks ran (a tick frame), the engine error of a root that has
/// a parent, and the listeners that failed.
#[derive(Debug, Default)]
pub struct FrameReport {
	/// Whether this was a tick frame: the elements' `update` callbacks were due (spec/ui/element-tree.md T20).
	pub ticked: bool,
	/// The root that had a parent and ended the interface update (T14).
	pub parented_root: Option<ParentedRoot>,
	/// The event listeners that raised an error during the frame.
	pub event_errors: Vec<EventError>,
}
