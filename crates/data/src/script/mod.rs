//! The script file format that every block kind shares (spec: data.scripts.grammar.001) and the order in which
//! script files are read (spec: data.scripts.order.001).
//!
//! Reading a file is two steps: [`clean_script_text`] removes carriage returns and comments, then
//! [`read_blocks`] splits the text into blocks, entries and nested blocks. [`ordered_script_files`] lists the
//! files of the base game and the enabled mods in load order. Item-specific rules are in [`crate::items`].

mod blocks;
mod files;
mod identity;
mod legacy_entries;
mod nested;
mod reading;
mod registry;
mod switches;
mod text;

pub use blocks::{Block, FileBlocks, Part, read_blocks, read_generic_block};
pub use files::{
    BASE_GAME_SOURCE_ID, ScriptFile, ScriptSource, ordered_script_files, script_sources,
};
pub use identity::{Identity, name_without_kind_word, split_at_first_equals};
pub use legacy_entries::legacy_entries;
pub use nested::{block_id, nested_entries};
pub use reading::{DefinitionOrigin, LoadProblem, modules_of_file, read_all_script_files};
pub use registry::{ScriptObject, ScriptRegistry};
pub use switches::ScriptSwitches;
pub use text::{clean_script_text, split_list, trim_script};

/// One `key = value` entry of a block (rule 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry<'t> {
    /// The key (trimmed, case kept) and the value (trimmed): the text between the first and second `=`.
    KeyValue { key: &'t str, value: &'t str },
    /// Fewer than two pieces once empty pieces at the end are dropped: no `=`, or nothing after it (`Key=`,
    /// `Key==`). Rule I10: this removes the item, whatever the key. Holds the trimmed text before any `=`.
    NoValue(&'t str),
}

/// Splits one raw entry piece at each `=` (rule 9). Completely empty pieces at the end (not even a space) are
/// dropped, so `Key=` has no value while `Key= ` and `Key==x` have the empty value; with two or more pieces
/// left, the key is the first and the value the second, both trimmed, and the rest is discarded.
pub fn split_entry(piece: &str) -> Entry<'_> {
    let meaningful = piece.trim_end_matches('=');
    let mut parts = meaningful.split('=');
    let key = trim_script(parts.next().unwrap_or(""));
    match parts.next() {
        Some(value) => Entry::KeyValue {
            key,
            value: trim_script(value),
        },
        None => Entry::NoValue(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_is_the_text_between_first_and_second_equals() {
        assert_eq!(
            split_entry(" Tooltip = a=b "),
            Entry::KeyValue {
                key: "Tooltip",
                value: "a"
            }
        );
    }

    #[test]
    fn empty_value_is_kept_as_empty_text() {
        assert_eq!(
            split_entry("Tooltip = "),
            Entry::KeyValue {
                key: "Tooltip",
                value: ""
            }
        );
    }

    #[test]
    fn piece_without_equals_is_key_only() {
        assert_eq!(split_entry("\n  Tooltip"), Entry::NoValue("Tooltip"));
    }

    #[test]
    fn equals_with_nothing_after_it_has_no_value_part() {
        assert_eq!(split_entry("Icon ="), Entry::NoValue("Icon"));
        assert_eq!(
            split_entry("Tip = a=b="),
            Entry::KeyValue {
                key: "Tip",
                value: "a"
            }
        );
    }
}
