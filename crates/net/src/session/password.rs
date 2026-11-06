//! The password field of the login packet (spec login-handshake L3): the 60-character bcrypt form (cost 12, a fixed
//! public salt) of the lowercase hexadecimal MD5 of the password. An empty password stays empty. Hashing takes
//! about a quarter of a second, so a caller does it once before connecting.

use bcrypt::{Version, hash_with_salt};
use md5::{Digest, Md5};

/// The fixed salt, 22 characters in bcrypt's base-64 (the part after `$2a$12$` in every observed login).
const SALT_TEXT: &str = "O/BFHoDFPrfFaNPAACmWpu";
/// Cost factor seen in every observed login.
const COST: u32 = 12;
/// Characters of bcrypt's base-64 alphabet, in value order.
const BCRYPT_ALPHABET: &[u8; 64] =
	b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const SALT_BYTES: usize = 16;

/// The field the stock client sends for a plain password.
pub fn password_field(plain: &str) -> String {
	if plain.is_empty() {
		return String::new();
	}
	let digest_hex = lowercase_hex(&Md5::digest(plain.as_bytes()));
	match hash_with_salt(digest_hex.as_bytes(), COST, fixed_salt()) {
		Ok(parts) => parts.format_for_version(Version::TwoA),
		Err(_) => String::new(),
	}
}

fn lowercase_hex(bytes: &[u8]) -> String {
	bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Decodes the 22 base-64 characters into the 16 salt bytes (the last character carries only 4 useful bits).
fn fixed_salt() -> [u8; SALT_BYTES] {
	let mut salt = [0u8; SALT_BYTES];
	let (mut accumulator, mut bits, mut next) = (0u32, 0u32, 0usize);
	for character in SALT_TEXT.bytes() {
		let value = BCRYPT_ALPHABET
			.iter()
			.position(|&c| c == character)
			.unwrap_or(0) as u32;
		accumulator = (accumulator << 6) | value;
		bits += 6;
		if bits >= 8 && next < SALT_BYTES {
			bits -= 8;
			salt[next] = (accumulator >> bits) as u8;
			next += 1;
		}
	}
	salt
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_field_for_the_capture_password_matches_the_capture() {
		// Spec L3: `pzrcapture1` gives the field the stock client sent in capture cap12.
		assert_eq!(
			password_field("pzrcapture1"),
			"$2a$12$O/BFHoDFPrfFaNPAACmWpuXn.Bs29hZt9qag0g1hXngnCjomw/5kW"
		);
	}

	#[test]
	fn an_empty_password_is_sent_empty() {
		assert_eq!(password_field(""), "");
	}

	#[test]
	fn the_md5_step_matches_the_spec_digest() {
		// Spec L3: MD5 of `pzrcapture1`.
		let digest = Md5::digest(b"pzrcapture1");
		assert_eq!(lowercase_hex(&digest), "6d94302e73c0282a64b3682d64a5bbf9");
	}
}
