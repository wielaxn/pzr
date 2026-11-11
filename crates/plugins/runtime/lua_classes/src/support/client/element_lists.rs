//! The lists of elements the Lua asks for: the root list (`UIManager.getUI()`) and the child list of an element (`getControls()`).
//!
//! Each is one list object that is kept for the life of the client and is a view of the tree: whenever the Lua uses it, it holds the elements
//! the tree holds then, as the stock's live lists do (spec/ui/element-tree.md T37, T15).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use pz_lua::{Exception, Lua, Return, Value};
use pz_ui::{ElementId, UiTree};

use super::ClientState;
use super::list_key::ListKey;
use super::state_class::object;

/// The list objects made so far, by what they list.
#[derive(Default)]
pub struct ElementLists {
	slots: HashMap<ListKey, u64>,
}

/// The list object for `key`: the one made before, else a new one that follows the tree.
pub fn live_list(
	state: &ClientState,
	key: ListKey,
) -> Return {
	if let Some(&raw) = state.element_lists.borrow().slots.get(&key) {
		return object("ArrayList", raw);
	}
	let tree = state.tree.clone();
	let source: super::object_store::LiveSource<Vec<Value>> = Rc::new(move |lua| {
		element_values(&tree, lua, &ids_of(&tree.borrow(), key)).unwrap_or_default()
	});
	let made = state.lists.make_live("ArrayList", Vec::new(), source);
	if let Return::Object {
		bits,
		..
	} = &made
	{
		state.element_lists.borrow_mut().slots.insert(key, bits.raw);
	}
	made
}

/// The elements `key` lists in the tree now.
fn ids_of(
	tree: &UiTree,
	key: ListKey,
) -> Vec<ElementId> {
	match key {
		ListKey::Roots => tree.roots().to_vec(),
		ListKey::Children(id) => tree.children_of(id),
	}
}

/// The Lua objects of elements.
pub fn element_values(
	tree: &RefCell<UiTree>,
	lua: &Lua,
	ids: &[ElementId],
) -> Result<Vec<Value>, Exception> {
	let tree = tree.borrow();
	ids.iter()
		.filter_map(|&id| tree.get(id).map(|element| (id, element.class_name.clone())))
		.map(|(id, class)| {
			let bits = pz_lua::HandleBits {
				raw: u64::from(id.0),
				kind: pz_lua::HOST_OBJECT_KIND,
			};
			lua.make_object(bits, &class).map_err(|why| Exception(why.to_string()))
		})
		.collect()
}

/// The elements a Lua list holds (the ones that are interface elements of this client), in order.
pub fn elements_of_list(
	state: &ClientState,
	lua: &Lua,
	raw: u64,
) -> Vec<ElementId> {
	let Some(values) = state.lists.with_raw(lua, raw, |list| list.clone()) else {
		return Vec::new();
	};
	values
		.iter()
		.filter_map(|value| match value {
			Value::Object(object) => Some(ElementId(object.bits.raw as u32)),
			_ => None,
		})
		.collect()
}
