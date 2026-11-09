/// A rotation key: a time in ticks and a quaternion.
///
/// The four numbers are stored in the file's order: `[w, x, y, z]`, the scalar part first. The matrix a key stands for has the layout
/// of the file's frame matrices (row-vector convention); see `pz-skeleton` for the conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationKey {
	/// The key's time in ticks (4,800 per second in every stock file).
	pub tick: u32,
	/// The quaternion `[w, x, y, z]`.
	pub value: [f32; 4],
}

/// A position or scale key: a time in ticks and three numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VectorKey {
	/// The key's time in ticks.
	pub tick: u32,
	/// The position (in model units, in the bone's parent space) or the scale.
	pub value: [f32; 3],
}

/// A key that has a time.
pub trait Keyed {
	/// The key's time in ticks.
	fn tick(&self) -> u32;
}

impl Keyed for RotationKey {
	fn tick(&self) -> u32 {
		self.tick
	}
}

impl Keyed for VectorKey {
	fn tick(&self) -> u32 {
		self.tick
	}
}
