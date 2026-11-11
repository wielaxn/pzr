/// One key press the host queued for a text box: the key's code and the character it typed (spec/ui/input.md I25). A character with no key
/// of its own (a composed letter) has code 0; a key that types nothing (an arrow) has no character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextEntryEvent {
	pub code: u16,
	pub character: Option<char>,
}

impl TextEntryEvent {
	/// A key that went down.
	pub fn key(code: u16) -> TextEntryEvent {
		TextEntryEvent {
			code,
			character: None,
		}
	}

	/// A character that was typed.
	pub fn character(character: char) -> TextEntryEvent {
		TextEntryEvent {
			code: 0,
			character: Some(character),
		}
	}
}
