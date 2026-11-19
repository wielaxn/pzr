//! The world build behind the loading screen (spec/sim/live-start.md LS7, LS12): the steps run one in each frame of the screen, in the stock's order, with
//! the events each fires and the work between them. The tile definitions and the world of the maps are made on threads of their own and joined at the
//! step that needs them; a step that has to wait gives its frame back, so the screen keeps drawing and answering input.

use std::rc::Rc;
use std::sync::Arc;

use pz_data_tiles::SpriteTable;
use pz_lua::{LuaError, Value};
use pz_lua_classes::classes::zombie::iso::iso_meta_grid::limits_of_game;
use pz_lua_classes::classes::zombie::iso::sprite::iso_sprite_manager::manager_value;
use pz_lua_classes::support::client::map_folders::map_setting_folders;
use pz_lua_classes::support::client::started_world::{StartPlace, StartedWorld};
use pz_lua_classes::support::sandbox_load::{
	apply_new_game_zombies, load_sandbox_vars, sandbox_variables,
};
use pz_lua_classes::support::start_arguments::cell_value;
use pz_lua_classes::support::start_clock::{current_clock, set_clock_from_sandbox};
use pz_world::{
	ChunkWindow, SquareArea, StartDate, WorldLoad, WorldMap, area_of_chunk, grid_width_for_screen,
};

use super::advance::Advance;
use super::build_step::{BUILD_ORDER, BuildStep};
use super::tile_definitions::TileDefinitions;
use super::worker::{Ready, take_if_ready};
use super::world_job::{TileJob, WorldInputs, WorldJob, start_tile_job, start_world_job};
use crate::logic::flow::climate_events::{forecast_at_start, manager_arguments, season_arguments};
use crate::logic::flow::context::FlowContext;
use crate::logic::flow::new_character::make_new_character;
use crate::logic::flow::save::{self, Saved};
use crate::logic::host::EventError;

/// The map folders the world is built from, joined with `;`: the setting the screens chose, and for the default setting ("DEFAULT") the folders of the install's
/// one group of maps; empty when the install has several groups (the world then keeps the builder's own default map).
fn map_folders_of(cx: &FlowContext<'_>) -> String {
	let setting = cx.client.setup.borrow().map_setting().to_owned();
	match map_setting_folders(cx.install, &setting) {
		Ok(folders) if !folders.is_empty() => folders.join(";"),
		Ok(_) => setting,
		Err(why) => {
			cx.client.log_line(format!("the map setting {setting:?} is not resolved: {why}"));
			String::new()
		}
	}
}

/// A job that has not finished after this many seconds of loading-screen time is waited for: the stock's own build takes about seven seconds, and a
/// program that steps its frames faster than real time must not run the screen past the build.
// pzr:dev D265 a build job that is not done after 10 seconds of screen time is waited for in that frame; the stock's main pass never waits
const WAIT_BEFORE_BLOCKING_SECONDS: f64 = 10.0;

const DISTRIBUTION_EVENTS: [&str; 3] =
	["OnPreDistributionMerge", "OnDistributionMerge", "OnPostDistributionMerge"];
const GLOBAL_OBJECT_EVENTS: [&str; 2] = ["OnSGlobalObjectSystemInit", "OnCGlobalObjectSystemInit"];
/// The Lua function that loads the spawn regions of the maps; it fires `OnSpawnRegionsLoaded` with them.
const SPAWN_REGIONS_CALL: &str = "return SpawnRegionMgr.getSpawnRegions()";
const SPAWN_REGIONS_NAME: &str = "SpawnRegionMgr.getSpawnRegions";

/// What a step gives back: the listeners' errors when it ran, none when it has to wait for a job.
type Ran = Result<Option<Vec<EventError>>, LuaError>;

fn done(errors: Vec<EventError>) -> Ran {
	Ok(Some(errors))
}

/// Fires events with no arguments, one after the other.
fn fire_all(
	cx: &FlowContext<'_>,
	names: &[&str],
) -> Ran {
	let mut errors = Vec::new();
	for name in names {
		errors.extend(cx.fire(name, &[])?);
	}
	done(errors)
}

/// Fires one event with its arguments.
fn fire_with(
	cx: &FlowContext<'_>,
	name: &str,
	arguments: Vec<Value>,
) -> Ran {
	done(cx.fire(name, &arguments)?)
}

/// The build of one new game's world.
pub struct WorldBuild {
	new_game: bool,
	next: usize,
	tile_job: Option<TileJob>,
	tiles: Option<Arc<SpriteTable>>,
	world_job: Option<WorldJob>,
	world: Option<WorldMap>,
	start_date: StartDate,
	/// The folder Continue loads, when the screens named a saved world that holds a living character.
	saved: Option<Saved>,
}

impl WorldBuild {
	/// Starts the build: the tile definitions are read on a thread of their own from the first moment.
	pub fn start(
		cx: &FlowContext<'_>,
		new_game: bool,
	) -> WorldBuild {
		WorldBuild {
			new_game,
			next: 0,
			tile_job: Some(start_tile_job(cx.install)),
			tiles: None,
			world_job: None,
			world: None,
			start_date: StartDate::default(),
			saved: if new_game { None } else { save::saved_world(cx) },
		}
	}

	/// Runs the next step, or gives the frame back when the step has to wait for a job. `screen_seconds` is how long the loading screen has been up.
	pub fn advance(
		&mut self,
		cx: &FlowContext<'_>,
		screen_seconds: f64,
	) -> Result<Advance, LuaError> {
		let Some(step) = BUILD_ORDER.get(self.next).copied() else {
			return Ok(Advance {
				finished: true,
				..Advance::default()
			});
		};
		let Some(errors) = self.run_step(step, cx, screen_seconds)? else {
			return Ok(Advance::default());
		};
		self.next += 1;
		Ok(Advance {
			errors,
			finished: self.next >= BUILD_ORDER.len(),
		})
	}

	fn run_step(
		&mut self,
		step: BuildStep,
		cx: &FlowContext<'_>,
		screen_seconds: f64,
	) -> Ran {
		match step {
			BuildStep::ClimateManager => fire_with(cx, "OnClimateManagerInit", manager_arguments(cx)?),
			BuildStep::DistributionTables => fire_all(cx, &DISTRIBUTION_EVENTS),
			BuildStep::InitWorld => fire_all(cx, &["OnInitWorld"]),
			BuildStep::Sandbox => load_sandbox(cx, self.saved.as_ref()),
			BuildStep::TileDefinitions => self.load_tile_definitions(cx, screen_seconds),
			BuildStep::Templates => fire_templates(cx),
			BuildStep::Clock => self.start_clock(cx),
			BuildStep::Seasons => self.start_world(cx),
			BuildStep::MapZones => fire_all(cx, &["OnLoadMapZones"]),
			BuildStep::MapZonesLoaded => self.finish_map_zones(cx, screen_seconds),
			BuildStep::ChunkWindow => self.make_chunk_window(cx),
			BuildStep::PostMapLoad => post_map_load(cx),
			BuildStep::NewCharacter => self.make_new_character(cx),
			BuildStep::GameTime => fire_all(cx, &["OnGameTimeLoaded"]),
			BuildStep::GlobalObjects => fire_all(cx, &GLOBAL_OBJECT_EVENTS),
			BuildStep::FirstSave => self.first_save(cx),
		}
	}

	/// Waits for the tile definitions, gives the Lua's sprites their properties and fires `OnLoadedTileDefinitions(spriteManager)`.
	fn load_tile_definitions(
		&mut self,
		cx: &FlowContext<'_>,
		screen_seconds: f64,
	) -> Ran {
		match take_if_ready(&mut self.tile_job, screen_seconds, WAIT_BEFORE_BLOCKING_SECONDS) {
			Ready::Waiting => return Ok(None),
			Ready::Done(Ok(table)) => self.tiles = Some(table),
			Ready::Done(Err(why)) => {
				cx.client.log_line(format!("the tile definitions were not read: {why}"));
			}
			Ready::Absent => {}
		}
		if let Some(tiles) = &self.tiles {
			let definitions = Rc::new(TileDefinitions(tiles.clone()));
			cx.client.sprites.borrow_mut().use_definitions(definitions);
		}
		done(cx.fire("OnLoadedTileDefinitions", &[manager_value(cx.lua)?])?)
	}

	/// Sets the clock from the sandbox start values and keeps the date erosion starts on.
	fn start_clock(
		&mut self,
		cx: &FlowContext<'_>,
	) -> Ran {
		let Some(api) = cx.api else {
			return done(Vec::new());
		};
		match set_clock_from_sandbox(api.host()) {
			Ok(started) => {
				let mut clock = started;
				if let Some(saved) = &self.saved {
					save::apply_clock(cx, saved);
					save::apply_place(cx, saved);
					clock = current_clock(api.host()).unwrap_or(started);
				}
				let date = clock.date();
				self.start_date = StartDate {
					year: date.year,
					month: (date.month + 1) as u32,
					day: (date.day + 1) as u32,
				};
			}
			Err(why) => cx.client.log_line(format!("the clock was not set: {}", why.0)),
		}
		done(Vec::new())
	}

	/// Erosion starts: the world of the maps is built on its own thread from here, and `OnInitSeasons` fires.
	fn start_world(
		&mut self,
		cx: &FlowContext<'_>,
	) -> Ran {
		let inputs = WorldInputs {
			install: cx.install.to_path_buf(),
			map_setting: map_folders_of(cx),
			seed: cx.client.world_generation.borrow().seed.clone(),
			start: self.start_date,
		};
		self.world_job = Some(start_world_job(inputs, self.tiles.clone()));
		let mut errors = cx.fire("OnInitSeasons", &season_arguments(cx)?)?;
		errors.extend(forecast_at_start(cx)?);
		done(errors)
	}

	/// Waits for the world of the maps, then `OnLoadedMapZones`, and the spawn regions are loaded a second time (which fires `OnSpawnRegionsLoaded`).
	fn finish_map_zones(
		&mut self,
		cx: &FlowContext<'_>,
		screen_seconds: f64,
	) -> Ran {
		match take_if_ready(&mut self.world_job, screen_seconds, WAIT_BEFORE_BLOCKING_SECONDS) {
			Ready::Waiting => return Ok(None),
			Ready::Done(Ok(world)) => self.world = Some(world),
			Ready::Done(Err(why)) => {
				cx.client.log_line(format!("the world was not built: {why}"));
			}
			Ready::Absent => {}
		}
		let mut errors = cx.fire("OnLoadedMapZones", &[])?;
		errors.extend(load_spawn_regions(cx));
		done(errors)
	}

	/// Reads the start place the Lua wrote, requests the chunks of the window around it in the world and keeps the result for the steps after the build.
	fn make_chunk_window(
		&mut self,
		cx: &FlowContext<'_>,
	) -> Ran {
		let (Some(api), Some(mut map)) = (cx.api, self.world.take()) else {
			cx.client.log_line("no world was built, so no chunk is loaded".to_owned());
			return done(Vec::new());
		};
		let place = start_place(cx);
		let (screen_width, screen_height) = cx.client.screen.get();
		let width = grid_width_for_screen(screen_width, screen_height);
		let window = ChunkWindow::around_square(place.x, place.y, width);
		let (low, high) = limits_of_game(api.host()).squares();
		let chunks = window.requested_chunks(Some(SquareArea::new(low, high)));
		for chunk in &chunks {
			map.ensure_area(area_of_chunk(*chunk));
		}
		match current_clock(api.host()) {
			Ok(clock) => {
				let started = StartedWorld {
					map,
					place,
					window,
					chunks,
					clock,
					sandbox: sandbox_variables(api.host()),
					zombie_free: None,
				};
				cx.client.chunk_window.set(Some(started.window));
				*cx.client.started_world.borrow_mut() = Some(started);
			}
			Err(why) => cx.client.log_line(format!("the clock could not be read: {}", why.0)),
		}
		done(Vec::new())
	}

	/// The character step: a new game makes the player from the description the screens filled and fires its events; a game that is loaded reads the saved
	/// character and the items lying on the floors; a saved world with no living character makes a new one.
	fn make_new_character(
		&self,
		cx: &FlowContext<'_>,
	) -> Ran {
		if let Some(saved) = &self.saved {
			if save::load_character(cx, saved)?.is_some() {
				return done(Vec::new());
			}
			cx.client.log_line("the saved character was not made".to_owned());
		}
		done(make_new_character(cx)?)
	}

	/// The first save of a new game writes the world's folder and fires `OnSave`; a game that is loaded has no first save.
	fn first_save(
		&self,
		cx: &FlowContext<'_>,
	) -> Ran {
		if !self.new_game {
			return done(Vec::new());
		}
		if let Err(why) = save::save_world(cx) {
			cx.client.log_line(format!("the first save failed: {why}"));
		}
		fire_all(cx, &["OnSave"])
	}
}

fn start_place(cx: &FlowContext<'_>) -> StartPlace {
	StartPlace::from_position(cx.client.setup.borrow().position)
}

/// The sandbox values the Lua's table holds become the options (a failure is logged: the options keep their defaults); the new game's zombie count of the
/// program applies when the screens left the option alone.
fn load_sandbox(
	cx: &FlowContext<'_>,
	saved: Option<&Saved>,
) -> Ran {
	if let Some(saved) = saved {
		save::apply_sandbox(cx, saved);
	}
	if let Some(api) = cx.api
		&& let Err(why) = load_sandbox_vars(api.host(), cx.lua)
	{
		cx.client.log_line(format!("the sandbox values were not loaded: {}", why.0));
	}
	if let (Some(api), Some(count), None) = (cx.api, cx.client.new_game_zombies.get(), saved)
		&& let Err(why) = apply_new_game_zombies(api.host(), count)
	{
		cx.client.log_line(format!("the new game's zombie count was not set: {}", why.0));
	}
	done(Vec::new())
}

/// The text templates, the recorded media, the radio scripts and the global mod data, with the arguments the stock gives (no manager object yet).
fn fire_templates(cx: &FlowContext<'_>) -> Ran {
	let mut errors = cx.fire("OnTemplateTextInit", &[])?;
	// pzr:dev D262 the recorded media and radio script manager arguments of these two events are nil: the objects do not exist yet
	errors.extend(cx.fire("OnInitRecordedMedia", &[Value::Nil])?);
	errors.extend(cx.fire("OnLoadRadioScripts", &[Value::Nil, Value::Bool(true)])?);
	errors.extend(cx.fire("OnInitGlobalModData", &[Value::Bool(true)])?);
	done(errors)
}

/// `OnPostMapLoad(cell, chunkX, chunkY)`: the chunk is the start place's.
fn post_map_load(cx: &FlowContext<'_>) -> Ran {
	let (chunk_x, chunk_y) = start_place(cx).chunk();
	let cell = match cx.api {
		Some(api) => cell_value(api.host(), cx.lua)?,
		None => Value::Nil,
	};
	let arguments = [cell, Value::Number(f64::from(chunk_x)), Value::Number(f64::from(chunk_y))];
	done(cx.fire("OnPostMapLoad", &arguments)?)
}

/// The spawn regions of the maps are loaded by the Lua, which fires `OnSpawnRegionsLoaded` with them.
fn load_spawn_regions(cx: &FlowContext<'_>) -> Vec<EventError> {
	cx.client.not_yet.set_context(SPAWN_REGIONS_NAME);
	match cx.lua.eval(SPAWN_REGIONS_CALL, "=spawn-regions") {
		Ok(_) => Vec::new(),
		Err(why) => vec![EventError {
			event: SPAWN_REGIONS_NAME.to_owned(),
			message: why.message().to_string(),
			stack: String::new(),
		}],
	}
}
