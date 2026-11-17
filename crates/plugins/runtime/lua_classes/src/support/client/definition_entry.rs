//! One trait or profession definition as the client's Lua sees it: the data of the install and the values the shipped Lua changes after
//! it was read (the description rewritten at boot, boosts and links added).

use pz_data_characters::character_definitions::CharacterDefinition;

/// A definition and its texts.
pub struct DefinitionEntry {
	/// The data as read from the scripts; the Lua may add boosts, granted traits and recipes and exclusions to it.
	pub definition: CharacterDefinition,
	/// The translated display name (`getUIName`, `getLabel`, `getLeftLabel`).
	pub label: String,
	/// The description now: the translation of the script's key until the Lua sets another.
	pub description: Option<String>,
	/// Whether the Lua turned the trait off for multiplayer after it was read.
	pub disabled_in_multiplayer: bool,
	/// The picture name the Lua set, when it set one; otherwise the one the script names.
	pub texture_name: Option<String>,
	/// Whether the picture is the one chosen by the trait's name because the script names none (C3): the picture may be a loose file or a texture of an
	/// interface pack, which is decided when the Lua asks for it.
	pub default_picture: bool,
}

impl DefinitionEntry {
	/// An entry as the scripts give it.
	pub fn from_definition(
		definition: CharacterDefinition,
		label: String,
		description: Option<String>,
	) -> DefinitionEntry {
		DefinitionEntry {
			disabled_in_multiplayer: definition.disabled_in_multiplayer,
			texture_name: definition.texture_path.clone(),
			default_picture: false,
			definition,
			label,
			description,
		}
	}

	/// The registered identifier, `base:cook`.
	pub fn type_id(&self) -> &str {
		&self.definition.type_id
	}
}
