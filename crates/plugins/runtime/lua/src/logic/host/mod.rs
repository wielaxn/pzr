//! The part of the Lua API that exists before any world does: what kind of process this is, the holder objects the
//! shipped Lua fetches while it loads, a plain list and vector, and the table copy function. Everything here is
//! installed over the placeholders of the surface list; a method it does not give stays a placeholder.
//!
//! The shipped Lua runs these calls at load time on a dedicated server (spec/lua-api/boot-values.md), so a holder
//! returns the same object every time and a keyed holder one object per key.

mod events;
mod global_objects;
mod holders;
mod lists;
mod make_up_table;
mod tables;

use std::rc::Rc;

use std::cell::RefCell;

use pz_actors::looks::dressing::location_groups::LocationGroups;
use pz_lua::{ClassDef, Lua, LuaError};

use events::SharedRegistry;
use global_objects::GlobalObjects;
pub use events::{EventError, EventRegistry};
use holders::HolderState;
pub use make_up_table::read_make_up_definitions;
use pz_lua_classes::classes::zombie::characters::attached_items::{
	attached_location, attached_location_group, attached_locations,
};
use pz_lua_classes::classes::zombie::characters::worn_items::{
	body_location, body_location_group, body_locations,
};
use pz_lua_classes::support::attached_book::{AttachedBook, SharedAttachedBook};
use pz_lua_classes::support::host::Host as SimHost;
use pz_lua_classes::support::client::text_functions;
use pz_lua_classes::support::client::{ClientState, SharedClient};
use pz_lua_classes::support::location_book::{LocationBook, SharedLocationBook};

/// What kind of process the Lua runs in (spec boot-values B1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostRole {
	/// A dedicated server: `isServer()` is true and `isClient()` false.
	DedicatedServer,
	/// The window client, not connected to a server: `isClient()` and `isServer()` are both false (spec/ui/core-and-misc-api.md N1; a client
	/// is `isClient()` only while connected to a server).
	Client,
}

/// The world-free API of one VM.
pub struct HostApi {
	role: HostRole,
	holders: Rc<HolderState>,
	global_objects: GlobalObjects,
	events: SharedRegistry,
	body_locations: SharedLocationBook,
	attached_locations: SharedAttachedBook,
	client: SharedClient,
}

impl HostApi {
	/// An API for a process of the given role, with a client state of its own.
	pub fn new(role: HostRole) -> HostApi {
		HostApi::over_client(role, ClientState::shared())
	}

	/// The API of a dedicated server whose lists and texts run over `client`, the state the sim API shares (a server that runs a world).
	pub fn for_server(client: SharedClient) -> HostApi {
		HostApi::over_client(HostRole::DedicatedServer, client)
	}

	/// This API over the location groups of a world's sim API, so the groups the shipped Lua builds are the ones the world's worn and attached
	/// lists follow.
	pub fn over_world_locations(
		mut self,
		world: &SimHost,
	) -> HostApi {
		self.body_locations = world.location_book().clone();
		self.attached_locations = world.attached_book().clone();
		self
	}

	/// The API of a client whose classes (the interface tree, the textures, the core settings) run over `client`.
	pub fn for_client(client: SharedClient) -> HostApi {
		HostApi::over_client(HostRole::Client, client)
	}

	fn over_client(
		role: HostRole,
		client: SharedClient,
	) -> HostApi {
		HostApi {
			role,
			holders: Rc::new(HolderState::default()),
			global_objects: GlobalObjects::default(),
			events: Rc::new(RefCell::new(None)),
			body_locations: LocationBook::shared(),
			attached_locations: AttachedBook::shared(),
			client,
		}
	}

	/// The hand-written classes, to pass to `install_surface_with`.
	pub fn classes(&self) -> Vec<ClassDef> {
		let mut classes = holders::holder_classes(&self.holders);
		classes.extend(self.global_objects.classes(&self.client.lists));
		classes.extend(body_location_classes(&self.body_locations));
		classes.extend(attached_location_classes(&self.attached_locations));
		classes.extend(lists::list_classes(&self.client.lists));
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
		holders::install_role(lua, self.role, &self.client)?;
		holders::install_holder_getters(lua, &self.holders, self.role)?;
		tables::install_copy_table(lua)?;
		for function in text_functions::functions(&self.client) {
			lua.register_global_function(function)?;
		}
		Ok(())
	}
}

/// The classes of the attached-item locations the shipped Lua fills.
fn attached_location_classes(book: &SharedAttachedBook) -> Vec<ClassDef> {
	vec![
		attached_locations::build_over(book),
		attached_location_group::build_over(book),
		attached_location::build_over(book),
	]
}

/// The classes of the body locations the shipped Lua fills.
fn body_location_classes(book: &SharedLocationBook) -> Vec<ClassDef> {
	vec![
		body_locations::build_over(book),
		body_location_group::build_over(book),
		body_location::build_over(book),
	]
}

/// The global functions the host itself provides: the role, the holders, the events and the two small utilities.
const HOST_GLOBAL_FUNCTIONS: [&str; 15] = [
	"isServer",
	"isClient",
	"getDebug",
	"isDebugEnabled",
	"getCore",
	"getTileOverlays",
	"getContainerOverlays",
	"triggerEvent",
	"copyTable",
	"getText",
	"getTextOrNull",
	"getTextMediaEN",
	"getItemText",
	"getRecipeDisplayName",
	"getItemNameFromFullType",
];

impl HostApi {
	/// The names of the global functions the host provides.
	pub fn global_function_names() -> &'static [&'static str] {
		&HOST_GLOBAL_FUNCTIONS
	}

	/// The state of the client's classes (the interface tree), for the code that reads what the Lua built.
	pub fn client(&self) -> &SharedClient {
		&self.client
	}

	/// The body-location groups the Lua built so far (`Human` once the shared Lua has run).
	pub fn body_locations(&self) -> LocationGroups {
		self.body_locations.borrow().groups.clone()
	}

	/// The event registry, once [`HostApi::install_globals`] has run.
	pub fn event_registry(&self) -> Option<EventRegistry> {
		self.events.borrow().clone()
	}
}
