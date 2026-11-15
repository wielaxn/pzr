//! The Lua class `zombie.modding.ActiveMods`: the named lists of active mods and their map order (spec/ui/core-and-misc-api.md N10).
//!
//! `ActiveMods.getById(id)` gives the list named `id`; the ids in use are `default` (the file `mods/default.txt`), `currentGame` (the game being
//! started) and `loaded` (the set loaded in this Lua world). An object names its list by position in the client's list book.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return, Value};

use crate::support::client::mod_lists::ModList;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, TEXT, class};

pub const LONG_NAME: &str = "zombie.modding.ActiveMods";
pub const CLASS_NAME: &str = "ActiveMods";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The cache folder is read the first time any list is asked for.
fn start_lists(state: &ClientState) {
	let cache = state.cache_dir.borrow().clone();
	state.mod_lists.borrow_mut().start_from(cache.as_deref());
}

fn get_by_id(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let id = c.text(0).map(str::trim).filter(|id| !id.is_empty());
	let id = id.ok_or_else(|| Exception("the id of an active mod list is blank".to_string()))?;
	start_lists(c.state);
	let index = c.state.mod_lists.borrow_mut().index_of(id);
	Ok(object(CLASS_NAME, index as u64))
}

/// Runs `read` over the list this call was made on.
fn with_list<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&mut ModList) -> R,
) -> Result<R, Exception> {
	let index = c.this_raw()? as usize;
	let mut lists = c.state.mod_lists.borrow_mut();
	lists
		.list_mut(index)
		.map(read)
		.ok_or_else(|| Exception("the active mod list is not part of this client".to_string()))
}

fn text_list(
	c: &Cx<'_, '_, ClientState>,
	names: Vec<String>,
) -> Return {
	c.state.lists.make("ArrayList", names.iter().map(|name| Value::text(name)).collect())
}

fn copy_from(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let from = c.object_raw(0).ok_or_else(|| Exception("copyFrom needs a list".to_string()))?;
	let source = c.state.mod_lists.borrow().list(from as usize).cloned();
	let source = source
		.ok_or_else(|| Exception("the active mod list is not part of this client".to_string()))?;
	with_list(c, |list| *list = source)?;
	nothing()
}

fn requires_reset(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let list =
		c.object_raw(0).ok_or_else(|| Exception("requiresResetLua needs a list".to_string()))?;
	start_lists(c.state);
	Ok(Return::Bool(c.state.mod_lists.borrow().requires_reset(list as usize)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let this_class = &[class(CLASS_NAME)];
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getById", &[TEXT], CLASS_NAME, get_by_id)
		.static_fn("requiresResetLua", this_class, "boolean", requires_reset)
		.method("getMods", &[], "ArrayList", |c| {
			let mods = with_list(c, |list| list.mods.clone())?;
			Ok(text_list(c, mods))
		})
		.method("getMapOrder", &[], "ArrayList", |c| {
			let maps = with_list(c, |list| list.maps.clone())?;
			Ok(text_list(c, maps))
		})
		.method("copyFrom", this_class, "void", copy_from)
		.method("clear", &[], "void", |c| {
			with_list(c, |list| *list = ModList::default())?;
			nothing()
		})
		.method("isModActive", &[TEXT], "boolean", |c| {
			let id = c.text(0).unwrap_or_default().to_owned();
			Ok(Return::Bool(with_list(c, |list| list.is_active(&id))?))
		})
		.method("setModActive", &[TEXT, BOOLEAN], "void", |c| {
			let (id, active) = (c.text(0).unwrap_or_default().to_owned(), c.bool(1));
			with_list(c, |list| list.set_active(&id, active))?;
			nothing()
		})
		.method("removeMod", &[TEXT], "void", |c| {
			let id = c.text(0).unwrap_or_default().to_owned();
			with_list(c, |list| list.set_active(&id, false))?;
			nothing()
		})
		.method("removeMapOrder", &[TEXT], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			with_list(c, |list| list.maps.retain(|map| *map != name))?;
			nothing()
		})
		.build()
}
