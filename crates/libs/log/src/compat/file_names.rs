//! The names of the `Logs/` files: `<stamp>_<prefix>_<name>.txt` (spec LG18, LG19).

/// The characters that cannot be in a file name on some system; they become an underscore.
const UNSAFE_CHARACTERS: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// How a run names its `Logs/` files: one start stamp and one prefix for every file of the run, `writeLog` files included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFileNames {
	stamp: Option<String>,
	prefix: Option<String>,
}

impl LogFileNames {
	/// `stamp` is the start stamp (`YYYY-MM-DD_HH-MM`), left out when `use_stamp` is false (`-useTimeStampedLogFileNames=false`);
	/// `prefix` is the text of `-debugLogFile=`, cleaned: trimmed, made safe, none when blank.
	pub fn new(stamp: &str, use_stamp: bool, prefix: Option<&str>) -> LogFileNames {
		LogFileNames {
			stamp: use_stamp.then(|| stamp.to_owned()),
			prefix: prefix
				.map(|p| safe_file_name(p.trim()))
				.filter(|p| !p.is_empty()),
		}
	}

	/// The file name of the log called `name`: `<stamp>_<prefix>_<name>.txt` with the parts that apply.
	pub fn file_name(&self, name: &str) -> String {
		let mut parts: Vec<&str> = Vec::new();
		parts.extend(self.stamp.as_deref());
		parts.extend(self.prefix.as_deref());
		let name = safe_file_name(name);
		parts.push(&name);
		format!("{}.txt", parts.join("_"))
	}
}

/// The text with every character a file name cannot hold replaced by `_`.
pub fn safe_file_name(text: &str) -> String {
	text.chars()
		.map(|c| {
			if UNSAFE_CHARACTERS.contains(&c) || c.is_control() {
				'_'
			} else {
				c
			}
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	const STAMP: &str = "2026-11-12_04-04";

	#[test]
	fn the_default_name_has_the_stamp() {
		let names = LogFileNames::new(STAMP, true, None);
		assert_eq!(names.file_name("DebugLog"), "2026-11-12_04-04_DebugLog.txt");
	}

	#[test]
	fn no_stamp_and_a_prefix() {
		let names = LogFileNames::new(STAMP, false, Some("lgprobe"));
		assert_eq!(
			names.file_name("DebugLog-server"),
			"lgprobe_DebugLog-server.txt"
		);
		assert_eq!(
			names.file_name("LGPROBE_custom"),
			"lgprobe_LGPROBE_custom.txt"
		);
	}

	#[test]
	fn stamp_then_prefix_then_name() {
		let names = LogFileNames::new(STAMP, true, Some("srv"));
		assert_eq!(names.file_name("chat"), "2026-11-12_04-04_srv_chat.txt");
	}

	#[test]
	fn a_blank_prefix_means_none_and_a_prefix_is_made_safe() {
		assert_eq!(
			LogFileNames::new(STAMP, false, Some("   ")).file_name("a"),
			"a.txt"
		);
		assert_eq!(
			LogFileNames::new(STAMP, false, Some(" a/b ")).file_name("c"),
			"a_b_c.txt"
		);
	}
}
