//! What a landing was.

/// How the landing is classed by the speed it was made at (player-traversal TF2, TV37): the landing clip and the get-up follow from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandingClass {
	/// Below the hard-fall speed: the light landing clip, then standing.
	Light,
	/// The hard class: the character is knocked down and gets up.
	Hard,
	/// The severe class (and the lethal one: its death is not modelled): the severe landing clip, then standing.
	Severe,
}

/// A landing (player-traversal TF3): the speed it was made at, its class and the general health reduction it asks for. The reduction is
/// handed on for the body's health to apply; no health is changed here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
	pub impact_speed: f64,
	pub class: LandingClass,
	/// The loss TF3 steps 1 to 5 ask for, in health points of 100 (0 for no damage, 1000 for a certain death).
	pub loss_request: f64,
}
