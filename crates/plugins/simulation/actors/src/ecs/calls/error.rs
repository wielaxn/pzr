//! Why a question about a character could not be answered.

use std::fmt;

/// A weapon question with no weapon to ask about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterCallError {
	/// Nothing is held in the primary hand.
	NoWeapon,
	/// The item is not a weapon.
	NotAWeapon,
}

impl fmt::Display for CharacterCallError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			CharacterCallError::NoWeapon => write!(f, "the character holds no weapon"),
			CharacterCallError::NotAWeapon => write!(f, "the item is not a weapon"),
		}
	}
}

impl std::error::Error for CharacterCallError {}
