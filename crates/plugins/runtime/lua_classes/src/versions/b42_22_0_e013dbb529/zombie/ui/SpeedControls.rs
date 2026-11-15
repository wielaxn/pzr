//! The Lua class `zombie.ui.SpeedControls`: the speed control of the game screen, reached by `UIManager.getSpeedControls()` (spec/ui/widgets-java.md V4).
//! The Lua's keys and the engine's buttons call it; it sets the game's speed and the factor the clock and every rate are scaled by
//! (`support/client/speed_control.rs`). The element's drawing is the interface step's.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.SpeedControls";
pub const CLASS_NAME: &str = "SpeedControls";
/// The one control of a game, as the object handle names it.
const THE_CONTROL: u64 = 0;
/// What the speed answers before the game screen made the control.
const NO_SPEED_CONTROL: i64 = 0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The control as a Lua object, or nil while the game screen has not made it.
pub fn the_control(client: &ClientState) -> Return {
	if client.flow.game_speed.get().is_some() {
		object(CLASS_NAME, THE_CONTROL)
	} else {
		Return::Null
	}
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getCurrentGameSpeed", &[], "int", |c| {
			Ok(Return::Int(c.state.flow.game_speed.get().map_or(NO_SPEED_CONTROL, i64::from)))
		})
		.method("SetCurrentGameSpeed", &[INT], "void", |c| {
			c.state.flow.set_current_speed(c.int(0) as i32);
			nothing()
		})
		.method("ButtonClicked", &[TEXT], "void", |c| {
			c.state.flow.click_speed_button(c.text(0).unwrap_or_default());
			nothing()
		})
		.method("Pause", &[], "void", |c| {
			c.state.flow.set_current_speed(0);
			nothing()
		})
		.method("isPaused", &[], "boolean", |c| Ok(Return::Bool(c.state.flow.is_paused())))
		.build()
}
