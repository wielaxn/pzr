//! The Lua class `zombie.inventory.ItemPickerJava$KeyNamer`: the lists the key namer reads (zones never used in a key's name, rooms, restaurants), which
//! the loot Lua fills (spec/sim/live-start.md LS31). `clear` empties every list before the Lua fills them again.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.ItemPickerJava$KeyNamer";
const CLASS_NAME: &str = "KeyNamer";
/// The lists of the class, by the names the Lua reaches them under.
const LISTS: [&str; 6] = [
	"badZones",
	"bigBuildingRooms",
	"restaurantSubstrings",
	"restaurants",
	"roomSubstrings",
	"rooms",
];

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// Empties each list through the list's own `clear`.
fn clear_lists(c: &Cx<'_, '_, ClientState>) -> Result<Return, pz_lua::Exception> {
	let source = LISTS.map(|name| format!("{CLASS_NAME}.{name}:clear()")).join("\n");
	c.lua().exec(&source, "=KeyNamer.clear").map_err(|why| pz_lua::Exception(why.to_string()))?;
	Ok(Return::Void)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("clear", &[], "void", clear_lists)
		.build()
}
