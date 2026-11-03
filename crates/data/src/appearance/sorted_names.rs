//! The sorted style lists Lua shows. spec: data.hair.styles.001 H8.

use std::cmp::Ordering;

use super::text_order::compare_utf16;

/// The key prefixes of the translated display texts.
pub const HAIR_TEXT_PREFIX: &str = "IGUI_Hair_";
pub const BEARD_TEXT_PREFIX: &str = "IGUI_Beard_";
pub const VOICE_TEXT_PREFIX: &str = "IGUI_Voice_";

/// H8: the names sorted by the translated text `<prefix><name>` in UTF-16 code unit order. The empty name sorts
/// first; equal texts keep the list order. `text_of` gives the text of a key (the key itself when the language
/// has none).
pub fn names_sorted_by_text(
    names: &[String],
    prefix: &str,
    text_of: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let mut keyed: Vec<(String, &String)> = names
        .iter()
        .map(|name| (text_of(&format!("{prefix}{name}")), name))
        .collect();
    keyed.sort_by(|(left_text, left), (right_text, right)| {
        match (left.is_empty(), right.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => compare_utf16(left_text, right_text),
        }
    });
    keyed.into_iter().map(|(_, name)| name.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn english(key: &str) -> String {
        match key {
            "IGUI_Hair_Bob" => "Zed Cut".to_owned(),
            "IGUI_Hair_Long" => "Alpha".to_owned(),
            "IGUI_Hair_Mid" => "alpha".to_owned(),
            other => other.to_owned(),
        }
    }

    fn sort(names: &[&str]) -> Vec<String> {
        let owned: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
        names_sorted_by_text(&owned, HAIR_TEXT_PREFIX, &english)
    }

    #[test]
    fn names_sort_by_their_translated_text_with_upper_case_first() {
        assert_eq!(sort(&["Bob", "Mid", "Long"]), ["Long", "Bob", "Mid"]);
    }

    #[test]
    fn the_empty_name_sorts_first_and_untranslated_names_use_the_key_text() {
        assert_eq!(sort(&["Bob", "", "Xyz", ""]), ["", "", "Xyz", "Bob"]);
    }

    #[test]
    fn equal_texts_keep_the_list_order() {
        let same = |_: &str| "same".to_owned();
        let owned = vec!["b".to_owned(), "a".to_owned()];
        assert_eq!(names_sorted_by_text(&owned, "x", &same), ["b", "a"]);
    }
}
