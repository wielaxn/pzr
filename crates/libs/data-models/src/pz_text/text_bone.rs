/// A bone of a skinned text model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextBone {
	/// The bone's name.
	pub name: String,
	/// The index of the parent bone, `None` for the root.
	pub parent: Option<usize>,
}
