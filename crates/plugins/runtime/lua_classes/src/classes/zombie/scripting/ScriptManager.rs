//! The Lua class `zombie.scripting.ScriptManager`: the loaded scripts by name. So far the item scripts: `FindItem(fullName)` and
//! `getItemsTag(tag)`. The other kinds of script are looked up by the steps that need them.

use std::rc::Rc;

use pz_lua::{ClassDef, Return, Value};

use crate::classes::zombie::scripting::objects::item::CLASS_NAME as ITEM_CLASS;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.scripting.ScriptManager";
const CLASS_NAME: &str = "ScriptManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("FindItem", &[TEXT], "Item", |c| Ok(item_named(c)))
		.method("getItem", &[TEXT], "Item", |c| Ok(item_named(c)))
		.method(
			"getItemsTag",
			&[pz_lua::ParamType::Class("ItemTag".to_string())],
			"ArrayList",
			|c| {
				let tag = c.constant_text(0).unwrap_or_default();
				let found = c.state.items.borrow().positions_with_tag(&tag);
				let objects = found
					.into_iter()
					.map(|at| c.lua().make_object(item_bits(at), ITEM_CLASS))
					.collect::<Result<Vec<Value>, _>>()
					.map_err(|e| pz_lua::Exception(e.to_string()))?;
				Ok(c.state.lists.make("ArrayList", objects))
			},
		)
		.build()
}

/// The item script the name in argument 0 gives, nil when there is none.
fn item_named(c: &crate::support::client::state_class::Cx<'_, '_, ClientState>) -> Return {
	let items = c.state.items.borrow();
	match items.position_of(c.text(0).unwrap_or_default()) {
		Some(at) => object(ITEM_CLASS, at as u64),
		None => Return::Null,
	}
}

fn item_bits(at: usize) -> pz_lua::HandleBits {
	pz_lua::HandleBits {
		raw: at as u64,
		kind: pz_lua::HOST_OBJECT_KIND,
	}
}
