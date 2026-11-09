//! The keys that decide how the played character moves, besides the four direction keys.

/// The keys that decide how the played character moves, besides the four direction keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldGaitKeys {
	/// The run key is down.
	pub run: bool,
	/// The sprint key is down.
	pub sprint: bool,
	/// The run key went down in this frame (a tap too short to be held at an update still counts: the toggle options act on the press).
	pub run_pressed: bool,
	/// The sprint key went down in this frame.
	pub sprint_pressed: bool,
	/// The sneak key is down.
	pub sneak: bool,
	/// The sneak key went down in this frame.
	pub sneak_pressed: bool,
}
