//! Languages: the folders of `Translate` that hold a `language.json`, and which one is selected.
//! spec: data.translations.001 L1 to L5.

use std::path::Path;

use pz_data::json::{JsonValue, read_object};

/// The default language, always in the list (L1).
pub const DEFAULT_LANGUAGE: &str = "EN";
/// Only this `language.json` version is accepted (L2).
const SUPPORTED_LANGUAGE_VERSION: &str = "1";
/// The file in each language folder that makes it a language (L1).
const LANGUAGE_FILE: &str = "language.json";
/// The languages whose keyboards are AZERTY (L7).
pub const AZERTY_LANGUAGES: [&str; 1] = ["FR"];

/// A language of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
	/// The folder name (`FR`).
	pub name: String,
	/// The name the language calls itself (`Français`).
	pub text: String,
	/// Another language this one builds on, when it names one.
	pub base: Option<String>,
	pub azerty: bool,
}

/// L2: reads the `language.json` of the folder `name`. A folder without a usable name or with another version is
/// not a language.
pub fn read_language_json(name: &str, json: &str) -> Option<Language> {
	let pairs = read_object(json).ok()?;
	let field = |key: &str| {
		pairs
			.iter()
			.find(|(k, _)| k == key)
			.map(|(_, v)| value_text(v))
	};
	let text = field("language_name")
		.flatten()
		.filter(|t| !t.trim().is_empty())?;
	let version = field("version")
		.flatten()
		.unwrap_or_else(|| SUPPORTED_LANGUAGE_VERSION.to_owned());
	if version != SUPPORTED_LANGUAGE_VERSION {
		return None;
	}
	Some(Language {
		name: name.to_owned(),
		text,
		base: field("base").flatten().filter(|b| !b.is_empty()),
		azerty: field("azerty")
			.flatten()
			.is_some_and(|a| a.eq_ignore_ascii_case("true")),
	})
}

/// The text of a value as the language file's fields are read: text, or the digits and words of a bare value.
/// A bare number or boolean is not kept by the lenient reader, so only text counts here.
fn value_text(value: &JsonValue) -> Option<String> {
	match value {
		JsonValue::Text(text) => Some(text.clone()),
		_ => None,
	}
}

/// L1: the languages of a `Translate` folder: each sub-folder with a usable `language.json`, English first and the others by name.
pub fn discover_languages(game_root: &Path) -> std::io::Result<Vec<Language>> {
	let mut languages = Vec::new();
	for entry in std::fs::read_dir(game_root)?.flatten() {
		let name = entry.file_name().to_string_lossy().into_owned();
		if let Ok(bytes) = std::fs::read(entry.path().join(LANGUAGE_FILE))
			&& let Some(language) = read_language_json(&name, &String::from_utf8_lossy(&bytes))
		{
			languages.push(language);
		}
	}
	Ok(sorted_languages(languages))
}

/// L1: orders a language list with EN first and the others by name (the game's order is the directory order).
pub fn sorted_languages(mut languages: Vec<Language>) -> Vec<Language> {
	languages.sort_by(|a, b| {
		let a_default = a.name == DEFAULT_LANGUAGE;
		let b_default = b.name == DEFAULT_LANGUAGE;
		b_default.cmp(&a_default).then_with(|| a.name.cmp(&b.name))
	});
	languages
}

/// L5: the language the option selects: its name compared ignoring letter case, else the system language when
/// that is in the list, else EN.
pub fn select_language<'a>(
	languages: &'a [Language],
	option: &str,
	system_language: &str,
) -> Option<&'a Language> {
	let find = |name: &str| {
		languages
			.iter()
			.find(|l| !name.is_empty() && l.name.eq_ignore_ascii_case(name))
	};
	find(option)
		.or_else(|| find(&system_language.to_uppercase()))
		.or_else(|| find(DEFAULT_LANGUAGE))
}

/// R1: the language stack of a selected language: English first, then the base chain from the farthest base to the
/// nearest, then the language itself. Loops in the base chain are cut.
pub fn language_stack(languages: &[Language], selected: &str) -> Vec<String> {
	let mut chain: Vec<String> = Vec::new();
	let mut current = Some(selected.to_owned());
	while let Some(name) = current {
		if chain.contains(&name) {
			break;
		}
		current = languages
			.iter()
			.find(|l| l.name == name)
			.and_then(|l| l.base.clone());
		chain.push(name);
	}
	if !chain.iter().any(|n| n == DEFAULT_LANGUAGE) {
		chain.push(DEFAULT_LANGUAGE.to_owned());
	}
	chain.reverse();
	chain
}

#[cfg(test)]
mod tests {
	use super::*;

	fn language(name: &str, base: Option<&str>) -> Language {
		Language {
			name: name.to_owned(),
			text: name.to_owned(),
			base: base.map(str::to_owned),
			azerty: false,
		}
	}

	#[test]
	fn language_json_needs_a_name_and_version_one() {
		let ok = read_language_json(
			"FR",
			"{\"language_name\": \"Français\", \"version\": \"1\", \"azerty\": \"true\"}",
		)
		.unwrap();
		assert_eq!(
			(ok.text.as_str(), ok.azerty, ok.base),
			("Français", true, None)
		);
		assert!(read_language_json("XX", "{\"language_name\": \"  \"}").is_none());
		assert!(read_language_json("XX", "{\"version\": \"1\"}").is_none());
		assert!(
			read_language_json("XX", "{\"language_name\": \"X\", \"version\": \"2\"}").is_none()
		);
		assert!(read_language_json("XX", "not json").is_none());
		assert!(read_language_json("XX", "{\"language_name\": \"X\"}").is_some());
	}

	#[test]
	fn the_option_picks_a_language_ignoring_case_else_the_system_one_else_english() {
		let list = vec![
			language("EN", None),
			language("FR", None),
			language("DE", None),
		];
		let pick = |option: &str, system: &str| {
			select_language(&list, option, system).map(|l| l.name.as_str())
		};
		assert_eq!(pick("fr", "en"), Some("FR"));
		assert_eq!(pick("xx", "en"), Some("EN"));
		assert_eq!(pick(" FR", "de"), Some("DE"));
		assert_eq!(pick("", "xx"), Some("EN"));
	}

	#[test]
	fn the_stack_is_english_then_bases_then_the_language_and_loops_are_cut() {
		let list = vec![
			language("EN", None),
			language("A", Some("B")),
			language("B", Some("A")),
			language("C", Some("A")),
		];
		assert_eq!(language_stack(&list, "EN"), ["EN"]);
		assert_eq!(language_stack(&list, "C"), ["EN", "B", "A", "C"]);
		assert_eq!(language_stack(&list, "A"), ["EN", "B", "A"]);
	}
}
