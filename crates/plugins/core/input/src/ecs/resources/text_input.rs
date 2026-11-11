//! Text the player typed, already composed by the keyboard layout.

use crate::types::physical_key::PhysicalKey;

/// The text typed since the last frame, one entry per text event, and the keys the window repeated while they were held. The backend fills
/// them; the input plugin has no other use for them.
#[derive(Debug, Default)]
pub struct ResourceTextInput {
	pub typed: Vec<String>,
	/// The keys whose held-key repeats came this frame, one entry per repeat, in order. A first press is not a repeat: it is in the raw input.
	pub repeated_keys: Vec<PhysicalKey>,
}
