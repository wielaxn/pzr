//! The Lua class `zombie.erosion.ErosionConfig`: the erosion settings. The Lua reads the debug part (spec/sim/live-start.md LS34).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::classes::zombie::erosion::erosion_config_debug::CLASS_NAME as DEBUG_CLASS;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.erosion.ErosionConfig";
pub const CLASS_NAME: &str = "ErosionConfig";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getDebug", &[], DEBUG_CLASS, |_| Ok(object(DEBUG_CLASS, 0)))
		.build()
}
