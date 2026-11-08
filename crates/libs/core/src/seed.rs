//! The seed of a world: the text a player types (or the golden runs' `pzr`) and the number made from it.
//!
//! The number is the one the original's seeded generator starts from (the hash of the text), because basement placement
//! must match the original exactly for the same text (spec `spec/data/map-extras.md` B6a). Every other random stream of our
//! own simulation derives from [`WorldSeed::number`] through [`WorldRng::for_stream`](crate::WorldRng::for_stream).

/// The seed text of the golden oracle runs (`meta.json` of 62 of the 63 screenshot runs; `docs/design/world.md` section 6).
pub const GOLDEN_SEED_TEXT: &str = "pzr";

/// A text turned into the signed 32-bit number `31 * h + c` over its UTF-16 code units (the public definition of the hash of a
/// string in Java's standard library).
pub fn text_hash(text: &str) -> i32 {
	text.encode_utf16().fold(0i32, |hash, unit| {
		hash.wrapping_mul(31).wrapping_add(i32::from(unit))
	})
}

/// The number a seed text stands for: its hash, sign-extended to 64 bits.
pub fn text_seed_number(text: &str) -> i64 {
	i64::from(text_hash(text))
}

/// The seed of one world: its text and the number derived from the text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorldSeed {
	text: String,
}

impl WorldSeed {
	/// A seed from the text a player entered.
	pub fn new(text: impl Into<String>) -> WorldSeed {
		WorldSeed { text: text.into() }
	}

	/// The text exactly as entered; placement uses it in this form.
	pub fn text(&self) -> &str {
		&self.text
	}

	/// The number the text stands for ([`text_seed_number`]).
	pub fn number(&self) -> i64 {
		text_seed_number(&self.text)
	}
}

impl Default for WorldSeed {
	/// The golden runs' seed, `pzr`.
	fn default() -> WorldSeed {
		WorldSeed::new(GOLDEN_SEED_TEXT)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_hash_of_a_text_follows_the_documented_formula() {
		assert_eq!(text_hash(""), 0);
		assert_eq!(text_hash("a"), 97);
		assert_eq!(text_hash("ab"), 97 * 31 + 98);
		// 31-based hash of a long text wraps in 32 bits.
		assert_eq!(text_hash("Hello, World!"), 1_498_789_909);
		assert_eq!(text_hash("pzr"), 111_528);
		// A character outside the basic plane is two code units.
		assert_eq!(text_hash("\u{1F600}"), 0xD83D * 31 + 0xDE00);
	}

	#[test]
	fn the_number_of_a_seed_is_the_sign_extended_hash_of_its_text() {
		assert_eq!(WorldSeed::new("pzr").number(), 111_528);
		// A text whose hash is negative keeps its sign in 64 bits (this one hashes to the smallest 32-bit number).
		assert_eq!(
			WorldSeed::new("polygenelubricants").number(),
			i64::from(i32::MIN)
		);
	}

	#[test]
	fn a_seed_keeps_its_text_and_the_default_is_the_golden_seed() {
		assert_eq!(WorldSeed::new("Muldraugh 7").text(), "Muldraugh 7");
		assert_eq!(WorldSeed::default().text(), GOLDEN_SEED_TEXT);
		assert_eq!(WorldSeed::new("a"), WorldSeed::new(String::from("a")));
		assert_ne!(WorldSeed::new("a"), WorldSeed::new("b"));
	}
}
