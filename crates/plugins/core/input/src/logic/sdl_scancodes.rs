//! The window library's scancodes read through the key table. SDL 3 numbers its scancodes with the USB usage numbers; the window plugin
//! hands the number of a scancode to [`physical_key_of_sdl_scancode`] and gets the key of this engine, or nothing for a key without one.

use crate::logic::key_table::KEY_TABLE;
use crate::types::physical_key::PhysicalKey;

/// The key of an SDL scancode; `None` for a scancode no row of the table has.
pub fn physical_key_of_sdl_scancode(scancode: u32) -> Option<PhysicalKey> {
	KEY_TABLE
		.iter()
		.find(|row| row.sdl_scancode.is_some_and(|own| u32::from(own) == scancode))
		.and_then(|row| row.key)
}

/// The SDL scancode number of a key; `None` for a mouse button and the inputs that are no keyboard key.
pub fn sdl_scancode_of(key: PhysicalKey) -> Option<u32> {
	KEY_TABLE
		.iter()
		.find(|row| row.key == Some(key))
		.and_then(|row| row.sdl_scancode)
		.map(u32::from)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_scancodes_are_the_usb_usage_numbers_of_the_keys() {
		assert_eq!(physical_key_of_sdl_scancode(4), Some(PhysicalKey::KeyA));
		assert_eq!(physical_key_of_sdl_scancode(26), Some(PhysicalKey::KeyW));
		assert_eq!(physical_key_of_sdl_scancode(225), Some(PhysicalKey::KeyShiftLeft));
		assert_eq!(physical_key_of_sdl_scancode(104), Some(PhysicalKey::KeyF13));
		assert_eq!(physical_key_of_sdl_scancode(227), Some(PhysicalKey::KeyMetaLeft));
	}

	#[test]
	fn a_scancode_without_a_row_is_none_and_every_key_round_trips() {
		assert_eq!(physical_key_of_sdl_scancode(0), None);
		assert_eq!(physical_key_of_sdl_scancode(u32::MAX), None);
		for row in KEY_TABLE {
			let (Some(key), Some(scancode)) = (row.key, row.sdl_scancode) else {
				continue;
			};
			assert_eq!(physical_key_of_sdl_scancode(u32::from(scancode)), Some(key), "{row:?}");
			assert_eq!(sdl_scancode_of(key), Some(u32::from(scancode)));
		}
	}

	#[test]
	fn no_two_rows_share_a_scancode() {
		let mut seen = Vec::new();
		for scancode in KEY_TABLE.iter().filter_map(|row| row.sdl_scancode) {
			assert!(!seen.contains(&scancode), "{scancode}");
			seen.push(scancode);
		}
	}
}
