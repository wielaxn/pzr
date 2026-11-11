//! The names of the keys the Lua sees: the `Keyboard.KEY_*` constants and the key name table (spec/ui/input.md, "Key code table" and I32).

use pz_input::{KEY_TABLE, KeyRow};

/// The first code of a mouse button used as a key (spec/ui/input.md I10).
const MOUSE_CODE_BASE: i32 = 10_000;
/// The name of key code 0.
const NO_KEY_NAME: &str = "NONE";
/// The prefix of the constants of the `Keyboard` class.
pub const CONSTANT_PREFIX: &str = "KEY_";
/// The code the host reports for a key it has no name for (`Keyboard.KEYBOARD_SIZE` minus one is the last code of the table's range).
const UNNAMED_CODE: i32 = 255;
/// The spellings of the modifier keys `getKeyCode` accepts besides the table's names.
const MODIFIER_SPELLINGS: [(&str, i32); 4] =
	[("Left SHIFT", 42), ("Right SHIFT", 54), ("Left ALT", 56), ("Right ALT", 184)];
/// The Windows keys: two more names of the two meta keys, constants only (`KEY_LWIN`).
const WINDOWS_KEY_CONSTANTS: [(&str, u16); 2] = [("LWIN", 219), ("RWIN", 220)];

fn is_keyboard_row(row: &KeyRow) -> bool {
	row.stock_name.is_some() && row.stock_code.is_some_and(|code| i32::from(code) < MOUSE_CODE_BASE)
}

/// The constants `Keyboard.KEY_<name>` and their codes: every key of the stock's table, the two Windows key names and `KEY_NONE`.
pub fn keyboard_constants() -> Vec<(String, u16)> {
	let mut found = vec![(format!("{CONSTANT_PREFIX}{NO_KEY_NAME}"), 0)];
	for row in KEY_TABLE.iter().filter(|row| is_keyboard_row(row)) {
		if let (Some(name), Some(code)) = (row.stock_name, row.stock_code) {
			found.push((format!("{CONSTANT_PREFIX}{name}"), code));
		}
	}
	for (name, code) in WINDOWS_KEY_CONSTANTS {
		found.push((format!("{CONSTANT_PREFIX}{name}"), code));
	}
	found
}

// pzr:dev D200 key names are the US layout's printable names; the stock asks the host's keyboard layout
/// The name `Keyboard.getKeyName` gives a keyboard code: the name of the stock's table, the `KP_` spelling for the keypad, and the printable
/// character of the keyboard layout (the US layout here) for keys that print one. None for a code with no key and for mouse codes.
pub fn keyboard_key_name(code: i32) -> Option<String> {
	if code == 0 {
		return Some(NO_KEY_NAME.to_owned());
	}
	let row = KEY_TABLE.iter().find(|row| {
		is_keyboard_row(row) && row.stock_code.is_some_and(|own| i32::from(own) == code)
	})?;
	Some(name_of_row(row))
}

fn name_of_row(row: &KeyRow) -> String {
	if let Some(keypad) = row.aliases.iter().find(|alias| alias.starts_with("KP_")) {
		return (*keypad).to_owned();
	}
	if row.display.chars().count() == 1 {
		return row.display.to_uppercase();
	}
	row.stock_name.unwrap_or_default().to_owned()
}

/// `getKeyCode(name)`: the code of a key by the names of the table or the four modifier spellings; 0 for a name that is none.
pub fn key_code_of_name(name: &str) -> i32 {
	if let Some((_, code)) = MODIFIER_SPELLINGS.iter().find(|(spelling, _)| *spelling == name) {
		return *code;
	}
	for row in KEY_TABLE.iter().filter(|row| is_keyboard_row(row)) {
		if name_of_row(row) == name || row.stock_name == Some(name) {
			return row.stock_code.map_or(0, i32::from);
		}
	}
	0
}

/// The translation key of the name of a key code, and whether it is a mouse button (`IGUI_mouse_btn_<n>`) or a keyboard key (`IGUI_Key_<name>`).
pub fn translation_key_of_code(code: i32) -> Option<(String, bool)> {
	if code >= MOUSE_CODE_BASE {
		return Some((format!("IGUI_mouse_btn_{}", code - MOUSE_CODE_BASE), true));
	}
	if code == UNNAMED_CODE {
		return None;
	}
	keyboard_key_name(code).map(|name| (format!("IGUI_Key_{name}"), false))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_names_of_the_keys_the_oracle_measured_are_the_same() {
		let want = [
			(1, "ESCAPE"),
			(14, "BACK"),
			(15, "TAB"),
			(28, "RETURN"),
			(29, "LCONTROL"),
			(30, "A"),
			(42, "LSHIFT"),
			(57, "SPACE"),
			(59, "F1"),
			(71, "KP_7"),
			(156, "KP_ENTER"),
			(199, "HOME"),
			(200, "UP"),
			(211, "DELETE"),
			(219, "LMETA"),
			(0, "NONE"),
		];
		for (code, name) in want {
			assert_eq!(keyboard_key_name(code).as_deref(), Some(name), "{code}");
		}
		assert_eq!(keyboard_key_name(255), None);
		assert_eq!(keyboard_key_name(10_000), None);
	}

	#[test]
	fn the_codes_of_names_include_the_modifier_spellings_and_give_zero_for_unknown_names() {
		assert_eq!(key_code_of_name("ESCAPE"), 1);
		assert_eq!(key_code_of_name("W"), 17);
		assert_eq!(key_code_of_name("Left SHIFT"), 42);
		assert_eq!(key_code_of_name("Right ALT"), 184);
		assert_eq!(key_code_of_name("nothing"), 0);
	}

	#[test]
	fn the_constants_hold_the_windows_key_names_and_none() {
		let constants = keyboard_constants();
		let has = |name: &str, code: u16| constants.iter().any(|(n, c)| n == name && *c == code);
		assert!(
			has("KEY_NONE", 0) && has("KEY_LWIN", 219) && has("KEY_LMETA", 219) && has("KEY_J", 36)
		);
	}

	#[test]
	fn mouse_codes_translate_by_button_number() {
		assert_eq!(translation_key_of_code(10_001), Some(("IGUI_mouse_btn_1".to_owned(), true)));
		assert_eq!(translation_key_of_code(29), Some(("IGUI_Key_LCONTROL".to_owned(), false)));
	}
}
