//! The Lua class `zombie.erosion.ErosionConfig$Debug`: the erosion debug settings, which are off in a game (spec/sim/live-start.md LS34).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.erosion.ErosionConfig$Debug";
pub const CLASS_NAME: &str = "Debug";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getEnabled", &[], "boolean", |_| Ok(Return::Bool(false)))
		.build()
}
