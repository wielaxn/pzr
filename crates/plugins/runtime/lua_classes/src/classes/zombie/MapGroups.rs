//! The Lua class `zombie.MapGroups`: the groups of map folders the map choice screens build (spec/ui/core-and-misc-api.md N11). So far a
//! group object can be made; the listing of the map folders belongs to the new-game step.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.MapGroups";
const CLASS_NAME: &str = "MapGroups";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| {
			let made = c.state.map_groups_made.get();
			c.state.map_groups_made.set(made + 1);
			Ok(object(CLASS_NAME, u64::from(made)))
		})
		.build()
}
