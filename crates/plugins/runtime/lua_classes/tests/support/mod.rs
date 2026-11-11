//! The fixture of the client class tests: a VM with the sim API over an empty world, and scratch folders for invented installs.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs, install_sim_api};
use pz_lua_classes::support::client::SharedClient;

pub struct Fixture {
	pub lua: Lua,
	pub api: SimApi,
}

pub fn fixture() -> Fixture {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options: OptionBook::default(),
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let api = install_sim_api(&lua, world, inputs).expect("the API installs");
	Fixture {
		lua,
		api,
	}
}

impl Fixture {
	pub fn run(
		&self,
		source: &str,
	) -> Vec<Value> {
		self.lua.eval(source, "=client").unwrap_or_else(|e| panic!("{e}"))
	}

	pub fn number(
		&self,
		source: &str,
	) -> f64 {
		self.run(source).first().and_then(Value::as_number).expect("a number")
	}

	pub fn text(
		&self,
		source: &str,
	) -> String {
		self.run(source).first().and_then(Value::as_text).expect("a text")
	}

	pub fn client(&self) -> &SharedClient {
		self.api.host().client()
	}
}

/// An empty folder of this test process, for an invented install or cache. Every call gets a folder of its own, so tests that run side by side do not
/// remove each other's files.
pub fn scratch(name: &str) -> PathBuf {
	static CALLS: AtomicUsize = AtomicUsize::new(0);
	let call = CALLS.fetch_add(1, Ordering::Relaxed);
	let folder = std::env::temp_dir()
		.join(format!("pz-client-classes-{name}-{}-{call}", std::process::id()));
	let _ = fs::remove_dir_all(&folder);
	fs::create_dir_all(&folder).unwrap();
	folder
}
