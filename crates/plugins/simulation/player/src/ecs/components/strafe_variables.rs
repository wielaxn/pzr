//! The strafe variables of the player that aims.

/// The animation variables of the strafe (PL-A2, PL-A3), written by `player_strafe_variables` every tick for the animation plugin to copy:
/// `isStrafing`, `StrafeSpeed`, and `DeltaX` and `DeltaY` (the move direction in the body's frame the strafe clips are blended by).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StrafeVariables {
	/// `isStrafing`: the player aims (a path that strafes is a later slice).
	pub strafing: bool,
	/// `StrafeSpeed`: the strafe clips' speed scale. Written only while the player aims; it keeps its last value when the aim ends
	/// (player-aiming AIM-S2, AIM-Q2).
	pub speed: f32,
	/// `DeltaX`: the part of the move direction across the body, positive to its right.
	pub delta_x: f32,
	/// `DeltaY`: the part of the move direction along the body, positive ahead.
	pub delta_y: f32,
}

impl StrafeVariables {
	/// Before the first aim: not strafing, and a strafe speed of 0 (the variable's default before the first aim is not recorded).
	pub const OFF: StrafeVariables = StrafeVariables {
		strafing: false,
		speed: 0.0,
		delta_x: 0.0,
		delta_y: 0.0,
	};
}

impl StrafeVariables {
	/// The aim has ended: the player does not strafe and the move direction is gone, and the strafe speed stays at its last value.
	pub fn stop_strafing(&mut self) {
		*self = StrafeVariables {
			strafing: false,
			delta_x: 0.0,
			delta_y: 0.0,
			..*self
		};
	}
}
