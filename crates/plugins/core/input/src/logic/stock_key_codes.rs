//! The stock's key codes (the numbers in `Lua/keysB42.ini`) read through the key table.
//!
//! The stock numbers keys with the LWJGL 2 scan code set (`spec/ui/input.md`, "Key code table") and mouse buttons as 10000 plus the button
//! number. The table of keys (`key_table`) holds each code beside the key's other names; this file only looks a code up in it.

use crate::logic::key_table::KEY_TABLE;
use crate::types::key_row::KeyRow;
use crate::types::stock_key_code::StockKeyCode;

/// The code of an action with no key.
pub const UNBOUND_CODE: u32 = 0;

/// The key row of a stock code; `None` for a number that is no code of the stock.
pub fn key_row_of_stock_code(code: u32) -> Option<&'static KeyRow> {
	KEY_TABLE.iter().find(|row| row.stock_code.is_some_and(|own| u32::from(own) == code))
}

/// What a code of the bindings file stands for.
pub fn stock_key_code(code: u32) -> StockKeyCode {
	if code == UNBOUND_CODE {
		return StockKeyCode::Unbound;
	}
	match key_row_of_stock_code(code).and_then(|row| row.key) {
		Some(key) => StockKeyCode::Key(key),
		None => StockKeyCode::Unsupported(code),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::physical_key::PhysicalKey;

	/// The code table of the spec, as `(name, code)` pairs.
	fn spec_table() -> Vec<(String, u32)> {
		let path =
			std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../spec/ui/input.md");
		let text = std::fs::read_to_string(path).expect("the input spec");
		let start = text.find("NONE 0; ESCAPE 1;").expect("the key code table of the spec");
		let line = text[start..].lines().next().expect("the table line").trim_end_matches('.');
		line.split(';')
			.map(|row| {
				let (name, code) = row.trim().rsplit_once(' ').expect("name and code");
				(name.to_owned(), code.parse().expect("a number"))
			})
			.collect()
	}

	#[test]
	fn every_key_the_stock_can_bind_is_in_the_table_under_its_name_and_code() {
		for (name, code) in spec_table().into_iter().filter(|(name, _)| name != "NONE") {
			let row = key_row_of_stock_code(code).unwrap_or_else(|| panic!("{name} {code}"));
			let known =
				row.stock_name == Some(name.as_str()) || row.aliases.contains(&name.as_str());
			assert!(known, "{name} is not a name of the row for {code}: {row:?}");
		}
	}

	#[test]
	fn the_table_holds_no_stock_code_the_spec_does_not_have() {
		let spec = spec_table();
		for row in KEY_TABLE {
			let Some(code) = row.stock_code else {
				continue;
			};
			let in_spec = spec.iter().any(|(_, number)| *number == u32::from(code));
			assert!(in_spec || code >= 10_000, "{row:?}");
		}
	}

	#[test]
	fn the_unsupported_stock_keys_are_exactly_the_ones_without_an_sdl_scancode() {
		let unsupported: Vec<&str> = KEY_TABLE
			.iter()
			.filter(|row| row.key.is_none())
			.map(|row| row.stock_name.expect("a stock key"))
			.collect();
		assert_eq!(
			unsupported,
			["CIRCUMFLEX", "AT", "COLON", "UNDERLINE", "KANJI", "AX", "UNLABELED", "FUNCTION"]
		);
		for row in KEY_TABLE {
			assert_eq!(row.key.is_none(), row.unsupported.is_some(), "{row:?}");
			if row.key.is_some() && row.sdl_scancode.is_none() {
				assert!(
					row.stock_code.is_some_and(|code| code >= 10_000),
					"{row:?}: a keyboard key needs an SDL scancode"
				);
			}
		}
	}

	#[test]
	fn the_codes_the_stock_binds_by_default_are_the_keys_the_client_uses() {
		assert_eq!(stock_key_code(17), StockKeyCode::Key(PhysicalKey::KeyW));
		assert_eq!(stock_key_code(31), StockKeyCode::Key(PhysicalKey::KeyS));
		assert_eq!(stock_key_code(42), StockKeyCode::Key(PhysicalKey::KeyShiftLeft));
		assert_eq!(stock_key_code(56), StockKeyCode::Key(PhysicalKey::KeyAltLeft));
		assert_eq!(stock_key_code(29), StockKeyCode::Key(PhysicalKey::KeyControlLeft));
		assert_eq!(stock_key_code(46), StockKeyCode::Key(PhysicalKey::KeyC));
		assert_eq!(stock_key_code(13), StockKeyCode::Key(PhysicalKey::KeyEqual));
		assert_eq!(stock_key_code(12), StockKeyCode::Key(PhysicalKey::KeyMinus));
		assert_eq!(stock_key_code(207), StockKeyCode::Key(PhysicalKey::KeyEnd));
	}

	#[test]
	fn the_keys_that_were_unsupported_before_map_now() {
		assert_eq!(stock_key_code(100), StockKeyCode::Key(PhysicalKey::KeyF13));
		assert_eq!(stock_key_code(113), StockKeyCode::Key(PhysicalKey::KeyF19));
		assert_eq!(stock_key_code(112), StockKeyCode::Key(PhysicalKey::KeyKana));
		assert_eq!(stock_key_code(219), StockKeyCode::Key(PhysicalKey::KeyMetaLeft));
		assert_eq!(stock_key_code(220), StockKeyCode::Key(PhysicalKey::KeyMetaRight));
		assert_eq!(stock_key_code(141), StockKeyCode::Key(PhysicalKey::KeyNumpadEqual));
		assert_eq!(stock_key_code(148), StockKeyCode::Unsupported(148));
	}

	#[test]
	fn zero_is_unbound_and_mouse_buttons_are_ten_thousand_plus_the_button() {
		assert_eq!(stock_key_code(0), StockKeyCode::Unbound);
		assert_eq!(stock_key_code(10_000), StockKeyCode::Key(PhysicalKey::MouseButtonLeft));
		assert_eq!(stock_key_code(10_001), StockKeyCode::Key(PhysicalKey::MouseButtonRight));
		assert_eq!(stock_key_code(10_002), StockKeyCode::Key(PhysicalKey::MouseButtonMiddle));
		assert_eq!(stock_key_code(10_003), StockKeyCode::Key(PhysicalKey::MouseButtonBack));
		assert_eq!(stock_key_code(10_004), StockKeyCode::Key(PhysicalKey::MouseButtonForward));
		assert_eq!(stock_key_code(10_005), StockKeyCode::Unsupported(10_005));
	}

	#[test]
	fn a_number_that_is_no_code_is_unsupported() {
		assert_eq!(stock_key_code(84), StockKeyCode::Unsupported(84));
		assert_eq!(stock_key_code(255), StockKeyCode::Unsupported(255));
	}
}
