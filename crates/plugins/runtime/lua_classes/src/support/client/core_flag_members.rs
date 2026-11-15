//! The small members of `Core` that answer a flag or keep a text for the screens (spec/ui/core-and-misc-api.md N1, N4, N5): the debug flags of a release client,
//! the microphone test with voice off, and the map the map screen selected.

use pz_lua::Return;

use super::ClientState;
use super::state_class::{StateClass, nothing};
use crate::support::params::{BOOLEAN, TEXT};

/// Adds the members to `Core`.
pub fn with_core_flag_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getDebug", &[], "boolean", |_| Ok(Return::Bool(false)))
		// pzr:dev D546 the game is never the tutorial (the tutorial world is not built) and select-all, a flag the Lua keeps, has no effect on the character input yet
		.method("isTutorial", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("setIsSelectingAll", &[BOOLEAN], "void", |c| {
			c.state.selecting_all.set(c.bool(0));
			nothing()
		})
		.method("isSelectingAll", &[], "boolean", |c| Ok(Return::Bool(c.state.selecting_all.get())))
		.method("isDedicated", &[], "boolean", |_| Ok(Return::Bool(false)))
		// voice is off: no receive buffer, so the loudness is 0 and the microphone reports an error; the server's voice flag is on (N5)
		.method("getMicVolumeIndicator", &[], "int", |_| Ok(Return::Int(0)))
		.method("getMicVolumeError", &[], "boolean", |_| Ok(Return::Bool(true)))
		.method("getServerVOIPEnable", &[], "boolean", |_| Ok(Return::Bool(true)))
		.method("setTestingMicrophone", &[BOOLEAN], "void", |c| {
			c.state.testing_microphone.set(c.bool(0));
			nothing()
		})
		.method("getSelectedMap", &[], "String", |c| {
			Ok(c.state.selected_map.borrow().clone().map_or(Return::Null, Return::Text))
		})
		.method("setSelectedMap", &[TEXT], "void", |c| {
			*c.state.selected_map.borrow_mut() = c.text(0).map(str::to_owned);
			nothing()
		})
}
