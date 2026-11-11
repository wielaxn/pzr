//! The Lua class `zombie.GameWindow`: the window of the game. So far `doRenderEvent(flag)`, which switches on or off the `OnRenderTick` event
//! that fires once per drawn frame (spec/ui/boot-and-flow.md B23): the main menu setup and the terms dialog switch it on, every game start
//! switches it off.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::BOOLEAN;

pub const LONG_NAME: &str = "zombie.GameWindow";
const CLASS_NAME: &str = "GameWindow";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("doRenderEvent", &[BOOLEAN], "void", |c| {
			c.state.render_event.set(c.bool(0));
			nothing()
		})
		.build()
}
