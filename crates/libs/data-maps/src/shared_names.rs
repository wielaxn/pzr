//! One copy of each tile name for all the cell headers that list it.
//!
//! A map's cells list tile names, and the cells of one map list mostly the same ones: a name read for each cell would be held again for every cell.

use std::collections::HashSet;
use std::sync::Arc;

/// The names read so far, each held once.
#[derive(Debug, Default)]
pub(crate) struct SharedNames {
	held: HashSet<Arc<str>>,
}

impl SharedNames {
	/// The copy of the name held here; a name not held yet is kept.
	pub fn share(&mut self, name: Arc<str>) -> Arc<str> {
		if let Some(held) = self.held.get(&name) {
			return Arc::clone(held);
		}
		self.held.insert(Arc::clone(&name));
		name
	}

	/// The names of a list, each as the copy held here, in a list with room for no more than they take.
	pub fn share_all(&mut self, names: Vec<Arc<str>>) -> Vec<Arc<str>> {
		let mut shared = Vec::with_capacity(names.len());
		shared.extend(names.into_iter().map(|name| self.share(name)));
		shared
	}
}
