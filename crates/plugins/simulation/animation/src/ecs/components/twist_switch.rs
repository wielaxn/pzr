//! Whether a person's spine twist is applied to the pose.

/// The twist switch of a person (animation-clips AC19a), set every update before the pose is mixed. A character without this component
/// (zombies, animals) is never twisted and keeps the pose the mix gives it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwistSwitch {
	pub on: bool,
	/// The shoulder twist weight: 1 while aiming, 0.75 otherwise.
	pub weight: f32,
	/// The character aims: the shoulders turn twice and the head once less.
	pub aiming: bool,
}

impl TwistSwitch {
	/// No twist: a person at rest.
	pub const OFF: TwistSwitch = TwistSwitch {
		on: false,
		weight: 0.75,
		aiming: false,
	};
}

impl Default for TwistSwitch {
	fn default() -> Self {
		Self::OFF
	}
}
