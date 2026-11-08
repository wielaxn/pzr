//! Whether the program should go on.

/// Set by the systems that see the program being asked to quit (or by a consumer that wants to end the run); the client's loop reads it.
#[derive(Debug, Default)]
pub struct LoopControl {
	// pzr:dev D014 a close request or a failed window open sets this, and the loop stops
	pub stop_requested: bool,
	/// Why a window could not be opened, when that happened; the loop reports it and stops.
	pub failure: Option<String>,
}
