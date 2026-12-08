//! The simulation's way to the Lua of the game it runs.

use std::cell::Cell;
use std::rc::Rc;

use pz_actors::InputFacts;
use pz_actors::placement::Position;
use pz_climate::{ClimateManager, WorldClock};
use pz_entities::hecs::{Entity, World};
use pz_entities::{Resources, Runner};
use pz_items::inventory::{ItemId, ItemStore};
use pz_lua::{Function, Lua, Value};
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::climate_calls::ClimateCalls;
use pz_lua_classes::support::door_calls::{DoorPlace, toggle};
use pz_lua_classes::support::host::Host;
use pz_lua_classes::support::rendered_highlights::RenderedHighlights;
use pz_lua_classes::support::target::Target;
use pz_lua_classes::support::timed_actions::lifecycle::{
	deliver_event, stop_by_input, update_character,
};
use pz_lua_classes::support::world_calls::WorldCalls;
use pz_world::ecs::resources::object_health::ObjectHealth;
use pz_world::{ChunkWindow, SharedObjectSwings, SquarePos, Terrain};

use super::character_dress::CharacterDress;
use super::game_speed::GameSpeed;
use crate::ecs::lua_thread::{clear_link, install_link};

/// The kinds of the Lua function of the hand requests (`HAND_REQUEST_CHUNK` of the host).
const HAND_DROP_ALL: f64 = 0.0;
const HAND_RELEASE_BROKEN: f64 = 1.0;

mod attack_events;
mod death_events;

/// What the stages that fire the Lua events and the host of the game share: the Lua's state of the game (the speed control, the player, the clock and
/// the climate the getters answer) and the objects the events carry.
pub struct LinkParts {
	lua: Lua,
	client: SharedClient,
	host: Rc<Host>,
	player: Option<Value>,
	climate: Option<Value>,
	contextual: Option<Function>,
	hands: Option<Function>,
	weather_period: Option<Function>,
	/// The bare-hands weapon the events of a shove carry, made when the first one fires.
	bare_hands: Cell<Option<ItemId>>,
}

impl LinkParts {
	// The link is made once, by the host, from the handles it holds.
	#[allow(clippy::too_many_arguments)]
	pub(crate) fn new(
		lua: Lua,
		client: SharedClient,
		host: Rc<Host>,
		player: Option<Value>,
		climate: Option<Value>,
		contextual: Option<Function>,
		hands: Option<Function>,
		weather_period: Option<Function>,
	) -> LinkParts {
		LinkParts {
			lua,
			client,
			host,
			player,
			climate,
			contextual,
			hands,
			weather_period,
			bare_hands: Cell::new(None),
		}
	}

	/// The Lua object of a weather period (the world's, or a forecast day's dummy): what the `OnWeatherPeriod*` events carry.
	pub fn weather_period(
		&self,
		source: pz_climate::weather_period::weather_event::PeriodRef,
	) -> Option<Value> {
		use pz_climate::weather_period::weather_event::PeriodRef;
		let (kind, offset) = match source {
			PeriodRef::Real => (0.0, 0.0),
			PeriodRef::Forecast(offset) => (1.0, f64::from(offset)),
		};
		let answer = self.weather_period.as_ref()?.call(&[Value::Number(kind), Value::Number(offset)]).ok()?;
		answer.into_iter().next().filter(|value| !matches!(value, Value::Nil))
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

	/// The Lua's copy of the climate manager when a script changed it since the last call (a trigger, an admin value, a colour), else none.
	pub fn take_climate_changes(&self) -> Option<ClimateManager> {
		if !self.host.take_climate_changed() {
			return None;
		}
		let mut world = self.host.world_mut().ok()?;
		let mut copy = world.climate_mut();
		let changed = copy.clone();
		// the events the script queued go to the simulation with the change, not a second time with the next one
		copy.take_weather_events();
		copy.take_thunder_events();
		Some(changed)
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

	/// The local player's own update of its timed action: the stop calls its input makes run first (PJ5), then `multiplier` of time, times the factor a
	/// script set with `GameTime.setMultiplier`, is counted and the action's Lua callbacks run. A failure is written to the console.
	pub(crate) fn update_player_action(
		&self,
		player: Entity,
		multiplier: f32,
		input: InputFacts,
	) {
		let result = stop_by_input(&self.host, player, input)
			.and_then(|()| {
				update_character(&self.host, player, multiplier * self.host.multiplier_factor())
			});
		if let Err(error) = result {
			let message = format!("the player's timed action failed: {}", error.0);
			self.client.console.borrow_mut().push(message);
		}
	}

	/// An animation event of the player reaches the action it runs: its `animEvent` is called (spec timed-actions TA13). A failure is written to the console.
	pub(crate) fn deliver_action_event(
		&self,
		player: Entity,
		event: &str,
		parameter: &str,
	) {
		if let Err(error) = deliver_event(&self.host, player, event, parameter) {
			let message = format!("the player's animation event {event} failed: {}", error.0);
			self.client.console.borrow_mut().push(message);
		}
	}

	/// The player's toggle of the door at this place of a square's list (the interact key found it): the engine function the Lua's `ToggleDoor` is, run with
	/// the game's world in the host. Whether the door opened or shut; a failure is written to the console.
	pub(crate) fn toggle_door(
		&self,
		player: Entity,
		square: SquarePos,
		index: usize,
	) -> Option<bool> {
		let place = DoorPlace {
			square,
			index,
		};
		match toggle(&self.host, place, Target::Player(player)) {
			Ok(done) => Some(done.0.flipped),
			Err(error) => {
				let message = format!("the player's door toggle failed: {}", error.0);
				self.client.console.borrow_mut().push(message);
				None
			}
		}
	}

	/// The player's contextual action `name` on the object at this place of a square's list (the interact key found a window): the player's
	/// `triggerContextualAction` runs, so the hook's handlers of the shipped Lua queue their actions. A failure is written to the console.
	pub(crate) fn trigger_contextual_action(
		&self,
		name: &str,
		square: SquarePos,
		index: usize,
	) {
		let Some(function) = &self.contextual else {
			return;
		};
		let Some(place) = self.lua_list_place(square, index) else {
			return;
		};
		let arguments = [
			Value::text(name),
			Value::Number(f64::from(square.x)),
			Value::Number(f64::from(square.y)),
			Value::Number(f64::from(square.z)),
			Value::Number(place as f64),
		];
		if let Err(error) = function.call(&arguments) {
			let message = format!("the player's contextual action {name} failed: {}", error.message());
			self.client.console.borrow_mut().push(message);
		}
	}

	/// The local player drops the items of both hands to the floor at its feet (weapon-equip WE16): its `dropHandItems` runs, with the events. A failure
	/// is written to the console.
	pub(crate) fn drop_hand_items(
		&self,
		player: Entity,
	) {
		self.ask_about_hands(player, HAND_DROP_ALL);
	}

	/// The local player's weapon at condition 0 leaves the hands and stays in the inventory (weapon-equip WE12). A failure is written to the console.
	pub(crate) fn release_broken_weapon(
		&self,
		player: Entity,
	) {
		self.ask_about_hands(player, HAND_RELEASE_BROKEN);
	}

	fn ask_about_hands(
		&self,
		player: Entity,
		kind: f64,
	) {
		let Some(function) = &self.hands else {
			return;
		};
		if self.client.local_player.get() != Some(player) {
			return;
		}
		if let Err(error) = function.call(&[Value::Number(kind)]) {
			let message = format!("the player's hand request failed: {}", error.message());
			self.client.console.borrow_mut().push(message);
		}
	}

	/// The place of the map's object at `index` of a square's list in the list the Lua's `getObjects` hands out, which leaves the floor items of the
	/// map out.
	fn lua_list_place(
		&self,
		square: SquarePos,
		index: usize,
	) -> Option<usize> {
		let terrain = self.host.terrain()?;
		let world = terrain.read();
		let found = world.square(square)?;
		Some(
			found
				.objects()
				.take(index)
				.filter(|object| object.kind() != pz_world::ObjectKind::WorldItem)
				.count(),
		)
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
		self.share_terrain(resources);
		true
	}

	/// Gives the Lua's squares the game's map, once: the terrain of the app is the one map of the game, held by both sides from then on.
	fn share_terrain(
		&self,
		resources: &Resources,
	) {
		if self.host.terrain().is_some() {
			return;
		}
		if let Some(terrain) = resources.read::<Terrain>() {
			self.host.set_terrain(terrain.shared());
		}
		if let Some(swings) = resources.read::<SharedObjectSwings>() {
			self.host.set_swings(swings.clone());
		}
		if let Some(health) = resources.read::<ObjectHealth>() {
			self.host.set_object_health(health.clone());
		}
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

	/// The objects and floor items the scripts hold highlighted, for the picture of this frame: counts one render of every highlight set for one render.
	pub fn highlights_for_render(&self) -> RenderedHighlights {
		self.parts.host.highlights_for_render()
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
		self.parts.host.clear_terrain();
		self.parts.host.clear_swings();
		clear_link();
	}
}
