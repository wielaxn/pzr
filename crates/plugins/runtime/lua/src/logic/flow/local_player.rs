//! The Lua-visible character of local player 0 (spec/sim/live-start.md LS9, LS13, LS32): the character `getSpecificPlayer(0)` answers and the events
//! `OnCreatePlayer` and `OnPlayerUpdate` carry. The build's character step makes it (see `new_character`).
//!
//! The simulation of the program that runs the game owns the played body; this is the character the Lua reads, and the program moves it with
//! [`GameLink::set_player_place`](crate::GameLink::set_player_place) after each update.

use pz_lua::{LuaError, Value};

use super::context::FlowContext;
use crate::logic::host::EventError;

/// The event the game screen's entry fires once the player exists: the number of the player and the player (LS12 row 16).
const EVENT_CREATE_PLAYER: &str = "OnCreatePlayer";
/// The number of the first local player.
const FIRST_PLAYER: f64 = 0.0;

/// The character of local player 0 as a Lua value, once it exists.
pub fn local_player_value(cx: &FlowContext<'_>) -> Result<Option<Value>, LuaError> {
	if cx.client.local_player.get().is_none() {
		return Ok(None);
	}
	let answer = cx.lua.eval("return getSpecificPlayer(0)", "=local-player")?;
	Ok(answer.into_iter().next().filter(|value| !matches!(value, Value::Nil)))
}

/// `OnCreatePlayer(0, player)`: fired once the interface exists and the player does, so the Lua's per-player set-up finds the player.
pub fn fire_create_player(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	let Some(player) = local_player_value(cx)? else {
		return Ok(Vec::new());
	};
	cx.fire(EVENT_CREATE_PLAYER, &[Value::Number(FIRST_PLAYER), player])
}
