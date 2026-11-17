//! The two Windows registry values that name Steam's folder (spec PM6.2), read only. Built on Windows only.

#![allow(unsafe_code)] // the registry calls are foreign calls; each block below says why it is sound

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
	HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegOpenKeyExW,
	RegQueryValueExW,
};

use crate::environment::RegistryValues;

const USER_STEAM_KEY: &str = "Software\\Valve\\Steam";
const USER_STEAM_VALUE: &str = "SteamPath";
const MACHINE_STEAM_KEY: &str = "SOFTWARE\\WOW6432Node\\Valve\\Steam";
const MACHINE_STEAM_VALUE: &str = "InstallPath";
/// A path longer than this many UTF-16 units is not a Steam folder.
const MAX_VALUE_UNITS: usize = 1024;

/// Reads both values; a missing key or value is `None`.
pub fn read_steam_values() -> RegistryValues {
	RegistryValues {
		steam_path: read_text_value(HKEY_CURRENT_USER, USER_STEAM_KEY, USER_STEAM_VALUE),
		install_path: read_text_value(HKEY_LOCAL_MACHINE, MACHINE_STEAM_KEY, MACHINE_STEAM_VALUE),
	}
}

fn read_text_value(root: HKEY, key: &str, value: &str) -> Option<String> {
	let key_name = wide(key);
	let value_name = wide(value);
	let mut opened: HKEY = std::ptr::null_mut();
	// SAFETY: both names are NUL-terminated UTF-16 buffers that outlive the call, and `opened` is a valid place for the handle.
	let status = unsafe { RegOpenKeyExW(root, key_name.as_ptr(), 0, KEY_READ, &mut opened) };
	if status != ERROR_SUCCESS {
		return None;
	}
	let text = query_text(opened, &value_name);
	// SAFETY: `opened` was opened above and is closed once.
	unsafe { RegCloseKey(opened) };
	text
}

fn query_text(key: HKEY, value_name: &[u16]) -> Option<String> {
	let mut units = vec![0u16; MAX_VALUE_UNITS];
	let mut size_bytes = (units.len() * 2) as u32;
	// SAFETY: `units` has `size_bytes` writable bytes, `value_name` is NUL-terminated, and the null type pointer is allowed.
	let status = unsafe {
		RegQueryValueExW(
			key,
			value_name.as_ptr(),
			std::ptr::null(),
			std::ptr::null_mut(),
			units.as_mut_ptr().cast::<u8>(),
			&mut size_bytes,
		)
	};
	if status != ERROR_SUCCESS {
		return None;
	}
	units.truncate(size_bytes as usize / 2);
	let end = units
		.iter()
		.position(|unit| *unit == 0)
		.unwrap_or(units.len());
	let text = String::from_utf16(&units[..end]).ok()?;
	(!text.is_empty()).then_some(text)
}

fn wide(text: &str) -> Vec<u16> {
	text.encode_utf16().chain(std::iter::once(0)).collect()
}
