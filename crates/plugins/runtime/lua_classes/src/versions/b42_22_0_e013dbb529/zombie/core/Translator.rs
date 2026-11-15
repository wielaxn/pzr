//! The Lua class `zombie.core.Translator`: the language list and the named text lookups. spec/data/translations.md L4 to L7, K3.
//!
//! Every member is a function of the class table. `getText` and `getTextOrNull` give what the global functions of the same name give.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use super::language::CLASS_NAME as LANGUAGE_CLASS;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::text_functions::{
	item_name_from_full_type, object_value, text_arguments, with_arguments,
};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT, class};

pub const LONG_NAME: &str = "zombie.core.Translator";
pub const CLASS_NAME: &str = "Translator";
/// The languages whose keyboards are AZERTY, as the fixed list `getAzertyMap` returns (L7).
const AZERTY_LANGUAGES: [&str; 1] = ["FR"];

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// A lookup on one table, by the name of the table and the way it forms the answer.
fn named(
	class: StateClass<ClientState>,
	member: &'static str,
	table: &'static str,
) -> StateClass<ClientState> {
	class.static_fn(member, &[TEXT], "String", move |c| {
		let key = c.text(0).unwrap_or_default();
		Ok(Return::Text(c.state.texts.borrow().translator().named_text(table, key)))
	})
}

fn language_object(position: usize) -> Return {
	object(LANGUAGE_CLASS, position as u64)
}

/// `getAvailableLanguage`: a list of the language objects, English first (L1, L7).
fn available_languages(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let count = c.state.texts.borrow().languages().len();
	let mut objects = Vec::with_capacity(count);
	for position in 0..count {
		objects.push(object_value(c, LANGUAGE_CLASS, position as u64)?);
	}
	Ok(c.state.lists.make("ArrayList", objects))
}

fn azerty_map(c: &Cx<'_, '_, ClientState>) -> Return {
	let names = AZERTY_LANGUAGES.iter().map(|name| pz_lua::Value::text(name)).collect();
	c.state.lists.make("ArrayList", names)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getLanguage", &[], LANGUAGE_CLASS, |c| {
			Ok(language_object(c.state.texts.borrow().selected_position()))
		})
		.static_fn("getDefaultLanguage", &[], LANGUAGE_CLASS, |c| {
			Ok(language_object(c.state.texts.borrow().default_position()))
		})
		.static_fn("getAvailableLanguage", &[], "List", available_languages)
		.static_fn("getAzertyMap", &[], "ArrayList", |c| Ok(azerty_map(c)))
		.static_fn("setLanguage", &[class(LANGUAGE_CLASS)], "void", |c| {
			c.state.texts.borrow_mut().select(c.object_raw(0).map(|raw| raw as usize));
			nothing()
		})
		.static_fn("setLanguage", &[INT], "void", |c| {
			c.state.texts.borrow_mut().select(usize::try_from(c.int(0)).ok());
			nothing()
		})
		.static_fn("loadFiles", &[], "void", |c| {
			c.state.texts.borrow_mut().load_files();
			nothing()
		});
	let class = with_arguments(class, "getText", 1, |c| {
		let args = text_arguments(c, 1);
		let text = c.state.texts.borrow().get_text(c.text(0).unwrap_or_default(), &args);
		Ok(text.map_or(Return::Void, Return::Text))
	});
	let class = with_arguments(class, "getTextOrNull", 1, |c| {
		let args = text_arguments(c, 1);
		let text = c.state.texts.borrow().get_text_or_null(c.text(0).unwrap_or_default(), &args);
		Ok(text.map_or(Return::Null, Return::Text))
	});
	named_lookups(class).build()
}

/// The lookups of K3 that work on one table.
fn named_lookups(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = named(class, "getFluidText", "Fluids");
	let class = named(class, "getEntityText", "Entity");
	let class = named(class, "getMapLabelText", "MapLabel");
	let class = named(class, "getAttributeText", "Attributes");
	class
		.static_fn("getAttributeTextOrNull", &[TEXT], "String", |c| {
			let key = c.text(0).unwrap_or_default();
			let text = c.state.texts.borrow().translator().attribute_text_or_null(key);
			Ok(text.map_or(Return::Null, Return::Text))
		})
		.static_fn("getRecipeName", &[TEXT], "String", |c| {
			Ok(Return::Text(
				c.state.texts.borrow().translator().recipe_name(c.text(0).unwrap_or_default()),
			))
		})
		.static_fn("getRecipeGroupName", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().recipe_group_name(name)))
		})
		.static_fn("getDisplayItemName", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().display_item_name(name)))
		})
		.static_fn("getMoveableDisplayName", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().moveable_display_name(name)))
		})
		.static_fn("getMoveableDisplayNameOrNull", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default();
			let text = c.state.texts.borrow().translator().moveable_display_name_or_null(name);
			Ok(text.map_or(Return::Null, Return::Text))
		})
		.static_fn("getTextMediaEN", &[TEXT], "String", |c| {
			let key = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().media_text_english(key)))
		})
		.static_fn("getItemNameFromFullType", &[TEXT], "String", |c| {
			Ok(item_name_from_full_type(c, c.text(0).unwrap_or_default()))
		})
}
