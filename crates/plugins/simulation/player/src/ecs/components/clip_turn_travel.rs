//! The part of the clips' movement that goes along a heading of its own.

/// The part of the movement of a turn-around clip that the animation plugin hands over beside [`ClipSpeed`](super::ClipSpeed): it
/// goes along the line the turn runs on, not along the turning body. `speed` is `(side, forward)` in squares a second in the frame of
/// that line and `heading` the line's angle in radians (east 0, south a quarter turn). `player_step` replaces the same part of the
/// `ClipSpeed` vector (which holds the whole movement along the body angle) by it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClipTurnTravel(pub Option<TurnTravel>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurnTravel {
	pub speed: (f64, f64),
	pub heading: f64,
}
