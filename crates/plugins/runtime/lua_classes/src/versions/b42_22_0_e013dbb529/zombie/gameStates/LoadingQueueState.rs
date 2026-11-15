//! The Lua class `zombie.gameStates.LoadingQueueState`: the queue screen between the menu and the loading screen. The Lua makes one with `new()` and hands it to
//! `forceChangeState` to start a game. spec/ui/boot-and-flow.md B10, B12.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::screen_kind::ScreenKind;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.gameStates.LoadingQueueState";
pub const CLASS_NAME: &str = "LoadingQueueState";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |_| Ok(object(CLASS_NAME, ScreenKind::LoadingQueue.raw())))
		.build()
}
