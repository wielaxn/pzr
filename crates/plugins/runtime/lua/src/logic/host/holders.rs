//! Holder objects: one object per holder (or per key) for the life of the VM. Their methods are the list's
//! placeholders; what is here is the part the shipped Lua needs to get an object back at all.

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{ClassDef, HOST_OBJECT_KIND, HandleBits, Lua, LuaError, MethodDef, Overload, Return};
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::character_states::{CHARACTER_STATES, state_object};

use super::HostRole;

/// The classes whose single instance a global function or a static `getInstance` hands out.
const GLOBAL_HOLDERS: [(&str, &str); 7] = [
	("getCore", "Core"),
	("getTileOverlays", "TileOverlays"),
	("getContainerOverlays", "ContainerOverlays"),
	("getWorld", "IsoWorld"),
	("getTextManager", "TextManager"),
	("getSandboxOptions", "SandboxOptions"),
	("getServerSettingsManager", "ServerSettingsManager"),
];
const INSTANCE_CLASSES: [&str; 3] =
	["MapSymbolDefinitions", "MusicIntensityConfig", "MusicThreatConfig"];
const GET_INSTANCE: &str = "getInstance";
const STATE_INSTANCE: &str = "instance";
/// The objects handed out so far: each (class, key) names one object.
#[derive(Default)]
pub(super) struct HolderState {
	keys: RefCell<Vec<(String, String)>>,
}

impl HolderState {
	/// The object of `class` for `key`; the same call gives the same object.
	fn object(
		&self,
		class: &str,
		key: &str,
	) -> Return {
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

/// `isServer`, `isClient`, `getDebug` and `isDebugEnabled` for the role (spec boot-values B1, B2).
pub(super) fn install_role(
	lua: &Lua,
	role: HostRole,
	client: &SharedClient,
) -> Result<(), LuaError> {
	let (is_server, is_client) = match role {
		HostRole::DedicatedServer => (true, false),
		HostRole::Client => (false, false),
	};
	let answer = |name: &str, value: bool| {
		MethodDef::single(name, Overload::new(&[], "boolean", move |_| Ok(Return::Bool(value))))
	};
	lua.register_global_function(answer("isServer", is_server))?;
	lua.register_global_function(answer("isClient", is_client))?;
	// both answer the process's debug flag, set once at the start (spec/ui/debug-mode.md DB3, DB4)
	for name in ["getDebug", "isDebugEnabled"] {
		let state = client.clone();
		let method = MethodDef::single(
			name,
			Overload::new(&[], "boolean", move |_| Ok(Return::Bool(state.debug.mode()))),
		);
		lua.register_global_function(method)?;
	}
	Ok(())
}

/// The holders the client does not make itself: its world and sandbox options are the sim API's classes and its text manager and core
/// object are the client's own classes.
const CLIENT_OWN_HOLDERS: [&str; 4] =
	["getWorld", "getSandboxOptions", "getTextManager", "getCore"];

/// `getTileOverlays()` and the other global functions that return the one holder of a class.
pub(super) fn install_holder_getters(
	lua: &Lua,
	state: &Rc<HolderState>,
	role: HostRole,
) -> Result<(), LuaError> {
	for (function, class) in GLOBAL_HOLDERS {
		if role == HostRole::Client && CLIENT_OWN_HOLDERS.contains(&function) {
			continue;
		}
		let state = state.clone();
		let method = MethodDef::single(
			function,
			Overload::new(&[], class, move |_| Ok(state.object(class, ""))),
		);
		lua.register_global_function(method)?;
	}
	Ok(())
}

/// The classes with a holder object or a keyed group.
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
	for (name, _) in CHARACTER_STATES {
		let mut class = ClassDef::new(name, name);
		class.statics.push(MethodDef::single(
			STATE_INSTANCE,
			Overload::new(&[], name, move |c| state_object(c.lua, name)),
		));
		classes.push(class);
	}
	classes
}
