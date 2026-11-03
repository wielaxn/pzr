//! The reading rules every appearance file shares: which child element a field takes, and how text becomes a
//! boolean, a whole number or a decimal number. spec: data.clothing.outfits.001 X1 to X6.
//!
//! The files are read with a lenient binding: element names are case sensitive, unknown elements are ignored,
//! a field written twice takes the last one, a list collects every element of its name, text is kept exactly,
//! and a value that cannot be read gives 0 or false (not the field's default).

use crate::xml::Element;

/// X4: the text that reads as true besides `true`.
const TRUE_TEXTS: [&str; 2] = ["true", "1"];
/// X6: texts that are numbers by themselves.
const NOT_A_NUMBER_TEXT: &str = "NaN";
const POSITIVE_INFINITY_TEXT: &str = "INF";
const NEGATIVE_INFINITY_TEXT: &str = "-INF";
/// X6: a number text must not end with a type letter.
const TYPE_LETTERS: [char; 4] = ['f', 'F', 'd', 'D'];
/// X6: the characters a number text may start and end with (a hexadecimal number ends in a digit of its exponent).
const NUMBER_EDGE_CHARACTERS: &str = "0123456789.+-";
/// The largest character that a trim removes (a space and everything below it).
const LAST_TRIMMED_CHARACTER: char = ' ';
const HEX_RADIX: u32 = 16;
/// A hexadecimal mantissa keeps digits while its top four bits are free (60 bits, more than a double holds).
const MANTISSA_ROOM_SHIFT: u32 = 60;
/// Binary exponents beyond this are 0 or infinity anyway.
const MOST_EXPONENT: i64 = 1_200;

/// X3: the text of the last child element named `tag`; `None` when there is none (the field keeps its default).
pub fn last_text<'e>(parent: &'e Element, tag: &str) -> Option<&'e str> {
    last_child(parent, tag).map(|child| child.text.as_str())
}

/// X2: the last child element named `tag`.
pub fn last_child<'e>(parent: &'e Element, tag: &str) -> Option<&'e Element> {
    parent.children.iter().rev().find(|child| child.tag == tag)
}

/// X2: every child element named `tag`, in order.
pub fn children_named<'e>(parent: &'e Element, tag: &str) -> impl Iterator<Item = &'e Element> {
    parent.children.iter().filter(move |child| child.tag == tag)
}

/// X2, X3: the texts of every child element named `tag`, in order (an empty element is an empty text).
pub fn text_list(parent: &Element, tag: &str) -> Vec<String> {
    children_named(parent, tag)
        .map(|child| child.text.clone())
        .collect()
}

/// The text with every leading and trailing character at or below a space removed.
pub fn java_trim(text: &str) -> &str {
    text.trim_matches(|c: char| c <= LAST_TRIMMED_CHARACTER)
}

/// X4: `true` and `1` (after trimming) are true; everything else is false.
pub fn read_bool(text: &str) -> bool {
    TRUE_TEXTS.contains(&java_trim(text))
}

/// X4: a boolean field with a default; a missing element keeps the default, a present one is read.
pub fn bool_field(parent: &Element, tag: &str, default: bool) -> bool {
    last_text(parent, tag).map_or(default, read_bool)
}

/// X5: an optional sign and decimal digits; anything else is 0. Values past 32 bits wrap around.
pub fn read_int(text: &str) -> i32 {
    let trimmed = java_trim(text);
    let (negative, digits) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    let magnitude = digits.bytes().fold(0u32, |acc, digit| {
        acc.wrapping_mul(10).wrapping_add(u32::from(digit - b'0'))
    });
    let wrapped = if negative {
        magnitude.wrapping_neg()
    } else {
        magnitude
    };
    wrapped as i32
}

/// X5: a whole-number field with a default.
pub fn int_field(parent: &Element, tag: &str, default: i32) -> i32 {
    last_text(parent, tag).map_or(default, read_int)
}

/// X6: `NaN`, `INF` and `-INF` are themselves; text that ends in a type letter or does not start and end with a
/// digit, point or sign is refused (0); anything else is read as a decimal or hexadecimal number.
pub fn read_float(text: &str) -> f64 {
    let trimmed = java_trim(text);
    match trimmed {
        NOT_A_NUMBER_TEXT => return f64::NAN,
        POSITIVE_INFINITY_TEXT => return f64::INFINITY,
        NEGATIVE_INFINITY_TEXT => return f64::NEG_INFINITY,
        _ => {}
    }
    let (Some(first), Some(last)) = (trimmed.chars().next(), trimmed.chars().next_back()) else {
        return 0.0;
    };
    let edge_ok = |c: char| NUMBER_EDGE_CHARACTERS.contains(c);
    if TYPE_LETTERS.contains(&last) || !edge_ok(first) || !edge_ok(last) {
        return 0.0;
    }
    parse_decimal_or_hexadecimal(trimmed).unwrap_or(0.0)
}

fn parse_decimal_or_hexadecimal(text: &str) -> Option<f64> {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if unsigned.starts_with("0x") || unsigned.starts_with("0X") {
        return parse_hexadecimal(text.starts_with('-'), &unsigned[2..]);
    }
    text.parse::<f64>().ok()
}

/// `0x hexdigits [. hexdigits] p [sign] digits` after the sign: the exponent letter is required.
fn parse_hexadecimal(negative: bool, body: &str) -> Option<f64> {
    let (mantissa_text, exponent_text) = body.split_once(['p', 'P'])?;
    let (whole, fraction) = mantissa_text.split_once('.').unwrap_or((mantissa_text, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let exponent: i64 = exponent_text.parse().ok()?;
    let mut mantissa = 0u64;
    let mut dropped_digits = 0i64;
    for digit in whole.chars().chain(fraction.chars()) {
        let value = digit.to_digit(HEX_RADIX)?;
        if mantissa >> MANTISSA_ROOM_SHIFT == 0 {
            mantissa = mantissa * u64::from(HEX_RADIX) + u64::from(value);
        } else {
            dropped_digits += 1;
        }
    }
    let binary_exponent = exponent - 4 * fraction.chars().count() as i64 + 4 * dropped_digits;
    let magnitude =
        mantissa as f64 * 2f64.powi(binary_exponent.clamp(-MOST_EXPONENT, MOST_EXPONENT) as i32);
    Some(if negative { -magnitude } else { magnitude })
}

/// I2: backslashes in a model, texture or folder text become `/`.
pub fn with_forward_slashes(text: &str) -> String {
    text.replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_true_and_one_read_as_true_after_trimming() {
        for yes in ["true", "1", " true ", "\n1\t"] {
            assert!(read_bool(yes), "{yes:?}");
        }
        for no in ["TRUE", "True", "yes", "on", "0", "false", "", "  ", "2"] {
            assert!(!read_bool(no), "{no:?}");
        }
    }

    #[test]
    fn a_boolean_field_keeps_its_default_only_when_the_element_is_missing() {
        let element = crate::xml::parse_xml("<a><x>yes</x><y></y></a>").unwrap();
        assert!(!bool_field(&element, "x", true));
        assert!(!bool_field(&element, "y", true));
        assert!(bool_field(&element, "missing", true));
    }

    #[test]
    fn whole_numbers_take_signs_and_digits_only_and_wrap_at_32_bits() {
        assert_eq!(read_int("3"), 3);
        assert_eq!(read_int(" +4 "), 4);
        assert_eq!(read_int("-5"), -5);
        assert_eq!(read_int("2147483647"), i32::MAX);
        assert_eq!(read_int("2147483648"), i32::MIN);
        assert_eq!(read_int("4294967296"), 0);
        assert_eq!(read_int("-2147483649"), i32::MAX);
        for refused in ["3.0", "0x10", "1e2", "", " ", "abc", "٣", "--1", "+", "1 2"] {
            assert_eq!(read_int(refused), 0, "{refused:?}");
        }
    }

    #[test]
    fn decimal_numbers_follow_the_edge_rules() {
        assert_eq!(read_float(".5"), 0.5);
        assert_eq!(read_float("5."), 5.0);
        assert_eq!(read_float(" +0.25 "), 0.25);
        assert_eq!(read_float("1E-1"), 0.1);
        assert_eq!(read_float("0x1p-1"), 0.5);
        assert_eq!(read_float("-0x1.8p1"), -3.0);
        assert!(read_float("NaN").is_nan());
        assert_eq!(read_float("INF"), f64::INFINITY);
        assert_eq!(read_float("-INF"), f64::NEG_INFINITY);
        for refused in [
            "abc", "50%", "Infinity", "1f", "1D", "0,5", "1_0", "", "  ", ".", "-", "1e", "0x10",
            "0x", "0xp1", "+-1", "1.5.5",
        ] {
            assert_eq!(read_float(refused), 0.0, "{refused:?}");
        }
    }

    #[test]
    fn the_last_element_of_a_name_wins_and_lists_keep_every_element() {
        let element =
            crate::xml::parse_xml("<a><n>one</n><l>x</l><n>two</n><l/><L>no</L></a>").unwrap();
        assert_eq!(last_text(&element, "n"), Some("two"));
        assert_eq!(last_text(&element, "N"), None);
        assert_eq!(text_list(&element, "l"), ["x", ""]);
    }

    #[test]
    fn backslashes_become_slashes() {
        assert_eq!(with_forward_slashes("Zz\\Dir\\m_full"), "Zz/Dir/m_full");
    }
}
