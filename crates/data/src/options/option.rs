//! One option of an option table: its type, range and default, and the rules for turning text into a value.
//! Shared by the sandbox and server option tables. spec: data.options.sandbox.001 T3, V1, V2.

use std::collections::HashMap;

use super::java_text::{double_text, parse_decimal, parse_whole};

/// The kind of value an option holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKind {
    Boolean,
    Integer,
    Double,
    /// A whole number from 1 to the number of values.
    Enum,
    String,
    /// A string edited as multi-line text (server options only).
    Text,
}

impl OptionKind {
    /// The kind named in the option tables (`boolean`, `integer`, ...).
    pub fn from_table_name(name: &str) -> Option<OptionKind> {
        match name {
            "boolean" => Some(OptionKind::Boolean),
            "integer" => Some(OptionKind::Integer),
            "double" => Some(OptionKind::Double),
            "enum" => Some(OptionKind::Enum),
            "string" => Some(OptionKind::String),
            "text" => Some(OptionKind::Text),
            _ => None,
        }
    }

    /// The name the option tables and the Lua view use.
    pub fn table_name(self) -> &'static str {
        match self {
            OptionKind::Boolean => "boolean",
            OptionKind::Integer => "integer",
            OptionKind::Double => "double",
            OptionKind::Enum => "enum",
            OptionKind::String => "string",
            OptionKind::Text => "text",
        }
    }

    fn is_whole_number(self) -> bool {
        matches!(self, OptionKind::Integer | OptionKind::Enum)
    }

    fn is_text(self) -> bool {
        matches!(self, OptionKind::String | OptionKind::Text)
    }
}

/// The value of an option.
#[derive(Debug, Clone, PartialEq)]
pub enum OptionValue {
    Boolean(bool),
    Whole(i64),
    Double(f64),
    Text(String),
}

impl OptionValue {
    /// The text form the files and the Lua view use: `true`, `5`, `0.65`, `1.0`, or the text itself.
    pub fn text(&self) -> String {
        match self {
            OptionValue::Boolean(value) => value.to_string(),
            OptionValue::Whole(value) => value.to_string(),
            OptionValue::Double(value) => double_text(*value),
            OptionValue::Text(value) => value.clone(),
        }
    }
}

/// Why a text was not accepted as a value. The option keeps its earlier value (V2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    NotBoolean,
    NotNumber,
    OutOfRange,
}

/// The definition of one option.
#[derive(Debug, Clone, PartialEq)]
pub struct OptionDef {
    /// Full name (`Table.Short` for options inside a named table).
    pub name: String,
    /// The named table the option lives in, when its full name has exactly one dot.
    pub table: Option<String>,
    pub short_name: String,
    pub kind: OptionKind,
    pub default: OptionValue,
    pub min: f64,
    pub max: f64,
    /// Number of values of an enum.
    pub num_values: u32,
    pub page: Option<String>,
    /// Translation key of the name and of the enum value texts (sandbox options).
    pub name_key: String,
    pub value_key: String,
    /// Added by a mod rather than defined by the game.
    pub custom: bool,
}

impl OptionDef {
    /// T2: splits a full name into table and short name; a name with two or more dots stays whole.
    pub fn split_name(full_name: &str) -> (Option<String>, String) {
        match full_name.split_once('.') {
            Some((table, short)) if !short.contains('.') => {
                (Some(table.to_owned()), short.to_owned())
            }
            _ => (None, full_name.to_owned()),
        }
    }

    /// V1, V2: the value a text gives, or why it is not accepted.
    pub fn parse_text(&self, text: &str) -> Result<OptionValue, Rejection> {
        if self.kind == OptionKind::Boolean {
            return parse_boolean_word(text).map(OptionValue::Boolean);
        }
        if self.kind.is_text() {
            return Ok(OptionValue::Text(text.to_owned()));
        }
        if self.kind.is_whole_number() {
            let whole = parse_whole(text).ok_or(Rejection::NotNumber)?;
            return self
                .check_range(whole as f64)
                .map(|_| OptionValue::Whole(whole));
        }
        let number = parse_decimal(text).ok_or(Rejection::NotNumber)?;
        self.check_range(number)
            .map(|_| OptionValue::Double(number))
    }

    /// V4: whether `parse_text` would accept the text.
    pub fn is_valid_text(&self, text: &str) -> bool {
        self.parse_text(text).is_ok()
    }

    fn check_range(&self, number: f64) -> Result<(), Rejection> {
        if number >= self.min && number <= self.max {
            Ok(())
        } else {
            Err(Rejection::OutOfRange)
        }
    }
}

/// V1: `true`, `false`, `1`, `0` in any letter case.
fn parse_boolean_word(text: &str) -> Result<bool, Rejection> {
    match text.to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(Rejection::NotBoolean),
    }
}

/// Why `OptionSet::set_text` changed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetError {
    UnknownOption,
    Rejected(Rejection),
}

/// A table of options with their current values, in the table's order.
#[derive(Debug, Clone)]
pub struct OptionSet {
    defs: Vec<OptionDef>,
    values: Vec<OptionValue>,
    by_name: HashMap<String, usize>,
}

impl OptionSet {
    /// A set at its defaults.
    pub fn new(defs: Vec<OptionDef>) -> OptionSet {
        let values = defs.iter().map(|def| def.default.clone()).collect();
        let mut set = OptionSet {
            defs,
            values,
            by_name: HashMap::new(),
        };
        set.index_names();
        set
    }

    fn index_names(&mut self) {
        self.by_name.clear();
        for (index, def) in self.defs.iter().enumerate() {
            // M4: two options with one name: the later one is found.
            self.by_name.insert(def.name.clone(), index);
        }
    }

    /// Adds an option after the existing ones (M4).
    pub fn push(&mut self, def: OptionDef) {
        self.by_name.insert(def.name.clone(), self.defs.len());
        self.values.push(def.default.clone());
        self.defs.push(def);
    }

    /// The definitions in table order.
    pub fn defs(&self) -> &[OptionDef] {
        &self.defs
    }

    /// The current values in table order.
    pub fn values(&self) -> &[OptionValue] {
        &self.values
    }

    /// The number of options.
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// Whether the table has no options.
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// The position of the option with this exact name.
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    /// The definition of the option with this exact name.
    pub fn def(&self, name: &str) -> Option<&OptionDef> {
        self.index_of(name).map(|i| &self.defs[i])
    }

    /// The current value of the option with this exact name.
    pub fn value(&self, name: &str) -> Option<&OptionValue> {
        self.index_of(name).map(|i| &self.values[i])
    }

    /// The current value as text, when the option exists.
    pub fn value_text(&self, name: &str) -> Option<String> {
        self.value(name).map(OptionValue::text)
    }

    /// V1, V2: sets an option from text. A rejected text changes nothing.
    pub fn set_text(&mut self, name: &str, text: &str) -> Result<(), SetError> {
        let index = self.index_of(name).ok_or(SetError::UnknownOption)?;
        let value = self.defs[index]
            .parse_text(text)
            .map_err(SetError::Rejected)?;
        self.values[index] = value;
        Ok(())
    }

    /// Sets a value directly, when the option exists.
    pub fn set_value(&mut self, name: &str, value: OptionValue) -> bool {
        match self.index_of(name) {
            Some(index) => {
                self.values[index] = value;
                true
            }
            None => false,
        }
    }

    /// V5: every option back to its default.
    pub fn reset_to_defaults(&mut self) {
        for (value, def) in self.values.iter_mut().zip(&self.defs) {
            *value = def.default.clone();
        }
    }

    /// The current values become the defaults.
    pub fn set_defaults_to_current(&mut self) {
        for (def, value) in self.defs.iter_mut().zip(&self.values) {
            def.default = value.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(kind: OptionKind, default: OptionValue, min: f64, max: f64) -> OptionDef {
        OptionDef {
            name: "Opt".to_owned(),
            table: None,
            short_name: "Opt".to_owned(),
            kind,
            default,
            min,
            max,
            num_values: 0,
            page: None,
            name_key: String::new(),
            value_key: String::new(),
            custom: false,
        }
    }

    #[test]
    fn boolean_words_in_any_case_and_nothing_else() {
        let d = def(OptionKind::Boolean, OptionValue::Boolean(false), 0.0, 0.0);
        assert_eq!(d.parse_text("TrUe"), Ok(OptionValue::Boolean(true)));
        assert_eq!(d.parse_text("0"), Ok(OptionValue::Boolean(false)));
        for bad in ["yes", "", "1.0", "0.0", " true"] {
            assert_eq!(d.parse_text(bad), Err(Rejection::NotBoolean), "{bad}");
        }
    }

    #[test]
    fn whole_numbers_are_cut_then_range_checked_with_inclusive_ends() {
        let d = def(OptionKind::Integer, OptionValue::Whole(5), 1.0, 10.0);
        assert_eq!(d.parse_text("4.9"), Ok(OptionValue::Whole(4)));
        assert_eq!(d.parse_text("10"), Ok(OptionValue::Whole(10)));
        assert_eq!(d.parse_text("1"), Ok(OptionValue::Whole(1)));
        assert_eq!(d.parse_text("0.9"), Err(Rejection::OutOfRange));
        assert_eq!(d.parse_text("11"), Err(Rejection::OutOfRange));
        assert_eq!(d.parse_text("x"), Err(Rejection::NotNumber));
        assert_eq!(d.parse_text("1e99"), Err(Rejection::OutOfRange));
    }

    #[test]
    fn rejected_text_keeps_the_earlier_value_and_unknown_names_are_reported() {
        let mut set = OptionSet::new(vec![def(
            OptionKind::Double,
            OptionValue::Double(1.0),
            0.0,
            2.0,
        )]);
        assert_eq!(set.set_text("Opt", "1.5"), Ok(()));
        assert_eq!(
            set.set_text("Opt", "9"),
            Err(SetError::Rejected(Rejection::OutOfRange))
        );
        assert_eq!(set.value_text("Opt").as_deref(), Some("1.5"));
        assert_eq!(set.set_text("Nope", "1"), Err(SetError::UnknownOption));
    }

    #[test]
    fn names_with_two_dots_are_not_split() {
        assert_eq!(
            OptionDef::split_name("A.B"),
            (Some("A".to_owned()), "B".to_owned())
        );
        assert_eq!(OptionDef::split_name("A.B.C"), (None, "A.B.C".to_owned()));
        assert_eq!(OptionDef::split_name("A"), (None, "A".to_owned()));
    }
}
