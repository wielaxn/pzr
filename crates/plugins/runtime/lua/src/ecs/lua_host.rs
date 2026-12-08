//! Boots the shipped Lua of the install on the calling thread and hands its event registry to the Lua plugin.
//!
//! The VM belongs to the thread that made it, so the [`LuaHost`] must live as long as the loop that ticks the app, on the same thread.

use std::path::Path;

use crate::ecs::lua_thread::{clear_registry_of, install_registry};
use crate::types::game_link::{GameLink, LinkParts};
use crate::logic::boot::{
	BootReport, ClientStart, Runner, StartKind, StartOptions, boot_client_then,
	boot_dedicated_server_then, collect_boot_garbage, start_client, start_dedicated_server,
};
use crate::logic::flow::{FlowContext, Machine, Screen, make_new_character};
use crate::logic::frame::{FrameReport, run_menu_frame};
use crate::logic::host::{EventRegistry, HostApi, HostRole, read_make_up_definitions};
use crate::logic::install::{Installed, install_surface_with};
use crate::logic::stubs::PlaceholderStyle;
use crate::logic::surface::SurfaceList;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::looks::dressing::defaults::{DefaultClothing, GarmentForms};
use pz_actors::looks::dressing::location_groups::LocationGroups;
use pz_actors::looks::dressing::make_up::MakeUpDefinition;
use pz_assets::InterfaceTextures;
use pz_audio::{SoundId, SoundTable};
use pz_core::local_config::repo_root;
use pz_items::environment::ItemEnvironment;
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs};
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::client::credits_book::{CreditsBook, DEFAULT_CREDITS_FILE};
use pz_lua_classes::support::client::credits_constants::install_credit_constants;
use pz_lua_classes::support::client::definition_book::DefinitionBook;
use pz_lua_classes::support::client::font_book::FontBook;
use pz_lua_classes::support::client::holder_functions::install_holder_functions;
use pz_lua_classes::support::client::live_camera::LiveCamera;
use pz_lua_classes::support::client::model_preview_state::PreviewSubject;
use pz_lua_classes::support::target::Target;
use pz_lua_classes::support::client::options_state::OptionsState;
use pz_lua_classes::support::client::started_world::StartedWorld;
use pz_lua_classes::support::client::text_book::TextBook;
use pz_lua_classes::support::sound::{SharedBackend, SoundHost};
use pz_ui::logic::fonts::font_size_level;
use pz_ui::{HostInput, PointerMode, UiFrame};

/// The list of the Lua-visible API, written by `tools/gen_lua_api` and never committed.
pub const DEFAULT_SURFACE_LIST: &str = ".local/lua-api/surface.txt";

/// The classes of the sim API that the client leaves out: its generic lists are its own.
/// The Lua function the key's window results call: the player of the game triggers the contextual action `name` on the object at this place of a
/// square's list (world-interaction WI3).
/// The action that runs when the key is pressed is kept for the Lua to start again after the interact action (player-interaction PI2, action-animations
/// AA-W2; not measured: QUESTIONS `sim.action.retrigger.001`).
const CONTEXTUAL_ACTION_CHUNK: &str = "return function(name, x, y, z, place)\n\tlocal square = getCell():getGridSquare(x, y, z)\n\tif not square then return end\n\tlocal player = getSpecificPlayer(0)\n\tlocal running = player:getCharacterActions()\n\tif running:size() > 0 then player:setTimedActionToRetrigger(running:get(0)) end\n\tplayer:triggerContextualAction(name, square:getObjects():get(place))\nend";

/// The Lua function the hand requests of the movement call: kind 0 drops the items of both hands (weapon-equip WE16), kind 1 takes a broken weapon out of
/// the hands (WE12; `weapon.equip.leave.001`). The calls are the player's own, so the hand events, the container update and the item falls fire.
const HAND_REQUEST_CHUNK: &str = "return function(kind)\n\tlocal player = getSpecificPlayer(0)\n\tif kind == 0 then player:dropHandItems() return end\n\tlocal item = player:getPrimaryHandItem()\n\tif item and instanceof(item, 'HandWeapon') and item:isBroken() then player:removeFromHands(item) end\nend";

/// The Lua function that finds the weather period an event is about: the world's (kind 0) or the dummy of a forecast day (kind 1, the day's offset).
const WEATHER_PERIOD_CHUNK: &str = "return function(kind, offset)\n\tlocal manager = getClimateManager()\n\tif kind == 0 then return manager:getWeatherPeriod() end\n\tlocal day = manager:getClimateForecaster():getForecast(offset)\n\treturn day and day:getWeatherPeriod()\nend";

const CLIENT_OWN_CLASSES: &[&str] = &["ArrayList"];

/// The events the dedicated server's list has that a client does not: the first two are added by the server's own Lua folder, the others are
/// never added in a client (spec/ui/events.md E1: the client has 263 names of its own and the shared and client Lua add 7).
const SERVER_ONLY_EVENTS: [&str; 4] =
	["OnForageRequestZone", "OnForageSpot", "OnUseVehicle", "OnVehicleHorn"];

/// Takes the events of [`SERVER_ONLY_EVENTS`] out of the `Events` table.
fn remove_server_only_events(lua: &Lua) -> Result<(), String> {
	let Value::Table(events) = lua.globals().get_str("Events").map_err(|why| why.to_string())?
	else {
		return Ok(());
	};
	for name in SERVER_ONLY_EVENTS {
		events.set_str(name, &Value::Nil).map_err(|why| why.to_string())?;
	}
	Ok(())
}

/// The measured option tables the option objects are made from, compiled in like the other tables (no file is read at run time).
const SANDBOX_OPTION_TABLE: &str = include_str!("../../../../../../spec/data/sandbox-options.tsv");
const SERVER_OPTION_TABLE: &str = include_str!("../../../../../../spec/data/server-options.tsv");

/// The sim API over an empty world: the option objects, the sound state, the clock and the enum classes that the client's Lua reads before a
/// game exists. The world is filled when a game starts.
fn client_sim_api(
	items: &Arc<ItemEnvironment>,
	random_seed: u64,
) -> Result<SimApi, String> {
	let options = OptionBook::from_tables(SANDBOX_OPTION_TABLE, SERVER_OPTION_TABLE)?;
	let setup = HostSetup {
		item_data: Some(items.clone()),
		..HostSetup::default()
	};
	let world = Rc::new(RefCell::new(CharacterHost::new(1, setup)));
	let inputs = SimInputs {
		options,
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let api = SimApi::new(world, inputs);
	api.host().seed_random(random_seed);
	Ok(api)
}

/// The names a client implements by hand: for each class its instance methods and statics (the parents' included), and the global functions.
#[derive(Clone, Debug, Default)]
pub struct ImplementedApi {
	pub classes: Vec<ImplementedClass>,
	pub global_functions: Vec<String>,
}

/// The hand-written members of one class.
#[derive(Clone, Debug)]
pub struct ImplementedClass {
	pub long_name: String,
	pub methods: Vec<String>,
	pub statics: Vec<String>,
	/// Whether `Class.new(...)` is implemented.
	pub has_constructor: bool,
}

impl ImplementedApi {
	fn of(
		api: &SimApi,
		host: &HostApi,
	) -> ImplementedApi {
		let classes = api
			.classes()
			.iter()
			.filter(|class| !CLIENT_OWN_CLASSES.contains(&class.name.as_str()))
			.cloned()
			.chain(host.classes())
			.map(|class| ImplementedClass {
				long_name: class.long_name.clone(),
				methods: class.methods.iter().map(|m| m.name.clone()).collect(),
				statics: class.statics.iter().map(|m| m.name.clone()).collect(),
				has_constructor: !class.constructors.is_empty(),
			})
			.collect();
		let functions = api.functions().iter().map(|f| f.name.clone());
		let own = HostApi::global_function_names().iter().map(|name| name.to_string());
		ImplementedApi {
			classes,
			global_functions: functions.chain(own).collect(),
		}
	}
}

/// The global table of the shipped Lua that lists the default clothing.
const DEFAULT_CLOTHING_TABLE: &str = "DefaultClothing";

/// The list of the Lua-visible API: the file named, else the default one. Without a file the list is empty and the VM gets no API.
fn read_surface(surface_list: Option<&Path>) -> Result<SurfaceList, String> {
	let list =
		surface_list.map_or_else(|| repo_root().join(DEFAULT_SURFACE_LIST), Path::to_path_buf);
	let surface = SurfaceList::read_file_or_empty(&list).map_err(|why| why.to_string())?;
	if surface.classes.is_empty() {
		eprintln!("lua: no surface list at {}; the VM gets no API", list.display());
	}
	Ok(surface)
}

/// A booted VM. Dropping it removes the registry from the thread and closes the VM: what the engine's functions keep (the client's tables, the event
/// handlers) holds the VM alive in turn, so without the close the VM and everything its functions captured would stay for the rest of the process.
pub struct LuaHost {
	_lua: Lua,
	report: BootReport,
	body_locations: LocationGroups,
	client: SharedClient,
	events: EventRegistry,
	installed: Installed,
	implemented: ImplementedApi,
	api: Option<SimApi>,
	/// The runner of the Lua files, kept for the server folder that runs when a game is loaded.
	runner: Option<Runner>,
	/// The screens of the client and where the machine is.
	machine: RefCell<Machine>,
	/// What the Lua world was made from, so it can be made again after a game or a reset.
	restart: Option<Restart>,
	/// The sound backend and table the Lua plays through, given again to a new Lua world.
	sound_wiring: RefCell<Option<(SharedBackend, SoundTable)>>,
}

/// The inputs of `boot_client`, kept to make the Lua world again.
struct Restart {
	install: std::path::PathBuf,
	surface_list: Option<std::path::PathBuf>,
	start: ClientStart,
}

impl LuaHost {
	/// Installs the API, runs the library file, the shared and server Lua of `install`, starts the server and registers the events.
	/// Errors in the Lua files are counted in the report, never fatal; a missing install is.
	pub fn boot(
		install: &Path,
		surface_list: Option<&Path>,
	) -> Result<LuaHost, String> {
		let surface = read_surface(surface_list)?;
		let lua = Lua::new(LuaOptions::default()).map_err(|why| why.to_string())?;
		let host = HostApi::new(HostRole::DedicatedServer);
		let installed =
			install_surface_with(&lua, &surface, &host.classes()).map_err(|why| why.to_string())?;
		host.install_globals(&lua).map_err(|why| why.to_string())?;
		let events = host.event_registry().ok_or("the host API is not installed")?;
		let report = boot_dedicated_server_then(&lua, install, |lua, report| {
			start_dedicated_server(
				lua,
				install,
				&surface,
				&events,
				&StartOptions::default(),
				report,
			)
		})
		.map_err(|why| why.to_string())?;
		collect_boot_garbage(&lua);
		install_registry(events.clone());
		Ok(LuaHost {
			_lua: lua,
			report,
			body_locations: host.body_locations(),
			client: host.client().clone(),
			events,
			installed,
			implemented: ImplementedApi::default(),
			api: None,
			runner: None,
			machine: RefCell::new(Machine::at_main_menu()),
			restart: None,
			sound_wiring: RefCell::new(None),
		})
	}

	/// Installs the API, runs the library file, the shared and client Lua of `install`, fires the boot events and enters the main menu.
	/// Errors in the Lua files are counted in the report, never fatal; a missing install is.
	pub fn boot_client(
		install: &Path,
		surface_list: Option<&Path>,
		start: &ClientStart,
	) -> Result<LuaHost, String> {
		let surface = read_surface(surface_list)?;
		let lua = Lua::new(LuaOptions::default()).map_err(|why| why.to_string())?;
		let items = Arc::new(ItemEnvironment::load_install(install)?);
		let api = client_sim_api(&items, start.random_seed)?;
		let host = HostApi::for_client(api.host().client().clone()).over_world_locations(api.host());
		let client = host.client();
		// the mode is set before any class is built or any Lua runs: the reflection classes exist only in debug mode and it never changes (DB4)
		client.debug.set_mode(start.debug_mode);
		let textures = Arc::new(InterfaceTextures::read_install(install));
		client.options.replace(OptionsState::over(start.options.clone()));
		client.apply_options_to_settings();
		client.display_modes.replace(start.modes());
		client.texts.replace(TextBook::read_install(install, &start.language()));
		// The fonts are built when the client starts, with the window at its first size: they are not rebuilt when the window changes (spec/ui/fonts-and-text.md F6, F16).
		let font_level = font_size_level(start.font_size(), start.resolution.old_height);
		let font_folder = client.texts.borrow().selected_name();
		client.fonts.replace(FontBook::read_install(
			install,
			&textures,
			&font_folder,
			font_level,
			start.dyslexic_font(),
			start.fallback_glyph_font,
		));
		client.textures.borrow_mut().use_install(textures);
		client.items.borrow_mut().use_catalog(items.catalog.clone());
		let (definitions, auto_learn) =
			DefinitionBook::read_install(install, &client.texts.borrow())?;
		client.definitions.replace(definitions);
		client.auto_learn.replace(auto_learn);
		client
			.credits
			.replace(CreditsBook::read_file_or_empty(&repo_root().join(DEFAULT_CREDITS_FILE)));
		client.cache_dir.replace(start.cache_dir.clone());
		client.debug.read_start_files(start.cache_dir.as_deref());
		client.new_game_zombies.set(start.new_game_zombies);
		client.close_failed_clips.set(start.close_failed_clips);
		client.skip_new_game_intro_wait.set(start.skip_new_game_intro_wait);
		client.install.replace(Some(install.to_path_buf()));
		client.video.borrow_mut().use_library(pz_video::library_path(install));
		let not_yet = host.client().not_yet.clone();
		let style = PlaceholderStyle::NotYet(not_yet.clone());
		let implemented = ImplementedApi::of(&api, &host);
		let installed = api
			.install_extended(&lua, &surface, &host.classes(), CLIENT_OWN_CLASSES, &style)
			.map_err(|why| why.to_string())?;
		host.install_globals(&lua).map_err(|why| why.to_string())?;
		install_holder_functions(&lua).map_err(|why| why.to_string())?;
		pz_lua_classes::support::world_menu::install(&lua, api.host()).map_err(|why| why.to_string())?;
		install_credit_constants(&lua, &client.credits.borrow())?;
		remove_server_only_events(&lua)?;
		let events = host.event_registry().ok_or("the host API is not installed")?;
		let (mut report, runner) = boot_client_then(&lua, install, |lua, report| {
			start_client(lua, &events, start, host.client(), report)
		})
		.map_err(|why| why.to_string())?;
		report.not_yet_calls = not_yet.calls();
		report.not_yet_first_context = not_yet.first_contexts();
		collect_boot_garbage(&lua);
		install_registry(events.clone());
		Ok(LuaHost {
			_lua: lua,
			report,
			body_locations: host.body_locations(),
			client: host.client().clone(),
			events,
			installed,
			implemented,
			api: Some(api),
			runner: Some(runner),
			machine: RefCell::new(Machine::at_main_menu()),
			restart: Some(Restart {
				install: install.to_path_buf(),
				surface_list: surface_list.map(Path::to_path_buf),
				start: start.clone(),
			}),
			sound_wiring: RefCell::new(None),
		})
	}

	/// The sound state of the client's Lua: its backend, the sound table, the music's state and markers. None for a dedicated server.
	pub fn sound(&self) -> Option<&SoundHost> {
		self.api.as_ref().map(SimApi::sound)
	}

	/// Gives the client's Lua a sound backend and a sound table: from now on `playUISound` and the other sound calls play on the backend, from
	/// the table. A host without sound (a dedicated server) ignores it.
	pub fn use_sound(
		&self,
		backend: SharedBackend,
		table: SoundTable,
	) {
		if let Some(sound) = self.sound() {
			sound.set_backend(backend.clone());
			sound.set_sound_table(table.clone());
			*self.sound_wiring.borrow_mut() = Some((backend, table));
		}
	}

	/// Plays an interface sound the engine itself makes (the click that ends the loading screen) through the same path as the Lua's
	/// `playUISound`. Nothing plays for a host without sound.
	pub fn play_engine_ui_sound(
		&self,
		name: &str,
	) -> Option<SoundId> {
		self.api.as_ref().map(|api| api.play_engine_ui_sound(name))
	}

	/// The names the hand-written classes and functions implement (the rest are placeholders), for the harness that compares with the stock.
	pub fn implemented(&self) -> &ImplementedApi {
		&self.implemented
	}

	/// What the API list installed into the VM: the classes and the global functions.
	pub fn installed(&self) -> &Installed {
		&self.installed
	}

	/// The VM the shipped Lua runs in, for reading what it built.
	pub fn lua(&self) -> &Lua {
		&self._lua
	}

	/// The state of the client's classes: the interface tree the Lua built, the textures it asked for. Empty for a dedicated server.
	pub fn client(&self) -> &SharedClient {
		&self.client
	}

	/// The world the loading screen's build made (the map with the chunks of the window, the start place, the window, the clock): the program that runs the
	/// game takes it once, when the build has ended, and makes its simulation from it. None before the build ends, after it was taken and for a dedicated
	/// server.
	pub fn take_started_world(&self) -> Option<StartedWorld> {
		self.client.take_started_world()
	}

	/// Runs the Lua files of the server folder in this VM, as the loading screen's entry does: the handlers of the world's events (the level handler that
	/// rewrites the Fitness and Strength traits, the global object systems) are added by them. For a program that makes a character without a loading screen.
	pub fn run_server_folder(&self) -> Result<(), String> {
		let runner = self.runner.as_ref().ok_or("this host has no Lua files to run")?;
		crate::logic::boot::run_server_folder(&self._lua, runner)
			.map(|_| ())
			.map_err(|why| why.to_string())
	}

	/// Makes the character of local player 0 from the description and traits the screens left, as the build's character step does, and fires its events: the
	/// listeners' errors come back. For a program that makes the character without a loading screen (the checks of the creation rules).
	pub fn make_new_character(&self) -> Result<Vec<crate::EventError>, String> {
		let install = self.restart.as_ref().map(|restart| restart.install.as_path());
		let cx = FlowContext {
			lua: &self._lua,
			client: &self.client,
			events: &self.events,
			api: self.api.as_ref(),
			runner: self.runner.as_ref(),
			install: install.unwrap_or_else(|| Path::new("")),
		};
		make_new_character(&cx).map_err(|why| why.to_string())
	}

	/// Tells the host that a simulation runs the game's updates from now on: the state machine fires no update event of its own and carries out only the
	/// exit sequence, and the player's events carry the Lua's player. The game screen must have been entered (the player exists). The link it returns is
	/// the simulation's way to the Lua: dropping it is the end of the game.
	pub fn attach_world(&self) -> Result<GameLink, String> {
		let api = self.api.as_ref().ok_or("this host has no client state to attach a world to")?;
		self.client.flow.world_runs_updates.set(true);
		let object_of = |chunk: &str| -> Result<Option<Value>, String> {
			let answer = self._lua.eval(chunk, "=game-objects").map_err(|why| why.to_string())?;
			Ok(answer.into_iter().next().filter(|value| !matches!(value, Value::Nil)))
		};
		let player = object_of("return getSpecificPlayer(0)")?;
		let climate = object_of("return getClimateManager()")?;
		let contextual = match object_of(CONTEXTUAL_ACTION_CHUNK)? {
			Some(Value::Function(function)) => Some(function),
			_ => None,
		};
		let hands = match object_of(HAND_REQUEST_CHUNK)? {
			Some(Value::Function(function)) => Some(function),
			_ => None,
		};
		let weather_period = match object_of(WEATHER_PERIOD_CHUNK)? {
			Some(Value::Function(function)) => Some(function),
			_ => None,
		};
		let parts = LinkParts::new(
			self._lua.clone(),
			self.client.clone(),
			api.host().clone(),
			player,
			climate,
			contextual,
			hands,
			weather_period,
		);
		Ok(GameLink::new(std::rc::Rc::new(parts)))
	}

	/// What the Lua told the model preview element `element` to show; none for an element that is not a preview.
	pub fn model_preview(
		&self,
		element: pz_ui::ElementId,
	) -> Option<pz_lua_classes::support::client::model_preview_state::ModelPreviewState> {
		self.client.model_previews.borrow().get(&element).cloned()
	}

	/// How the subject of a model preview is dressed now: what it wears and the description's look. The description's clothes are the worn list of
	/// its holder character, which exists once the screens dressed it; before that it wears nothing. None when the world cannot be read now.
	pub fn preview_dress(
		&self,
		subject: &PreviewSubject,
	) -> Option<crate::types::character_dress::CharacterDress> {
		let api = self.api.as_ref()?;
		let holder = match subject {
			PreviewSubject::Description => self.client.wardrobe.get(),
			PreviewSubject::Character(Value::Object(object)) => {
				match api.host().target_of(object.bits) {
					Some(Target::Player(character)) => Some(character),
					_ => self.client.wardrobe.get(),
				}
			}
			PreviewSubject::Character(_) => self.client.wardrobe.get(),
		};
		match holder {
			Some(character) => {
				crate::types::character_dress::CharacterDress::of(api.host(), &self.client, character)
			}
			None => Some(crate::types::character_dress::CharacterDress {
				female: self.client.survivor.borrow().female,
				look: self.client.human_look.borrow().clone(),
				worn: Vec::new(),
				held: Vec::new(),
				attached: Vec::new(),
			}),
		}
	}

	/// The body-location groups the Lua built while it loaded: the slots of the clothes, their order and the matrices of
	/// exclusion, hidden models and alternate models (spec render.models.assembly.001 MA3).
	pub fn body_locations(&self) -> &LocationGroups {
		&self.body_locations
	}

	/// The default clothing lists the shipped Lua defines (`DefaultClothing`): the item names of the pants, T-shirt, decal T-shirt and vest,
	/// for each of the hue, texture and tint forms. Missing tables give empty lists (spec data.clothing.outfits.001 O7).
	pub fn default_clothing(&self) -> DefaultClothing {
		let list_of = |garment: &str, form: &str| -> Vec<String> {
			let table = |value: Value| match value {
				Value::Table(table) => Some(table),
				_ => None,
			};
			let names = self
				._lua
				.globals()
				.get_str(DEFAULT_CLOTHING_TABLE)
				.ok()
				.and_then(table)
				.and_then(|all| all.get_str(garment).ok().and_then(table))
				.and_then(|forms| forms.get_str(form).ok().and_then(table));
			let Some(names) = names else {
				return Vec::new();
			};
			(1..)
				.map_while(|position| {
					names.get(&Value::Number(f64::from(position))).ok()?.as_text()
				})
				.collect()
		};
		let garment = |name: &str| GarmentForms {
			hue: list_of(name, "hue"),
			texture: list_of(name, "texture"),
			tint: list_of(name, "tint"),
		};
		DefaultClothing {
			pants: garment("Pants"),
			tshirt: garment("TShirt"),
			tshirt_decal: garment("TShirtDecal"),
			vest: garment("Vest"),
		}
	}

	/// The make-up the shipped Lua defines (`MakeUpDefinitions.makeup`), in the table's order: the names a test switch accepts and the items worn for
	/// them (spec render.models.materials.001 MM20). Empty when the table is missing.
	pub fn make_up_definitions(&self) -> Vec<MakeUpDefinition> {
		read_make_up_definitions(&self._lua)
	}

	/// Runs one frame of the main menu at the time `now_ms` (milliseconds): the interface update, `OnFETick`, the interface frame, `OnRenderTick`
	/// (spec/ui/boot-and-flow.md B7). The time is the caller's: a window client gives its clock, a harness a fixed step.
	pub fn run_menu_frame(
		&self,
		now_ms: f64,
	) -> Result<FrameReport, String> {
		let report = run_menu_frame(&self._lua, &self.client, &self.events, now_ms)
			.map_err(|why| why.to_string())?;
		// the interface emitter's tick follows the Lua's handlers (spec/audio/ui.md UA11)
		if let Some(sound) = self.sound() {
			sound.tick_ui_emitter();
		}
		Ok(report)
	}

	/// Runs one frame of the client on the screen its state machine is on: the main menu, the queue, the loading screen or the game (spec/ui/boot-and-flow.md
	/// B7). The time is the caller's. The report says whether the Lua asked for the process to end or for its world to be made again ([`LuaHost::reset_lua`]).
	pub fn run_frame(
		&self,
		now_ms: f64,
	) -> Result<FrameReport, String> {
		let install = self.restart.as_ref().map(|restart| restart.install.as_path());
		let cx = FlowContext {
			lua: &self._lua,
			client: &self.client,
			events: &self.events,
			api: self.api.as_ref(),
			runner: self.runner.as_ref(),
			install: install.unwrap_or_else(|| Path::new("")),
		};
		let report =
			self.machine.borrow_mut().run_frame(&cx, now_ms).map_err(|why| why.to_string())?;
		// the interface emitter's tick follows the Lua's handlers (spec/audio/ui.md UA11)
		if let Some(sound) = self.sound() {
			sound.tick_ui_emitter();
		}
		Ok(report)
	}

	/// Makes the Lua world again, as the stock does after a game or on `ResetLua` (spec/ui/boot-and-flow.md B14b, B25): the old VM is dropped, a new one boots
	/// the Lua files and fires the boot events for `kind`, and the options, the display size and the sound wiring carry over.
	pub fn reset_lua(
		&mut self,
		kind: StartKind,
	) -> Result<(), String> {
		let restart = self.restart.take().ok_or("this host cannot make its Lua world again")?;
		let mut start = restart.start;
		start.kind = kind;
		// the new Lua world goes on with the draws of the old one: a second game of a process is not the first one's again
		start.random_seed = self.api.as_ref().map_or(start.random_seed, |api| api.host().random_state());
		let options = self.client.options.borrow().store().clone();
		let revision = self.client.options.borrow().revision();
		start.options = options;
		start.cache_dir = self.client.cache_dir.borrow().clone();
		let display = self.client.display_size.get();
		let lock_cursor = self.client.input.lock_cursor.get();
		let wiring = self.sound_wiring.borrow().clone();
		let fresh =
			LuaHost::boot_client(&restart.install, restart.surface_list.as_deref(), &start)?;
		fresh.client.display_size.set(display);
		fresh.client.input.lock_cursor.set(lock_cursor);
		fresh.client.options.borrow_mut().continue_after(revision);
		if let Some((backend, table)) = wiring {
			fresh.use_sound(backend, table);
		}
		*self = fresh;
		Ok(())
	}

	/// Tells the host the size of the display's drawing area: the next frame gives the core's screen that size and fires `OnResolutionChange` when it changed
	/// (spec/ui/scaling.md S1, S2).
	pub fn set_display_size(
		&self,
		width: u32,
		height: u32,
	) {
		self.client.display_size.set(Some((width, height)));
	}

	/// The host's devices: what a window or a script does with the mouse and the keys is put here and read by the next frame.
	pub fn with_input(
		&self,
		change: impl FnOnce(&mut HostInput),
	) {
		change(&mut self.client.input.host.borrow_mut());
	}

	/// Whether an interface element took the last turn of the wheel: the camera of a game under the interface does not zoom by it.
	pub fn wheel_taken(&self) -> bool {
		self.client.input.wheel_taken.get()
	}

	/// Shares the camera the window runs for the played game, or none when it runs none: the Lua's camera functions and the pointer's pick read it.
	pub fn share_camera(
		&self,
		camera: Option<LiveCamera>,
	) {
		self.client.camera.set(camera);
	}

	/// Whether the pointer is over any visible interface element: the screen of the Escape menu is one.
	pub fn pointer_over_interface(&self) -> bool {
		self.client.input.pointer_over_interface.get()
	}

	/// How the window's pointer is treated now: shown, hidden, or captured and drawn by the engine (spec/ui/widgets-java.md V11).
	pub fn pointer_mode(&self) -> PointerMode {
		let input = &self.client.input;
		pz_ui::pointer_mode(input.cursor_visible.get(), input.lock_cursor.get())
	}

	/// Takes the draw list of the last finished frame (spec/ui/drawing.md): what the Lua's draw calls made between `OnPreUIDraw` and `OnPostUIDraw`
	/// turned into. The next call gives an empty list until another frame has run.
	pub fn take_frame(&self) -> UiFrame {
		self.client.finished_frame.borrow_mut().take()
	}

	/// The names of the events fired in this Lua world so far, in order.
	pub fn fired_events(&self) -> Vec<String> {
		self.events.fired_events()
	}

	/// The screen the state machine is on.
	pub fn screen(&self) -> Screen {
		self.machine.borrow().screen()
	}

	/// Waits until every open video has shown the frame its last draw asked for. A program that steps a simulated clock and paints each step calls this
	/// between the frame and the paint, so the picture is the frame of that step; a window client does not.
	pub fn settle_video(&self) {
		self.client.video.borrow().settle_all();
	}

	/// Takes the draw list of the engine's own picture behind the interface (the title screen's background) of the last finished frame.
	pub fn take_background(&self) -> UiFrame {
		self.client.finished_background.borrow_mut().take()
	}

	/// The music reported its `Lightning` marker at `now_ms`: the title screen flashes (spec/audio/ui.md UA6).
	pub fn lightning_marker(
		&self,
		now_ms: f64,
	) {
		self.machine.borrow_mut().lightning_marker(now_ms);
	}

	/// The textures of the install the draw list refers to, for the painter that loads their pictures.
	pub fn textures(&self) -> Arc<InterfaceTextures> {
		self.client.textures.borrow().install_textures()
	}

	/// The errors the Lua callbacks of elements raised so far, as `callback: message` (empty when none).
	pub fn callback_errors(&self) -> Vec<String> {
		self.client.callback_errors.borrow().clone()
	}

	/// The lines the client wrote to its log while the Lua ran, in the order written: refused option values, the Lua's own `log` calls, the events fired by a name no
	/// event has, and the errors of listeners that Lua fired.
	pub fn log_lines(&self) -> Vec<String> {
		let mut lines = self.client.console.borrow().clone();
		lines.extend(self.events.log_lines());
		lines
	}

	/// The options as the Lua has them now: what the options screen changed and the file would hold.
	pub fn options_text(&self) -> String {
		self.client.options.borrow().store().file_text()
	}

	/// The boot report: the files run, the errors counted.
	pub fn report(&self) -> &BootReport {
		&self.report
	}
}

impl Drop for LuaHost {
	fn drop(&mut self) {
		clear_registry_of(&self.events);
		self._lua.close();
	}
}
