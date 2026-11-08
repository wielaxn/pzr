//! Names of items and containers inside one [`super::ItemStore`].

/// An item in an [`super::ItemStore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(pub(super) u32);

/// A container in an [`super::ItemStore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContainerId(pub(super) u32);

impl ItemId {
	pub(super) fn index(self) -> usize {
		self.0 as usize
	}
}

impl ContainerId {
	pub(super) fn index(self) -> usize {
		self.0 as usize
	}
}
