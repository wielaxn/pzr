//! The global object systems the shipped farming, campfire, trap, rain-barrel and feeding-trough Lua register: a registry of systems for the server's side and one
//! for the client's, each system with a name, a mod data table and the list of its objects (spec/sim/live-start.md LS35 G5). A game starts with no objects;
//! the Lua makes them with `newObject`.

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{
	Call, ClassDef, Exception, HOST_OBJECT_KIND, HandleBits, MethodDef, Overload, ParamType,
	Return, Table, Value,
};
use pz_lua_classes::support::client::object_store::ObjectStore;

/// The squares along one side of a chunk (spec/protocol/sync-world-objects.md O30: a square's code in a chunk is x + y * 8 + z * 64).
const CHUNK_SIDE: i64 = 8;
// pzr:dev D461 a system that loaded no saved objects reports the world version a new world is written with (251, spec/save/layout.md L5), and the squares adjacent to a place are the ones within one step on its level: neither rule is measured
const NEW_WORLD_VERSION: i64 = 251;
const LIST_CLASS: &str = "ArrayList";

/// Which of the two sides a registry serves, with the names its classes go by.
#[derive(Clone, Copy)]
pub(super) struct Side {
	registry: &'static str,
	system_class: &'static str,
	system_long_name: &'static str,
	object_class: &'static str,
	object_long_name: &'static str,
	/// Whether the side knows the world version the systems were loaded at (only the server loads them).
	loads_systems: bool,
}

pub(super) const SERVER_SIDE: Side = Side {
	registry: "SGlobalObjects",
	system_class: "zombie.globalObjects.SGlobalObjectSystem",
	system_long_name: "zombie.globalObjects.SGlobalObjectSystem",
	object_class: "zombie.globalObjects.SGlobalObject",
	object_long_name: "zombie.globalObjects.SGlobalObject",
	loads_systems: true,
};

pub(super) const CLIENT_SIDE: Side = Side {
	registry: "CGlobalObjects",
	system_class: "CGlobalObjectSystem",
	system_long_name: "zombie.globalObjects.CGlobalObjectSystem",
	object_class: "CGlobalObject",
	object_long_name: "zombie.globalObjects.CGlobalObject",
	loads_systems: false,
};

// pzr:dev D460 the objects of a global object system live in memory for the run: nothing saves, loads or sends them, and the key lists the systems set for saving and sending are taken and ignored
struct GlobalObject {
	system: usize,
	x: i64,
	y: i64,
	z: i64,
	mod_data: Option<Table>,
}

struct System {
	name: String,
	mod_data: Option<Table>,
	/// Handles of the system's objects (places in the registry's object list), in the order they were made.
	objects: Vec<usize>,
}

/// One side's systems and objects. An object removed from its system keeps its place in `objects` so that the handles of the others stay valid.
#[derive(Default)]
pub(super) struct Registry {
	systems: RefCell<Vec<System>>,
	objects: RefCell<Vec<GlobalObject>>,
}

type SharedRegistry = Rc<Registry>;
type Lists = Rc<ObjectStore<Vec<Value>>>;

impl Registry {
	/// The place of the system called `name`, made when it is new.
	fn register(
		&self,
		name: &str,
	) -> usize {
		let mut systems = self.systems.borrow_mut();
		systems.iter().position(|system| system.name == name).unwrap_or_else(|| {
			systems.push(System {
				name: name.to_string(),
				mod_data: None,
				objects: Vec::new(),
			});
			systems.len() - 1
		})
	}

	fn system_count(&self) -> usize {
		self.systems.borrow().len()
	}

	fn find_system(
		&self,
		name: &str,
	) -> Option<usize> {
		self.systems.borrow().iter().position(|system| system.name == name)
	}

	fn system_name(
		&self,
		system: usize,
	) -> String {
		self.systems.borrow()[system].name.clone()
	}

	fn object_count(
		&self,
		system: usize,
	) -> usize {
		self.systems.borrow()[system].objects.len()
	}

	fn object_by_index(
		&self,
		system: usize,
		index: i64,
	) -> Option<usize> {
		let at = usize::try_from(index).ok()?;
		self.systems.borrow()[system].objects.get(at).copied()
	}

	/// The objects of the system that stand at a square `keep` accepts, in the order they were made.
	fn objects_where(
		&self,
		system: usize,
		keep: impl Fn(&GlobalObject) -> bool,
	) -> Vec<usize> {
		let objects = self.objects.borrow();
		self.systems.borrow()[system]
			.objects
			.iter()
			.copied()
			.filter(|handle| keep(&objects[*handle]))
			.collect()
	}

	fn object_at(
		&self,
		system: usize,
		x: i64,
		y: i64,
		z: i64,
	) -> Option<usize> {
		self.objects_where(system, |o| (o.x, o.y, o.z) == (x, y, z)).first().copied()
	}

	fn make_object(
		&self,
		system: usize,
		x: i64,
		y: i64,
		z: i64,
	) -> usize {
		let mut objects = self.objects.borrow_mut();
		objects.push(GlobalObject {
			system,
			x,
			y,
			z,
			mod_data: None,
		});
		let handle = objects.len() - 1;
		self.systems.borrow_mut()[system].objects.push(handle);
		handle
	}

	fn remove_object(
		&self,
		handle: usize,
	) {
		let system = self.objects.borrow()[handle].system;
		self.systems.borrow_mut()[system].objects.retain(|other| *other != handle);
	}
}

fn handle_of(call: &Call<'_>) -> Result<usize, Exception> {
	call.this
		.map(|bits| bits.raw as usize)
		.ok_or_else(|| Exception("the object is not one this API made".to_string()))
}

fn host_object(
	handle: usize,
	class: &str,
) -> Return {
	Return::Object {
		bits: HandleBits {
			raw: handle as u64,
			kind: HOST_OBJECT_KIND,
		},
		class: class.to_string(),
	}
}

fn optional_object(
	handle: Option<usize>,
	class: &str,
) -> Return {
	handle.map_or(Return::Null, |handle| host_object(handle, class))
}

fn text_argument(call: &Call<'_>) -> Result<String, Exception> {
	call.text(0)
		.map(str::to_string)
		.ok_or_else(|| Exception("a text argument is missing".to_string()))
}

/// The table an object keeps its saved data in: made at the first ask, the same one every time.
fn table_in(
	slot: &mut Option<Table>,
	call: &Call<'_>,
) -> Return {
	let table = slot.get_or_insert_with(|| call.lua.create_table()).clone();
	Return::Value(Value::Table(table))
}

/// The registry class (`SGlobalObjects`, `CGlobalObjects`), the system class and the object class of one side.
pub(super) fn side_classes(
	side: Side,
	registry: &SharedRegistry,
	lists: &Lists,
) -> Vec<ClassDef> {
	vec![
		registry_class(side, registry),
		system_class(side, registry, lists),
		object_class(side, registry),
	]
}

fn registry_class(
	side: Side,
	registry: &SharedRegistry,
) -> ClassDef {
	let mut class = ClassDef::new(side.registry, side.registry);
	let system_class = side.system_class;
	let this = registry.clone();
	class.statics.push(MethodDef::single(
		"registerSystem",
		Overload::new(&[ParamType::Text], system_class, move |call| {
			Ok(host_object(this.register(&text_argument(call)?), system_class))
		}),
	));
	let this = registry.clone();
	class.statics.push(MethodDef::single(
		"getSystemCount",
		Overload::new(&[], "int", move |_| Ok(Return::Int(this.system_count() as i64))),
	));
	let this = registry.clone();
	class.statics.push(MethodDef::single(
		"getSystemByIndex",
		Overload::new(&[ParamType::Int], system_class, move |call| {
			let at = usize::try_from(call.int(0)).ok().filter(|at| *at < this.system_count());
			Ok(optional_object(at, system_class))
		}),
	));
	let this = registry.clone();
	class.statics.push(MethodDef::single(
		"getSystemByName",
		Overload::new(&[ParamType::Text], system_class, move |call| {
			Ok(optional_object(this.find_system(&text_argument(call)?), system_class))
		}),
	));
	class
}

fn system_class(
	side: Side,
	registry: &SharedRegistry,
	lists: &Lists,
) -> ClassDef {
	let mut class = ClassDef::new(side.system_class, side.system_long_name);
	add_system_identity(&mut class, side, registry);
	add_system_lookups(&mut class, side, registry);
	add_system_lists(&mut class, side, registry, lists);
	add_system_key_settings(&mut class, side);
	class
}

/// `getName`, `getModData` and `loadedWorldVersion`.
fn add_system_identity(
	class: &mut ClassDef,
	side: Side,
	registry: &SharedRegistry,
) {
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"getName",
		Overload::new(&[], "String", move |call| {
			Ok(Return::Text(this.system_name(handle_of(call)?)))
		}),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"getModData",
		Overload::new(&[], "KahluaTable", move |call| {
			let handle = handle_of(call)?;
			Ok(table_in(&mut this.systems.borrow_mut()[handle].mod_data, call))
		}),
	));
	if side.loads_systems {
		class.methods.push(MethodDef::single(
			"loadedWorldVersion",
			Overload::new(&[], "int", |_| Ok(Return::Int(NEW_WORLD_VERSION))),
		));
	}
}

/// `getObjectCount`, `getObjectByIndex`, `getObjectAt`, `newObject` and `removeObject`.
fn add_system_lookups(
	class: &mut ClassDef,
	side: Side,
	registry: &SharedRegistry,
) {
	let object_class = side.object_class;
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"getObjectCount",
		Overload::new(&[], "int", move |call| {
			Ok(Return::Int(this.object_count(handle_of(call)?) as i64))
		}),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"getObjectByIndex",
		Overload::new(&[ParamType::Int], object_class, move |call| {
			Ok(optional_object(this.object_by_index(handle_of(call)?, call.int(0)), object_class))
		}),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"getObjectAt",
		Overload::new(
			&[ParamType::Int, ParamType::Int, ParamType::Int],
			object_class,
			move |call| {
				let found = this.object_at(handle_of(call)?, call.int(0), call.int(1), call.int(2));
				Ok(optional_object(found, object_class))
			},
		),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"newObject",
		Overload::new(
			&[ParamType::Int, ParamType::Int, ParamType::Int],
			object_class,
			move |call| {
				let made =
					this.make_object(handle_of(call)?, call.int(0), call.int(1), call.int(2));
				Ok(host_object(made, object_class))
			},
		),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"removeObject",
		Overload::new(&[ParamType::Class(object_class.to_string())], "void", move |call| {
			let Some(Value::Object(object)) = argument_value(call, 0) else {
				return Err(Exception("no object to remove".to_string()));
			};
			this.remove_object(object.bits.raw as usize);
			Ok(Return::Void)
		}),
	));
}

fn argument_value(
	call: &Call<'_>,
	index: usize,
) -> Option<Value> {
	match call.args.get(index) {
		Some(pz_lua::Arg::Value(value)) => Some(value.clone()),
		_ => None,
	}
}

/// `getObjectsInChunk`, `hasObjectsInChunk`, `getObjectsAdjacentTo`, `allocList` and `finishedWithList`: lists of the system's objects.
fn add_system_lists(
	class: &mut ClassDef,
	side: Side,
	registry: &SharedRegistry,
	lists: &Lists,
) {
	let object_class = side.object_class;
	let (this, made) = (registry.clone(), lists.clone());
	class.methods.push(MethodDef::single(
		"getObjectsInChunk",
		Overload::new(&[ParamType::Int, ParamType::Int], "ArrayList", move |call| {
			let (chunk_x, chunk_y) = (call.int(0), call.int(1));
			let found = this.objects_where(handle_of(call)?, |o| {
				(o.x.div_euclid(CHUNK_SIDE), o.y.div_euclid(CHUNK_SIDE)) == (chunk_x, chunk_y)
			});
			list_of(call, &made, &found, object_class)
		}),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"hasObjectsInChunk",
		Overload::new(&[ParamType::Int, ParamType::Int], "boolean", move |call| {
			let (chunk_x, chunk_y) = (call.int(0), call.int(1));
			let found = this.objects_where(handle_of(call)?, |o| {
				(o.x.div_euclid(CHUNK_SIDE), o.y.div_euclid(CHUNK_SIDE)) == (chunk_x, chunk_y)
			});
			Ok(Return::Bool(!found.is_empty()))
		}),
	));
	let (this, made) = (registry.clone(), lists.clone());
	class.methods.push(MethodDef::single(
		"getObjectsAdjacentTo",
		Overload::new(
			&[ParamType::Int, ParamType::Int, ParamType::Int],
			"ArrayList",
			move |call| {
				let (x, y, z) = (call.int(0), call.int(1), call.int(2));
				let found = this.objects_where(handle_of(call)?, |o| {
					o.z == z && (o.x - x).abs() <= 1 && (o.y - y).abs() <= 1
				});
				list_of(call, &made, &found, object_class)
			},
		),
	));
	let made = lists.clone();
	class.methods.push(MethodDef::single(
		"allocList",
		Overload::new(&[], "ArrayList", move |_| Ok(made.make(LIST_CLASS, Vec::new()))),
	));
	class.methods.push(MethodDef::single(
		"finishedWithList",
		Overload::new(&[ParamType::Object], "void", |_| Ok(Return::Void)),
	));
}

/// A list holding the objects at `handles`.
fn list_of(
	call: &Call<'_>,
	lists: &Lists,
	handles: &[usize],
	object_class: &str,
) -> Result<Return, Exception> {
	let values = handles
		.iter()
		.map(|handle| {
			call.lua
				.make_object(
					HandleBits {
						raw: *handle as u64,
						kind: HOST_OBJECT_KIND,
					},
					object_class,
				)
				.map_err(|why| Exception(why.to_string()))
		})
		.collect::<Result<Vec<Value>, Exception>>()?;
	Ok(lists.make(LIST_CLASS, values))
}

/// `setModDataKeys`, `setObjectModDataKeys` and `setObjectSyncKeys` (the server's): they name the fields the save and the network keep; they take the list and keep nothing.
fn add_system_key_settings(
	class: &mut ClassDef,
	side: Side,
) {
	if !side.loads_systems {
		return;
	}
	for name in ["setModDataKeys", "setObjectModDataKeys", "setObjectSyncKeys"] {
		class.methods.push(MethodDef::single(
			name,
			Overload::new(&[ParamType::Object], "void", |_| Ok(Return::Void)),
		));
	}
}

fn object_class(
	side: Side,
	registry: &SharedRegistry,
) -> ClassDef {
	let mut class = ClassDef::new(side.object_class, side.object_long_name);
	for (name, pick) in [
		("getX", (|o: &GlobalObject| o.x) as fn(&GlobalObject) -> i64),
		("getY", |o| o.y),
		("getZ", |o| o.z),
	] {
		let this = registry.clone();
		class.methods.push(MethodDef::single(
			name,
			Overload::new(&[], "int", move |call| {
				Ok(Return::Int(pick(&this.objects.borrow()[handle_of(call)?])))
			}),
		));
	}
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"setLocation",
		Overload::new(&[ParamType::Int, ParamType::Int, ParamType::Int], "void", move |call| {
			let mut objects = this.objects.borrow_mut();
			let object = &mut objects[handle_of(call)?];
			(object.x, object.y, object.z) = (call.int(0), call.int(1), call.int(2));
			Ok(Return::Void)
		}),
	));
	let this = registry.clone();
	class.methods.push(MethodDef::single(
		"getModData",
		Overload::new(&[], "KahluaTable", move |call| {
			let handle = handle_of(call)?;
			Ok(table_in(&mut this.objects.borrow_mut()[handle].mod_data, call))
		}),
	));
	let (this, system_class) = (registry.clone(), side.system_class);
	class.methods.push(MethodDef::single(
		"getSystem",
		Overload::new(&[], system_class, move |call| {
			let system = this.objects.borrow()[handle_of(call)?].system;
			Ok(host_object(system, system_class))
		}),
	));
	class
}

/// Both sides' registries.
#[derive(Default)]
pub(super) struct GlobalObjects {
	pub(super) server: SharedRegistry,
	pub(super) client: SharedRegistry,
}

impl GlobalObjects {
	pub(super) fn classes(
		&self,
		lists: &Lists,
	) -> Vec<ClassDef> {
		let mut classes = side_classes(SERVER_SIDE, &self.server, lists);
		classes.extend(side_classes(CLIENT_SIDE, &self.client, lists));
		classes
	}
}
