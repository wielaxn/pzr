//! Number text the way the option files and the skin colour texts write and read it: floats and doubles in the
//! shortest form that reads back, with at least one decimal (`1.0`, `0.65`, `1.0E10`), and decimal numbers cut
//! toward zero for whole-number options.
//! spec: data.options.sandbox.001 V1, F8; data.options.server.001 I5; xui-skins.md K14.

use std::fmt::{Display, LowerExp};

/// Numbers at or above this size, or below the small limit, are written with an exponent.
const PLAIN_TEXT_LARGEST: f64 = 10_000_000.0;
const PLAIN_TEXT_SMALLEST: f64 = 0.001;

/// A 32-bit float as the skin colour texts write it: `1.0`, `0.7882353`, `1.0E-4`.
pub fn float_text(value: f32) -> String {
	special_text(f64::from(value)).unwrap_or_else(|| shortest_text(value, f64::from(value).abs()))
}

/// A double as the option files write it: `150.0`, `0.35`, `1.0E7`.
pub fn double_text(value: f64) -> String {
	special_text(value).unwrap_or_else(|| shortest_text(value, value.abs()))
}

/// Not-a-number, the infinities and zero (which keeps its sign): the values with no digits to lay out.
fn special_text(value: f64) -> Option<String> {
	if value.is_nan() {
		return Some("NaN".to_owned());
	}
	if value.is_infinite() {
		return Some(if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned());
	}
	if value == 0.0 {
		return Some(
			if value.is_sign_negative() {
				"-0.0"
			} else {
				"0.0"
			}
			.to_owned(),
		);
	}
	None
}

/// The shortest digits that read back, plain between the two limits and with an exponent outside them.
fn shortest_text<T: Display + LowerExp>(value: T, magnitude: f64) -> String {
	if (PLAIN_TEXT_SMALLEST..PLAIN_TEXT_LARGEST).contains(&magnitude) {
		return with_decimal_point(format!("{value}"));
	}
	exponent_text(&format!("{value:e}"))
}

fn with_decimal_point(text: String) -> String {
	if text.contains('.') {
		text
	} else {
		format!("{text}.0")
	}
}

fn exponent_text(scientific: &str) -> String {
	let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific, "0"));
	format!("{}E{exponent}", with_decimal_point(mantissa.to_owned()))
}

/// A decimal number (a point or an exponent is allowed), or nothing when the text is not one. Blanks around the
/// number are ignored; names such as `inf` or `nan` are not numbers here.
pub fn parse_decimal(text: &str) -> Option<f64> {
	let trimmed = text.trim();
	let starts_like_number = trimmed
		.trim_start_matches(['+', '-'])
		.starts_with(|c: char| c.is_ascii_digit() || c == '.');
	if !starts_like_number {
		return None;
	}
	trimmed.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A whole number from decimal text, cut toward zero (`4.9` is 4, `-4.9` is -4).
pub fn parse_whole(text: &str) -> Option<i64> {
	let value = parse_decimal(text)?;
	Some(value.trunc() as i64)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn doubles_are_written_with_a_decimal_and_exponents_when_large() {
		assert_eq!(double_text(1.0), "1.0");
		assert_eq!(double_text(0.65), "0.65");
		assert_eq!(double_text(-0.5), "-0.5");
		assert_eq!(double_text(216.0), "216.0");
		assert_eq!(double_text(2_147_483_647.0), "2.147483647E9");
		assert_eq!(double_text(1.0e10), "1.0E10");
		assert_eq!(double_text(0.0001), "1.0E-4");
		assert_eq!(double_text(0.0), "0.0");
	}

	#[test]
	fn whole_numbers_are_cut_toward_zero() {
		assert_eq!(parse_whole("4.9"), Some(4));
		assert_eq!(parse_whole("-4.9"), Some(-4));
		assert_eq!(parse_whole("1e3"), Some(1000));
		assert_eq!(parse_whole("abc"), None);
		assert_eq!(parse_whole("inf"), None);
		assert_eq!(parse_whole(""), None);
	}

	#[test]
	fn floats_print_with_a_digit_after_the_point() {
		assert_eq!(float_text(1.0), "1.0");
		assert_eq!(float_text(0.0), "0.0");
		assert_eq!(float_text(0.1), "0.1");
		assert_eq!(float_text(201.0 / 255.0), "0.7882353");
		assert_eq!(float_text(0.05490196), "0.05490196");
		assert_eq!(float_text(-0.5), "-0.5");
		assert_eq!(float_text(1234.5), "1234.5");
	}

	#[test]
	fn doubles_print_the_shortest_text_that_reads_back() {
		assert_eq!(double_text(150.0), "150.0");
		assert_eq!(double_text(-1.0), "-1.0");
		assert_eq!(double_text(0.35), "0.35");
		assert_eq!(double_text(1234567.0), "1234567.0");
	}

	#[test]
	fn extreme_magnitudes_use_scientific_notation() {
		assert_eq!(double_text(1e7), "1.0E7");
		assert_eq!(double_text(1.5e-4), "1.5E-4");
		assert_eq!(float_text(0.001), "0.001");
		assert_eq!(float_text(0.0009), "9.0E-4");
	}

	#[test]
	fn special_values_use_the_platform_words() {
		assert_eq!(float_text(f32::NAN), "NaN");
		assert_eq!(double_text(f64::NEG_INFINITY), "-Infinity");
		assert_eq!(double_text(-0.0), "-0.0");
	}
}
