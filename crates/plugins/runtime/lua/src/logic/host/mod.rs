//! The part of the Lua API that exists before any world does: what kind of process this is, the holder objects the
//! shipped Lua fetches while it loads, a plain list and vector, and the table copy function. Everything here is
//! installed over the placeholders of the surface list; a method it does not give stays a placeholder.
//!
//! The shipped Lua runs these calls at load time on a dedicated server (spec/lua-api/boot-values.md), so a holder
//! returns the same object every time and a keyed holder one object per key.

mod events;
mod holders;
mod lists;
mod tables;

use std::rc::Rc;

use std::cell::RefCell;

use pz_lua::{ClassDef, Lua, LuaError};

use events::SharedRegistry;
pub use events::{EventError, EventRegistry};
use holders::HolderState;

/// What kind of process the Lua runs in (spec boot-values B1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostRole {
	/// A dedicated server: `isServer()` is true and `isClient()` false.
	DedicatedServer,
}

/// The world-free API of one VM.
pub struct HostApi {
	role: HostRole,
	holders: Rc<HolderState>,
	events: SharedRegistry,
}

impl HostApi {
	/// An API for a process of the given role.
	pub fn new(role: HostRole) -> HostApi {
		HostApi {
			role,
			holders: Rc::new(HolderState::default()),
			events: Rc::new(RefCell::new(None)),
		}
	}

	/// The hand-written classes, to pass to `install_surface_with`.
	pub fn classes(&self) -> Vec<ClassDef> {
		let mut classes = holders::holder_classes(&self.holders);
		classes.extend(lists::list_classes());
		classes.push(events::event_manager_class(&self.events));
		classes
	}

	/// Registers the global functions and the event registry (after the surface list is installed, so they replace
	/// its placeholders).
	pub fn install_globals(
		&self,
		lua: &Lua,
	) -> Result<(), LuaError> {
		*self.events.borrow_mut() = Some(EventRegistry::install(lua)?);
		lua.register_global_function(events::trigger_global(&self.events))?;
		holders::install_role(lua, self.role)?;
		holders::install_holder_getters(lua, &self.holders)?;
		tables::install_copy_table(lua)?;
		tables::install_get_text(lua)
	}
}

impl HostApi {
	/// The event registry, once [`HostApi::install_globals`] has run.
	pub fn event_registry(&self) -> Option<EventRegistry> {
		self.events.borrow().clone()
	}
}
