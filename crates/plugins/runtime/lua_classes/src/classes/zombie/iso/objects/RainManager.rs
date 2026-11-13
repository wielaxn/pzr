//! The Lua class `zombie.iso.objects.RainManager`: the rain's drops and splashes. No weather exists yet, so `isRaining` is false (spec/sim/live-start.md
//! LS34, LS12 omissions).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.objects.RainManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "RainManager", LONG_NAME)
		// pzr:dev D257 `RainManager.isRaining` is false: weather periods are omitted in the first slice
		.static_fn("isRaining", &[], "boolean", |_| Ok(Return::Bool(false)))
		.build()
}
