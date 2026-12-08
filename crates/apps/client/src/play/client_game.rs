//! The game the menu's Play starts: the world the loading screen built, taken into a session with the played character in it, stepped by the frames of the
//! window the menu runs in (spec/sim/live-start.md LS21 to LS25). The window shows its world under the interface and gives it the keys and the time.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use pz_actors::placement::Position;
use pz_lua_api::{CharacterDress, LuaEventErrors, LuaHost};
use pz_render_shared::character_model::{BodySex, CharacterLook};
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::floor_items::FloorItem;
use pz_render_shared::types::other_body::OtherBody;
use pz_render_shared::world::{ObjectHighlight, ObjectSwing};
use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::weather::{LiveWeather, WeatherOptions};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::world::SharedTerrain;
use pz_session::{ChunkWindowWidth, Session, SessionRole, SessionSetup};
use pz_world::SquarePos;
use pz_world::StateChange;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};

use crate::args::ClientRun;
use crate::play::animation_data::load_player_and_zombie_animation;
use crate::play::character_look::CharacterDresser;
use crate::play::door_request::{DoorRequestFile, doors_near};
use crate::play::game_floor_items::floor_items_of;
use crate::play::game_sky::live_climate_of;
use crate::play::game_weather::{WeatherSandbox, live_weather_of, weather_options};
use crate::play::played_player::PlayedPlayer;
use crate::play::zombie_look::zombie_dressing_of;
use crate::play::zombie_targets::ZombieTargets;
use crate::play::player_plugins::{add_path_follow, add_player_plugins, add_viewer_plugin};
use crate::play::{Play, PlayInput, PlayedPlace};
use crate::types::play_summary::PlaySummary;

/// A new character stands at the middle of its square (live-start LS9).
const SQUARE_CENTRE: f64 = 0.5;
/// The most Lua errors a game keeps to report; the rest are counted.
const KEPT_ERRORS: usize = 200;

/// The world being played behind the menu's window.
pub struct ClientGame {
	played: PlayedPlayer,
	/// The first lines of the errors the game's Lua listeners raised, and how many were raised in all.
	lua_errors: Vec<String>,
	lua_errors_raised: usize,
	/// How many of `lua_errors` the host was told about already.
	told: usize,
	/// How the played body is dressed: the look of the character the creation screens made, made again when what the character wears changes.
	look: Option<Arc<CharacterLook>>,
	/// The dress the look was made from, and what makes a look from a dress (none when the install's files could not be read).
	dressed: CharacterDress,
	dresser: Option<CharacterDresser>,
	sex: BodySex,
	/// The file a harness drops to have the doors near the player opened (`PZR_GAME_DOOR_FILE`).
	door_requests: Option<DoorRequestFile>,
	/// The sandbox values the weather is drawn under, and how the client's options and those values have it drawn.
	weather_sandbox: WeatherSandbox,
	weather_options: WeatherOptions,
	/// The zombies a tester places as targets, in a game started with `-debug`.
	zombies: Option<RefCell<ZombieTargets>>,
	/// The floor items the scripts hold highlighted, with the colour of each, as of the last frame's list of highlights.
	highlighted_items: HashMap<pz_items::inventory::ItemId, pz_world::HighlightLook>,
	/// What the game was stepped with since the recorder last asked, while a run is recorded.
	play_log: Option<Vec<PlayInput>>,
}

impl ClientGame {
	/// Attaches to the host, takes the world the build made out of it, makes the session over it and plays the character the creation screens made at the start
	/// place: the entity the Lua holds is the one the session moves, in the one world of the game (its entities and its items). From now on the session's
	/// stages fire the update events, lend the world to the Lua for each and tell it what the clock and the climate read. The game screen must have been
	/// entered (the Lua's player exists).
	pub fn start(
		run: &ClientRun,
		host: &LuaHost,
	) -> Result<ClientGame, String> {
		let world = host.take_started_world().ok_or("the loading screen made no world to play")?;
		let link = host.attach_world()?;
		let dress = link.character_dress().ok_or("the Lua's character cannot be read")?;
		let mut dresser = dresser_of(run, host);
		let look = dress_the_character(dresser.as_mut(), &dress);
		let sex = if dress.female {
			BodySex::Female
		} else {
			BodySex::Male
		};
		let mut setup = session_setup(run);
		// the sandbox values of this game: the screens' choice and the new-game default, not the cache folder's file
		setup.sandbox = world.sandbox.clone();
		let weather_sandbox = WeatherSandbox::of(&world.sandbox);
		setup.climate = link.climate();
		// every game with a window shows its zombies: the population's by the sandbox options, and in a game started with -debug also the ones a tester places
		let shows_zombies = run.animation;
		let animation = if shows_zombies {
			load_player_and_zombie_animation(&run.window.install)
		} else {
			None
		};
		let shows_zombies = shows_zombies && animation.is_some();
		let takes_zombie_commands = run.debug_mode && shows_zombies;
		// the files the simulation dresses a zombie from and the renderer draws it from (without them the zombies are bare and drawn as plain bodies)
		let dressing = shows_zombies
			.then(|| zombie_dressing_of(host, &run.window.install))
			.and_then(|dressing| {
				dressing.map_err(|why| eprintln!("WARNING: the zombies are not dressed: {why}")).ok()
			});
		let session = Session::start(&setup, world, |app| {
			add_player_plugins(app, run, animation);
			add_path_follow(app);
			add_viewer_plugin(app);
			if shows_zombies {
				if let Some(dressing) = dressing {
					app.resources.insert(dressing);
				}
				app.add_plugin(pz_zombie_testbed::ZombieTestbedPlugin);
			}
		})?;
		// the character stands where the Lua made it: the centre of the start square for a new game, the saved place for a game that is continued
		let own_place = link.local_player().and_then(|player| {
			link.read_world(|world, _| world.get::<&Position>(player).ok().map(|place| *place)).flatten()
		});
		let at = match own_place {
			Some(place) => FollowedPosition {
				x: place.x,
				y: place.y,
				level: f64::from(place.level),
			},
			None => FollowedPosition {
				x: f64::from(session.start_place.x) + SQUARE_CENTRE,
				y: f64::from(session.start_place.y) + SQUARE_CENTRE,
				level: f64::from(session.start_place.z),
			},
		};
		let tick_rate = f64::from(setup.role.mode().tick_rate().per_second());
		let window_width = session.window.width();
		let mut played = PlayedPlayer::start_as(session.runner, run, at, tick_rate, Some(link))?;
		// the chunk window follows the player, as wide as the window of the build (live-start LS8)
		let player = played.player();
		played.in_game_world(|me| {
			me.runner
				.world
				.insert_one(player, ChunkWindowWidth(window_width))
				.map_err(|why| format!("the player has no chunk window: {why}"))
		})?;
		Ok(ClientGame {
			played,
			lua_errors: Vec::new(),
			lua_errors_raised: 0,
			told: 0,
			look,
			dressed: dress,
			dresser,
			sex,
			door_requests: DoorRequestFile::from_environment(),
			weather_options: weather_options(&run.options.client, &weather_sandbox),
			weather_sandbox,
			zombies: shows_zombies
				.then(|| RefCell::new(ZombieTargets::new(&run.window.install, takes_zombie_commands))),
			highlighted_items: HashMap::new(),
			play_log: None,
		})
	}

	/// Starts keeping what the game is stepped with, for the input recorder.
	pub fn start_play_log(&mut self) {
		self.play_log.get_or_insert_with(Vec::new);
	}

	/// What the game was stepped with since the last call, in order.
	pub fn take_play_log(&mut self) -> Vec<PlayInput> {
		self.play_log.as_mut().map(std::mem::take).unwrap_or_default()
	}

	/// The first lines of the Lua errors raised since the last call, for the host to tell on its terminal.
	pub fn take_new_lua_errors(&mut self) -> Vec<String> {
		let fresh = self.lua_errors[self.told..].to_vec();
		self.told = self.lua_errors.len();
		fresh
	}

	/// How many Lua errors the game's listeners raised (every one counted, the first lines of the first ones kept).
	pub fn lua_errors_raised(&self) -> usize {
		self.lua_errors_raised
	}

	/// The Lua errors of the game so far, as `event: message`.
	pub fn lua_errors(&self) -> &[String] {
		&self.lua_errors
	}

	/// The game's session runner, for a test that reads the app's resources (its entities and items are in the Lua's host between updates: see
	/// [`ClientGame::with_world`]).
	pub fn runner(&self) -> &pz_entities::Runner {
		&self.played.runner
	}

	/// Runs `read` over the game's one world, the entities and the items, between the updates.
	pub fn with_world<R>(
		&self,
		read: impl FnOnce(&pz_entities::hecs::World, &pz_items::inventory::ItemStore) -> R,
	) -> Option<R> {
		self.played.link()?.read_world(read)
	}

	/// Runs `work` over the game's app with its world in it: the entities and items the Lua holds, for something that changes them the way a system would.
	pub fn with_runner<R>(
		&mut self,
		work: impl FnOnce(&mut pz_entities::Runner) -> R,
	) -> R {
		self.played.in_game_world(|played| work(&mut played.runner))
	}

	/// The player's entity: the one the Lua holds.
	pub fn player(&self) -> pz_entities::hecs::Entity {
		self.played.player()
	}

	/// Where the player stands after the last update.
	pub fn player_at(&self) -> Option<FollowedPosition> {
		self.played.at()
	}

	/// Opens the doors near the player when a harness asked for it: the requests are the simulation's next update's to apply.
	fn serve_door_request(&mut self) {
		if !self.door_requests.as_ref().is_some_and(DoorRequestFile::is_dropped) {
			return;
		}
		let (Some(at), Some(world)) = (self.played.at(), self.played.shared_world()) else {
			return;
		};
		let from = SquarePos::new(at.x.floor() as i32, at.y.floor() as i32, at.level as i32);
		let doors = doors_near(&*world.read(), from);
		if let Some(mut requests) = self.played.runner.resources.write::<StateRequests>() {
			requests.0.extend(doors.into_iter().map(|(pos, index)| StateRequest {
				pos,
				index,
				change: StateChange::Open {
					keys: Vec::new(),
				},
			}));
		}
	}

	/// Gives the zombies the commands a tester dropped: the simulation carries them out in its next update.
	fn serve_zombie_commands(&mut self) {
		let Some(zombies) = &self.zombies else {
			return;
		};
		let player = self.played.player();
		let at = self.played.at();
		zombies.borrow_mut().serve_commands(&self.played.runner.resources, player, at);
	}

	/// Gives the zombies the commands of `text` as a tester's file would (see `zombie_commands`); `false` when the game is not a debug game with zombie targets.
	pub fn give_zombie_commands(
		&mut self,
		text: &str,
	) -> bool {
		let Some(zombies) = self.zombies.as_ref().filter(|zombies| zombies.borrow().takes_commands())
		else {
			return false;
		};
		let player = self.played.player();
		let at = self.played.at();
		zombies.borrow_mut().run_commands(text, &self.played.runner.resources, player, at);
		true
	}

	/// What the character wears or its description's look changed in the last update (a wear or take-off action, a dye, a haircut): the drawn body follows.
	fn dress_again_when_changed(&mut self) {
		let Some(mut dress) = self.played.link().and_then(|link| link.character_dress()) else {
			return;
		};
		let [right_hidden, left_hidden] = self.played.hands_hidden_by_animation();
		// HI8 step 1: a hand whose animation holds its hide flag draws nothing, whatever it holds or an action shows
		dress.held.retain(|draw| match draw.hand {
			pz_items::inventory::Hand::Primary => !right_hidden,
			pz_items::inventory::Hand::Secondary => !left_hidden,
		});
		if dress == self.dressed {
			return;
		}
		self.look = dress_the_character(self.dresser.as_mut(), &dress);
		self.dressed = dress;
	}

	/// Collects what the game's Lua listeners raised in the last frame.
	fn collect_lua_errors(&mut self) {
		let Some(mut errors) = self.played.runner.resources.write::<LuaEventErrors>() else {
			return;
		};
		for error in errors.take() {
			self.lua_errors_raised += 1;
			if self.lua_errors.len() < KEPT_ERRORS {
				self.lua_errors.push(error.lines().next().unwrap_or_default().to_owned());
			}
		}
	}
}

/// What makes the character's look from its dress; none, told once, when the install's files cannot be read.
fn dresser_of(
	run: &ClientRun,
	host: &LuaHost,
) -> Option<CharacterDresser> {
	CharacterDresser::new(host, &run.window.install)
		.map_err(|why| eprintln!("WARNING: look: {why}"))
		.ok()
}

/// The look of the character the creation screens made: its clothes, hair, beard and skin; none when it cannot be made (told once).
fn dress_the_character(
	dresser: Option<&mut CharacterDresser>,
	dress: &CharacterDress,
) -> Option<Arc<CharacterLook>> {
	match dresser?.look(dress) {
		Ok(made) => Some(made.look),
		Err(why) => {
			eprintln!("WARNING: look: {why}");
			None
		}
	}
}

/// What the session needs of the run: the engine settings the plugins read and the stock's server options of the cache folder. The sandbox variables are
/// the game's own: the build's.
fn session_setup(run: &ClientRun) -> SessionSetup {
	let mut setup = SessionSetup::new(SessionRole::SinglePlayer);
	setup.settings_file = run.window.settings_file.clone();
	setup.settings = run.window.settings.clone();
	// the one registry of the engine, so the simulation accepts every switch, number and key the client does
	setup.registry = Some(pz_engine_settings::engine_registry());
	setup.server_settings = run.options.server.clone();
	setup
}

impl Play for ClientGame {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<PlayedPlace> {
		if let Some(log) = &mut self.play_log {
			log.push(input);
		}
		self.played.speed = self.played.game_speed();
		self.serve_door_request();
		self.serve_zombie_commands();
		let place = self.played.step(&input);
		self.dress_again_when_changed();
		self.collect_lua_errors();
		place
	}

	fn played_body(&self) -> Option<PlayedBody> {
		let mut body = self.played.played_body();
		body.look.clone_from(&self.look);
		body.sex = self.sex;
		Some(body)
	}

	fn is_paused(&self) -> bool {
		self.played.game_speed().is_some_and(|speed| speed.is_paused())
	}

	fn follow_options(
		&mut self,
		options: &pz_options::ClientOptionsStore,
	) {
		let resources = &self.played.runner.resources;
		if let Some(mut held) = resources.write::<pz_options::ClientOptionsStore>() {
			*held = options.clone();
		}
		pz_options::ecs::option_setter::refresh_groups(resources, options);
		self.weather_options = weather_options(options, &self.weather_sandbox);
	}

	fn scene_world(&self) -> Option<SharedTerrain> {
		self.played.shared_world()
	}

	fn live_climate(&self) -> Option<LiveClimate> {
		live_climate_of(&self.played.runner, &self.weather_sandbox, self.weather_options)
	}

	fn live_weather(&self) -> Option<LiveWeather> {
		live_weather_of(&self.played.runner, self.weather_options)
	}

	fn floor_items(&self) -> Option<Vec<FloorItem>> {
		self.with_world(|_, store| floor_items_of(store, &self.highlighted_items))
	}

	fn other_bodies(&self) -> Option<Vec<OtherBody>> {
		let zombies = self.zombies.as_ref()?;
		let resources = &self.played.runner.resources;
		self.with_world(|world, _| zombies.borrow_mut().bodies(resources, world))
	}

	fn object_highlights(&mut self) -> Option<Vec<ObjectHighlight>> {
		let shown = self.played.link()?.highlights_for_render();
		self.highlighted_items = shown.floor_items;
		Some(shown.objects)
	}

	fn object_swings(&self) -> Option<Vec<ObjectSwing>> {
		let swings = self.played.runner.resources.read::<pz_world::SharedObjectSwings>()?;
		let active = swings.lock().active().to_vec();
		Some(active)
	}

	fn trace_note(&self) -> Option<String> {
		self.played.trace_note()
	}

	fn summary(&self) -> serde_json::Value {
		PlaySummary {
			mode: "menu game",
			ticks: self.played.ticks(),
			player: self.played.at().map(|at| [at.x, at.y, at.level]),
			..PlaySummary::default()
		}
		.to_json()
	}

	fn finish(&mut self) {
		self.played.finish();
	}
}
