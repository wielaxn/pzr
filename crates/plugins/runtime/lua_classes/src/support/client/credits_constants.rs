//! The constants of the credits classes (`CreditsRole.LOCALIZATION`, `CreditsRoleGroup.PRODUCTION`): both classes are enums of the game, and the
//! screen's Lua compares the roles it walks with these constants, so each constant is the very object the walk hands out.

use pz_lua::{HOST_OBJECT_KIND, HandleBits, Lua, Value};

use super::credits_book::{CreditsBook, constant_name};

const ROLE_CLASS: &str = "CreditsRole";
const GROUP_CLASS: &str = "CreditsRoleGroup";

/// Puts the object of every role and group of the book into the member of its class table that carries its name.
pub fn install_credit_constants(
	lua: &Lua,
	book: &CreditsBook,
) -> Result<(), String> {
	for group in 0..book.group_count() {
		let title = book.group_title(group).unwrap_or_default();
		set_member(lua, GROUP_CLASS, title, group)?;
	}
	for role in 0..book.role_count() {
		let title = book.role_title(role).unwrap_or_default();
		set_member(lua, ROLE_CLASS, title, role)?;
	}
	Ok(())
}

fn set_member(
	lua: &Lua,
	class: &str,
	title: &str,
	position: usize,
) -> Result<(), String> {
	let Ok(Value::Table(table)) = lua.globals().get_str(class) else {
		return Ok(());
	};
	let bits = HandleBits {
		raw: position as u64,
		kind: HOST_OBJECT_KIND,
	};
	let object = lua.make_object(bits, class).map_err(|why| why.to_string())?;
	table.set_str(&constant_name(title), &object).map_err(|why| why.to_string())
}
