//! The Lua class `zombie.iso.sprite.IsoSprite`: a sprite of the manager, with its name and its property container (spec/sim/live-start.md LS31).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::classes::zombie::core::properties::property_container::CLASS_NAME as CONTAINER_CLASS;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.sprite.IsoSprite";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "IsoSprite", LONG_NAME)
		.method("getName", &[], "String", |c| {
			let number = c.this_raw()? as usize;
			let name = c.state.sprites.borrow().get(number).map(|sprite| sprite.name.clone());
			Ok(name.map_or(Return::Null, Return::Text))
		})
		.method("getProperties", &[], CONTAINER_CLASS, |c| {
			Ok(object(CONTAINER_CLASS, c.this_raw()?))
		})
		.build()
}
