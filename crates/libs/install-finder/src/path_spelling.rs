//! The two spellings of a path under Wine as pure text work (spec PM6.22, PM6.23): a Linux path as the `Z:` path the program sees,
//! and a drive path tidied. Nothing here reads a disk.
//!
//! pzr:ext D1595 a Linux path becomes its `Z:` spelling under Wine by one fixed text rule; the stock has no such conversion

/// Why a typed text is not a path (spec PM6.21, PM6.22). The `Display` text is the one the player sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathRefusal {
	/// A relative text, or a drive with nothing after it.
	NotAFullPath,
	LinuxPathOnWindows,
	WindowsPathOnLinux,
	/// `~name/...`: only the one host user is ever read.
	TildeNameNotHandled,
	/// `~` with no known home; carries the reason in words.
	HomeUnknown(String),
	BackslashInLinuxPath,
	/// A name Windows cannot hold (a colon, a question mark and the like); carries the name.
	NotRepresentable(String),
}

impl std::fmt::Display for PathRefusal {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NotAFullPath => formatter.write_str("not a full path"),
			Self::LinuxPathOnWindows => formatter.write_str("a Linux path on Windows"),
			Self::WindowsPathOnLinux => formatter.write_str("a Windows path on Linux"),
			Self::TildeNameNotHandled => formatter.write_str("~name not handled"),
			Self::HomeUnknown(reason) => write!(formatter, "home unknown: {reason}"),
			Self::BackslashInLinuxPath => formatter.write_str("a backslash in a Linux path"),
			Self::NotRepresentable(name) => {
				write!(formatter, "not representable in a Windows path: {name}")
			}
		}
	}
}

/// The drive that shows the host's root folder.
pub const HOST_DRIVE_PREFIX: &str = "Z:";
const WINDOWS_SEPARATOR: char = '\\';
const LINUX_SEPARATOR: char = '/';
const CURRENT_FOLDER_NAME: &str = ".";
/// Characters a Windows name cannot hold besides the backslash and control characters.
const NOT_IN_WINDOWS_NAMES: [char; 7] = ['<', '>', ':', '"', '|', '?', '*'];

/// The names of a Linux path: split at `/`, empty names and `.` dropped, `..` kept as typed (PM6.22 step 1).
pub fn linux_names(text: &str) -> Vec<&str> {
	text.split(LINUX_SEPARATOR)
		.filter(|name| !name.is_empty() && *name != CURRENT_FOLDER_NAME)
		.collect()
}

/// A Linux path in the host spelling, tidied: names joined with `/` behind a leading `/`.
pub fn host_spelling_of_names(names: &[&str]) -> String {
	format!(
		"{LINUX_SEPARATOR}{}",
		names.join(&LINUX_SEPARATOR.to_string())
	)
}

/// The `Z:` spelling of a Linux path (PM6.22): `Z:\` and the names joined with `\`.
pub fn linux_to_windows(host: &str) -> Result<String, PathRefusal> {
	let names = linux_names(host);
	for name in &names {
		check_name(name)?;
	}
	Ok(drive_spelling(HOST_DRIVE_PREFIX, &names))
}

fn check_name(name: &str) -> Result<(), PathRefusal> {
	if name.contains(WINDOWS_SEPARATOR) {
		return Err(PathRefusal::BackslashInLinuxPath);
	}
	let unrepresentable = name
		.chars()
		.any(|c| c.is_control() || NOT_IN_WINDOWS_NAMES.contains(&c));
	if unrepresentable {
		return Err(PathRefusal::NotRepresentable(name.to_string()));
	}
	Ok(())
}

/// A drive prefix (`C:`, `z:`) and names as a Windows path; no names gives the drive root, `C:\`.
pub fn drive_spelling(drive: &str, names: &[&str]) -> String {
	format!(
		"{drive}{WINDOWS_SEPARATOR}{}",
		names.join(&WINDOWS_SEPARATOR.to_string())
	)
}

/// A text that starts with a drive letter and a colon: its prefix (`C:`, case kept) and the names after it, split at either
/// separator with the empty ones dropped (PM6.21 step 2). `None` when the text is not drive-spelled (a letter, a colon, then a
/// separator or the end).
pub fn split_drive_text(text: &str) -> Option<(&str, Vec<&str>)> {
	let mut chars = text.chars();
	let letter = chars.next().filter(char::is_ascii_alphabetic)?;
	if chars.next() != Some(':') {
		return None;
	}
	let rest = &text[letter.len_utf8() + 1..];
	let starts_a_path = rest.is_empty() || rest.starts_with([WINDOWS_SEPARATOR, LINUX_SEPARATOR]);
	if !starts_a_path {
		return None;
	}
	let names = rest
		.split([WINDOWS_SEPARATOR, LINUX_SEPARATOR])
		.filter(|name| !name.is_empty())
		.collect();
	Some((&text[..letter.len_utf8() + 1], names))
}

/// The host spelling of names under a host folder: the folder, a `/`, and the names; the folder alone when there are none.
pub fn names_under_host_folder(folder: &str, names: &[&str]) -> String {
	let folder = folder.trim_end_matches(LINUX_SEPARATOR);
	if names.is_empty() {
		return if folder.is_empty() {
			LINUX_SEPARATOR.to_string()
		} else {
			folder.to_string()
		};
	}
	format!(
		"{folder}{LINUX_SEPARATOR}{}",
		names.join(&LINUX_SEPARATOR.to_string())
	)
}
