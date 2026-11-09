/// One keyed pose of a bone in a text model's own animation.
#[derive(Debug, Clone, PartialEq)]
pub struct TextAnimationFrame {
	/// The index of the bone in the model's bone list.
	pub bone: usize,
	/// The bone's name as the frame line writes it.
	pub bone_name: String,
	/// The time in seconds.
	pub seconds: f32,
	/// The bone's position.
	pub translation: [f32; 3],
	/// The bone's rotation as a quaternion `[x, y, z, w]`.
	pub rotation: [f32; 4],
}

/// An animation stored inside a text model.
#[derive(Debug, Clone, PartialEq)]
pub struct TextAnimation {
	/// The animation's name.
	pub name: String,
	/// The length in seconds.
	pub duration_seconds: f32,
	/// The keyed poses, bone after bone.
	pub frames: Vec<TextAnimationFrame>,
}
