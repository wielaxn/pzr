//! The Lua class `zombie.basements.Basements`: the entry of the basement definitions' interface (spec/sim/live-start.md LS31). `getAPIv1()` hands out the
//! one object the map's basement Lua registers its definitions with.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::classes::zombie::basements::basements_v1::CLASS_NAME as API_CLASS;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.basements.Basements";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "Basements", LONG_NAME)
		.static_fn("getAPIv1", &[], API_CLASS, |_| Ok(object(API_CLASS, 0)))
		.build()
}
