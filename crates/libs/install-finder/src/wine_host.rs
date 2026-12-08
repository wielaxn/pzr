//! The questions the Windows build asks of Wine itself, all read only (spec PM6.12, PM6.24): whether it is Wine, which host folder a
//! drive shows, and which host path a path really is. Built on Windows only.
//!
//! pzr:ext D1595 Wine is recognised by an export of `ntdll.dll` and a drive's host folder is asked of Wine's own conversion; real Windows has neither

#![allow(unsafe_code)] // both questions are lookups of exported functions by name; each block below says why it is sound

use std::ffi::{CStr, c_char, c_void};

use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapFree};

use crate::file_view::DriveFolder;

const NTDLL: &str = "ntdll.dll";
const KERNEL32: &str = "kernel32.dll";
/// Wine's documented export that tells a program it runs on Wine. It is looked up and never called.
const WINE_VERSION_EXPORT: &[u8] = b"wine_get_version\0";
/// Wine's documented export that turns a Windows path into the host's path.
const WINE_UNIX_NAME_EXPORT: &[u8] = b"wine_get_unix_file_name\0";

/// Wine's conversion: a NUL-terminated UTF-16 Windows path in, a host path in a heap block of the process out (null when there is none).
type UnixFileName = unsafe extern "C" fn(*const u16) -> *mut c_char;

/// Whether the already loaded `ntdll.dll` exports Wine's version function. Absent library or name: not Wine.
pub fn exports_wine_version() -> bool {
	loaded_module(NTDLL).is_some_and(|module| export_of(module, WINE_VERSION_EXPORT).is_some())
}

/// The host folder a drive letter is mapped to, by asking Wine to convert the drive's root (`X:\`).
pub fn drive_folder(letter: char) -> DriveFolder {
	let root = format!("{}:\\", letter.to_ascii_uppercase());
	match host_name_of(&root) {
		HostName::Path(text) => DriveFolder::Folder(text),
		HostName::None => DriveFolder::NotMapped,
		HostName::CannotAsk => DriveFolder::Unknown,
	}
}

/// The host path of a Windows path with the host's links resolved (the Windows file calls do not resolve them under Wine), without
/// a trailing `/`; `None` when Wine cannot be asked or has no such name.
pub fn host_real_path(windows_path: &str) -> Option<String> {
	match host_name_of(windows_path) {
		HostName::Path(text) => {
			Some(text.trim_end_matches('/').to_string()).filter(|text| !text.is_empty())
		}
		HostName::None | HostName::CannotAsk => None,
	}
}

enum HostName {
	Path(String),
	/// Wine answered and has no host name for the path.
	None,
	/// There is no Wine here to ask.
	CannotAsk,
}

fn host_name_of(windows_path: &str) -> HostName {
	let Some(module) = loaded_module(KERNEL32) else {
		return HostName::CannotAsk;
	};
	let Some(address) = export_of(module, WINE_UNIX_NAME_EXPORT) else {
		return HostName::CannotAsk;
	};
	// SAFETY: the export of this name has this signature in Wine (documented); a Windows without Wine has no such export, and then
	// `export_of` found nothing above.
	let convert: UnixFileName = unsafe { std::mem::transmute(address) };
	let wide_path = wide(windows_path);
	// SAFETY: `wide_path` is a NUL-terminated UTF-16 buffer that outlives the call.
	let block = unsafe { convert(wide_path.as_ptr()) };
	if block.is_null() {
		return HostName::None;
	}
	// SAFETY: a non-null answer is a NUL-terminated string in a heap block of this process, valid until it is freed below.
	let text = unsafe { CStr::from_ptr(block) }
		.to_string_lossy()
		.into_owned();
	// SAFETY: the block came from the process heap (Wine's documented rule) and is freed once, after the copy above.
	unsafe { HeapFree(GetProcessHeap(), 0, block.cast::<c_void>()) };
	HostName::Path(text)
}

fn loaded_module(name: &str) -> Option<HMODULE> {
	let wide_name = wide(name);
	// SAFETY: `wide_name` is a NUL-terminated UTF-16 buffer that outlives the call; the call only looks the module up and does not load one.
	let module = unsafe { GetModuleHandleW(wide_name.as_ptr()) };
	(!module.is_null()).then_some(module)
}

fn export_of(module: HMODULE, name: &[u8]) -> Option<unsafe extern "system" fn() -> isize> {
	// SAFETY: `module` is a handle that `GetModuleHandleW` returned, and `name` is NUL-terminated ASCII.
	unsafe { GetProcAddress(module, name.as_ptr()) }
}

fn wide(text: &str) -> Vec<u16> {
	text.encode_utf16().chain(std::iter::once(0)).collect()
}
