//! What the pad is doing this update.

/// P6: what the pad is doing this update.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct JoypadPanFacts {
	/// The player is aiming, or looking out of a vehicle.
	pub aiming_or_looking: bool,
	/// The right bumper is held.
	pub right_bumper_held: bool,
	/// The aim has been centred since the last time it was ignored.
	pub aim_centred: bool,
	/// The right stick, each axis from -1 to 1.
	pub stick: (f32, f32),
}
