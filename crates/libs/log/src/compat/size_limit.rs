//! The console file's size limit and its switch (spec LG21).

use crate::role::Role;

/// The smallest limit the switch accepts, in KB.
pub const MIN_CONSOLE_LIMIT_KB: u64 = 512;
/// The largest limit the switch accepts, in KB.
pub const MAX_CONSOLE_LIMIT_KB: u64 = 102_400;

/// The limit in KB from the switch's text (`-console_dot_txt_size_kb=<n>`): clamped to 512..102,400; the role's default when the text is
/// missing, not a number or not positive.
pub fn console_limit_kb(requested: Option<&str>, role: Role) -> u64 {
	let parsed = requested
		.and_then(|text| text.trim().parse::<i64>().ok())
		.filter(|n| *n > 0);
	match parsed {
		Some(kb) => (kb as u64).clamp(MIN_CONSOLE_LIMIT_KB, MAX_CONSOLE_LIMIT_KB),
		None => role.default_console_limit_kb(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn defaults_by_role() {
		assert_eq!(console_limit_kb(None, Role::Client), 5_120);
		assert_eq!(console_limit_kb(None, Role::Server), 20_480);
	}

	#[test]
	fn values_are_clamped() {
		assert_eq!(console_limit_kb(Some("100"), Role::Client), 512);
		assert_eq!(console_limit_kb(Some("512"), Role::Client), 512);
		assert_eq!(console_limit_kb(Some("999999"), Role::Server), 102_400);
	}

	#[test]
	fn unusable_values_are_ignored() {
		for text in ["abc", "0", "-5", ""] {
			assert_eq!(
				console_limit_kb(Some(text), Role::Server),
				20_480,
				"{text:?}"
			);
		}
	}
}
