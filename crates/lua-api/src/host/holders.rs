//! Holder objects: one object per holder (or per key) for the life of the VM. Their methods are the list's
//! placeholders; what is here is the part the shipped Lua needs to get an object back at all.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use pz_lua::{
	Call, ClassDef, Exception, HOST_OBJECT_KIND, HandleBits, Lua, LuaError, MethodDef, Overload,
	ParamType, Return, Table, Value,
};

use super::HostRole;

/// The classes whose single instance a global function or a static `getInstance` hands out.
const GLOBAL_HOLDERS: [(&str, &str); 6] = [
	("getCore", "Core"),
	("getTileOverlays", "TileOverlays"),
	("getContainerOverlays", "ContainerOverlays"),
	("getWorld", "IsoWorld"),
	("getTextManager", "TextManager"),
	("getSandboxOptions", "SandboxOptions"),
];
const INSTANCE_CLASSES: [&str; 3] = ["BentFences", "BrokenFences", "MapSymbolDefinitions"];
const GET_INSTANCE: &str = "getInstance";
/// (holder class, group class, location class): `BodyLocations.getGroup(name)` and `group:getOrCreateLocation(x)`.
const KEYED_GROUPS: [(&str, &str, &str); 2] = [
	("BodyLocations", "BodyLocationGroup", "BodyLocation"),
	(
		"AttachedLocations",
		"AttachedLocationGroup",
		"AttachedLocation",
	),
];
const GET_OR_CREATE_LOCATION: &str = "getOrCreateLocation";
const GET_GROUP: &str = "getGroup";
const SYSTEMS_CLASS: &str = "SGlobalObjects";
/// A class without a global name is registered under its long name (spec surface R1).
const SYSTEM_CLASS: &str = "zombie.globalObjects.SGlobalObjectSystem";

/// The objects handed out so far: each (class, key) names one object.
#[derive(Default)]
pub(super) struct HolderState {
	keys: RefCell<Vec<(String, String)>>,
	/// The `getModData()` table of each object that has been asked for one, by raw name.
	mod_data: RefCell<HashMap<u64, Table>>,
}

impl HolderState {
	/// How many objects of `class` were handed out.
	fn count_of(&self, class: &str) -> usize {
		self.keys
			.borrow()
			.iter()
			.filter(|(c, _)| c == class)
			.count()
	}

	/// The object of `class` for `key`; the same call gives the same object.
	fn object(&self, class: &str, key: &str) -> Return {
		let mut keys = self.keys.borrow_mut();
		let at = match keys.iter().position(|(c, k)| c == class && k == key) {
			Some(at) => at,
			None => {
				keys.push((class.to_string(), key.to_string()));
				keys.len() - 1
			}
		};
		Return::Object {
			bits: HandleBits {
				raw: at as u64,
				kind: HOST_OBJECT_KIND,
			},
			class: class.to_string(),
		}
	}
}

/// `isServer`, `isClient` and `getDebug` for the role (spec boot-values B1, B2).
pub(super) fn install_role(lua: &Lua, role: HostRole) -> Result<(), LuaError> {
	let (is_server, is_client) = match role {
		HostRole::DedicatedServer => (true, false),
	};
	let answer = |name: &str, value: bool| {
		MethodDef::single(
			name,
			Overload::new(&[], "boolean", move |_| Ok(Return::Bool(value))),
		)
	};
	lua.register_global_function(answer("isServer", is_server))?;
	lua.register_global_function(answer("isClient", is_client))?;
	lua.register_global_function(answer("getDebug", false))
}

/// `getTileOverlays()` and the other global functions that return the one holder of a class.
pub(super) fn install_holder_getters(lua: &Lua, state: &Rc<HolderState>) -> Result<(), LuaError> {
	for (function, class) in GLOBAL_HOLDERS {
		let state = state.clone();
		let method = MethodDef::single(
			function,
			Overload::new(&[], class, move |_| Ok(state.object(class, ""))),
		);
		lua.register_global_function(method)?;
	}
	Ok(())
}

/// The classes with a holder object or a keyed group, and the registry of global object systems.
pub(super) fn holder_classes(state: &Rc<HolderState>) -> Vec<ClassDef> {
	let mut classes = Vec::new();
	for name in INSTANCE_CLASSES {
		let state = state.clone();
		let mut class = ClassDef::new(name, name);
		class.statics.push(MethodDef::single(
			GET_INSTANCE,
			Overload::new(&[], name, move |_| Ok(state.object(name, ""))),
		));
		classes.push(class);
	}
	for (name, group_class, location_class) in KEYED_GROUPS {
		let group_state = state.clone();
		let mut class = ClassDef::new(name, name);
		class.statics.push(MethodDef::single(
			GET_GROUP,
			Overload::new(&[ParamType::Text], group_class, move |call| {
				Ok(group_state.object(group_class, &text_argument(call)?))
			}),
		));
		classes.push(class);
		classes.push(location_holder(state, group_class, location_class));
	}
	classes.push(global_object_systems(state));
	classes.push(system_object_class(state));
	classes
}

/// `group:getOrCreateLocation(x)`: the location of that group for that argument, the same object every time.
fn location_holder(
	state: &Rc<HolderState>,
	group_class: &str,
	location_class: &'static str,
) -> ClassDef {
	let state = state.clone();
	let mut class = ClassDef::new(group_class, group_class);
	class.methods.push(MethodDef::single(
		GET_OR_CREATE_LOCATION,
		Overload::new(&[ParamType::Object], location_class, move |call| {
			let group = call.this.map_or(0, |bits| bits.raw);
			let key = format!("{group}/{:?}", call.args.first());
			Ok(state.object(location_class, &key))
		}),
	));
	class
}

fn text_argument(call: &Call<'_>) -> Result<String, Exception> {
	call.text(0)
		.map(str::to_string)
		.ok_or_else(|| Exception("a text argument is missing".to_string()))
}

/// `SGlobalObjects.registerSystem(name)` makes (or finds) the system of that name; `getSystemCount()` counts them.
fn global_object_systems(state: &Rc<HolderState>) -> ClassDef {
	let mut class = ClassDef::new(SYSTEMS_CLASS, SYSTEMS_CLASS);
	let register = state.clone();
	class.statics.push(MethodDef::single(
		"registerSystem",
		Overload::new(&[ParamType::Text], SYSTEM_CLASS, move |call| {
			Ok(register.object(SYSTEM_CLASS, &text_argument(call)?))
		}),
	));
	let count = state.clone();
	class.statics.push(MethodDef::single(
		"getSystemCount",
		Overload::new(&[], "int", move |_| {
			Ok(Return::Int(count.count_of(SYSTEM_CLASS) as i64))
		}),
	));
	class
}

/// `system:getModData()`: the table a global object system keeps its saved data in; the same table every time.
fn system_object_class(state: &Rc<HolderState>) -> ClassDef {
	let state = state.clone();
	let mut class = ClassDef::new(SYSTEM_CLASS, SYSTEM_CLASS);
	class.methods.push(MethodDef::single(
		"getModData",
		Overload::new(&[], "KahluaTable", move |call| {
			let raw = call.this.map_or(0, |bits| bits.raw);
			let table = state
				.mod_data
				.borrow_mut()
				.entry(raw)
				.or_insert_with(|| call.lua.create_table())
				.clone();
			Ok(Return::Value(Value::Table(table)))
		}),
	));
	class
}
