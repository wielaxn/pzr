//! One row of the key table: everything the engine knows about one key, in one place.

use crate::types::physical_key::PhysicalKey;

/// One key. The table of these rows (`logic::key_table::KEY_TABLE`) is the only place a key's identity is written down: the key's name in
/// the stock's table, its code in the stock's bindings file, its SDL scancode, the name settings files show and the other spellings they
/// accept. The lookups by name, by stock code and by SDL scancode are all made from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyRow {
	/// The key of this engine. `None` is a key the stock can bind that this engine has no input for; `unsupported` then says why.
	pub key: Option<PhysicalKey>,
	/// The name in the stock's key table (`LCONTROL`, `NUMPAD7`); none for a key the stock has no code for.
	pub stock_name: Option<&'static str>,
	/// The code in the stock's bindings file (the LWJGL 2 scan code; 10000 plus the button for a mouse button).
	pub stock_code: Option<u16>,
	/// The SDL3 scancode number (SDL's scancodes are the USB usage numbers); none for a mouse button and for a key SDL has no scancode for.
	pub sdl_scancode: Option<u16>,
	/// The name settings files, command lines and lists show (`Left Shift`, `C`, `Keypad +`).
	pub display: &'static str,
	/// Other spellings that name the key, besides the display name and the stock's name.
	pub aliases: &'static [&'static str],
	/// Why this engine has no input for the key; set exactly when `key` is `None`.
	pub unsupported: Option<&'static str>,
}

impl KeyRow {
	/// A key of the keyboard that the stock can bind and SDL has a scancode for.
	pub const fn stock_key(
		key: PhysicalKey,
		stock_name: &'static str,
		stock_code: u16,
		sdl_scancode: u16,
		display: &'static str,
		aliases: &'static [&'static str],
	) -> KeyRow {
		KeyRow {
			key: Some(key),
			stock_name: Some(stock_name),
			stock_code: Some(stock_code),
			sdl_scancode: Some(sdl_scancode),
			display,
			aliases,
			unsupported: None,
		}
	}

	/// A key of the keyboard that SDL has and the stock has no code for (the media keys).
	pub const fn sdl_key(
		key: PhysicalKey,
		sdl_scancode: u16,
		display: &'static str,
		aliases: &'static [&'static str],
	) -> KeyRow {
		KeyRow {
			key: Some(key),
			stock_name: None,
			stock_code: None,
			sdl_scancode: Some(sdl_scancode),
			display,
			aliases,
			unsupported: None,
		}
	}

	/// A mouse button the stock numbers (10000 plus the button).
	pub const fn mouse_button(
		key: PhysicalKey,
		stock_code: u16,
		display: &'static str,
		aliases: &'static [&'static str],
	) -> KeyRow {
		KeyRow {
			key: Some(key),
			stock_name: None,
			stock_code: Some(stock_code),
			sdl_scancode: None,
			display,
			aliases,
			unsupported: None,
		}
	}

	/// A key the stock can bind that this engine has no input for, with the reason.
	pub const fn unsupported(
		stock_name: &'static str,
		stock_code: u16,
		display: &'static str,
		reason: &'static str,
	) -> KeyRow {
		KeyRow {
			key: None,
			stock_name: Some(stock_name),
			stock_code: Some(stock_code),
			sdl_scancode: None,
			display,
			aliases: &[],
			unsupported: Some(reason),
		}
	}
}
