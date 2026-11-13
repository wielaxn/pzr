//! The Lua class `zombie.inventory.ItemPickerJava`: the loot tables' picker. `fillContainer` does nothing in the first slice, which builds no loot
//! (spec/sim/live-start.md LS20, LS31).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::class;

pub const LONG_NAME: &str = "zombie.inventory.ItemPickerJava";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "ItemPickerJava", LONG_NAME)
		// pzr:dev D256 `fillContainer` puts no loot in the container: the first slice builds no loot
		.static_fn("fillContainer", &[class("ItemContainer"), class("IsoPlayer")], "void", |_| {
			Ok(Return::Void)
		})
		.build()
}
