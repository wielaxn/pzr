//! A key that counts only while modifier keys are held.

use pz_input::{ModifierSet, PhysicalKey};

/// A key with the modifiers that must be held with it (`Zoom in=key:13;shift:true` is `=` with shift).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModifiedKey {
	pub modifiers: ModifierSet,
	pub key: PhysicalKey,
}
