//! The values an item's definitions gave its keys, kept only for the keys that were set.
//!
//! An item sets a few dozen of the 372 known keys at most, so the values are a list sorted by key slot and not one cell per
//! known key: a cell per key held 32 bytes for every key of every item, set or not.

use super::convert::KeyValue;
use super::keys::ItemKeyId;

/// The value of each key an item set, in key slot order.
// pzr:opt D428 an item keeps the values of the keys it set, not one cell for each of the 372 known keys, so the item scripts take a fraction of the memory (the same values are read; item probe sets and boot probe rows)
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct KeyValues {
	entries: Vec<(u16, KeyValue)>,
}

impl KeyValues {
	fn position(&self, key: ItemKeyId) -> Result<usize, usize> {
		let slot = slot_of(key);
		self.entries.binary_search_by_key(&slot, |(held, _)| *held)
	}

	/// The value the key was set to.
	pub fn get(&self, key: ItemKeyId) -> Option<&KeyValue> {
		let at = self.position(key).ok()?;
		Some(&self.entries[at].1)
	}

	/// The value the key was set to, to change.
	pub fn get_mut(&mut self, key: ItemKeyId) -> Option<&mut KeyValue> {
		let at = self.position(key).ok()?;
		Some(&mut self.entries[at].1)
	}

	/// Sets the value of the key, replacing the one it had.
	pub fn set(&mut self, key: ItemKeyId, value: KeyValue) {
		match self.position(key) {
			Ok(at) => self.entries[at].1 = value,
			Err(at) => self.entries.insert(at, (slot_of(key), value)),
		}
	}

	/// Gives back the memory the list reserved beyond its values.
	pub fn shrink(&mut self) {
		self.entries.shrink_to_fit();
	}
}

fn slot_of(key: ItemKeyId) -> u16 {
	u16::try_from(key.slot()).expect("the known item keys are fewer than 65,536")
}
