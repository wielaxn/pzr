//! The Lua class `zombie.characters.traits.CharacterTraitDefinition`: one trait of the character creation screen (spec/data/character-definitions.md).
//!
//! The definitions are read from the scripts of the install when the client boots; the shipped Lua rewrites their descriptions while it
//! loads (C10).

use std::rc::Rc;

use pz_data_characters::character_definitions::DefinitionKind;
use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::definition_calls::{
	change_entry, list_of_constants, list_of_definitions, type_id_arg, with_common_methods,
	with_entry,
};
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, TEXT, class, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.traits.CharacterTraitDefinition";
const KIND: DefinitionKind = DefinitionKind::Trait;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let builder = ClassBuilder::new(host, "CharacterTraitDefinition", LONG_NAME)
		.static_fn("getTraits", &[], "ArrayList", |c| list_of_definitions(c, KIND))
		.static_fn(
			"getCharacterTraitDefinition",
			&[ParamType::Object],
			"CharacterTraitDefinition",
			|c| {
				let id = type_id_arg(c, KIND, 0)?;
				let at = c.host.client().definitions.borrow().position_of(KIND, &id);
				Ok(match at {
					Some(at) => {
						let world = c.host.world()?;
						c.host.object(&world, Target::TraitDefinition(at as u32))
					}
					None => Return::Null,
				})
			},
		)
		.static_fn(
			"setMutualExclusive",
			&[class("CharacterTraitDefinition"), class("CharacterTraitDefinition")],
			"void",
			|c| {
				let (first, second) = (trait_position(c, 0)?, trait_position(c, 1)?);
				exclude_each_other(c, first, second)
			},
		)
		.method("isFree", &[], "boolean", |c| {
			Ok(Return::Bool(with_entry(c, KIND, |e| e.definition.is_free)?))
		})
		.method("isDisabledInMultiplayer", &[], "boolean", |c| {
			Ok(Return::Bool(with_entry(c, KIND, |e| e.disabled_in_multiplayer)?))
		})
		.method("setDisabledInMultiplayer", &[BOOLEAN], "void", |c| {
			let disabled = c.bool(0);
			change_entry(c, KIND, |e| e.disabled_in_multiplayer = disabled)
		})
		.method("setTexture", &[TEXT], "void", |c| {
			let name = c.text(0)?.to_owned();
			change_entry(c, KIND, |e| e.texture_name = Some(name))
		})
		.method("getMutuallyExclusiveTraits", &[], "ArrayList", |c| {
			let ids = with_entry(c, KIND, |e| e.definition.mutually_exclusive.clone())?;
			Ok(list_of_constants(c, KIND, &ids))
		})
		.method("hasMutuallyExclusiveTraits", &[], "boolean", |c| {
			Ok(Return::Bool(with_entry(c, KIND, |e| !e.definition.mutually_exclusive.is_empty())?))
		})
		.method("isMutuallyExclusive", &[class("CharacterTraitDefinition")], "boolean", |c| {
			let other = trait_position(c, 0)?;
			let other_id = c.host.client().definitions.borrow().traits[other].type_id().to_owned();
			Ok(Return::Bool(with_entry(c, KIND, |e| e.definition.lists_as_excluded(&other_id))?))
		})
		.method("addMutuallyExclusive", &[ParamType::Object], "void", |c| {
			let id = type_id_arg(c, KIND, 0)?;
			change_entry(c, KIND, |e| e.definition.mutually_exclusive.push(id))
		});
	with_common_methods(builder, KIND).build()
}

/// The position in the book of the trait definition given as argument `index`.
fn trait_position(
	c: &crate::support::builder::Ctx<'_, '_>,
	index: usize,
) -> Result<usize, pz_lua::Exception> {
	match c.target_arg(index)? {
		Some(Target::TraitDefinition(at)) => Ok(at as usize),
		_ => Err(fail(format!("argument {} is not a trait definition", index + 1))),
	}
}

/// Each of the two traits lists the other as excluded.
fn exclude_each_other(
	c: &crate::support::builder::Ctx<'_, '_>,
	first: usize,
	second: usize,
) -> Result<Return, pz_lua::Exception> {
	let client = c.host.client();
	let mut book = client.definitions.borrow_mut();
	let first_id = book.traits[first].type_id().to_owned();
	let second_id = book.traits[second].type_id().to_owned();
	book.traits[first].definition.mutually_exclusive.push(second_id);
	book.traits[second].definition.mutually_exclusive.push(first_id);
	nothing()
}
