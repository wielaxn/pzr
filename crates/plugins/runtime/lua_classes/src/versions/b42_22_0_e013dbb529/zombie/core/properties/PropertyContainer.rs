//! The Lua class `zombie.core.properties.PropertyContainer`: the properties of one sprite, a name with a text value each; a flag has an empty text
//! (spec/sim/live-start.md LS31). The container's number is the sprite's.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, TEXT, class};

pub const LONG_NAME: &str = "zombie.core.properties.PropertyContainer";
pub const CLASS_NAME: &str = "PropertyContainer";
/// The classes of the flags and of the typed property names the container also takes.
const FLAG_CLASS: &str = "IsoFlagType";
const KEY_CLASS: &str = "IsoPropertyType";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// Runs `change` on the properties of the sprite the container belongs to.
fn with_properties<R>(
	c: &Cx<'_, '_, ClientState>,
	change: impl FnOnce(&mut std::collections::BTreeMap<String, String>) -> R,
) -> Result<Option<R>, pz_lua::Exception> {
	let number = c.this_raw()? as usize;
	Ok(c.state.sprites.borrow_mut().get_mut(number).map(|sprite| change(&mut sprite.properties)))
}

fn set_value(
	c: &Cx<'_, '_, ClientState>,
	name: &str,
	value: &str,
) -> Result<Return, pz_lua::Exception> {
	with_properties(c, |properties| properties.insert(name.to_owned(), value.to_owned()))?;
	Ok(Return::Void)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("has", &[TEXT], "boolean", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			let found = with_properties(c, |properties| properties.contains_key(&name))?;
			Ok(Return::Bool(found.unwrap_or(false)))
		})
		.method("set", &[TEXT], "void", |c| set_value(c, c.text(0).unwrap_or_default(), ""))
		.method("set", &[TEXT, TEXT], "void", |c| {
			set_value(c, c.text(0).unwrap_or_default(), c.text(1).unwrap_or_default())
		})
		.method("set", &[TEXT, TEXT, BOOLEAN], "void", |c| {
			set_value(c, c.text(0).unwrap_or_default(), c.text(1).unwrap_or_default())
		})
		.method("has", &[class(FLAG_CLASS)], "boolean", |c| {
			let name = c.constant_text(0).unwrap_or_default();
			let found = with_properties(c, |properties| properties.contains_key(&name))?;
			Ok(Return::Bool(found.unwrap_or(false)))
		})
		.method("set", &[class(FLAG_CLASS)], "void", |c| {
			set_value(c, &c.constant_text(0).unwrap_or_default(), "")
		})
		.method("set", &[class(FLAG_CLASS), TEXT], "void", |c| {
			set_value(c, &c.constant_text(0).unwrap_or_default(), c.text(1).unwrap_or_default())
		})
		.method("set", &[class(KEY_CLASS), TEXT], "void", |c| {
			set_value(c, &c.constant_text(0).unwrap_or_default(), c.text(1).unwrap_or_default())
		})
		.method("set", &[class(KEY_CLASS), TEXT, BOOLEAN], "void", |c| {
			set_value(c, &c.constant_text(0).unwrap_or_default(), c.text(1).unwrap_or_default())
		})
		.method("has", &[class(KEY_CLASS)], "boolean", |c| {
			let name = c.constant_text(0).unwrap_or_default();
			let found = with_properties(c, |properties| properties.contains_key(&name))?;
			Ok(Return::Bool(found.unwrap_or(false)))
		})
		.method("unset", &[class(FLAG_CLASS)], "void", |c| {
			let name = c.constant_text(0).unwrap_or_default();
			with_properties(c, |properties| properties.remove(&name))?;
			Ok(Return::Void)
		})
		.method("unset", &[TEXT], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			with_properties(c, |properties| properties.remove(&name))?;
			Ok(Return::Void)
		})
		.build()
}
