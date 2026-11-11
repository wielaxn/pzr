//! Boots the shipped Lua of the install on the calling thread and hands its event registry to the Lua plugin.
//!
//! The VM belongs to the thread that made it, so the [`LuaHost`] must live as long as the loop that ticks the app, on the same thread.

use std::path::Path;

use crate::ecs::lua_thread::{clear_registry, install_registry};
use crate::logic::boot::{
	BootReport, ClientStart, StartOptions, boot_client_then, boot_dedicated_server_then,
	start_client, start_dedicated_server,
};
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
use pz_core::local_config::repo_root;
use pz_items::environment::ItemEnvironment;
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs};
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::client::definition_book::DefinitionBook;
use pz_lua_classes::support::client::font_book::FontBook;
use pz_lua_classes::support::client::holder_functions::install_holder_functions;
use pz_lua_classes::support::client::options_state::OptionsState;
use pz_lua_classes::support::client::text_book::TextBook;
use pz_ui::logic::fonts::font_size_level;
use pz_ui::{HostInput, PointerMode, UiFrame};

/// The list of the Lua-visible API, written by `tools/gen_lua_api` and never committed.
pub const DEFAULT_SURFACE_LIST: &str = ".local/lua-api/surface.txt";

/// The classes of the sim API that the client leaves out: its generic lists are its own.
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

/// The folder of the specification tables the option objects are made from.
const OPTION_TABLES_FOLDER: &str = "spec/data";

/// The sim API over an empty world: the option objects, the sound state, the clock and the enum classes that the client's Lua reads before a
/// game exists. The world is filled when a game starts.
fn client_sim_api(items: &Arc<ItemEnvironment>) -> Result<SimApi, String> {
	let table = |name: &str| {
		let path = repo_root().join(OPTION_TABLES_FOLDER).join(name);
		std::fs::read_to_string(&path)
			.map_err(|why| format!("cannot read {}: {why}", path.display()))
	};
	let options =
		OptionBook::from_tables(&table("sandbox-options.tsv")?, &table("server-options.tsv")?)?;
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
	Ok(SimApi::new(world, inputs))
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

/// A booted VM. Dropping it removes the registry from the thread.
pub struct LuaHost {
	_lua: Lua,
	report: BootReport,
	body_locations: LocationGroups,
	client: SharedClient,
	events: EventRegistry,
	installed: Installed,
	implemented: ImplementedApi,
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
		install_registry(events.clone());
		Ok(LuaHost {
			_lua: lua,
			report,
			body_locations: host.body_locations(),
			client: host.client().clone(),
			events,
			installed,
			implemented: ImplementedApi::default(),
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
		let api = client_sim_api(&items)?;
		let host = HostApi::for_client(api.host().client().clone());
		let client = host.client();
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
		));
		client.textures.borrow_mut().use_install(textures);
		client.items.borrow_mut().use_catalog(items.catalog.clone());
		let definitions = DefinitionBook::read_install(install, &client.texts.borrow())?;
		client.definitions.replace(definitions);
		client.cache_dir.replace(start.cache_dir.clone());
		client.install.replace(Some(install.to_path_buf()));
		let not_yet = host.client().not_yet.clone();
		let style = PlaceholderStyle::NotYet(not_yet.clone());
		let implemented = ImplementedApi::of(&api, &host);
		let installed = api
			.install_extended(&lua, &surface, &host.classes(), CLIENT_OWN_CLASSES, &style)
			.map_err(|why| why.to_string())?;
		host.install_globals(&lua).map_err(|why| why.to_string())?;
		install_holder_functions(&lua).map_err(|why| why.to_string())?;
		remove_server_only_events(&lua)?;
		let events = host.event_registry().ok_or("the host API is not installed")?;
		let mut report = boot_client_then(&lua, install, |lua, report| {
			start_client(lua, &events, start, host.client(), report)
		})
		.map_err(|why| why.to_string())?;
		report.not_yet_calls = not_yet.calls();
		report.not_yet_first_context = not_yet.first_contexts();
		install_registry(events.clone());
		Ok(LuaHost {
			_lua: lua,
			report,
			body_locations: host.body_locations(),
			client: host.client().clone(),
			events,
			installed,
			implemented,
		})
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

	/// The body-location groups the shipped Lua built while it loaded: the slots of the clothes, their order and the matrices of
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
		run_menu_frame(&self._lua, &self.client, &self.events, now_ms)
			.map_err(|why| why.to_string())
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
		clear_registry();
	}
}
