//! The trait and profession definitions of the install, in the order the Lua lists them (spec/data/character-definitions.md C8), with
//! the names and descriptions in the interface language. An object the Lua holds names its definition by position.

use std::path::Path;

use pz_actors::creation::auto_learn::AutoLearnTable;
use pz_assets::InterfaceTextures;
use pz_actors::trait_exclusions::close_exclusions;
use pz_data::script::{read_all_script_files, script_sources};
use pz_data::tables::TranslationTable;
use pz_data_characters::character_definitions::{
	CharacterCatalog, CharacterDefinition, CharacterReader, DefinitionKind,
};
use pz_data_items::recipes::RecipeReader;

use super::class_constants::{identifier_spelling, local_name};
use super::definition_entry::DefinitionEntry;
use super::text_book::TextBook;

/// Where the pictures of the traits are, below the install.
const TRAIT_PICTURE_FOLDER: &str = "media/ui/Traits";
const TRAIT_PICTURE_PREFIX: &str = "trait_";
const PICTURE_SUFFIX: &str = ".png";
/// The picture of a trait that has none of its own.
const GENERIC_TRAIT_PICTURE: &str = "trait_generic.png";

/// The two lists of definitions.
#[derive(Default)]
pub struct DefinitionBook {
	pub traits: Vec<DefinitionEntry>,
	pub professions: Vec<DefinitionEntry>,
}

impl DefinitionBook {
	/// The definitions the scripts of the install give (the base game only), with their names and descriptions from the interface table of the
	/// language in force (C5), and the recipes that are learned by skill: both are read in one pass over the script files.
	pub fn read_install(
		install: &Path,
		texts: &TextBook,
	) -> Result<(DefinitionBook, AutoLearnTable), String> {
		let mut reader = CharacterReader::default();
		let mut recipes = RecipeReader::default();
		read_all_script_files(&script_sources(install, &[]), |module, origin| {
			reader.read_module(module, origin);
			recipes.read_module(module, origin);
		})
		.map_err(|why| why.to_string())?;
		let table = TranslationTable::from_pairs(texts.interface_pairs());
		let mut book = DefinitionBook::from_catalog(reader.finish(), &table);
		book.use_default_trait_pictures(&install.join(TRAIT_PICTURE_FOLDER));
		Ok((book, AutoLearnTable::from_recipes(&recipes.finish())))
	}

	/// C3: a trait whose script names no picture uses the picture of its name in the trait folder, or the generic one when the folder has none (a picture
	/// of the interface packs counts as in the folder: see `packed_trait_picture`).
	fn use_default_trait_pictures(
		&mut self,
		folder: &Path,
	) {
		let files: Vec<String> = std::fs::read_dir(folder)
			.map(|entries| {
				entries
					.filter_map(|entry| entry.ok()?.file_name().into_string().ok())
					.filter(|name| {
						name.starts_with(TRAIT_PICTURE_PREFIX) && name.ends_with(PICTURE_SUFFIX)
					})
					.collect()
			})
			.unwrap_or_default();
		for entry in self.traits.iter_mut().filter(|entry| entry.texture_name.is_none()) {
			let wanted = local_name(entry.type_id());
			let own = files.iter().find(|name| {
				let stem = &name[TRAIT_PICTURE_PREFIX.len()..name.len() - PICTURE_SUFFIX.len()];
				identifier_spelling(stem) == wanted
			});
			let file = own.map_or(GENERIC_TRAIT_PICTURE, String::as_str);
			entry.texture_name = Some(format!("{TRAIT_PICTURE_FOLDER}/{file}"));
			entry.default_picture = true;
		}
	}

	/// The book of a catalog: the exclusions that granted traits bring are closed (C7), and the texts translated (C5).
	pub fn from_catalog(
		mut catalog: CharacterCatalog,
		texts: &TranslationTable,
	) -> DefinitionBook {
		close_exclusions(&mut catalog.traits);
		let entries = |definitions: Vec<CharacterDefinition>| {
			definitions
				.into_iter()
				.map(|definition| {
					let label = definition.label(texts);
					let description = definition.description(texts);
					DefinitionEntry::from_definition(definition, label, description)
				})
				.collect()
		};
		DefinitionBook {
			traits: entries(catalog.traits),
			professions: entries(catalog.professions),
		}
	}

	/// Makes these the professions, with no texts (the scenario runner's, which only needs what each grants).
	pub fn use_professions(
		&mut self,
		definitions: Vec<CharacterDefinition>,
	) {
		self.professions = definitions
			.into_iter()
			.map(|definition| DefinitionEntry::from_definition(definition, String::new(), None))
			.collect();
	}

	/// The list of one kind.
	pub fn list(
		&self,
		kind: DefinitionKind,
	) -> &[DefinitionEntry] {
		match kind {
			DefinitionKind::Trait => &self.traits,
			DefinitionKind::Profession => &self.professions,
		}
	}

	/// The list of one kind, to change.
	pub fn list_mut(
		&mut self,
		kind: DefinitionKind,
	) -> &mut Vec<DefinitionEntry> {
		match kind {
			DefinitionKind::Trait => &mut self.traits,
			DefinitionKind::Profession => &mut self.professions,
		}
	}

	/// The position of the definition with this type, `base:cook`.
	pub fn position_of(
		&self,
		kind: DefinitionKind,
		type_id: &str,
	) -> Option<usize> {
		self.list(kind).iter().position(|entry| entry.type_id() == type_id)
	}
}

impl DefinitionBook {
	/// The position of the definition a constant's text names: an identifier (`base:cook`, `base:target_shooter`), or a member name (`BURGER_FLIPPER`).
	pub fn position_of_text(
		&self,
		kind: DefinitionKind,
		text: &str,
	) -> Option<usize> {
		let given = local_name(text);
		let spelled = identifier_spelling(given);
		self.list(kind).iter().position(|entry| {
			local_name(entry.type_id()) == given || local_name(entry.type_id()) == spelled
		})
	}
}

/// The texture the interface packs hold for a trait whose script names no picture: the `trait_` texture whose name spells the trait's identifier
/// (`trait_gardener` for `base:gardener`), as a picture name the Lua can ask for; none when the packs hold none.
pub fn packed_trait_picture(
	textures: &InterfaceTextures,
	type_id: &str,
) -> Option<String> {
	let wanted = local_name(type_id);
	textures
		.packed_names_starting(TRAIT_PICTURE_PREFIX)
		.into_iter()
		.find(|name| identifier_spelling(&name[TRAIT_PICTURE_PREFIX.len()..]) == wanted)
		.map(|name| format!("{TRAIT_PICTURE_FOLDER}/{name}{PICTURE_SUFFIX}"))
}
