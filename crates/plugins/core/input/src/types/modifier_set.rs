//! The modifier keys a binding needs held with its key.

use crate::types::physical_key::PhysicalKey;

/// Which of shift, control and alt a binding needs held. Each one is met by its left key or its right key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ModifierSet {
	pub shift: bool,
	pub control: bool,
	pub alt: bool,
}

impl ModifierSet {
	/// Whether no modifier is needed.
	pub fn is_empty(self) -> bool {
		!(self.shift || self.control || self.alt)
	}

	/// For each needed modifier, its left key and its right key.
	pub fn key_pairs(self) -> Vec<[PhysicalKey; 2]> {
		let mut pairs = Vec::new();
		if self.shift {
			pairs.push([PhysicalKey::KeyShiftLeft, PhysicalKey::KeyShiftRight]);
		}
		if self.control {
			pairs.push([PhysicalKey::KeyControlLeft, PhysicalKey::KeyControlRight]);
		}
		if self.alt {
			pairs.push([PhysicalKey::KeyAltLeft, PhysicalKey::KeyAltRight]);
		}
		pairs
	}

	/// The set without the modifier that `key` is a key of: a modifier key held on its own already meets its own modifier.
	pub fn without_the_modifier_of(
		self,
		key: PhysicalKey,
	) -> ModifierSet {
		let mut rest = self;
		match key {
			PhysicalKey::KeyShiftLeft | PhysicalKey::KeyShiftRight => rest.shift = false,
			PhysicalKey::KeyControlLeft | PhysicalKey::KeyControlRight => rest.control = false,
			PhysicalKey::KeyAltLeft | PhysicalKey::KeyAltRight => rest.alt = false,
			_ => {}
		}
		rest
	}
}
