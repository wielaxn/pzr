//! The methods the trait and profession definition classes share, and the helpers they use: the entry a call was made on, lists of
//! definitions, and the answers that are constants of the class tables.

use std::collections::BTreeMap;

use pz_data_characters::character_definitions::DefinitionKind;
use pz_lua::{Exception, ParamType, Return, Value};

use super::builder::{ClassBuilder, Ctx};
use super::client::class_constants::{constant_of, identifier_of};
use super::client::definition_book::packed_trait_picture;
use super::client::definition_entry::DefinitionEntry;
use super::client::state_class::object;
use super::enums::{EnumClass, EnumValue};
use super::host::fail;
use super::params::{INT, TEXT, nothing};
use super::target::Target;
use crate::classes::java::lang::integer::integer_value;

/// The class table that holds the constants of a kind (`CharacterTrait.COOK`, `CharacterProfession.CHEF`).
fn constants_table(kind: DefinitionKind) -> &'static str {
	match kind {
		DefinitionKind::Trait => "CharacterTrait",
		DefinitionKind::Profession => "CharacterProfession",
	}
}

/// The Lua class of the definitions of a kind.
pub fn definition_class(kind: DefinitionKind) -> &'static str {
	match kind {
		DefinitionKind::Trait => "CharacterTraitDefinition",
		DefinitionKind::Profession => "CharacterProfessionDefinition",
	}
}

/// The target of the definition at a position.
pub fn target_at(
	kind: DefinitionKind,
	at: usize,
) -> Target {
	match kind {
		DefinitionKind::Trait => Target::TraitDefinition(at as u32),
		DefinitionKind::Profession => Target::Profession(at as u32),
	}
}

/// The position of the definition the call was made on.
fn this_position(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
) -> Result<usize, Exception> {
	match (c.this()?, kind) {
		(Target::TraitDefinition(at), DefinitionKind::Trait)
		| (Target::Profession(at), DefinitionKind::Profession) => Ok(at as usize),
		_ => Err(fail(format!("not a {}", definition_class(kind)))),
	}
}

/// Runs `read` on the definition the call was made on.
pub fn with_entry<R>(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
	read: impl FnOnce(&DefinitionEntry) -> R,
) -> Result<R, Exception> {
	let at = this_position(c, kind)?;
	let client = c.host.client();
	let book = client.definitions.borrow();
	book.list(kind).get(at).map(read).ok_or_else(|| fail("the definition is not in this client"))
}

/// Runs `change` on the definition the call was made on.
pub fn change_entry(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
	change: impl FnOnce(&mut DefinitionEntry),
) -> Result<Return, Exception> {
	let at = this_position(c, kind)?;
	let client = c.host.client();
	let mut book = client.definitions.borrow_mut();
	let entry = book
		.list_mut(kind)
		.get_mut(at)
		.ok_or_else(|| fail("the definition is not in this client"))?;
	change(entry);
	nothing()
}

/// The definition objects of a kind as a new list, in order.
pub fn list_of_definitions(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
) -> Result<Return, Exception> {
	let client = c.host.client();
	let count = client.definitions.borrow().list(kind).len();
	let class_name = definition_class(kind);
	let mut objects = Vec::with_capacity(count);
	for at in 0..count {
		let bits = c.host.bits_of(target_at(kind, at));
		objects.push(c.lua().make_object(bits, class_name).map_err(fail)?);
	}
	Ok(client.lists.make("ArrayList", objects))
}

/// The constant a type id stands for: the object the class table holds when it has one, else a plain object of the kind.
pub fn type_constant(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
	type_id: &str,
) -> Return {
	match constant_of(c.lua(), constants_table(kind), type_id) {
		Some(constant) => Return::Value(constant),
		None => Return::Null,
	}
}

/// A list of the constants of the identifiers given.
pub fn list_of_constants(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
	type_ids: &[String],
) -> Return {
	let values = type_ids
		.iter()
		.filter_map(|id| match type_constant(c, kind, id) {
			Return::Value(value) => Some(value),
			_ => None,
		})
		.collect();
	c.host.client().lists.make("ArrayList", values)
}

/// A list of texts.
fn list_of_texts(
	c: &Ctx<'_, '_>,
	texts: &[String],
) -> Return {
	let values = texts.iter().map(|text| Value::text(text)).collect();
	c.host.client().lists.make("ArrayList", values)
}

/// The identifier of the constant given as argument `index`, as the book names it.
pub fn type_id_arg(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
	index: usize,
) -> Result<String, Exception> {
	let value =
		c.value_arg(index).ok_or_else(|| fail(format!("argument {} is missing", index + 1)))?;
	let text = identifier_of(c.lua(), &value).ok_or_else(|| fail("the argument has no name"))?;
	let client = c.host.client();
	let book = client.definitions.borrow();
	let at = book
		.position_of_text(kind, &text)
		.ok_or_else(|| fail(format!("no {} named {text}", definition_class(kind))))?;
	Ok(book.list(kind)[at].type_id().to_owned())
}

/// A map from the skill objects to the levels a definition boosts them by.
fn boosts_table(
	c: &Ctx<'_, '_>,
	boosts: &BTreeMap<String, i32>,
) -> Result<Return, Exception> {
	let mut pairs = Vec::new();
	for (perk_id, level) in boosts {
		let Some(perk) = EnumValue::named(EnumClass::Perk, perk_id) else {
			continue;
		};
		let bits = c.host.bits_of(Target::Enum(perk));
		let key = c.lua().make_object(bits, EnumClass::Perk.class_name()).map_err(fail)?;
		let level = integer_value(c.lua(), *level).map_err(fail)?;
		pairs.push((key, level));
	}
	Ok(c.host.client().maps.make("HashMap", pairs))
}

/// The texture object of a picture name, or nil when the install has no such picture.
fn texture_of(
	c: &Ctx<'_, '_>,
	name: Option<String>,
) -> Return {
	let client = c.host.client();
	let found = name.and_then(|name| client.textures.borrow_mut().object_for(&name));
	match found {
		Some(texture) => object("Texture", texture as u64),
		None => Return::Null,
	}
}

/// The picture a trait with no picture in its script uses: the one of the interface packs that is named for it, else `fallback` (the loose file or the generic one).
fn packed_or(
	c: &Ctx<'_, '_>,
	type_id: &str,
	fallback: Option<String>,
) -> Option<String> {
	let textures = c.host.client().textures.borrow().install_textures();
	packed_trait_picture(&textures, type_id).or(fallback)
}

/// Adds the getters and setters that traits and professions have in common to a class under construction.
pub fn with_common_methods(
	class_builder: ClassBuilder,
	kind: DefinitionKind,
) -> ClassBuilder {
	class_builder
		.method("getType", &[], "Object", move |c| {
			let id = with_entry(c, kind, |entry| entry.type_id().to_owned())?;
			match (type_constant(c, kind, &id), kind) {
				(Return::Null, DefinitionKind::Profession) => {
					let at = this_position(c, kind)?;
					let world = c.host.world()?;
					Ok(c.host.object(&world, Target::ProfessionType(at as u32)))
				}
				(constant, _) => Ok(constant),
			}
		})
		.method("getUIName", &[], "String", move |c| text_of(c, kind, |e| e.label.clone()))
		.method("getLabel", &[], "String", move |c| text_of(c, kind, |e| e.label.clone()))
		.method("getLeftLabel", &[], "String", move |c| text_of(c, kind, |e| e.label.clone()))
		.method("getRightLabel", &[], "String", move |c| {
			text_of(c, kind, |e| e.definition.right_label())
		})
		.method("getCost", &[], "int", move |c| {
			Ok(Return::Int(i64::from(with_entry(c, kind, |e| e.definition.cost)?)))
		})
		.method("getDescription", &[], "String", move |c| {
			Ok(match with_entry(c, kind, |e| e.description.clone())? {
				Some(text) => Return::Text(text),
				None => Return::Null,
			})
		})
		.method("setDescription", &[TEXT], "void", move |c| {
			let text = c.text(0)?.to_owned();
			change_entry(c, kind, |e| e.description = Some(text))
		})
		.method("getGrantedTraits", &[], "ArrayList", move |c| {
			let ids = with_entry(c, kind, |e| e.definition.granted_traits.clone())?;
			Ok(list_of_constants(c, DefinitionKind::Trait, &ids))
		})
		.method("addGrantedTrait", &[ParamType::Object], "void", move |c| {
			let id = type_id_arg(c, DefinitionKind::Trait, 0)?;
			change_entry(c, kind, |e| e.definition.granted_traits.push(id))
		})
		.method("getGrantedRecipes", &[], "ArrayList", move |c| {
			let recipes = with_entry(c, kind, |e| e.definition.granted_recipes.clone())?;
			Ok(list_of_texts(c, &recipes))
		})
		.method("hasGrantedRecipes", &[], "boolean", move |c| {
			Ok(Return::Bool(with_entry(c, kind, |e| !e.definition.granted_recipes.is_empty())?))
		})
		.method("isGrantedRecipe", &[TEXT], "boolean", move |c| {
			let name = c.text(0)?.to_owned();
			Ok(Return::Bool(with_entry(c, kind, |e| e.definition.granted_recipes.contains(&name))?))
		})
		.method("addGrantedRecipe", &[TEXT], "void", move |c| {
			let name = c.text(0)?.to_owned();
			change_entry(c, kind, |e| e.definition.granted_recipes.push(name))
		})
		.method("addXPBoost", &[ParamType::Object, INT], "void", move |c| {
			let perk = c.perk_arg(0)?.id().to_owned();
			let level = c.int32(1);
			change_entry(c, kind, |e| {
				e.definition.xp_boosts.insert(perk, level);
			})
		})
		.method("getXpBoosts", &[], "Object", move |c| {
			let boosts = with_entry(c, kind, |e| e.definition.xp_boosts.clone())?;
			boosts_table(c, &boosts)
		})
		.method("getTexture", &[], "Texture", move |c| {
			let (name, default_picture, type_id) =
				with_entry(c, kind, |e| (e.texture_name.clone(), e.default_picture, e.type_id().to_owned()))?;
			Ok(texture_of(c, if default_picture { packed_or(c, &type_id, name) } else { name }))
		})
}

fn text_of(
	c: &Ctx<'_, '_>,
	kind: DefinitionKind,
	read: impl FnOnce(&DefinitionEntry) -> String,
) -> Result<Return, Exception> {
	Ok(Return::Text(with_entry(c, kind, read)?))
}
