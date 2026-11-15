//! The Lua class `zombie.gameStates.MainScreenState`: the main menu screen. `MainScreenState.getInstance()` is the one screen object; on
//! every entry the engine fires `OnMainMenuEnter`. spec/ui/boot-and-flow.md B6.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::screen_kind::ScreenKind;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.gameStates.MainScreenState";
pub const CLASS_NAME: &str = "MainScreenState";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], "MainScreenState", |_| {
			Ok(object(CLASS_NAME, ScreenKind::MainMenu.raw()))
		})
		.build()
}
