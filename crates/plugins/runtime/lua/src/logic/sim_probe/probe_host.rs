//! One booted VM over a fresh world, and the run of a probe on it.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_items::environment::ItemEnvironment;
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, OptionValue, SimApi, SimInputs};
use pz_lua_classes::support::client::definition_book::DefinitionBook;
use pz_lua_classes::support::client::text_book::TextBook;

use crate::logic::boot::{
	BootReport, StartOptions, boot_dedicated_server_requirable_client_then, start_dedicated_server,
};
use crate::logic::host::HostApi;
use crate::logic::stubs::PlaceholderStyle;
use crate::logic::surface::SurfaceList;

/// The measured option tables the option objects are made from, compiled in like the other tables.
const SANDBOX_OPTION_TABLE: &str =
	include_str!("../../../../../../../spec/data/sandbox-options.tsv");
const SERVER_OPTION_TABLE: &str = include_str!("../../../../../../../spec/data/server-options.tsv");

/// The seed of the world's own random stream. A probe compares what random draws look like, never their sequence, so any seed does.
const WORLD_SEED: u64 = 1;
/// The language of the texts the items' names are made from (the oracle runs in English).
const LANGUAGE: &str = "EN";
/// Where the script player stands: the square the stock's protocol bot was put on.
const PLAYER_POSITION: (i32, i32) = (10776, 9764);
/// The VM's own class test.
const INSTANCEOF: &str = "instanceof";
/// The classes the sim API leaves to the host API: its generic lists are the client state's own.
const HOST_OWN_CLASSES: &[&str] = &["ArrayList"];

/// What a probe run produced.
pub struct ProbeRun {
	/// The lines the driver and the probe emitted: `{"kind":"start"}`, one line per observation, `{"kind":"end"}` or `{"kind":"error",...}`.
	pub lines: Vec<String>,
	/// The messages of the bridge's log (calls it rejected, engine failures it swallowed) and the lines the engine wrote to its console.
	pub log: Vec<String>,
}

/// A VM that has the sim API, the host API of a dedicated server and the shipped Lua of an install.
pub struct ProbeHost {
	lua: Lua,
	report: BootReport,
	log: Rc<RefCell<Vec<String>>>,
	api: SimApi,
}

impl ProbeHost {
	/// Makes the world from the install's item scripts, installs the API over the placeholders of `surface` and boots the shipped Lua.
	pub fn boot(
		install: &Path,
		surface: &SurfaceList,
	) -> Result<ProbeHost, String> {
		ProbeHost::boot_in(install, surface, false)
	}

	/// As [`ProbeHost::boot`], with the names the API does not implement answering with the neutral value of their type and being counted
	/// ([`ProbeHost::missing_names_called`]) instead of failing: a probe then runs on and says which names it needed.
	pub fn boot_noting_missing(
		install: &Path,
		surface: &SurfaceList,
	) -> Result<ProbeHost, String> {
		ProbeHost::boot_in(install, surface, true)
	}

	fn boot_in(
		install: &Path,
		surface: &SurfaceList,
		noting_missing: bool,
	) -> Result<ProbeHost, String> {
		let items = Arc::new(ItemEnvironment::load_install(install)?);
		let api = sim_api_over(&items)?;
		let client = api.host().client().clone();
		client.texts.replace(TextBook::read_install(install, LANGUAGE));
		// The trait and profession definitions come from the install's files, as the client reads them: a probe asks `hasTrait` of the traits the
		// definitions name (`CharacterTrait.DEXTROUS`).
		let (definitions, _) = DefinitionBook::read_install(install, &client.texts.borrow())?;
		client.definitions.replace(definitions);
		client.items.borrow_mut().use_catalog(items.catalog.clone());
		client.install.replace(Some(install.to_path_buf()));
		let host = HostApi::for_server(client).over_world_locations(api.host());
		let lua = Lua::new(LuaOptions::default()).map_err(|e| e.to_string())?;
		let log = Rc::new(RefCell::new(Vec::new()));
		let sink = log.clone();
		lua.set_logger(move |entry| sink.borrow_mut().push(entry.message.clone()));
		let instanceof = lua.globals().get_str(INSTANCEOF).map_err(|e| e.to_string())?;
		let style = if noting_missing {
			PlaceholderStyle::NotYet(api.host().client().not_yet.clone())
		} else {
			PlaceholderStyle::Failing
		};
		api.install_extended(&lua, surface, &host.classes(), HOST_OWN_CLASSES, &style)
		.map_err(|e| e.to_string())?;
		// The surface list put a placeholder over `instanceof`; the probes need the VM's own, which knows the classes' parents.
		lua.globals().set_str(INSTANCEOF, &instanceof).map_err(|e| e.to_string())?;
		host.install_globals(&lua).map_err(|e| e.to_string())?;
		let events = host.event_registry().ok_or("the host API is not installed")?;
		let report = boot_dedicated_server_requirable_client_then(&lua, install, |lua, report| {
			start_dedicated_server(lua, install, surface, &events, &StartOptions::default(), report)
		})
		.map_err(|e| e.to_string())?;
		Ok(ProbeHost {
			lua,
			report,
			log,
			api,
		})
	}

	/// Sets a sandbox option to a number before a probe runs (`StartYear` 3 for the dates of the creation functions).
	pub fn set_sandbox_number(
		&self,
		name: &str,
		value: f64,
	) -> Result<(), String> {
		let mut options = self.api.host().options_mut();
		let at = options.sandbox.find(name).ok_or(format!("no sandbox option {name}"))?;
		options.sandbox.set_value(at, OptionValue::Number(value));
		Ok(())
	}

	/// The names the API does not implement that the probe called, and how often (empty unless booted with [`ProbeHost::boot_noting_missing`]).
	pub fn missing_names_called(&self) -> std::collections::BTreeMap<String, usize> {
		self.api.host().client().not_yet.calls()
	}

	/// How many male forenames, female forenames and surnames the shipped Lua registered at boot.
	pub fn survivor_name_counts(&self) -> (usize, usize, usize) {
		let host = self.api.host();
		let names = host.survivor_names();
		(names.male_count(), names.female_count(), names.surname_count())
	}

	/// What the boot of the shipped Lua reported.
	pub fn boot_report(&self) -> &BootReport {
		&self.report
	}

	/// Runs `probe_source` under `driver_source` and returns the lines it emitted and the bridge's log.
	pub fn run(
		&self,
		driver_source: &str,
		probe_source: &str,
	) -> Result<ProbeRun, String> {
		let lines = Rc::new(RefCell::new(Vec::<String>::new()));
		let sink = lines.clone();
		let emit = self.lua.create_function(move |_, args| {
			if let Some(text) = args.first().and_then(Value::as_text) {
				sink.borrow_mut().push(text);
			}
			Ok(Vec::new())
		});
		let driver = self.lua.load(driver_source, "=driver").map_err(|e| e.to_string())?;
		driver
			.call(&[
				Value::text(probe_source),
				Value::Number(f64::from(PLAYER_POSITION.0)),
				Value::Number(f64::from(PLAYER_POSITION.1)),
				Value::Function(emit),
			])
			.map_err(|e| e.to_string())?;
		let mut log = self.log.take();
		log.extend(self.api.host().client().console.take());
		Ok(ProbeRun {
			lines: lines.take(),
			log,
		})
	}
}

/// The sim API over a world that makes its items from `items`.
fn sim_api_over(items: &Arc<ItemEnvironment>) -> Result<SimApi, String> {
	let options = OptionBook::from_tables(SANDBOX_OPTION_TABLE, SERVER_OPTION_TABLE)?;
	let setup = HostSetup {
		item_data: Some(items.clone()),
		..HostSetup::default()
	};
	let world = Rc::new(RefCell::new(CharacterHost::new(WORLD_SEED, setup)));
	let from = (PLAYER_POSITION.0 + ROOM_DISTANCE, PLAYER_POSITION.1 + ROOM_DISTANCE);
	let inputs = SimInputs {
		options,
		professions: Vec::new(),
		cell: CellLayout {
			room_from: from,
			room_to: (from.0 + ROOM_SIZE - 1, from.1 + ROOM_SIZE - 1),
		},
	};
	Ok(SimApi::new(world, inputs))
}

/// How far from the player the stub cell puts its room, and how large the room is.
const ROOM_DISTANCE: i32 = 5;
const ROOM_SIZE: i32 = 3;
