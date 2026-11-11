/// The name of one element of a [`crate::UiTree`]. It stays valid for the life of the tree: an element is never freed, as the Lua may still
/// hold it after it left every list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementId(pub u32);

impl ElementId {
	/// The position of the element in the tree's storage.
	pub fn index(self) -> usize {
		self.0 as usize
	}
}
