/// Which edges of the parent an element keeps its distance to when the parent is resized (spec/ui/element-tree.md T8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchors {
	pub left: bool,
	pub right: bool,
	pub top: bool,
	pub bottom: bool,
}

impl Default for Anchors {
	/// A fresh element is anchored to the top and left only (T1).
	fn default() -> Self {
		Anchors {
			left: true,
			right: false,
			top: true,
			bottom: false,
		}
	}
}
