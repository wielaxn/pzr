use crate::logic::object_state::StateChange;
use crate::logic::view::SquarePos;

/// A character, script or rule asks for an object's state to change (a door to open, a plank to go on).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateRequest {
	pub pos: SquarePos,
	/// The object's place in the square's list.
	pub index: usize,
	pub change: StateChange,
}

/// The requests to change object state since the World stage last ran, in the order made.
#[derive(Debug, Default)]
pub struct StateRequests(pub Vec<StateRequest>);
