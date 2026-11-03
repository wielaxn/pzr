//! The older entry reader that evolved recipes and fixings use (spec evolved-recipes.md E2).
//!
//! Unlike the generic block reader, it reads the text between the block's opening brace and the first brace of
//! either kind after it, so a last entry without a comma is still read and a nested block ends the entries.

/// The `key = value` entries of a block, in order. The text is cut at commas; a piece without `=` is ignored; the
/// others are cut at the first `=` and both sides trimmed. Values may be empty. Keys keep their case.
pub fn legacy_entries(block_text: &str) -> Vec<(&str, &str)> {
    let Some((_, body)) = block_text.split_once('{') else {
        return Vec::new();
    };
    let end = body.find(['{', '}']).unwrap_or(body.len());
    body[..end]
        .split(',')
        .filter_map(|piece| piece.split_once('='))
        .map(|(key, value)| (super::trim_script(key), super::trim_script(value)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_entry_without_a_comma_is_kept() {
        let entries =
            legacy_entries("evolvedrecipe A { BaseItem = Base.Pot, ResultItem = Base.Soup }");
        assert_eq!(
            entries,
            vec![("BaseItem", "Base.Pot"), ("ResultItem", "Base.Soup")]
        );
    }

    #[test]
    fn value_is_everything_after_the_first_equals() {
        assert_eq!(legacy_entries("x A { Name = a=b, }"), vec![("Name", "a=b")]);
    }

    #[test]
    fn piece_without_equals_is_ignored_and_empty_value_kept() {
        assert_eq!(legacy_entries("x A { Junk, Name = , }"), vec![("Name", "")]);
    }

    #[test]
    fn a_nested_block_ends_the_entries() {
        assert_eq!(
            legacy_entries("x A { a = 1, inner { b = 2, } c = 3, }"),
            vec![("a", "1")]
        );
    }

    #[test]
    fn text_without_braces_has_no_entries() {
        assert!(legacy_entries("no braces here").is_empty());
        assert!(legacy_entries("").is_empty());
    }
}
