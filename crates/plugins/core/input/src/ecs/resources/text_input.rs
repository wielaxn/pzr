//! Text the player typed, already composed by the keyboard layout.

/// The text typed since the last frame, one entry per text event. The backend fills it; the input plugin has no other use for it.
#[derive(Debug, Default)]
pub struct ResourceTextInput {
	pub typed: Vec<String>,
}
