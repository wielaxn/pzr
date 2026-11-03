//! Comparing names the way the game's lists do: ignoring case for lookups, and in UTF-16 code unit order for
//! sorted lists (upper case before lower case). spec: data.clothing.outfits.001 L3, O12; data.hair.styles.001 H8.

use std::cmp::Ordering;

/// True when two names are equal ignoring case, one character at a time (a character matches its upper case and
/// lower case forms).
pub fn equal_ignoring_case(a: &str, b: &str) -> bool {
    let mut left = a.chars();
    let mut right = b.chars();
    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if characters_match_ignoring_case(x, y) => {}
            _ => return false,
        }
    }
}

fn characters_match_ignoring_case(x: char, y: char) -> bool {
    x == y || upper(x) == upper(y) || lower(upper(x)) == lower(upper(y))
}

fn upper(c: char) -> char {
    single_character(c.to_uppercase()).unwrap_or(c)
}

fn lower(c: char) -> char {
    single_character(c.to_lowercase()).unwrap_or(c)
}

fn single_character(mut mapped: impl Iterator<Item = char>) -> Option<char> {
    let first = mapped.next()?;
    mapped.next().is_none().then_some(first)
}

/// Order of two texts by UTF-16 code units, as the game's string sort does.
pub fn compare_utf16(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// The texts sorted in UTF-16 code unit order; equal texts keep their order.
pub fn sorted_utf16(mut names: Vec<String>) -> Vec<String> {
    names.sort_by(|a, b| compare_utf16(a, b));
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_ignoring_case_and_only_then() {
        assert!(equal_ignoring_case("Police", "police"));
        assert!(equal_ignoring_case("ZZBEARDDUP", "zzbearddup"));
        assert!(equal_ignoring_case("", ""));
        assert!(!equal_ignoring_case("police", "police "));
        assert!(!equal_ignoring_case("a", ""));
    }

    #[test]
    fn upper_case_sorts_before_lower_case_and_wide_characters_after_ascii() {
        let sorted = sorted_utf16(vec![
            "agent".to_owned(),
            "Zed".to_owned(),
            "1RJTest".to_owned(),
            "\u{1F600}".to_owned(),
            "\u{FF21}".to_owned(),
        ]);
        assert_eq!(sorted, ["1RJTest", "Zed", "agent", "\u{1F600}", "\u{FF21}"]);
    }
}
