//! Keys by name: the words a settings file or a command line uses for a keyboard key or a mouse button. A name is matched without regard
//! to case, spaces, underscores and hyphens (`left-shift`, `LeftShift` and `left shift` are one key), and every key answers to the name
//! the stock's key table gives it (`LCONTROL`, `NUMPAD7`), to the name settings show (`Left Ctrl`, `Keypad 7`) and to its aliases
//! (`Ctrl`, `Esc`, `Enter`, `KP_7`). All of it comes from the key table; this file holds no name.

use crate::logic::key_table::KEY_TABLE;
use crate::types::key_row::KeyRow;
use crate::types::physical_key::PhysicalKey;

/// A name with case, spaces, underscores and hyphens taken out. A hyphen that is the last character stays (`Keypad -`, `-`).
fn squeeze(name: &str) -> String {
	let letters: Vec<char> = name.trim().to_lowercase().chars().collect();
	let last = letters.len().saturating_sub(1);
	letters
		.iter()
		.enumerate()
		.filter(|(at, letter)| match letter {
			' ' | '_' => false,
			'-' => *at == last,
			_ => true,
		})
		.map(|(_, letter)| *letter)
		.collect()
}

/// Every name a row answers to: the stock's, the one settings show, and the aliases.
fn names_of(row: &KeyRow) -> impl Iterator<Item = &'static str> + '_ {
	row.stock_name
		.into_iter()
		.chain(std::iter::once(row.display))
		.chain(row.aliases.iter().copied())
}

/// The row a name stands for: a key of this engine or a key of the stock's that has no input here. `None` for a word that names no key.
pub fn key_row_from_name(name: &str) -> Option<&'static KeyRow> {
	let wanted = squeeze(name);
	if wanted.is_empty() {
		return None;
	}
	KEY_TABLE.iter().find(|row| names_of(row).any(|known| squeeze(known) == wanted))
}

/// The key a name stands for, or `None` for a name that is no key of this engine (a key only the stock has is none here too; ask
/// [`key_row_from_name`] for the reason).
pub fn physical_key_from_name(name: &str) -> Option<PhysicalKey> {
	key_row_from_name(name)?.key
}

/// The name settings show for a key (`Left Shift`, `C`); `None` for a gamepad input and the like, which have no name.
pub fn display_name_of(key: PhysicalKey) -> Option<&'static str> {
	KEY_TABLE.iter().find(|row| row.key == Some(key)).map(|row| row.display)
}

/// The display names of every key of this engine that settings may use, joined for an error message.
pub fn key_names_text() -> String {
	KEY_TABLE
		.iter()
		.filter(|row| row.key.is_some())
		.map(|row| row.display)
		.collect::<Vec<_>>()
		.join(", ")
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn names_match_without_case_spaces_or_hyphens() {
		for spelling in
			["Left Shift", "left shift", "LeftShift", "left-shift", "left_shift", "LSHIFT"]
		{
			assert_eq!(
				physical_key_from_name(spelling),
				Some(PhysicalKey::KeyShiftLeft),
				"{spelling}"
			);
		}
		assert_eq!(physical_key_from_name("c"), Some(PhysicalKey::KeyC));
		assert_eq!(physical_key_from_name("F5"), Some(PhysicalKey::KeyF5));
		assert_eq!(physical_key_from_name("7"), Some(PhysicalKey::KeyDigit7));
	}

	#[test]
	fn the_minus_keys_keep_their_trailing_hyphen_and_aliases_work() {
		assert_eq!(physical_key_from_name("-"), Some(PhysicalKey::KeyMinus));
		assert_eq!(physical_key_from_name("Keypad -"), Some(PhysicalKey::KeyNumpadSubtract));
		assert_eq!(physical_key_from_name("Ctrl"), Some(PhysicalKey::KeyControlLeft));
		assert_eq!(physical_key_from_name("Esc"), Some(PhysicalKey::KeyEscape));
		assert_eq!(physical_key_from_name("Enter"), Some(PhysicalKey::KeyEnter));
	}

	#[test]
	fn the_stocks_own_names_work() {
		assert_eq!(physical_key_from_name("LCONTROL"), Some(PhysicalKey::KeyControlLeft));
		assert_eq!(physical_key_from_name("NUMPAD7"), Some(PhysicalKey::KeyNumpad7));
		assert_eq!(physical_key_from_name("KP_7"), Some(PhysicalKey::KeyNumpad7));
		assert_eq!(physical_key_from_name("PRIOR"), Some(PhysicalKey::KeyPageUp));
		assert_eq!(physical_key_from_name("LWIN"), Some(PhysicalKey::KeyMetaLeft));
		assert_eq!(physical_key_from_name("BACK"), Some(PhysicalKey::KeyBackspace));
	}

	#[test]
	fn a_key_only_the_stock_has_is_a_row_without_a_key_and_with_a_reason() {
		let row = key_row_from_name("Kanji").expect("a stock key");
		assert_eq!(row.key, None);
		assert!(row.unsupported.is_some_and(|reason| reason.contains("PC-98")));
		assert_eq!(physical_key_from_name("Kanji"), None);
	}

	#[test]
	fn a_word_that_is_no_key_is_none() {
		assert_eq!(physical_key_from_name("Hyper"), None);
		assert_eq!(physical_key_from_name(""), None);
		assert_eq!(physical_key_from_name("   "), None);
		assert!(key_row_from_name("Hyper").is_none());
	}

	#[test]
	fn no_two_keys_answer_to_the_same_name() {
		let mut seen: Vec<(String, usize)> = Vec::new();
		for (at, row) in KEY_TABLE.iter().enumerate() {
			for name in names_of(row) {
				let squeezed = squeeze(name);
				match seen.iter().find(|(known, _)| *known == squeezed) {
					Some((_, other)) => {
						assert_eq!(
							*other, at,
							"`{name}` names two keys: {:?} and {:?}",
							KEY_TABLE[*other], row
						)
					}
					None => seen.push((squeezed, at)),
				}
			}
		}
	}

	#[test]
	fn every_name_of_every_key_finds_its_own_row_and_the_display_name_comes_back() {
		for row in KEY_TABLE {
			for name in names_of(row) {
				assert_eq!(key_row_from_name(name), Some(row), "{name}");
			}
			if let Some(key) = row.key {
				assert_eq!(display_name_of(key), Some(row.display));
				assert_eq!(physical_key_from_name(row.display), Some(key));
			}
		}
	}

	#[test]
	fn the_old_names_still_find_the_same_keys() {
		let old = [
			("Escape", PhysicalKey::KeyEscape),
			("Space", PhysicalKey::KeySpace),
			("Return", PhysicalKey::KeyEnter),
			("Tab", PhysicalKey::KeyTab),
			("Backspace", PhysicalKey::KeyBackspace),
			("Caps Lock", PhysicalKey::KeyCapsLock),
			("Left Shift", PhysicalKey::KeyShiftLeft),
			("Right Shift", PhysicalKey::KeyShiftRight),
			("Left Ctrl", PhysicalKey::KeyControlLeft),
			("Right Ctrl", PhysicalKey::KeyControlRight),
			("Left Alt", PhysicalKey::KeyAltLeft),
			("Right Alt", PhysicalKey::KeyAltRight),
			("Up", PhysicalKey::KeyArrowUp),
			("Down", PhysicalKey::KeyArrowDown),
			("Left", PhysicalKey::KeyArrowLeft),
			("Right", PhysicalKey::KeyArrowRight),
			("Page Up", PhysicalKey::KeyPageUp),
			("Page Down", PhysicalKey::KeyPageDown),
			("\\", PhysicalKey::KeyBackslash),
			("'", PhysicalKey::KeyQuote),
			("`", PhysicalKey::KeyBackquote),
			("Keypad 0", PhysicalKey::KeyNumpad0),
			("Keypad +", PhysicalKey::KeyNumpadAdd),
			("Keypad *", PhysicalKey::KeyNumpadMultiply),
			("Keypad /", PhysicalKey::KeyNumpadDivide),
			("Keypad .", PhysicalKey::KeyNumpadDecimal),
			("Keypad Enter", PhysicalKey::KeyNumpadEnter),
			("Control", PhysicalKey::KeyControlLeft),
			("Shift", PhysicalKey::KeyShiftLeft),
			("Alt", PhysicalKey::KeyAltLeft),
			("Arrow Up", PhysicalKey::KeyArrowUp),
			("PgUp", PhysicalKey::KeyPageUp),
			("PgDn", PhysicalKey::KeyPageDown),
			("Minus", PhysicalKey::KeyMinus),
			("Equals", PhysicalKey::KeyEqual),
			("Plus", PhysicalKey::KeyEqual),
		];
		for (name, key) in old {
			assert_eq!(physical_key_from_name(name), Some(key), "{name}");
		}
	}
}
