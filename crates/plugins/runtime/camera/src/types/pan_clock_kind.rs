//! How the length of an update is measured for the pan rates.

/// How the length of an update is measured for the pan rates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanClockKind {
	/// P3: the wall clock in whole milliseconds since the camera's previous update (the first update counts as 1/110 s, a second
	/// update inside the same millisecond as nothing).
	WholeMilliseconds,
	/// The exact time the frame took.
	ExactFrameTime,
}
