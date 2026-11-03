//! Install data files that script values look up: the English translation tables (item, fluid, entity, recipe
//! and perk names) and the clothing file table (spec item-derived-properties.md N1 to N3, D19; fluids.md F3, E1;
//! craft-recipes.md R7, R9).
//!
//! Both readers are small and forgiving: they take what they can recognise and skip the rest, and never panic.

use std::collections::HashMap;

/// Where the base game's English item names are, below the install root (N1).
pub const ITEM_NAME_TABLE_PATH: &str = "media/lua/shared/Translate/EN/ItemName.json";
/// Fluid display names (fluids.md F3).
pub const FLUID_NAME_TABLE_PATH: &str = "media/lua/shared/Translate/EN/Fluids.json";
/// Energy display names (fluids.md E1).
pub const ENTITY_NAME_TABLE_PATH: &str = "media/lua/shared/Translate/EN/Entity.json";
/// Recipe display names (craft-recipes.md R9).
pub const RECIPE_NAME_TABLE_PATH: &str = "media/lua/shared/Translate/EN/Recipes.json";
/// Perk names and other interface texts (craft-recipes.md R7).
pub const INTERFACE_TEXT_TABLE_PATH: &str = "media/lua/shared/Translate/EN/IG_UI.json";
/// Trait and profession names and descriptions (character-definitions.md C5).
pub const UI_TEXT_TABLE_PATH: &str = "media/lua/shared/Translate/EN/UI.json";
/// Where the clothing file table is, below the install root (D19).
pub const FILE_GUID_TABLE_PATH: &str = "media/fileGuidTable.xml";
/// Folder and extension of clothing item files in the file table (D19).
const CLOTHING_FILE_PREFIX: &str = "media/clothing/clothingItems/";
const CLOTHING_FILE_EXTENSION: &str = ".xml";
/// The prefix the base game's table entries get (D19).
const BASE_GAME_GUID_PREFIX: &str = "game-";

/// A translation table: texts by key (an item's full type, a fluid's name key, ...).
#[derive(Debug, Clone, Default)]
pub struct TranslationTable {
    names: HashMap<String, String>,
}

/// The item name table is a translation table keyed by full type (N1).
pub type ItemNameTable = TranslationTable;

impl TranslationTable {
    /// Reads a JSON object of key to text. Entries that are not string to string are skipped.
    pub fn from_json(text: &str) -> TranslationTable {
        TranslationTable {
            names: json_string_pairs(text).into_iter().collect(),
        }
    }

    /// The text of a key, when the table has it.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.names.get(key).map(String::as_str)
    }

    /// The text of a key, or the key itself (fluids.md F3, E1; craft-recipes.md R9).
    pub fn text_or_key<'a>(&'a self, key: &'a str) -> &'a str {
        self.text(key).unwrap_or(key)
    }

    /// N1, N3: the table's name for the full type (an empty one counts as the full type; `%1` to `%9` become
    /// `%1$s` to `%9$s`), else the `DisplayName` key, else the full type.
    pub fn display_name(&self, full_type: &str, display_name_key: Option<&str>) -> String {
        match self.names.get(full_type) {
            Some(name) if name.is_empty() => full_type.to_owned(),
            Some(name) => with_positional_arguments(name),
            None => display_name_key.unwrap_or(full_type).to_owned(),
        }
    }
}

/// N3: `%1` to `%9` become `%1$s` to `%9$s`.
fn with_positional_arguments(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '%'
            && let Some(&digit) = chars.peek()
            && ('1'..='9').contains(&digit)
        {
            out.push(digit);
            out.push_str("$s");
            chars.next();
        }
    }
    out
}

/// A clothing item file listed in the file table (D19).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClothingAsset {
    /// The file name without `.xml`, spelled as the table spells it.
    pub name: String,
    /// The guid with its source prefix (`game-` for the base game).
    pub guid: String,
}

/// The clothing file table: clothing item files by lowercase path (D19).
#[derive(Debug, Clone, Default)]
pub struct ClothingTable {
    by_path: HashMap<String, ClothingAsset>,
}

impl ClothingTable {
    /// Reads the base game's `fileGuidTable.xml`: each `<files>` entry pairs a `<path>` with a `<guid>`.
    pub fn from_base_game_xml(text: &str) -> ClothingTable {
        let mut by_path = HashMap::new();
        for entry in text.split("<files>").skip(1) {
            let (Some(path), Some(guid)) =
                (element_text(entry, "path"), element_text(entry, "guid"))
            else {
                continue;
            };
            let Some(name) = clothing_file_name(path) else {
                continue;
            };
            let asset = ClothingAsset {
                name: name.to_owned(),
                guid: format!("{BASE_GAME_GUID_PREFIX}{guid}"),
            };
            by_path.insert(path.to_lowercase(), asset);
        }
        ClothingTable { by_path }
    }

    /// D19: the asset of a `ClothingItem` value, the path compared ignoring case.
    pub fn asset_for(&self, clothing_item: &str) -> Option<&ClothingAsset> {
        let path = format!("{CLOTHING_FILE_PREFIX}{clothing_item}{CLOTHING_FILE_EXTENSION}");
        self.by_path.get(&path.to_lowercase())
    }
}

fn clothing_file_name(path: &str) -> Option<&str> {
    let prefix = path.get(..CLOTHING_FILE_PREFIX.len())?;
    if !prefix.eq_ignore_ascii_case(CLOTHING_FILE_PREFIX) {
        return None;
    }
    let file = &path[CLOTHING_FILE_PREFIX.len()..];
    let stem_end = file.len().checked_sub(CLOTHING_FILE_EXTENSION.len())?;
    let extension = file.get(stem_end..)?;
    extension
        .eq_ignore_ascii_case(CLOTHING_FILE_EXTENSION)
        .then(|| &file[..stem_end])
}

/// The trimmed text between `<tag>` and `</tag>`.
fn element_text<'t>(text: &'t str, tag: &str) -> Option<&'t str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = start + text[start..].find(&close)?;
    Some(text[start..end].trim())
}

/// The `"key": "value"` pairs of a flat JSON object, with string escapes decoded.
fn json_string_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut rest = text;
    while let Some((key, after_key)) = next_json_string(rest) {
        let after_colon = after_key
            .trim_start()
            .strip_prefix(':')
            .unwrap_or(after_key);
        match next_json_string(after_colon) {
            Some((value, after_value)) if after_colon.trim_start().starts_with('"') => {
                pairs.push((key, value));
                rest = after_value;
            }
            _ => rest = after_colon,
        }
    }
    pairs
}

/// The next JSON string literal in `text` and the text after it.
fn next_json_string(text: &str) -> Option<(String, &str)> {
    let start = text.find('"')? + 1;
    let mut out = String::new();
    let mut chars = text[start..].char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Some((out, &text[start + at + 1..])),
            '\\' => {
                let (_, escaped) = chars.next()?;
                match escaped {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => out.push(read_unicode_escape(&mut chars)?),
                    other => out.push(other),
                }
            }
            c => out.push(c),
        }
    }
    None
}

/// `\uXXXX`, joining a surrogate pair written as two escapes; a lone surrogate becomes U+FFFD.
fn read_unicode_escape(chars: &mut std::str::CharIndices<'_>) -> Option<char> {
    let first = read_hex4(chars)?;
    if !(0xD800..0xDC00).contains(&first) {
        return Some(char::from_u32(first).unwrap_or('\u{FFFD}'));
    }
    let mut lookahead = chars.clone();
    if lookahead.next().map(|(_, c)| c) == Some('\\')
        && lookahead.next().map(|(_, c)| c) == Some('u')
    {
        let second = read_hex4(&mut lookahead)?;
        if (0xDC00..0xE000).contains(&second) {
            *chars = lookahead;
            let combined = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
            return Some(char::from_u32(combined).unwrap_or('\u{FFFD}'));
        }
    }
    Some('\u{FFFD}')
}

fn read_hex4(chars: &mut std::str::CharIndices<'_>) -> Option<u32> {
    let mut value = 0;
    for _ in 0..4 {
        value = value * 16 + chars.next()?.1.to_digit(16)?;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_table_wins_then_display_name_key_then_full_type() {
        let table = ItemNameTable::from_json(
            r#"{ "M.A": "Apple \"Red\"", "M.E": "", "M.P": "Has %1 and %10" }"#,
        );
        assert_eq!(table.display_name("M.A", Some("Key")), "Apple \"Red\"");
        assert_eq!(table.display_name("M.B", Some("Key")), "Key");
        assert_eq!(table.display_name("M.B", None), "M.B");
        assert_eq!(table.display_name("M.E", Some("Key")), "M.E");
        assert_eq!(table.display_name("M.P", None), "Has %1$s and %1$s0");
    }

    #[test]
    fn json_escapes_are_decoded() {
        let table = ItemNameTable::from_json(r#"{"M.U": "café 😀 a\/b"}"#);
        assert_eq!(table.display_name("M.U", None), "café 😀 a/b");
    }

    #[test]
    fn malformed_json_never_panics() {
        for text in [
            "{",
            "{\"a\":",
            "{\"a\": 3, \"b\": \"x\"}",
            "\"\\u12",
            "\"\\ud800\\u",
        ] {
            let _ = ItemNameTable::from_json(text);
        }
        let table = ItemNameTable::from_json("{\"a\": 3, \"b\": \"x\"}");
        assert_eq!(table.display_name("b", None), "x");
    }

    #[test]
    fn clothing_assets_are_found_ignoring_case() {
        let xml = "<fileGuidTable><files><path>media/clothing/clothingItems/Hat_Red.xml</path>\
                   <guid>1234</guid></files><files><path>media/other/x.xml</path><guid>9</guid></files>";
        let table = ClothingTable::from_base_game_xml(xml);
        let asset = table.asset_for("hat_red").unwrap();
        assert_eq!(
            (asset.name.as_str(), asset.guid.as_str()),
            ("Hat_Red", "game-1234")
        );
        assert!(table.asset_for("x").is_none());
    }
}
