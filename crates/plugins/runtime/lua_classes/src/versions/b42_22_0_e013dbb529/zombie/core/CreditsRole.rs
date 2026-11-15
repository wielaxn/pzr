//! The Lua class `zombie.core.CreditsRole`: one role on the credits screen with the people who hold it, and the translators' credits of the
//! languages (spec/data/translations.md C1). An object names its role by the position in the credits book; the title is a translation key.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return, Value};

use super::credits_name::CLASS_NAME as NAME_CLASS;
use super::language::CLASS_NAME as LANGUAGE_CLASS;
use crate::support::client::credits_book::constant_name;
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::text_functions::object_value;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::class;

pub const LONG_NAME: &str = "zombie.core.CreditsRole";
pub const CLASS_NAME: &str = "CreditsRole";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn title(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	let title = book.role_title(c.this_raw()? as usize);
	Ok(title.map_or(Return::Null, |title| Return::Text(title.to_owned())))
}

fn names(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let positions = c.state.credits.borrow().role_names(c.this_raw()? as usize);
	let mut names = Vec::with_capacity(positions.len());
	for name in positions {
		names.push(object_value(c, NAME_CLASS, name as u64)?);
	}
	Ok(c.state.lists.make("ArrayList", names))
}

/// The folder code of the language object given.
fn language_code(c: &Cx<'_, '_, ClientState>) -> Option<String> {
	let position = c.object_raw(0)? as usize;
	c.state.texts.borrow().language(position).map(|language| language.name.clone())
}

fn name_list(
	c: &Cx<'_, '_, ClientState>,
	names: &[String],
) -> Return {
	c.state.lists.make("ArrayList", names.iter().map(|name| Value::text(name)).collect())
}

/// `getTranslatorCreditsList(language)`: the translators of one language, empty for a language without a list.
fn translators_of_language(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let names = language_code(c)
		.map(|code| c.state.texts.borrow().translator_credits(&code))
		.unwrap_or_default();
	Ok(name_list(c, &names))
}

/// A list as the value a table holds.
fn list_value(
	c: &Cx<'_, '_, ClientState>,
	names: &[String],
) -> Result<Value, Exception> {
	match name_list(c, names) {
		Return::Object {
			bits,
			class,
		} => c.lua().make_object(bits, &class).map_err(|why| Exception(why.to_string())),
		_ => Err(Exception("a list was not made".to_owned())),
	}
}

/// `getTranslatorCredits()`: a table from the text of each language to its translators.
fn translators_by_language(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let table = c.lua().create_table();
	let lists = c.state.texts.borrow().translator_credits_by_language();
	for (language, names) in lists {
		table
			.set_str(&language, &list_value(c, &names)?)
			.map_err(|why| Exception(why.to_string()))?;
	}
	Ok(Return::Value(Value::Table(table)))
}

/// `name()` and `toString()`: the name of the constant.
fn constant(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	let title = book.role_title(c.this_raw()? as usize);
	Ok(title.map_or(Return::Null, |title| Return::Text(constant_name(title))))
}

/// `ordinal()`: the position of the constant in the book.
fn ordinal(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	Ok(book
		.role_ordinal(c.this_raw()? as usize)
		.map_or(Return::Null, |ordinal| Return::Int(ordinal as i64)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getTitle", &[], "String", title)
		.method("name", &[], "String", constant)
		.method("toString", &[], "String", constant)
		.method("ordinal", &[], "int", ordinal)
		.describe(|state, raw| {
			let book = state.credits.borrow();
			book.role_title(raw as usize).map_or_else(String::new, constant_name)
		})
		.method("getNames", &[], "ArrayList", names)
		.static_fn(
			"getTranslatorCreditsList",
			&[class(LANGUAGE_CLASS)],
			"ArrayList",
			translators_of_language,
		)
		.static_fn("getTranslatorCredits", &[], "KahluaTable", translators_by_language)
		.build()
}
