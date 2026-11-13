//! The members of `Core` that steer the state machine: leaving a game, quitting, and the reset of the Lua world (spec/ui/boot-and-flow.md B14b, B24).

use super::ClientState;
use super::flow_requests::LuaReset;
use super::state_class::{StateClass, nothing};
use super::world_setup_members::game_mode_value;
use crate::support::params::{TEXT, class};

/// The list of active mods a reset activates is named by an object of `ActiveMods`.
const ACTIVE_MODS: &str = "ActiveMods";

/// Adds the members to `Core`.
pub fn with_flow_members(class_def: StateClass<ClientState>) -> StateClass<ClientState> {
	class_def
		.method("exitToMenu", &[], "void", |c| {
			c.state.flow.exit_to_menu.set(true);
			nothing()
		})
		.method("getGameMode", &[], "GameMode", |c| {
			let mode = c.state.setup.borrow().game_mode_text().to_owned();
			game_mode_value(c.lua(), &mode)
		})
		.method("quit", &[], "void", |c| {
			c.state.flow.quit.set(true);
			nothing()
		})
		.method("quitToDesktop", &[], "void", |c| {
			c.state.flow.quit_to_desktop.set(true);
			nothing()
		})
		.method("ResetLua", &[class(ACTIVE_MODS), TEXT], "void", |c| {
			request_reset(c.state, c.text(1), false);
			nothing()
		})
		.method("ResetLua", &[TEXT, TEXT], "void", |c| {
			request_reset(c.state, c.text(1), false);
			nothing()
		})
		.method("DelayResetLua", &[class(ACTIVE_MODS), TEXT], "void", |c| {
			request_reset(c.state, c.text(1), true);
			nothing()
		})
		.method("DelayResetLua", &[TEXT, TEXT], "void", |c| {
			request_reset(c.state, c.text(1), true);
			nothing()
		})
}

fn request_reset(
	state: &ClientState,
	reason: Option<&str>,
	delayed: bool,
) {
	*state.flow.reset.borrow_mut() = Some(LuaReset {
		reason: reason.unwrap_or_default().to_owned(),
		delayed,
	});
}
