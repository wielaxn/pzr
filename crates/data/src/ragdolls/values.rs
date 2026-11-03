//! The value forms of ragdoll and physics hit reaction entries (spec ragdolls.md G7).

use crate::items::{read_integer, read_number};
use crate::script::trim_script;

/// G7: the pieces of a vector are cut at single space characters.
const VECTOR_SEPARATOR: char = ' ';

/// G7: an integer is an optional sign and decimal digits in the 32-bit range. A bad value fails the script.
pub fn int(key: &str, value: &str) -> Result<i32, String> {
    read_integer(value).ok_or_else(|| format!("{key} = {value} is not an integer"))
}

/// G7: a 32-bit float in the platform's decimal and hexadecimal forms. A bad value fails the script.
pub fn float(key: &str, value: &str) -> Result<f32, String> {
    read_number(value).ok_or_else(|| format!("{key} = {value} is not a number"))
}

/// G7: `true` in any case is true, anything else is false and never fails.
pub fn boolean(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}

/// G7: the first three pieces between single spaces, each a float. A fourth and later piece is never read; fewer
/// than three pieces, an empty piece (two spaces in a row) or a piece that is not a float fails the script.
pub fn vector3(key: &str, value: &str) -> Result<[f32; 3], String> {
    let mut numbers = [0.0; 3];
    let mut pieces = value.split(VECTOR_SEPARATOR);
    for slot in &mut numbers {
        let piece = pieces
            .next()
            .ok_or_else(|| format!("{key} = {value} has fewer than three numbers"))?;
        *slot = read_number(trim_script(piece))
            .ok_or_else(|| format!("{key} = {value} has a piece that is not a number"))?;
    }
    Ok(numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_follow_the_32_bit_decimal_form() {
        for good in ["7", "-7", "+7", "007", "2147483647", "-2147483648"] {
            assert!(int("k", good).is_ok(), "{good}");
        }
        for bad in [
            "abc",
            "1.5",
            "7.0",
            "0x10",
            "1e2",
            "1_0",
            "7 7",
            "",
            "2147483648",
            "99999999999",
        ] {
            assert!(int("k", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn floats_accept_suffixes_special_words_and_hexadecimal() {
        for good in [
            "1.5",
            "1.5f",
            "1.5d",
            "1.5F",
            "1e3",
            ".5",
            "5.",
            "+2",
            "-0.5",
            "1e400",
            "NaN",
            "Infinity",
            "-Infinity",
            "0x1p3",
        ] {
            assert!(float("k", good).is_ok(), "{good}");
        }
        for bad in ["abc", "1_0", "1 5", "1;5", "", "nan", "inf", ".", "0x10"] {
            assert!(float("k", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn booleans_never_fail() {
        assert!(boolean("TRUE") && boolean("true"));
        assert!(!boolean("abc") && !boolean("") && !boolean("1"));
    }

    #[test]
    fn vectors_read_three_pieces_and_ignore_the_rest() {
        assert_eq!(vector3("k", "1 2 3 x"), Ok([1.0, 2.0, 3.0]));
        assert_eq!(vector3("k", "1f 2d 3"), Ok([1.0, 2.0, 3.0]));
        assert_eq!(vector3("k", "0x1p3 1 2"), Ok([8.0, 1.0, 2.0]));
        for bad in ["1 2", "1", "", "1\t2\t3", "1  2 3", "1 2 x", "x 2 3"] {
            assert!(vector3("k", bad).is_err(), "{bad}");
        }
    }
}
