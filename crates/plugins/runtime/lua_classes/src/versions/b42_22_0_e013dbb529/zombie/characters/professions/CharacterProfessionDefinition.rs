//! The Lua class `zombie.characters.professions.CharacterProfessionDefinition`: one profession of the character creation screen
//! (spec/data/character-definitions.md). The definitions are the book's professions: those the install's scripts give a client, or the
//! ones a scenario runner was given.

use std::rc::Rc;

use pz_data_characters::character_definitions::DefinitionKind;
use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::definition_calls::{
	list_of_definitions, target_at, type_id_arg, with_common_methods,
};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.characters.professions.CharacterProfessionDefinition";
const KIND: DefinitionKind = DefinitionKind::Profession;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let builder = ClassBuilder::new(host, "CharacterProfessionDefinition", LONG_NAME)
		.static_fn("getProfessions", &[], "ArrayList", |c| list_of_definitions(c, KIND))
		.static_fn(
			"getCharacterProfessionDefinition",
			&[ParamType::Object],
			"CharacterProfessionDefinition",
			|c| {
				let id = type_id_arg(c, KIND, 0)?;
				let at = c.host.client().definitions.borrow().position_of(KIND, &id);
				Ok(match at {
					Some(at) => {
						let world = c.host.world()?;
						c.host.object(&world, target_at(KIND, at))
					}
					None => Return::Null,
				})
			},
		);
	with_common_methods(builder, KIND).build()
}
