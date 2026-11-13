//! Giving the fonts of a set their fallback chain (registry Q333, spec/ui/fonts-and-text.md F10, F17): for a character beyond a font's highest
//! code, the Chinese, Japanese, Korean and Thai fonts of the install at the same size level and in the same style supply the glyph.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::font_loading::{ENGLISH, LIST_FILE, find_in_search_order, read_list_file};
use super::interface_textures::InterfaceTextures;
use crate::types::fallback_chain::FallbackChain;
use crate::types::fallback_font::FallbackFont;
use crate::types::font_set::FontSet;
use crate::types::loaded_font::LoadedFont;

/// The language folders whose fonts make the chain, in the order of the chain. Chinese first: its font has the wider Han set (15,383 of the Han
/// block against 12,747 in the Japanese one) and the Chinese language has two entries of the credits. The Chinese folders `CN` and `CH` list
/// the same files (byte for byte at every size level), so one of them is read. Then Japanese (kana, and the Han the Chinese font lacks),
/// Korean (Hangul), Thai.
const CHAIN_LANGUAGES: [&str; 4] = ["CN", "JP", "KO", "TH"];
/// The language whose font a text with kana is drawn from first.
const JAPANESE: &str = "JP";

/// The files of one font of a chain.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ChainFile {
	language: &'static str,
	description: PathBuf,
	image: Option<PathBuf>,
}

/// What one chain is made of, so two names with the same fonts share one chain.
type ChainFiles = Vec<ChainFile>;

/// Gives every font of the set that has fonts to fall back to a chain of them, at the size level the set was read at. A font whose style the
/// install has no non-English font for (the code, menu, credits and display fonts) keeps no chain and draws `?` as before. The CJK fonts are not
/// read here: the first glyph asked of one reads it.
pub fn add_fallback_glyphs(
	set: &mut FontSet,
	install: &Path,
	textures: &Arc<InterfaceTextures>,
	level: u32,
) {
	let english_files = english_font_files(install);
	let mut chains: HashMap<ChainFiles, Arc<FallbackChain>> = HashMap::new();
	let mut rebuilt: HashMap<(*const LoadedFont, ChainFiles), Arc<LoadedFont>> = HashMap::new();
	for (name, font) in &mut set.fonts {
		let files = chain_files(install, level, name, &english_files);
		if files.is_empty() {
			continue;
		}
		let key = (Arc::as_ptr(font), files.clone());
		let with_chain = rebuilt.entry(key).or_insert_with(|| {
			let chain = chains
				.entry(files.clone())
				.or_insert_with(|| Arc::new(make_chain(install, textures, &files)))
				.clone();
			Arc::new(LoadedFont {
				fallback: Some(chain),
				..(**font).clone()
			})
		});
		*font = with_chain.clone();
	}
}

/// The description files the English list names: a language's font that is one of them adds no characters the English fonts lack.
fn english_font_files(install: &Path) -> HashSet<String> {
	read_list_file(install, ENGLISH, LIST_FILE).into_iter().map(|entry| entry.fnt).collect()
}

/// The files of the chain of a `UIFont` name: in each chain language's own list the font of that name, when it is not an English font.
fn chain_files(
	install: &Path,
	level: u32,
	name: &str,
	english_files: &HashSet<String>,
) -> ChainFiles {
	CHAIN_LANGUAGES
		.iter()
		.filter_map(|language| {
			let entry = read_list_file(install, language, LIST_FILE)
				.into_iter()
				.find(|entry| entry.name == name)
				.filter(|entry| !english_files.contains(&entry.fnt))?;
			let description = find_in_search_order(install, language, level, &entry.fnt)?;
			let image = entry
				.img
				.as_deref()
				.and_then(|img| find_in_search_order(install, language, level, img));
			Some(ChainFile {
				language,
				description,
				image,
			})
		})
		.collect()
}

fn make_chain(
	install: &Path,
	textures: &Arc<InterfaceTextures>,
	files: &ChainFiles,
) -> FallbackChain {
	let font_of = |file: &ChainFile| {
		Arc::new(FallbackFont::new(
			install.to_path_buf(),
			textures.clone(),
			file.description.clone(),
			file.image.clone(),
		))
	};
	let fonts: Vec<Arc<FallbackFont>> = files.iter().map(font_of).collect();
	let japanese =
		files.iter().position(|file| file.language == JAPANESE).map(|at| fonts[at].clone());
	FallbackChain {
		fonts,
		japanese,
	}
}
