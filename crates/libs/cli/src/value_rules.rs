//! The stock's rules for the value of an argument: what the server checks while it reads the line (spec CL5, CL6, CL21, CL22) and how a
//! cache folder is written (CL11).

use std::net::Ipv4Addr;
use std::path::PathBuf;

use crate::word::ValueCheck;

/// The port a server listens on when none is given or the given one is out of range (spec CL6).
pub const DEFAULT_PORT: u16 = 16261;

/// Account names are 2 to 32 characters (spec CL21).
const ACCOUNT_NAME_LENGTH: std::ops::RangeInclusive<usize> = 2..=32;
/// Characters an account name may not hold (spec CL21).
const ACCOUNT_NAME_FORBIDDEN: &str = ";@$,\\/.'?\"";
/// The reserved account name: other names may not start with it (spec CL21).
const ADMIN_NAME: &str = "admin";

/// What a checked value became.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checked {
	Text(String),
	Port(u16),
	Address(Ipv4Addr),
}

/// Checks `value` of the argument `spelling` as the stock's server does; the error is the line to write before the process ends.
pub fn check_value(check: ValueCheck, spelling: &str, value: &str) -> Result<Checked, String> {
	let value = value.trim();
	if value.is_empty() && check != ValueCheck::None {
		return Err(format!("empty argument given to \"{spelling}\""));
	}
	match check {
		ValueCheck::None | ValueCheck::Text => Ok(Checked::Text(value.to_owned())),
		ValueCheck::Port => check_port(spelling, value).map(Checked::Port),
		ValueCheck::Address => check_address(value).map(Checked::Address),
		ValueCheck::Switch => check_switch(spelling, value).map(Checked::Text),
		ValueCheck::AccountName => check_account_name(spelling, value).map(Checked::Text),
	}
}

/// A port is an integer; one outside 0..=65535 falls back to the default (spec CL6).
fn check_port(spelling: &str, value: &str) -> Result<u16, String> {
	let number: i32 = value
		.parse()
		.map_err(|_| format!("expected an integer after \"{spelling}\""))?;
	Ok(u16::try_from(number).unwrap_or(DEFAULT_PORT))
}

fn check_address(value: &str) -> Result<Ipv4Addr, String> {
	let bad = || format!("expected IP address after \"-ip\", got \"{value}\"");
	let parts: Vec<&str> = value.split('.').collect();
	if parts.len() != 4 || parts.iter().any(|part| !is_decimal_digits(part)) {
		return Err(bad());
	}
	let octet = |part: &&str| part.parse::<u8>().map_err(|_| bad());
	let octets: Result<Vec<u8>, String> = parts.iter().map(octet).collect();
	let octets = octets?;
	Ok(Ipv4Addr::new(octets[0], octets[1], octets[2], octets[3]))
}

fn is_decimal_digits(part: &str) -> bool {
	!part.is_empty() && part.chars().all(|c| c.is_ascii_digit())
}

fn check_switch(spelling: &str, value: &str) -> Result<String, String> {
	match value.to_ascii_lowercase().as_str() {
		"true" | "false" => Ok(value.to_ascii_lowercase()),
		_ => Err(format!("expected true or false after \"{spelling}\"")),
	}
}

/// The account name rule: length, forbidden characters, and the `admin` prefix belongs to the account `admin` alone. The stock also
/// refuses names that hold a word of its profanity filter; that list is not part of this layer.
fn check_account_name(spelling: &str, value: &str) -> Result<String, String> {
	let valid = ACCOUNT_NAME_LENGTH.contains(&value.chars().count())
		&& !value
			.chars()
			.any(|c| ACCOUNT_NAME_FORBIDDEN.contains(c) || c.is_control())
		&& (value == ADMIN_NAME || !value.starts_with(ADMIN_NAME));
	if valid {
		Ok(value.to_owned())
	} else {
		Err(format!("invalid username given to \"{spelling}\""))
	}
}

/// The cache folder an `-cachedir=` value names: trimmed, `/` made the platform's separator, relative paths taken from the working
/// folder (spec CL11). An empty value is the working folder itself.
pub fn resolve_cache_folder(value: &str) -> PathBuf {
	let separator = std::path::MAIN_SEPARATOR.to_string();
	let path = PathBuf::from(value.trim().replace('/', &separator));
	if path.is_absolute() {
		return path;
	}
	std::env::current_dir().map_or(path.clone(), |here| here.join(path))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn error(check: ValueCheck, spelling: &str, value: &str) -> String {
		check_value(check, spelling, value).expect_err("a bad value")
	}

	#[test]
	fn a_port_is_trimmed_and_out_of_range_gives_the_default() {
		assert_eq!(
			check_value(ValueCheck::Port, "-port", " 17031 "),
			Ok(Checked::Port(17031))
		);
		assert_eq!(
			check_value(ValueCheck::Port, "-port", "0"),
			Ok(Checked::Port(0))
		);
		assert_eq!(
			check_value(ValueCheck::Port, "-port", "65535"),
			Ok(Checked::Port(65535))
		);
		assert_eq!(
			check_value(ValueCheck::Port, "-port", "-5"),
			Ok(Checked::Port(DEFAULT_PORT))
		);
		assert_eq!(
			check_value(ValueCheck::Port, "-port", "70000"),
			Ok(Checked::Port(DEFAULT_PORT))
		);
	}

	#[test]
	fn a_port_that_is_not_an_integer_is_an_error() {
		assert_eq!(
			error(ValueCheck::Port, "-port", "abc"),
			"expected an integer after \"-port\""
		);
		assert_eq!(
			error(ValueCheck::Port, "-udpport", "1.5"),
			"expected an integer after \"-udpport\""
		);
		assert_eq!(
			error(ValueCheck::Port, "-port", "  "),
			"empty argument given to \"-port\""
		);
	}

	#[test]
	fn an_address_is_four_decimal_numbers_up_to_255() {
		assert_eq!(
			check_value(ValueCheck::Address, "-ip", "127.0.0.1"),
			Ok(Checked::Address(Ipv4Addr::LOCALHOST))
		);
		assert_eq!(
			error(ValueCheck::Address, "-ip", "1.2.3"),
			"expected IP address after \"-ip\", got \"1.2.3\""
		);
		assert!(error(ValueCheck::Address, "-ip", "300.1.1.1").contains("got \"300.1.1.1\""));
		assert!(error(ValueCheck::Address, "-ip", "1.2.3.+4").contains("expected IP address"));
	}

	#[test]
	fn a_switch_is_true_or_false_in_any_case() {
		assert_eq!(
			check_value(ValueCheck::Switch, "-steamvac", "TRUE"),
			Ok(Checked::Text("true".into()))
		);
		assert_eq!(
			error(ValueCheck::Switch, "-steamvac", "yes"),
			"expected true or false after \"-steamvac\""
		);
	}

	#[test]
	fn account_names_follow_the_rules_of_the_stock() {
		let ok = |name: &str| check_value(ValueCheck::AccountName, "-adminusername", name).is_ok();
		assert!(ok("admin") && ok("cliadmin") && ok("ab"));
		let (long, longest) = ("x".repeat(33), "x".repeat(32));
		assert!(!ok("a") && !ok(&long) && ok(&longest));
		assert!(!ok("a.b") && !ok("a b;") && !ok("administrator"));
		assert_eq!(
			error(ValueCheck::AccountName, "-adminusername", "a.b"),
			"invalid username given to \"-adminusername\""
		);
	}

	#[test]
	fn a_cache_folder_is_made_absolute_from_the_working_folder() {
		assert_eq!(resolve_cache_folder(" /tmp/x "), PathBuf::from("/tmp/x"));
		let here = std::env::current_dir().expect("a working folder");
		assert_eq!(resolve_cache_folder("rel/dir"), here.join("rel/dir"));
		assert_eq!(resolve_cache_folder(""), here);
	}
}
