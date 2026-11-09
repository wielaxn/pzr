use glam::Vec3;

/// Which two axes of the root bone's position are the horizontal plane of the character's movement (spec animation-clips AC15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeferredAxis {
	/// The x axis and the minus z axis. The default of a node that names no mode.
	#[default]
	Y,
	/// The x and y axes. All 143 stock nodes that give a mode say this.
	Z,
}

impl DeferredAxis {
	/// The horizontal vector of a bone position (AC16): `(x, -z)` for mode `Y`, `(x, y)` for mode `Z`.
	pub fn horizontal(self, position: Vec3) -> [f32; 2] {
		match self {
			Self::Y => [position.x, -position.z],
			Self::Z => [position.x, position.y],
		}
	}
}

impl DeferredAxis {
	/// The mode a node names by its letter (`Y` or `Z`, any case); `None` for another word.
	pub fn from_letter(letter: &str) -> Option<Self> {
		match letter.trim().to_ascii_uppercase().as_str() {
			"Y" => Some(Self::Y),
			"Z" => Some(Self::Z),
			_ => None,
		}
	}
}
