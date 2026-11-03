//! The Lua tables a vehicle part carries (spec vehicles.md T3): `table <id> { key = value, nested { ... } }`.

use std::collections::BTreeMap;

use crate::script::Block;

use super::values::nested_entries;

/// T3: the largest whole number Lua writes out in full; larger numbers are written with an exponent.
const LARGEST_PLAIN_NUMBER: u64 = 99_999_999_999_999;
/// Significant digits Lua writes for a number that does not fit in full.
const NUMBER_DIGITS: usize = 13;

/// A table key: a number for a key written with digits only, else text. Numbers sort before text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TableKey {
    Number(u64),
    Text(String),
}

impl TableKey {
    /// T3: keys that are only digits become numbers (`007` is 7), any other key stays text.
    pub fn read(key: &str) -> TableKey {
        let digits_only = !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit());
        match key.parse::<u64>() {
            Ok(number) if digits_only => TableKey::Number(number),
            _ => TableKey::Text(key.to_owned()),
        }
    }

    /// The key as the dump writes it: `n:<number>` or `s:<text>`.
    pub fn dump_text(&self) -> String {
        match self {
            TableKey::Number(number) => format!("n:{}", lua_number_text(*number)),
            TableKey::Text(text) => format!("s:{text}"),
        }
    }
}

/// A number the way Lua writes it: in full up to 14 digits, else as `d.ddddddddddddde+XX`.
fn lua_number_text(number: u64) -> String {
    if number <= LARGEST_PLAIN_NUMBER {
        return number.to_string();
    }
    let text = format!("{:.NUMBER_DIGITS$e}", number as f64);
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
    format!("{mantissa}e+{exponent:0>2}")
}

/// A value in a table.
#[derive(Debug, Clone, PartialEq)]
pub enum TableValue {
    Text(String),
    Table(LuaTable),
}

/// A table of a vehicle part, kept in key order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LuaTable {
    pub entries: BTreeMap<TableKey, TableValue>,
}

impl LuaTable {
    /// T3: merges the entries of a block into the table. A text value is the trimmed text and an empty value
    /// removes the key; a nested block is a table under the block's first header word, merged into the table
    /// already there.
    pub fn merge_block(&mut self, block: &Block<'_>) {
        self.merge_entries(block);
        for nested in block.children() {
            let key = TableKey::read(nested.kind());
            if nested.kind().is_empty() {
                continue;
            }
            let mut table = match self.entries.remove(&key) {
                Some(TableValue::Table(existing)) => existing,
                _ => LuaTable::default(),
            };
            table.merge_block(nested);
            self.entries.insert(key, TableValue::Table(table));
        }
    }

    fn merge_entries(&mut self, block: &Block<'_>) {
        for (key, value) in nested_entries(block) {
            let key = TableKey::read(key);
            if value.is_empty() {
                self.entries.remove(&key);
            } else {
                self.entries.insert(key, TableValue::Text(value.to_owned()));
            }
        }
    }

    /// The table as the dump writes it: `key=value` entries joined by `;`, numbers first, nested tables in
    /// braces, text values after `string:`.
    pub fn dump_text(&self) -> String {
        let entries: Vec<String> = self
            .entries
            .iter()
            .map(|(key, value)| match value {
                TableValue::Text(text) => format!("{}=string:{text}", key.dump_text()),
                TableValue::Table(table) => {
                    format!("{}={{{}}}", key.dump_text(), table.dump_text())
                }
            })
            .collect();
        entries.join(";")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    fn table(texts: &[&str]) -> LuaTable {
        let mut table = LuaTable::default();
        for text in texts {
            table.merge_block(&read_generic_block(text).unwrap());
        }
        table
    }

    #[test]
    fn digit_keys_become_numbers_and_come_first() {
        let t = table(&["table a { 007 = x, b = y, 1x = z, 2 = w, }"]);
        assert_eq!(
            t.dump_text(),
            "n:2=string:w;n:7=string:x;s:1x=string:z;s:b=string:y"
        );
    }

    #[test]
    fn a_second_block_merges_and_an_empty_value_removes_a_key() {
        let t = table(&[
            "table a { x = 1, y = 2, nested { p = 1, q = 2, } deeper { d = 1, } }",
            "table a { x = , nested { q = 3, r = 4, } }",
        ]);
        assert_eq!(
            t.dump_text(),
            "s:deeper={s:d=string:1};s:nested={s:p=string:1;s:q=string:3;s:r=string:4};s:y=string:2"
        );
    }

    #[test]
    fn a_nested_block_named_by_a_number_is_a_numbered_table() {
        let t = table(&["table a { items { 1 { count = 2, } } }"]);
        assert_eq!(t.dump_text(), "s:items={n:1={s:count=string:2}}");
    }

    #[test]
    fn very_large_digit_keys_are_written_the_way_lua_does() {
        assert_eq!(lua_number_text(123_456_789_012_345), "1.2345678901234e+14");
        assert_eq!(lua_number_text(100_000_000_000_000), "1e+14");
        assert_eq!(lua_number_text(99_999_999_999_999), "99999999999999");
    }
}
