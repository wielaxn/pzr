//! The flags of a container a script sets (CO6): the pane's acknowledgement, the network flag and "explored".

use super::ids::ContainerId;
use super::store::ItemStore;

impl ItemStore {
	/// `setDrawDirty`: the pane's acknowledgement.
	pub fn set_draw_dirty(
		&mut self,
		container: ContainerId,
		dirty: bool,
	) {
		self.container_mut(container).draw_dirty = dirty;
	}

	/// `setDirty`.
	pub fn set_dirty(
		&mut self,
		container: ContainerId,
		dirty: bool,
	) {
		self.container_mut(container).dirty = dirty;
	}

	/// `setExplored`.
	pub fn set_explored(
		&mut self,
		container: ContainerId,
		explored: bool,
	) {
		self.container_mut(container).explored = explored;
	}
}
