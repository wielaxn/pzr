//! The texts of the client: the language list of the install's `Translate` folder, the language the option names and the translation tables of that
//! language over English (spec/data/translations.md L1 to L7, R1 to R6, K1 to K5; spec/ui/translations.md L1, L7).
//!
//! The tables are read when the client boots and again when the Lua calls `Translator.loadFiles()`. Choosing a language object with
//! `Translator.setLanguage` changes the language the Lua sees but does not reload the tables (L6).

use std::path::{Path, PathBuf};

use pz_data_text::translations::credits::translator_credits;
use pz_data_text::translations::language::{
	DEFAULT_LANGUAGE, Language, discover_languages, language_stack, select_language,
};
use pz_data_text::translations::{LoadFailure, TextArg, TextError, TranslationSources, Translator};

/// Where the translation folders are, below the install.
const TRANSLATE_FOLDER: &str = "media/lua/shared/Translate";
/// The system language the option falls back to; the host's real language is not looked up so that a run does not depend on the machine's locale.
const SYSTEM_LANGUAGE: &str = "EN";

/// The language list, the language in force and the text tables of one client.
#[derive(Default)]
pub struct TextBook {
	game_root: PathBuf,
	languages: Vec<Language>,
	/// The position in `languages` of the language `Translator.getLanguage()` answers.
	selected: usize,
	/// The code the option `language` holds.
	option: String,
	translator: Translator,
	/// Why the last `loadFiles` stopped, when it did (R5).
	failure: Option<LoadFailure>,
}

impl TextBook {
	/// Reads the language list of an install and loads the tables of the language the option names (L5, R1). An install without translation
	/// folders gives a book with no language and no text: every key answers itself.
	pub fn read_install(
		install: &Path,
		option: &str,
	) -> TextBook {
		let game_root = install.join(TRANSLATE_FOLDER);
		let languages = discover_languages(&game_root).unwrap_or_default();
		let mut book = TextBook {
			game_root,
			languages,
			option: option.to_owned(),
			..TextBook::default()
		};
		book.load_files();
		book
	}

	/// `Translator.loadFiles()` (L6): forgets the selected language, picks the one the option names and reads every table for it.
	pub fn load_files(&mut self) {
		let chosen =
			select_language(&self.languages, &self.option, SYSTEM_LANGUAGE).map(|l| l.name.clone());
		self.selected = chosen
			.as_deref()
			.and_then(|name| self.position_of(name))
			.or_else(|| self.position_of(DEFAULT_LANGUAGE))
			.unwrap_or(0);
		let name = chosen.unwrap_or_else(|| DEFAULT_LANGUAGE.to_owned());
		let stack = language_stack(&self.languages, &name);
		let sources = TranslationSources {
			game_root: self.game_root.clone(),
			mod_roots: Vec::new(),
		};
		let (translator, failure) = Translator::load(&sources, &stack, Some(&self.translator));
		self.translator = translator;
		self.failure = failure;
	}

	fn position_of(
		&self,
		name: &str,
	) -> Option<usize> {
		self.languages.iter().position(|language| language.name == name)
	}

	/// The code the option `language` holds (`getOptionLanguageName`).
	pub fn option(&self) -> &str {
		&self.option
	}

	/// `setOptionLanguageName(code)`: stores the code; the tables follow at the next `loadFiles`.
	pub fn set_option(
		&mut self,
		code: &str,
	) {
		self.option = code.to_owned();
	}

	/// The languages in the order of the list (English first).
	pub fn languages(&self) -> &[Language] {
		&self.languages
	}

	/// The language object at a position.
	pub fn language(
		&self,
		position: usize,
	) -> Option<&Language> {
		self.languages.get(position)
	}

	/// The position of the language the Lua sees as the language in force.
	pub fn selected_position(&self) -> usize {
		self.selected
	}

	/// The folder code of the language in force (`EN` when there is no language list).
	pub fn selected_name(&self) -> String {
		self.language(self.selected)
			.map_or_else(|| DEFAULT_LANGUAGE.to_owned(), |language| language.name.clone())
	}

	/// C1: the translators of one language folder, one name a line of its credits file.
	pub fn translator_credits(
		&self,
		language: &str,
	) -> Vec<String> {
		translator_credits(&self.game_root, language)
	}

	/// C1, credits CR5a: the translators of every language but the default one whose list is not empty, as (the language's own text, the list), in the
	/// order of the language list (the file system's listing). A language whose text an earlier one already has keeps that one's place and takes
	/// the later list.
	pub fn translator_credits_by_language(&self) -> Vec<(String, Vec<String>)> {
		let mut lists: Vec<(String, Vec<String>)> = Vec::new();
		for language in self.languages.iter().filter(|language| language.name != DEFAULT_LANGUAGE) {
			let names = self.translator_credits(&language.name);
			if names.is_empty() {
				continue;
			}
			match lists.iter_mut().find(|(text, _)| *text == language.text) {
				Some(entry) => entry.1 = names,
				None => lists.push((language.text.clone(), names)),
			}
		}
		lists
	}

	/// The position of the default language (L7).
	pub fn default_position(&self) -> usize {
		self.position_of(DEFAULT_LANGUAGE).unwrap_or(0)
	}

	/// `Translator.setLanguage(language)`: changes the language the Lua sees and leaves the tables as they are (L6); nothing selects the default.
	pub fn select(
		&mut self,
		position: Option<usize>,
	) {
		self.selected = position
			.filter(|at| *at < self.languages.len())
			.unwrap_or_else(|| self.default_position());
	}

	/// Why the last load stopped, if it did.
	pub fn failure(&self) -> Option<&LoadFailure> {
		self.failure.as_ref()
	}

	/// The tables, for the named lookups.
	pub fn translator(&self) -> &Translator {
		&self.translator
	}

	/// `getText(key, ...)`: nothing (`None`) when the call fails (K4, X5).
	pub fn get_text(
		&self,
		key: &str,
		args: &[TextArg],
	) -> Option<String> {
		self.translator.get_text(key, args).map_err(|TextError| ()).ok()
	}

	/// `getTextOrNull(key, ...)`.
	pub fn get_text_or_null(
		&self,
		key: &str,
		args: &[TextArg],
	) -> Option<String> {
		self.translator.get_text_or_null(key, args)
	}

	/// The interface table (`UI`) as the character definitions read it: the stored texts of the language in force over English.
	pub fn interface_pairs(&self) -> Vec<(String, String)> {
		self.translator
			.table_entries("UI")
			.map(|(key, text)| (key.to_owned(), text.to_owned()))
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn write_language(
		root: &Path,
		code: &str,
		display_name: &str,
		translators: &str,
	) {
		let folder = root.join(TRANSLATE_FOLDER).join(code);
		std::fs::create_dir_all(&folder).unwrap();
		std::fs::write(
			folder.join("language.json"),
			format!("{{\"language_name\": \"{display_name}\"}}"),
		)
		.unwrap();
		std::fs::write(
			folder.join("Credits_Translator.json"),
			format!("{{\"Translator\": \"{translators}\"}}"),
		)
		.unwrap();
	}

	fn scratch_install(name: &str) -> PathBuf {
		let root = std::env::temp_dir().join(format!("pz-text-book-{name}-{}", std::process::id()));
		let _ = std::fs::remove_dir_all(&root);
		root
	}

	/// CR5a: the credits' languages come in the order the file system lists the folders, not sorted by code or by name.
	#[test]
	fn translator_languages_follow_the_listing_of_the_folders() {
		let root = scratch_install("order");
		let codes = ["ZH", "YY", "XX", "WW", "VV", "UU", "TT", "SS", "RR", "QQ", "PP", "OO"];
		for code in codes {
			write_language(&root, code, &format!("Name {code}"), "A\\nB");
		}
		write_language(&root, "EN", "English", " ");
		let listing: Vec<String> = std::fs::read_dir(root.join(TRANSLATE_FOLDER))
			.unwrap()
			.flatten()
			.map(|entry| format!("Name {}", entry.file_name().to_string_lossy()))
			.filter(|text| text != "Name EN")
			.collect();
		let keys: Vec<String> = TextBook::read_install(&root, "EN")
			.translator_credits_by_language()
			.into_iter()
			.map(|(text, _)| text)
			.collect();
		std::fs::remove_dir_all(&root).unwrap();
		assert_eq!(keys, listing);
	}

	/// CR5a (2) to (4): English, a language without a list and a language with empty text are skipped; a second folder with the same display name keeps
	/// the first key's place and takes the later list.
	#[test]
	fn skipped_languages_and_a_repeated_display_name() {
		let root = scratch_install("rules");
		write_language(&root, "EN", "English", "Someone");
		write_language(&root, "AA", "Alpha", "First");
		write_language(&root, "BB", "Beta", "");
		write_language(&root, "CC", "Alpha", "Second");
		let later_folder = std::fs::read_dir(root.join(TRANSLATE_FOLDER))
			.unwrap()
			.flatten()
			.map(|entry| entry.file_name().to_string_lossy().into_owned())
			.find(|code| code == "AA" || code == "CC")
			.map(|first| {
				if first == "AA" {
					"CC"
				} else {
					"AA"
				}
			})
			.unwrap();
		let lists = TextBook::read_install(&root, "EN").translator_credits_by_language();
		std::fs::remove_dir_all(&root).unwrap();
		let expected = if later_folder == "AA" {
			"First"
		} else {
			"Second"
		};
		assert_eq!(lists, [("Alpha".to_owned(), vec![expected.to_owned()])]);
	}
}
