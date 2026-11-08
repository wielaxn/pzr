//! The engine side of the Lua classes and functions the sim scenario runner calls, backed by `pz-sim`.
//!
//! [`SimApi`] holds the description of every class (characters, containers, items, fluids, the clock, the option
//! objects, the combat configuration and the stand-ins around them) and the global functions, all closures over one
//! [`Host`]. Installing it puts the classes over the placeholders of [`install_surface`](crate::install_surface) (a
//! class the list knows keeps a placeholder for every name this API does not implement) or, with no list, installs
//! the classes alone. Either way it runs before the shipped Lua boots, so the boot sees the real classes.
//!
//! Design: `pz-sim` stays free of Lua. The world is lent to the calls as an `Rc<RefCell<World>>` ([`host`]); Lua
//! objects are generation-checked handles ([`target`]); a stale or foreign handle is a bridge-style Lua error that is
//! also logged ([`resolver`]).

mod builder;
mod classes;
mod enums;
mod host;
mod options;
mod resolver;
mod sound;
mod target;
mod world_calls;

use std::rc::Rc;

use pz_lua::{ClassDef, Lua, LuaError, MethodDef, Value};

use crate::logic::install::{Installed, install_surface_with};
use crate::logic::surface::SurfaceList;

pub use enums::{EnumClass, EnumValue};
pub use host::{CellLayout, Host, Profession, SharedWorld, SimInputs};
pub use options::{OptionBook, OptionKind, OptionSpec, OptionValue};
pub use resolver::WorldHandleResolver;
pub use sound::{
	BANK_LOADER_FUNCTION, FootstepSet, LoaderRun, Mix, SharedBackend, SoundHost, Voice,
};
pub use target::{API_OBJECT_KIND, Target};
pub use world_calls::WorldCalls;

/// The classes and global functions of the sim API, ready to install.
pub struct SimApi {
	host: Rc<Host>,
	classes: Vec<ClassDef>,
	functions: Vec<MethodDef>,
}

impl SimApi {
	/// The API over `world`, with the options, professions and cell of `inputs`.
	pub fn new(
		world: SharedWorld,
		inputs: SimInputs,
	) -> SimApi {
		let host = Host::new(world, inputs);
		let mut classes = Vec::new();
		classes.extend(classes::character::classes(&host));
		classes.extend(classes::inventory::classes(&host));
		classes.extend(classes::item::classes(&host));
		classes.extend(classes::fluids::classes(&host));
		classes.extend(classes::time::classes(&host));
		classes.extend(classes::options::classes(&host));
		classes.extend(classes::combat::classes(&host));
		classes.extend(classes::scene::classes(&host));
		classes.extend(enum_classes(&host));
		classes.extend(sound::classes(&host));
		sound::add_character_emitters(&host, &mut classes);
		let mut functions = classes::globals::functions(&host);
		functions.extend(sound::functions(&host));
		SimApi {
			host,
			classes,
			functions,
		}
	}

	/// The host the classes run against.
	pub fn host(&self) -> &Rc<Host> {
		&self.host
	}

	/// The hand-written classes (the signatures the harnesses compare with the oracle's).
	pub fn classes(&self) -> &[ClassDef] {
		&self.classes
	}

	/// The sound state: give it a backend, a sound table, or run the sound bank loader through it.
	pub fn sound(&self) -> &SoundHost {
		self.host.sound()
	}

	/// Runs the shipped Lua's sound bank loader (the handler of `OnLoadSoundBanks`) once the Lua is booted. Does
	/// nothing when the loader is not defined.
	pub fn run_sound_bank_loader(
		&self,
		lua: &Lua,
	) -> Result<LoaderRun, LuaError> {
		sound::run_sound_bank_loader(&self.host, lua)
	}

	/// Installs the surface list's placeholders with this API's classes over them, the global functions, the enum
	/// members and the stale-handle check.
	pub fn install(
		&self,
		lua: &Lua,
		surface: &SurfaceList,
	) -> Result<Installed, LuaError> {
		lua.set_handle_resolver(Rc::new(WorldHandleResolver::new(self.host.clone())));
		let installed = install_surface_with(lua, surface, &self.classes)?;
		for function in &self.functions {
			lua.register_global_function(function.clone())?;
		}
		self.install_enum_members(lua)?;
		Ok(installed)
	}

	/// `CharacterStat.HUNGER` and the other members: objects in the class table.
	fn install_enum_members(
		&self,
		lua: &Lua,
	) -> Result<(), LuaError> {
		for class in EnumClass::ALL {
			let Value::Table(table) = lua.globals().get_str(class.table_name())? else {
				return Err(LuaError::host(format!("no class table {}", class.table_name())));
			};
			for (ordinal, member) in class.member_names().iter().enumerate() {
				let value = EnumValue {
					class,
					ordinal: ordinal as u16,
				};
				let bits = self.host.bits_of(Target::Enum(value));
				table.set_str(member, &lua.make_object(bits, class.class_name())?)?;
			}
		}
		Ok(())
	}
}

/// The classes of the enum-like values (`CharacterStat`, `Perk`, ...) and the table `Perks` that holds the members of
/// `Perk`. A member prints as its name.
fn enum_classes(host: &Rc<Host>) -> Vec<ClassDef> {
	let mut defs = Vec::new();
	for class in EnumClass::ALL {
		let long_name = format!("zombie.enums.{}", class.class_name());
		let def = builder::ClassBuilder::new(host, class.class_name(), &long_name)
			.describe(|_, target| match target {
				Target::Enum(value) => value.name(),
				_ => String::new(),
			})
			.build();
		defs.push(def);
	}
	defs.push(ClassDef::new(
		EnumClass::Perk.table_name(),
		"zombie.characters.skills.PerkFactory$Perks",
	));
	defs
}

/// Installs the sim API alone, without the surface list: the classes and global functions, nothing else. For a host
/// that has no list (tests, tools); with a list, use [`SimApi::install`] so the names this API does not implement keep
/// their placeholders.
pub fn install_sim_api(
	lua: &Lua,
	world: SharedWorld,
	inputs: SimInputs,
) -> Result<SimApi, LuaError> {
	let api = SimApi::new(world, inputs);
	api.install(lua, &SurfaceList::default())?;
	Ok(api)
}
