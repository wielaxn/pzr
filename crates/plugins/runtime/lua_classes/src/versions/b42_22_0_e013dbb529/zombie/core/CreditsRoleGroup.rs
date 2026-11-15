//! The Lua class `zombie.core.CreditsRoleGroup`: one group of roles on the credits screen (a team, a studio). An object names its group by the
//! position in the credits book. The title is a translation key; the logo is a picture path, or nothing.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use super::credits_role::CLASS_NAME as ROLE_CLASS;
use crate::support::client::credits_book::constant_name;
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::text_functions::object_value;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.CreditsRoleGroup";
pub const CLASS_NAME: &str = "CreditsRoleGroup";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// `getAll`: the groups in the order of the screen.
fn all_groups(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let count = c.state.credits.borrow().group_count();
	let mut groups = Vec::with_capacity(count);
	for group in 0..count {
		groups.push(object_value(c, CLASS_NAME, group as u64)?);
	}
	Ok(c.state.lists.make("ArrayList", groups))
}

fn title(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	let title = book.group_title(c.this_raw()? as usize);
	Ok(title.map_or(Return::Null, |title| Return::Text(title.to_owned())))
}

fn logo(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	let logo = book.group_logo(c.this_raw()? as usize);
	Ok(logo.map_or(Return::Null, |logo| Return::Text(logo.to_owned())))
}

fn roles(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let positions = c.state.credits.borrow().group_roles(c.this_raw()? as usize);
	let mut roles = Vec::with_capacity(positions.len());
	for role in positions {
		roles.push(object_value(c, ROLE_CLASS, role as u64)?);
	}
	Ok(c.state.lists.make("ArrayList", roles))
}

/// `name()` and `toString()`: the name of the constant.
fn constant(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	let title = book.group_title(c.this_raw()? as usize);
	Ok(title.map_or(Return::Null, |title| Return::Text(constant_name(title))))
}

/// `ordinal()`: the position of the constant in the book.
fn ordinal(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	Ok(book
		.group_ordinal(c.this_raw()? as usize)
		.map_or(Return::Null, |ordinal| Return::Int(ordinal as i64)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getAll", &[], "ArrayList", all_groups)
		.method("getTitle", &[], "String", title)
		.method("name", &[], "String", constant)
		.method("toString", &[], "String", constant)
		.method("ordinal", &[], "int", ordinal)
		.describe(|state, raw| {
			let book = state.credits.borrow();
			book.group_title(raw as usize).map_or_else(String::new, constant_name)
		})
		.method("getLogo", &[], "String", logo)
		.method("getRoles", &[], "ArrayList", roles)
		.build()
}
