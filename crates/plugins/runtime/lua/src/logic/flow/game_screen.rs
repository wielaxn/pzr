//! The game screen: how it is entered, how an update runs and how it is left (spec/ui/boot-and-flow.md B16, B17, B21, B22, B24).
//!
//! With a simulation attached ([`FlowRequests::world_runs_updates`](pz_lua_classes::support::client::flow_requests::FlowRequests)) the world's update, the
//! player's and `OnTick` come from its stages and the machine only carries out the exit sequence; without one the events of the frame fire in the measured order
//! so the Lua's listeners and the interface they build run, and the picture under the interface is black.

use pz_lua::{LuaError, Value};
use pz_lua_classes::support::client::ClientState;
use pz_lua_classes::support::client::moodle_panel_place::ensure_panels;

use super::climate_events::first_climate_update;
use super::context::FlowContext;
use super::load_events::{
	EVENT_CREATE_UI, EVENT_GAME_START, EVENT_LOAD, EVENT_POST_RENDER, EVENT_TICK,
	EVENT_TICK_EVEN_PAUSED,
};
use super::local_player::fire_create_player;
use super::save::{Autosave, save_player, save_world};
use crate::logic::boot::collect_boot_garbage;
use crate::logic::host::EventError;

/// The event that follows the save of a game that is left (B24).
const EVENT_POST_SAVE: &str = "OnPostSave";
const EVENT_SAVE: &str = "OnSave";
/// The speed the new speed control starts at (B7, measured: 1 in a started game).
const START_SPEED: i32 = 1;

/// What the exit sequence of a game ends in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
	/// Back to the main menu: the Lua world is made again.
	Menu,
}

/// The game screen's own state.
#[derive(Debug, Default)]
pub struct GameScreen {
	/// The number of completed updates: the argument of `OnTick` (B21).
	pub updates: u64,
	/// The clock of the autosave of the played character, started with the first update.
	autosave: Option<Autosave>,
}

/// What one update gave.
#[derive(Debug, Default)]
pub struct GameUpdate {
	pub errors: Vec<EventError>,
	/// Set when the exit sequence ran.
	pub leave: Option<Leave>,
}

/// The exit of the loading screen and the entry of the game (B16, B17): the interface is made again with a speed control at speed 1 and `OnCreateUI`,
/// `OnCreatePlayer(0, player)` follows (the player was made by the build), the music moves to its game state, and `OnGameStart` and `OnLoad` fire back to
/// back.
pub fn enter_game(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	cx.client.tree.borrow_mut().clear_roots();
	add_moodle_panels(cx.client);
	cx.client.flow.game_speed.set(Some(START_SPEED));
	let mut errors = cx.fire(EVENT_CREATE_UI, &[])?;
	cx.client.flow.in_game.set(true);
	errors.extend(fire_create_player(cx)?);
	if let Some(sound) = cx.sound() {
		sound.game_started();
	}
	errors.extend(first_climate_update(cx)?);
	errors.extend(cx.fire(EVENT_GAME_START, &[])?);
	errors.extend(cx.fire(EVENT_LOAD, &[])?);
	collect_boot_garbage(cx.lua);
	Ok(errors)
}

/// The four moodle panels join the root list as the interface is made again: the panels of the second, third and fourth player first, the first player's
/// last (measured: the stock lists three hidden panels and, after its debug console, the first player's shown one).
fn add_moodle_panels(client: &ClientState) {
	let panels = ensure_panels(client);
	let mut tree = client.tree.borrow_mut();
	let mut roots = tree.roots().to_vec();
	roots.extend(panels.iter().skip(1));
	roots.push(panels[0]);
	tree.set_roots(roots);
}

/// One update of the game (B21): while paused only `OnTickEvenPaused(0)` fires; otherwise `OnTickEvenPaused(n)`, then the exit sequence if the player asked
/// to leave, then the world's update (nothing yet), then `OnTick(n)`.
pub fn update_game(
	cx: &FlowContext<'_>,
	screen: &mut GameScreen,
) -> Result<GameUpdate, LuaError> {
	let mut update = GameUpdate::default();
	if cx.client.flow.world_runs_updates.get() {
		return update_leaving_only(cx, screen);
	}
	if cx.client.flow.is_paused() {
		update.errors.extend(cx.fire(EVENT_TICK_EVEN_PAUSED, &[Value::Number(0.0)])?);
		return Ok(update);
	}
	let count = Value::Number(screen.updates as f64);
	update.errors.extend(cx.fire(EVENT_TICK_EVEN_PAUSED, std::slice::from_ref(&count))?);
	if let Some(leave) = asked_to_leave(cx) {
		update.errors.extend(leave_game(cx)?);
		update.leave = Some(leave);
		return Ok(update);
	}
	update.errors.extend(cx.fire(EVENT_TICK, &[count])?);
	screen.updates += 1;
	Ok(update)
}

/// The update of a game whose simulation fires the update events: a running game carries out the exit sequence the Lua asked for (B24); a paused one does
/// nothing here.
fn update_leaving_only(
	cx: &FlowContext<'_>,
	screen: &mut GameScreen,
) -> Result<GameUpdate, LuaError> {
	let mut update = GameUpdate::default();
	if cx.client.flow.is_paused() {
		return Ok(update);
	}
	autosave_player(cx, screen);
	if let Some(leave) = asked_to_leave(cx) {
		update.errors.extend(leave_game(cx)?);
		update.leave = Some(leave);
	}
	Ok(update)
}

/// The character is written every ten seconds of wall time (LS26).
fn autosave_player(
	cx: &FlowContext<'_>,
	screen: &mut GameScreen,
) {
	if !screen.autosave.get_or_insert_with(Autosave::start).due() {
		return;
	}
	if let Err(why) = save_player(cx) {
		cx.client.log_line(format!("the character was not saved: {why}"));
	}
}

/// The exit sequence: the character and the world are saved, `OnSave` and `OnPostSave` fire and the game is over (B24, LS28).
fn leave_game(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	if let Err(why) = save_world(cx) {
		cx.client.log_line(format!("the world was not saved: {why}"));
	}
	let mut errors = cx.fire(EVENT_SAVE, &[])?;
	errors.extend(cx.fire(EVENT_POST_SAVE, &[])?);
	cx.client.flow.in_game.set(false);
	Ok(errors)
}

/// The draw's event of the world pass: `OnPostRender` once for the one local player (B22).
pub fn draw_world(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	cx.client.frame.borrow_mut().items.clear();
	cx.fire(EVENT_POST_RENDER, &[])
}

fn asked_to_leave(cx: &FlowContext<'_>) -> Option<Leave> {
	let flow = &cx.client.flow;
	// B24: in a game `quit()` sets the same exiting flag as `exitToMenu()`; only `quitToDesktop()` ends the process.
	let quit = flow.quit.replace(false);
	let exit_to_menu = flow.exit_to_menu.replace(false);
	(quit || exit_to_menu).then_some(Leave::Menu)
}
