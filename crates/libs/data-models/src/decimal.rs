//! Fast paths for the numbers of the stock files, which are plain decimals with a few digits (`-0.173648`, `0.03427700`, `4800`).
//!
//! Each function reads a number at the start of the bytes it is given and answers `None` when the number is not of the plain shape, so
//! that the caller reads it the general way and gets exactly the value (or the error) it always got. The caller checks what follows the
//! number: `1e5` starts with the plain number `1`, and it is the caller's check that rejects it.

/// The largest whole number an `f64` holds exactly (2 to the power 53).
const LARGEST_EXACT_WHOLE: u64 = 1 << 53;

/// The powers of ten an `f64` holds exactly, 1 to 10^22.
const EXACT_POWERS_OF_TEN: [f64; 23] = [
	1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
	1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

/// A decimal number such as `-0.173648` at the start of `bytes` (no exponent, no sign other than `-`), and the number of bytes it takes.
///
/// The digits make a whole number below 2^53, which is divided by a power of ten up to 10^22. Both are exact `f64` values, so the one
/// division gives the correctly rounded `f64`; rounding that to `f32` gives the correctly rounded `f32` as well, because an `f64` has more
/// than twice the digits of an `f32` plus two. The general parser (`str::parse`) is correctly rounded too, so the values are equal.
pub(crate) fn plain_float(bytes: &[u8]) -> Option<(f32, usize)> {
	let negative = bytes.first() == Some(&b'-');
	let mut at = usize::from(negative);
	let (whole, whole_digits) = digits_value(bytes, &mut at, 0)?;
	let mut value = whole;
	let mut fraction_digits = 0;
	if bytes.get(at) == Some(&b'.') {
		at += 1;
		let fraction_start = at;
		(value, _) = digits_value(bytes, &mut at, whole)?;
		fraction_digits = at - fraction_start;
	}
	if whole_digits + fraction_digits == 0 || fraction_digits >= EXACT_POWERS_OF_TEN.len() {
		return None;
	}
	let magnitude = (value as f64 / EXACT_POWERS_OF_TEN[fraction_digits]) as f32;
	Some((if negative { -magnitude } else { magnitude }, at))
}

/// A run of decimal digits as a whole number at the start of `bytes`, and the number of bytes it takes.
pub(crate) fn plain_unsigned(bytes: &[u8]) -> Option<(u32, usize)> {
	let mut length = 0;
	let value = bytes
		.iter()
		.take_while(|byte| byte.is_ascii_digit())
		.try_fold(0u32, |value, &byte| {
			length += 1;
			value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))
		})?;
	(length > 0).then_some((value, length))
}

/// Appends the digits at `at` to `value` (moving `at` past them) while the result stays a whole number an `f64` holds exactly.
/// Answers the new value and how many digits were taken, or `None` when the number outgrows that.
fn digits_value(bytes: &[u8], at: &mut usize, mut value: u64) -> Option<(u64, usize)> {
	let start = *at;
	while let Some(digit) = bytes.get(*at).filter(|byte| byte.is_ascii_digit()) {
		value = value * 10 + u64::from(digit - b'0');
		if value > LARGEST_EXACT_WHOLE {
			return None;
		}
		*at += 1;
	}
	Some((value, *at - start))
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A small deterministic generator, so that the test needs no crate and repeats.
	struct Sequence(u64);

	impl Sequence {
		fn next(&mut self) -> u64 {
			self.0 = self
				.0
				.wrapping_mul(6_364_136_223_846_793_005)
				.wrapping_add(1_442_695_040_888_963_407);
			self.0 >> 33
		}
	}

	/// The text of a number: a sign, up to `whole_digits` whole digits and up to `fraction_digits` fraction digits of random value.
	fn random_number(rng: &mut Sequence, whole_digits: u64, fraction_digits: u64) -> String {
		let mut text = String::new();
		if rng.next().is_multiple_of(3) {
			text.push('-');
		}
		for _ in 0..=rng.next() % whole_digits {
			text.push(char::from(b'0' + (rng.next() % 10) as u8));
		}
		if !rng.next().is_multiple_of(8) {
			text.push('.');
			for _ in 0..rng.next() % (fraction_digits + 1) {
				text.push(char::from(b'0' + (rng.next() % 10) as u8));
			}
		}
		text
	}

	fn assert_same_as_the_general_parser(text: &str) {
		let general = text.parse::<f32>();
		match (plain_float(text.as_bytes()), general) {
			(Some((value, length)), Ok(general)) => {
				assert_eq!(length, text.len(), "{text}");
				assert_eq!(value.to_bits(), general.to_bits(), "{text}");
			}
			(Some(_), Err(_)) => panic!("{text} is not a number for the general parser"),
			(None, _) => {}
		}
	}

	#[test]
	fn plain_floats_equal_the_general_parser_bit_for_bit() {
		let mut rng = Sequence(7);
		for _ in 0..2_000_000 {
			assert_same_as_the_general_parser(&random_number(&mut rng, 8, 14));
		}
	}

	#[test]
	fn plain_floats_with_many_digits_equal_the_general_parser() {
		let mut rng = Sequence(11);
		for _ in 0..500_000 {
			assert_same_as_the_general_parser(&random_number(&mut rng, 17, 25));
		}
	}

	#[test]
	fn the_stock_shapes_are_taken_on_the_fast_path() {
		for text in [
			"0.173648",
			"-0.000000",
			"1.000000",
			"-0.64742450",
			"12",
			"7.",
		] {
			assert!(plain_float(text.as_bytes()).is_some(), "{text}");
		}
	}

	#[test]
	fn other_shapes_are_left_to_the_general_parser() {
		for text in [
			"",
			"-",
			".",
			"-.",
			"+1",
			"1e5",
			"nan",
			"inf",
			"x",
			"\"1\"",
			"123456789012345678901",
		] {
			let taken = plain_float(text.as_bytes()).filter(|&(_, length)| length == text.len());
			assert!(taken.is_none(), "{text}");
		}
	}

	#[test]
	fn a_number_stops_where_its_digits_stop() {
		assert_eq!(plain_float(b"1.5;2").map(|found| found.1), Some(3));
		assert_eq!(plain_unsigned(b"42,7"), Some((42, 2)));
		assert_eq!(plain_unsigned(b"4294967296"), None);
		assert_eq!(plain_unsigned(b";"), None);
	}
}
