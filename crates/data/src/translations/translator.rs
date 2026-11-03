//! The text tables of one language and the lookups over them. spec: data.translations.001 R1 to R6, K1 to K5.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::format::{FormatFailure, format_with_fallback, java_format};
use super::json::{JsonValue, hash_map_order, read_object};
use super::tables::{KEPT_ON_RELOAD, MEDIA_TABLE, TABLES, table_for_key};

/// A table: key to stored text.
pub type TextTable = HashMap<String, String>;

/// Where translation files are read from, in the order they override each other.
#[derive(Debug, Clone, Default)]
pub struct TranslationSources {
    /// The game's `Translate` folder (holds `<LANG>/<table>.json`).
    pub game_root: PathBuf,
    /// Each active mod's translation folders in order: the `common` one, then the version folder's (M2).
    pub mod_roots: Vec<PathBuf>,
}

/// Why a load stopped (R5): the table and file whose text was not readable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadFailure {
    pub table: &'static str,
    pub file: PathBuf,
    pub reason: String,
}

/// The tables of the selected language.
#[derive(Debug, Clone, Default)]
pub struct Translator {
    tables: HashMap<&'static str, TextTable>,
    media_english: TextTable,
}

impl Translator {
    /// R1 to R6: reads every table for the language stack. When a file cannot be read the load stops there: the
    /// tables before are complete, the failing table has what was stored before the failure and every later table
    /// is empty. `previous` supplies the table that survives a reload (R5).
    pub fn load(
        sources: &TranslationSources,
        stack: &[String],
        previous: Option<&Translator>,
    ) -> (Translator, Option<LoadFailure>) {
        let mut translator = Translator::default();
        if let Some(previous) = previous {
            translator.carry_over(previous);
        }
        for table in &TABLES {
            match read_table(sources, stack, table.name, &mut translator) {
                Ok(()) => {}
                Err(failure) => return (translator, Some(failure)),
            }
        }
        translator.media_english = read_media_english(sources);
        (translator, None)
    }

    fn carry_over(&mut self, previous: &Translator) {
        if let Some(kept) = previous.tables.get(KEPT_ON_RELOAD) {
            self.tables.insert(KEPT_ON_RELOAD, kept.clone());
        }
        self.media_english = previous.media_english.clone();
    }

    /// The stored text of a table's key.
    pub fn stored(&self, table: &str, key: &str) -> Option<&str> {
        self.tables.get(table)?.get(key).map(String::as_str)
    }

    /// The number of keys in a table.
    pub fn table_len(&self, table: &str) -> usize {
        self.tables.get(table).map_or(0, HashMap::len)
    }

    /// The English-only media table (K5).
    pub fn media_english(&self) -> &TextTable {
        &self.media_english
    }

    fn table_mut(&mut self, name: &'static str) -> &mut TextTable {
        self.tables.entry(name).or_default()
    }
}

fn file_in(root: &Path, language: &str, table: &str) -> PathBuf {
    root.join(language).join(format!("{table}.json"))
}

fn read_table(
    sources: &TranslationSources,
    stack: &[String],
    table: &'static str,
    translator: &mut Translator,
) -> Result<(), LoadFailure> {
    // R5: the entity table is not emptied when a reload starts; the new texts are merged into the old.
    if table == KEPT_ON_RELOAD {
        translator.tables.entry(table).or_default();
    } else {
        translator.tables.insert(table, TextTable::new());
    }
    for language in stack {
        let roots = std::iter::once(&sources.game_root).chain(&sources.mod_roots);
        for root in roots {
            let path = file_in(root, language, table);
            merge_file(&path, table, translator.table_mut(table))?;
        }
    }
    Ok(())
}

/// R2, R3: reads one file into a table; a missing file is skipped.
fn merge_file(path: &Path, table: &'static str, into: &mut TextTable) -> Result<(), LoadFailure> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(());
    };
    let failure = |reason: String| LoadFailure {
        table,
        file: path.to_owned(),
        reason,
    };
    let text = String::from_utf8_lossy(&bytes);
    let pairs = read_object(&text).map_err(|e| failure(e.0))?;
    for (key, value) in hash_map_order(pairs) {
        let JsonValue::Text(value) = value else {
            return Err(failure(format!("value of {key} is not text")));
        };
        store(into, key, value);
    }
    Ok(())
}

/// R2, R4: an empty text does not replace a key that has text; stored texts have `%1` written `%1$s`.
fn store(table: &mut TextTable, key: String, value: String) {
    let keeps_old = value.is_empty() && table.contains_key(&key);
    if !keeps_old {
        table.insert(key, stored_form(&value));
    }
}

/// R4: `%` and a digit 1 to 9 become `%` digit `$s`; `%%` stays.
pub fn stored_form(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut out = String::with_capacity(value.len() + 4);
    let mut at = 0;
    while at < chars.len() {
        out.push(chars[at]);
        if chars[at] == '%' {
            match chars.get(at + 1) {
                Some('%') => {
                    out.push('%');
                    at += 1;
                }
                Some(&digit) if ('1'..='9').contains(&digit) => {
                    out.push(digit);
                    out.push_str("$s");
                    at += 1;
                }
                _ => {}
            }
        }
        at += 1;
    }
    out
}

/// K5: the English file of the media table with the mods' English files, merged the same way.
fn read_media_english(sources: &TranslationSources) -> TextTable {
    let mut table = TextTable::new();
    let roots = std::iter::once(&sources.game_root).chain(&sources.mod_roots);
    for root in roots {
        let path = file_in(root, "EN", MEDIA_TABLE);
        let _ = merge_file(&path, "Recorded_Media", &mut table);
    }
    table
}

/// An argument of `getText`, as the Lua side hands it over (X2).
#[derive(Debug, Clone, PartialEq)]
pub enum TextArg {
    Nil,
    Boolean(bool),
    Number(f64),
    Text(String),
    /// Any other object, by its usual text.
    Other(String),
}

impl TextArg {
    /// X2: the text of an argument.
    pub fn to_text(&self) -> String {
        match self {
            TextArg::Nil => String::new(),
            TextArg::Boolean(b) => b.to_string(),
            TextArg::Number(n) => number_text(*n),
            TextArg::Text(t) | TextArg::Other(t) => t.clone(),
        }
    }
}

/// 2^63 as a double: numbers from here up are not whole numbers of the 64-bit range.
const TWO_POW_63: f64 = 9_223_372_036_854_775_808.0;

fn number_text(number: f64) -> String {
    if number.is_finite() && number.fract() == 0.0 && number.abs() < TWO_POW_63 {
        return (number as i64).to_string();
    }
    if number == TWO_POW_63 {
        return i64::MAX.to_string();
    }
    crate::options::java_text::double_text(number)
}

/// The `getText` call failed in a way that gives Lua nothing (K4, X5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextError;

impl Translator {
    /// K1 to K2, X1 to X5: `getTextOrNull(key, ...)`.
    pub fn get_text_or_null(&self, key: &str, args: &[TextArg]) -> Option<String> {
        let table = table_for_key(key)?;
        let stored = self.stored(table, key)?;
        Some(format_stored(stored, &texts_of(args)))
    }

    /// K2, X5: `getText(key, ...)`: the formatted text, or the key (formatted) when the table has none. A
    /// format failure on a missing key that holds a `%` gives Lua nothing.
    pub fn get_text(&self, key: &str, args: &[TextArg]) -> Result<String, TextError> {
        let args = texts_of(args);
        let found = table_for_key(key).and_then(|table| self.stored(table, key));
        match found {
            Some(stored) => Ok(format_stored(stored, &args)),
            None => format_missing_key(key, &args),
        }
    }
}

fn texts_of(args: &[TextArg]) -> Vec<String> {
    args.iter().map(TextArg::to_text).collect()
}

/// X1, X3, X4: line breaks, then the format.
fn format_stored(stored: &str, args: &[String]) -> String {
    let text = stored.replace("<br>", "\n").replace("<BR>", "\n");
    format_with_fallback(&text, args)
}

fn format_missing_key(key: &str, args: &[String]) -> Result<String, TextError> {
    match java_format(key, args) {
        Ok(done) => Ok(done),
        Err(FormatFailure::MissingArgument) => Ok(key.to_owned()),
        Err(FormatFailure::Other) => Err(TextError),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_form_numbers_the_markers_and_keeps_double_percent() {
        assert_eq!(stored_form("a %1 b %2 %%1"), "a %1$s b %2$s %%1");
        assert_eq!(stored_form("%10 %0 %s 50%"), "%1$s0 %0 %s 50%");
    }

    #[test]
    fn empty_text_does_not_replace_but_can_be_stored_new() {
        let mut table = TextTable::new();
        store(&mut table, "k".to_owned(), "text".to_owned());
        store(&mut table, "k".to_owned(), String::new());
        store(&mut table, "e".to_owned(), String::new());
        assert_eq!(table["k"], "text");
        assert_eq!(table["e"], "");
    }

    #[test]
    fn numbers_reach_the_formatter_as_java_text() {
        assert_eq!(TextArg::Number(5.0).to_text(), "5");
        assert_eq!(TextArg::Number(-0.0).to_text(), "0");
        assert_eq!(TextArg::Number(2.5).to_text(), "2.5");
        assert_eq!(TextArg::Number(1e19).to_text(), "1.0E19");
        assert_eq!(TextArg::Number(1e-5).to_text(), "1.0E-5");
        assert_eq!(TextArg::Number(1e16).to_text(), "10000000000000000");
        assert_eq!(TextArg::Number(f64::INFINITY).to_text(), "Infinity");
        assert_eq!(TextArg::Number(f64::NAN).to_text(), "NaN");
        assert_eq!(TextArg::Nil.to_text(), "");
    }

    #[test]
    fn a_missing_key_comes_back_formatted_or_fails() {
        let translator = Translator::default();
        assert_eq!(
            translator.get_text("UI_Zz%sMiss", &[TextArg::Text("a".into())]),
            Ok("UI_ZzaMiss".to_owned())
        );
        assert_eq!(
            translator.get_text("UI_Zz%1Miss", &[TextArg::Text("a".into())]),
            Err(TextError)
        );
        assert_eq!(translator.get_text("UI_Zz50%", &[]), Err(TextError));
        assert_eq!(translator.get_text("", &[]), Ok(String::new()));
        assert_eq!(translator.get_text_or_null("UI_x", &[]), None);
    }
}
