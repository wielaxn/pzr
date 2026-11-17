//! The sim API: the hand-written classes and global functions the scenario runner and the shipped Lua call, over the characters, items,
//! clock and sound of the other plugins, ready to install over the placeholders of the surface list.
//!
//! [`SimApi`] holds the description of every class (one file each under `classes/`, listed in [`registry`](crate::registry)) and the
//! global functions, all closures over one [`Host`]. Installing it puts the classes over the placeholders of
//! [`install_surface`](crate::logic::install::install_surface) (a class the list knows keeps a placeholder for every name this API does
//! not implement) or, with no list, installs the classes alone. Either way it runs before the shipped Lua boots, so the boot sees the real
//! classes.
//!
//! Design: the simulation plugins stay free of Lua. The world is lent to the calls as an `Rc<RefCell<World>>` ([`host`](crate::support::host));
//! Lua objects are generation-checked handles ([`target`](crate::support::target)); a stale or foreign handle is a bridge-style Lua error that is
//! also logged ([`resolver`](crate::support::resolver)).

use std::borrow::Cow;
use std::rc::Rc;

use pz_audio::SoundId;
use pz_lua::{ClassDef, Lua, LuaError, MethodDef, Value};

use crate::logic::install::{Installed, install_surface_in, install_surface_with};
use crate::logic::stubs::PlaceholderStyle;
use crate::logic::surface::SurfaceList;
use crate::profile::Profile;
use crate::profile::surface_edit::edit_surface;
use crate::registry::compose;
use crate::support::perk_facts::install_perk_list;
use crate::support::sound::clip_picker;

pub use crate::support::enums::{EnumClass, EnumValue};
pub use crate::support::host::{CellLayout, Host, SharedWorld, SimInputs};
pub use crate::support::options::{OptionBook, OptionKind, OptionSpec, OptionValue};
pub use crate::support::resolver::WorldHandleResolver;
pub use crate::support::sound::{
	BANK_LOADER_FUNCTION, FootstepSet, LoaderRun, Mix, SharedBackend, SoundHost, Voice,
};
pub use crate::support::target::{API_OBJECT_KIND, Target};
pub use crate::support::world_calls::WorldCalls;

/// The classes and global functions of the sim API, ready to install.
pub struct SimApi {
	host: Rc<Host>,
	classes: Vec<ClassDef>,
	functions: Vec<MethodDef>,
	/// The version profile the API is seen under; `None` is the base API (the faithful one).
	profile: Option<Profile>,
}

impl SimApi {
	/// The API over `world`, with the options, professions and cell of `inputs`.
	pub fn new(
		world: SharedWorld,
		inputs: SimInputs,
	) -> SimApi {
		Self::composed(world, inputs, None)
	}

	// pzr:ext D359 the classes and the surface list of another patch's profile over the base, for a mod written for that patch
	/// The API as a mod of another patch sees it: the base classes with `profile` laid over them (an extension, off by default).
	pub fn under_profile(
		world: SharedWorld,
		inputs: SimInputs,
		profile: Profile,
	) -> SimApi {
		Self::composed(world, inputs, Some(profile))
	}

	fn composed(
		world: SharedWorld,
		inputs: SimInputs,
		profile: Option<Profile>,
	) -> SimApi {
		let host = Host::new(world, inputs);
		let set = compose(&host, profile.as_ref());
		SimApi {
			host,
			classes: set.classes,
			functions: set.functions,
			profile,
		}
	}

	/// The classes to install: all of them in debug mode, and without the reflection classes otherwise (the mode is set before the install and never changes).
	// pzr:ext D1061 the classes of the reflection helpers (`Field`, `Method`) exist only in debug mode, as in the stock; ours list the methods the Lua can call, not Java members
	fn classes_in_mode(&self) -> Vec<ClassDef> {
		let debug_mode = self.host.client().debug.mode();
		self.classes
			.iter()
			.filter(|class| debug_mode || !crate::registry::DEBUG_ONLY_CLASSES.contains(&class.name.as_str()))
			.cloned()
			.collect()
	}

	/// The surface list this API installs: the given one, with the profile's changes laid over a copy when there is a profile.
	fn surface_under_profile<'a>(
		&self,
		surface: &'a SurfaceList,
	) -> Cow<'a, SurfaceList> {
		match &self.profile {
			None => Cow::Borrowed(surface),
			Some(profile) => {
				let mut edited = surface.clone();
				edit_surface(&mut edited, profile);
				Cow::Owned(edited)
			}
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

	/// The global functions of this API.
	pub fn functions(&self) -> &[MethodDef] {
		&self.functions
	}

	/// The sound state: give it a backend, a sound table, or run the sound bank loader through it.
	pub fn sound(&self) -> &SoundHost {
		self.host.sound()
	}

	/// Plays an interface sound the engine itself makes (the click that ends the loading screen, the click of the engine's own buttons) on the
	/// interface's emitter. The same path as the Lua's `playUISound`, so the sound is placed and released the same way.
	pub fn play_engine_ui_sound(
		&self,
		name: &str,
	) -> SoundId {
		let mut pick = clip_picker(&self.host);
		self.host.sound().play_ui_sound(name, &mut pick).unwrap_or(SoundId::NONE)
	}

	/// Runs the shipped Lua's sound bank loader (the handler of `OnLoadSoundBanks`) once the Lua is booted. Does
	/// nothing when the loader is not defined.
	pub fn run_sound_bank_loader(
		&self,
		lua: &Lua,
	) -> Result<LoaderRun, LuaError> {
		crate::support::sound::run_sound_bank_loader(&self.host, lua)
	}

	/// Installs the surface list's placeholders with this API's classes over them, the global functions, the enum
	/// members and the stale-handle check.
	pub fn install(
		&self,
		lua: &Lua,
		surface: &SurfaceList,
	) -> Result<Installed, LuaError> {
		lua.set_handle_resolver(Rc::new(WorldHandleResolver::new(self.host.clone())));
		let surface = self.surface_under_profile(surface);
		let installed = install_surface_with(lua, &surface, &self.classes_in_mode())?;
		for function in &self.functions {
			lua.register_global_function(function.clone())?;
		}
		self.install_enum_members(lua)?;
		Ok(installed)
	}

	/// Installs the surface list with this API's classes (except those named in `leave_out`) and `extra` classes over it, the global
	/// functions, the enum members and the stale-handle check; the placeholders behave as `style` says. For a host that has classes of its
	/// own with the same names as some of this API's (the client's lists).
	pub fn install_extended(
		&self,
		lua: &Lua,
		surface: &SurfaceList,
		extra: &[ClassDef],
		leave_out: &[&str],
		style: &PlaceholderStyle,
	) -> Result<Installed, LuaError> {
		lua.set_handle_resolver(Rc::new(WorldHandleResolver::new(self.host.clone())));
		let mut classes: Vec<ClassDef> = self
			.classes_in_mode()
			.into_iter()
			.filter(|c| !leave_out.contains(&c.name.as_str()))
			.collect();
		classes.extend(extra.iter().cloned());
		let surface = self.surface_under_profile(surface);
		let installed = install_surface_in(lua, &surface, &classes, style)?;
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
				// A profile may leave the class out of its build.
				if self.profile.is_some() {
					continue;
				}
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
		install_perk_list(lua, &self.host)?;
		Ok(())
	}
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
