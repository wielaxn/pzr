//! Loading the font set of a language at a size level from the install: which list, which description file, which page images.
//! spec/ui/fonts-and-text.md F2 (the search order of the files), F4 (the font lists), F5 (two names with the same files share one font).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::bitmap_font_file::parse_bitmap_font;
use super::font_list::parse_font_list;
use super::interface_textures::InterfaceTextures;
use crate::types::font_entry::FontEntry;
use crate::types::font_set::FontSet;
use crate::types::loaded_font::LoadedFont;
use crate::types::resolved_texture::ResolvedTexture;

const FONT_FOLDER: &str = "media/fonts";
pub(crate) const LIST_FILE: &str = "fonts.txt";
/// The list of a language that is read instead of the ordinary ones when the dyslexic font option is on (F4).
/// The start of the file names of the normal fonts (F20).
const NORMAL_FONT_PREFIX: &str = "zomboidNormal";
const DYSLEXIC_LIST_FILE: &str = "fontsDyslexic.txt";
pub(crate) const ENGLISH: &str = "EN";
const MEDIA_FOLDER: &str = "media";

/// The folder inside a language folder that holds the files of a size level (F2): none for level 1, then `1x` to `4x`.
fn size_folder(level: u32) -> Option<String> {
	level.checked_sub(2).map(|step| format!("{}x", step + 1))
}

/// Reads the font set of `language` (a folder code such as `EN`) at the size level 1 to 5: the English list first, a language's own list
/// replacing the fonts it names (F4). With the dyslexic option on and a dyslexic list present for the language, that list is read instead of
/// both; an empty or missing dyslexic list leaves the ordinary ones. A font whose files are missing is left out.
pub fn load_font_set(
	install: &Path,
	textures: &InterfaceTextures,
	language: &str,
	level: u32,
	dyslexic: bool,
) -> FontSet {
	let entries = dyslexic
		.then(|| read_list_file(install, language, DYSLEXIC_LIST_FILE))
		.filter(|entries| !entries.is_empty())
		.unwrap_or_else(|| ordinary_entries(install, language));
	let mut shared: HashMap<(PathBuf, Option<PathBuf>), Arc<LoadedFont>> = HashMap::new();
	let mut set = FontSet::default();
	for entry in entries {
		let Some(fnt) = find_in_search_order(install, language, level, &entry.fnt) else {
			continue;
		};
		let image = entry
			.img
			.as_deref()
			.and_then(|img| find_in_search_order(install, language, level, img));
		let font = shared
			.entry((fnt.clone(), image.clone()))
			.or_insert_with(|| Arc::new(load_font(install, textures, &fnt, image.as_deref())))
			.clone();
		set.fonts.insert(entry.name, font);
	}
	set
}

/// F4: the English list with the language's own list over it.
fn ordinary_entries(
	install: &Path,
	language: &str,
) -> Vec<FontEntry> {
	let mut entries = read_list_file(install, ENGLISH, LIST_FILE);
	if language != ENGLISH {
		for own in read_list_file(install, language, LIST_FILE) {
			match entries.iter_mut().find(|e| e.name == own.name) {
				Some(entry) => *entry = own,
				None => entries.push(own),
			}
		}
	}
	entries
}

pub(crate) fn read_list_file(
	install: &Path,
	language: &str,
	file: &str,
) -> Vec<FontEntry> {
	let relative = format!("{FONT_FOLDER}/{language}/{file}");
	find_install_file(install, &relative)
		.and_then(|path| std::fs::read_to_string(path).ok())
		.map(|text| parse_font_list(&text))
		.unwrap_or_default()
}

/// The "normal" font of a point size (11 to 24): `media/fonts/zomboidNormal<points>.fnt`; none when the install has no such file (F20).
pub fn load_normal_font(
	install: &Path,
	textures: &InterfaceTextures,
	points: u32,
) -> Option<LoadedFont> {
	let file =
		find_install_file(install, &format!("{FONT_FOLDER}/{NORMAL_FONT_PREFIX}{points}.fnt"))?;
	Some(load_font(install, textures, &file, None))
}

/// Whether a language has a font list of its own (F4, F17): the languages `isUsingNonEnglishFonts` is true for.
pub fn language_has_font_list(
	install: &Path,
	language: &str,
) -> bool {
	language != ENGLISH && !read_list_file(install, language, LIST_FILE).is_empty()
}

/// The first file of the F2 order that exists: the language's size folder, the language's folder, for another language the English ones,
/// then `media/fonts` and `media`.
pub(crate) fn find_in_search_order(
	install: &Path,
	language: &str,
	level: u32,
	file: &str,
) -> Option<PathBuf> {
	let mut candidates = Vec::new();
	let mut languages = vec![language];
	if language != ENGLISH {
		languages.push(ENGLISH);
	}
	for lang in languages {
		if let Some(folder) = size_folder(level) {
			candidates.push(format!("{FONT_FOLDER}/{lang}/{folder}/{file}"));
		}
		candidates.push(format!("{FONT_FOLDER}/{lang}/{file}"));
	}
	candidates.push(format!("{FONT_FOLDER}/{file}"));
	candidates.push(format!("{MEDIA_FOLDER}/{file}"));
	candidates.iter().find_map(|relative| find_install_file(install, relative))
}

pub(crate) fn load_font(
	install: &Path,
	textures: &InterfaceTextures,
	fnt: &Path,
	image: Option<&Path>,
) -> LoadedFont {
	let text = std::fs::read(fnt)
		.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
		.unwrap_or_default();
	let font = parse_bitmap_font(&text);
	let folder = fnt.parent().unwrap_or(install);
	let pages = font
		.pages
		.iter()
		.enumerate()
		.map(|(page, name)| {
			let path = match (page, image) {
				(0, Some(image)) => image.to_path_buf(),
				_ => folder.join(name),
			};
			page_texture(install, textures, &path)
		})
		.collect();
	LoadedFont {
		font,
		pages,
		fallback: None,
	}
}

/// The texture of a font page: looked up by name like any texture, so a page that is also a sub-texture of an interface pack is that
/// sub-texture (spec/ui/textures.md X1, X6).
fn page_texture(
	install: &Path,
	textures: &InterfaceTextures,
	path: &Path,
) -> Option<ResolvedTexture> {
	let relative = path.strip_prefix(install).ok()?.to_string_lossy().replace('\\', "/");
	textures.resolve(&relative)
}

/// The file of an install by its relative path, found without regard to case (spec/ui/textures.md X4).
pub fn find_install_file(
	install: &Path,
	relative: &str,
) -> Option<PathBuf> {
	let exact = install.join(relative);
	if exact.is_file() {
		return Some(exact);
	}
	let mut current = install.to_path_buf();
	for part in relative.split('/') {
		let wanted = part.to_ascii_lowercase();
		let found = std::fs::read_dir(&current)
			.ok()?
			.flatten()
			.find(|entry| entry.file_name().to_string_lossy().to_ascii_lowercase() == wanted)?;
		current = found.path();
	}
	current.is_file().then_some(current)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_size_folders_follow_the_level() {
		assert_eq!(size_folder(1), None);
		assert_eq!(size_folder(2).as_deref(), Some("1x"));
		assert_eq!(size_folder(5).as_deref(), Some("4x"));
	}

	#[test]
	fn a_file_is_found_without_regard_to_case_and_a_missing_one_is_not() {
		let folder = std::env::temp_dir().join(format!("pz-assets-fonts-{}", std::process::id()));
		std::fs::create_dir_all(folder.join("media/Fonts/EN")).unwrap();
		std::fs::write(folder.join("media/Fonts/EN/Small.FNT"), b"x").unwrap();
		let found = find_install_file(&folder, "media/fonts/en/small.fnt");
		assert_eq!(found, Some(folder.join("media/Fonts/EN/Small.FNT")));
		assert_eq!(find_install_file(&folder, "media/fonts/en/other.fnt"), None);
		std::fs::remove_dir_all(&folder).unwrap();
	}
}
