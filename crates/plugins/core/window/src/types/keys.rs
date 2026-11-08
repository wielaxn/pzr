//! The keyboard keys, named by where they sit on the keyboard (physical keys), not by what they print.
//!
//! WASD stays WASD on every layout this way. A key without a name here is [`Key::Other`], carrying the scancode.

/// A physical key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
	/// A letter key, `'A'` to `'Z'`.
	Letter(char),
	/// A key of the number row, `'0'` to `'9'`.
	Digit(char),
	/// A function key, 1 to 12.
	Function(u8),
	ArrowUp,
	ArrowDown,
	ArrowLeft,
	ArrowRight,
	Space,
	Enter,
	Escape,
	Tab,
	Backspace,
	Delete,
	Insert,
	Home,
	End,
	PageUp,
	PageDown,
	Minus,
	Equals,
	KeypadPlus,
	KeypadMinus,
	LeftShift,
	RightShift,
	LeftControl,
	RightControl,
	LeftAlt,
	RightAlt,
	/// Any other key, by its scancode (the USB usage number of the key).
	Other(u32),
}

impl Key {
	/// The letter of a letter key.
	pub fn letter(self) -> Option<char> {
		match self {
			Key::Letter(c) => Some(c),
			_ => None,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_a_letter_key_has_a_letter() {
		assert_eq!(Key::Letter('W').letter(), Some('W'));
		assert_eq!(Key::Digit('1').letter(), None);
		assert_eq!(Key::Space.letter(), None);
	}
}
