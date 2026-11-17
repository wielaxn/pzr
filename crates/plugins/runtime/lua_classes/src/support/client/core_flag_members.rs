//! The small members of `Core` that answer a flag or keep a text for the screens (spec/ui/core-and-misc-api.md N1, N4, N5): the debug flags of a release client,
//! the microphone test with voice off, and the map the map screen selected.

use pz_lua::Return;

use super::ClientState;
use super::state_class::{StateClass, nothing};
use crate::support::params::{BOOLEAN, INT, TEXT};
use crate::support::world_view::NEUTRAL_ZOOM;

/// Adds the members to `Core`.
pub fn with_core_flag_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getDebug", &[], "boolean", |c| Ok(Return::Bool(c.state.debug.mode())))
		// pzr:dev D484 the world zoom is the neutral one: the live camera's zoom is not yet shared with the Lua host
		.method("getZoom", &[INT], "float", |_| Ok(Return::Float(NEUTRAL_ZOOM)))
		// pzr:dev D640 the game is the tutorial when the screens set the tutorial's game mode; the tutorial world is not built, so it lasts until the return to the menu
		.method("isTutorial", &[], "boolean", |c| Ok(Return::Bool(c.state.setup.borrow().is_tutorial())))
		// pzr:dev D546 select-all, a flag the Lua keeps, has no effect on the character input yet
		.method("setIsSelectingAll", &[BOOLEAN], "void", |c| {
			c.state.selecting_all.set(c.bool(0));
			nothing()
		})
		.method("isSelectingAll", &[], "boolean", |c| Ok(Return::Bool(c.state.selecting_all.get())))
		// pzr:dev D746 the display-cursor flag is kept and read back but changes nothing: the pointer's look is the engine's own, drawn by the window layer
		.method("setDisplayCursor", &[BOOLEAN], "void", |c| {
			c.state.display_cursor.set(c.bool(0));
			nothing()
		})
		.method("isDisplayCursor", &[], "boolean", |c| Ok(Return::Bool(c.state.display_cursor.get())))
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
