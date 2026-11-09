/// The two scales of the animation defaults file (`media/AnimSets/Defaults.xml`; spec animation-clips AC16).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionScales {
	/// The scale on the distance a clip moves the character (`MotionScale`).
	pub motion: f32,
	/// The scale on the turning a clip gives the character (`RotationScale`).
	pub rotation: f32,
}

impl Default for MotionScales {
	fn default() -> Self {
		Self {
			motion: 1.6,
			rotation: 1.1,
		}
	}
}
