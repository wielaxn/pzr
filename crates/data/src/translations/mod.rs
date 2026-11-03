//! Translations: language folders, the 30 text tables, `getText` and the named lookups, formatting of arguments.
//! spec: data.translations.001 (`spec/data/translations.md`).
//!
//! - [`json`]: the lenient JSON object reader of the text files.
//! - [`language`]: `language.json`, choosing the language, the language stack.
//! - [`translator`]: reading the tables with the merge, mod and failure rules, and `getText`.
//! - [`lookup`]: the named lookups for items, recipes, moveables and the small tables.
//! - [`format`]: the Java-style format language the texts use, and the game's fallback on failure.
//! - [`credits`]: the translators' names.
//!
//! Item names that fall back to an item script are given by the caller (the scripts live in [`crate::items`]).

pub mod credits;
pub mod format;
pub mod json;
pub mod language;
pub mod lookup;
pub mod tables;
pub mod translator;

pub use language::{
    Language, language_stack, read_language_json, select_language, sorted_languages,
};
pub use translator::{LoadFailure, TextArg, TextError, TranslationSources, Translator};
