//! The Lua class `zombie.characters.traits.CharacterTraits`: the traits of one character, by the constants of the class table `CharacterTrait`
//! (spec/sim/player-creation.md PS3, PS4; spec/data/character-definitions.md).

use std::rc::Rc;

use pz_data_characters::character_definitions::DefinitionKind;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::definition_calls::list_of_constants;
use crate::support::host::{Host, fail};
use crate::support::params::{class, nothing};
use crate::support::trait_members::trait_identifier_arg;

pub const LONG_NAME: &str = "zombie.characters.traits.CharacterTraits";
const KIND: DefinitionKind = DefinitionKind::Trait;
const TRAIT: &str = "CharacterTrait";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CharacterTraits", LONG_NAME)
		.method("add", &[class(TRAIT)], "void", |c| {
			let (handle, id) = (c.this_character()?, trait_identifier_arg(c, 0)?);
			c.host
				.world_mut()?
				.change_known_traits(handle, |known| {
					known.add(&id);
				})
				.map_err(fail)?;
			nothing()
		})
		.method("remove", &[class(TRAIT)], "void", |c| {
			let (handle, id) = (c.this_character()?, trait_identifier_arg(c, 0)?);
			c.host
				.world_mut()?
				.change_known_traits(handle, |known| {
					known.remove(&id);
				})
				.map_err(fail)?;
			nothing()
		})
		.method("get", &[class(TRAIT)], "boolean", |c| {
			let id = trait_identifier_arg(c, 0)?;
			Ok(Return::Bool(c.host.has_trait(c.this_character()?, &id)?))
		})
		.method("getKnownTraits", &[], "ArrayList", |c| {
			let ids = c.host.known_traits(c.this_character()?)?;
			Ok(list_of_constants(c, KIND, &ids))
		})
		.build()
}
