//! The simulation's way to the Lua of the game it runs.

use std::rc::Rc;

use pz_actors::placement::Position;
use pz_climate::{ClimateManager, WorldClock};
use pz_entities::hecs::{Entity, World};
use pz_entities::{Resources, Runner};
use pz_items::inventory::ItemStore;
use pz_lua::Value;
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::climate_calls::ClimateCalls;
use pz_lua_classes::support::host::Host;
use pz_lua_classes::support::timed_actions::lifecycle::update_character;
use pz_lua_classes::support::world_calls::WorldCalls;
use pz_world::ChunkWindow;

use super::character_dress::CharacterDress;
use super::game_speed::GameSpeed;
use crate::ecs::lua_thread::{clear_link, install_link};

/// What the stages that fire the Lua events and the host of the game share: the Lua's state of the game (the speed control, the player, the clock and
/// the climate the getters answer) and the objects the events carry.
pub struct LinkParts {
	client: SharedClient,
	host: Rc<Host>,
	player: Option<Value>,
	climate: Option<Value>,
}

impl LinkParts {
	pub(crate) fn new(
		client: SharedClient,
		host: Rc<Host>,
		player: Option<Value>,
		climate: Option<Value>,
	) -> LinkParts {
		LinkParts {
			client,
			host,
			player,
			climate,
		}
	}

	/// The Lua object of the local player: what `OnPlayerUpdate` carries.
	pub fn player(&self) -> Option<&Value> {
		self.player.as_ref()
	}

	/// The Lua object of the climate manager: what `OnClimateTick` carries.
	pub fn climate_manager(&self) -> Option<&Value> {
		self.climate.as_ref()
	}

	/// The speed the speed control holds: the game is paused at index 0, and the factor scales the clock and every rate.
	pub fn speed(&self) -> GameSpeed {
		let flow = &self.client.flow;
		GameSpeed {
			index: flow.game_speed.get().unwrap_or(1),
			factor: flow.speed_factor.get(),
		}
	}

	/// Tells the Lua what the game clock shows now: `getGameTime()` and the date it answers follow the simulation's clock.
	pub fn set_clock(
		&self,
		clock: WorldClock,
	) {
		if let Ok(mut world) = self.host.world_mut() {
			*world.clock_mut() = clock;
		}
	}

	/// Tells the Lua what the climate is now: the getters of the manager answer the simulation's manager.
	pub fn set_climate(
		&self,
		manager: ClimateManager,
	) {
		if let Ok(mut world) = self.host.world_mut() {
			*world.climate_mut() = manager;
		}
	}

	/// The local player's own update of its timed action: `multiplier` of time is counted and the action's Lua callbacks run. A failure is written to
	/// the console.
	pub(crate) fn update_player_action(
		&self,
		player: Entity,
		multiplier: f32,
	) {
		if let Err(error) = update_character(&self.host, player, multiplier) {
			let message = format!("the player's timed action failed: {}", error.0);
			self.client.console.borrow_mut().push(message);
		}
	}

	/// Tells the Lua's map where the player stands now: the chunk window is the one round the player's chunk (spec/sim/live-start.md LS8). The player's own
	/// place is the entity's, which the Lua reads where it is.
	pub fn set_player_place(
		&self,
		place: &Position,
	) {
		if let Some(window) = self.client.chunk_window.get() {
			let (square_x, square_y, _) = place.square();
			self.client.chunk_window.set(Some(ChunkWindow::around_square(
				square_x,
				square_y,
				window.width(),
			)));
		}
	}

	/// Trades the entities and the items of the game between the Lua's host and `world` and the item store of `resources` (the session's app): the one
	/// world of the game is in the host between the updates, so every call of the Lua finds it, and in the app while an update runs. Whether it traded:
	/// nothing is traded when the host's world is in use or the app has no item store.
	pub(crate) fn exchange_world(
		&self,
		world: &mut World,
		resources: &Resources,
	) -> bool {
		let Some(mut items) = resources.write::<ItemStore>() else {
			return false;
		};
		let Ok(mut host) = self.host.world_mut() else {
			return false;
		};
		host.exchange_world(world, &mut items);
		true
	}

	/// Runs `read` over the entities and items of the game while they are in the host (between the updates).
	pub(crate) fn read_world<R>(
		&self,
		read: impl FnOnce(&World, &ItemStore) -> R,
	) -> Option<R> {
		let host = self.host.world().ok()?;
		let items = host.items();
		Some(read(&host.runner.world, &items))
	}

	/// How the character is dressed now.
	pub(crate) fn character_dress(&self) -> Option<CharacterDress> {
		let player = self.client.local_player.get()?;
		CharacterDress::of(&self.host, &self.client, player)
	}
}

/// The hold a game has on the host. Dropping it ends the game's hold: the state machine fires the update events itself again and the stages fire
/// nothing.
pub struct GameLink {
	parts: Rc<LinkParts>,
}

impl GameLink {
	pub(crate) fn new(parts: Rc<LinkParts>) -> GameLink {
		install_link(parts.clone());
		GameLink {
			parts,
		}
	}

	/// The speed the speed control holds.
	pub fn speed(&self) -> GameSpeed {
		self.parts.speed()
	}

	/// Puts the game's world into `runner` for the length of an update, or takes it back out: the call trades the runner's world and item store with the
	/// host's, so the first call of an update brings the game in and the second sends it back. The Lua events the update fires lend it to the host for the
	/// length of their call, whichever side holds it. Whether it traded.
	pub fn exchange_world(
		&self,
		runner: &mut Runner,
	) -> bool {
		self.parts.exchange_world(&mut runner.world, &runner.resources)
	}

	/// Runs `read` over the game's entities and items between the updates, when they are in the host.
	pub fn read_world<R>(
		&self,
		read: impl FnOnce(&World, &ItemStore) -> R,
	) -> Option<R> {
		self.parts.read_world(read)
	}

	/// The Lua's local player: the entity the game plays.
	pub fn local_player(&self) -> Option<pz_entities::hecs::Entity> {
		self.parts.client.local_player.get()
	}

	/// How the played character is dressed to be drawn: its worn clothes and the description's look.
	pub fn character_dress(&self) -> Option<CharacterDress> {
		self.parts.character_dress()
	}

	/// The climate manager the Lua's getters answer now: the simulation of the game starts from it, so both have the same noise.
	pub fn climate(&self) -> Option<ClimateManager> {
		self.parts.host.world().ok().map(|world| world.climate().clone())
	}
}

impl Drop for GameLink {
	fn drop(&mut self) {
		self.parts.client.flow.world_runs_updates.set(false);
		clear_link();
	}
}
