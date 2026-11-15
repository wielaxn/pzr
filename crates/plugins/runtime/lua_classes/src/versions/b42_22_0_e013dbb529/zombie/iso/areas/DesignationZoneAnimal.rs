//! The Lua class `zombie.iso.areas.DesignationZoneAnimal`: the zones a player marks for animals. The shipped zone panel lists them.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.areas.DesignationZoneAnimal";
const CLASS_NAME: &str = "DesignationZoneAnimal";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		// pzr:dev D483 no animal zone exists: a world starts with none and zones cannot be made yet, so the list of all zones is empty
		.static_fn("getAllZones", &[], "ArrayList", |c| {
			Ok(c.state.lists.make("ArrayList", Vec::new()))
		})
		.build()
}
