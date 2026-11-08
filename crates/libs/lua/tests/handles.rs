//! Handles as userdata: identity, and the stale-handle rule (a stale or wrong-kind handle is a Lua error and never
//! reaches another entity). The store here is a stand-in with the entity store's handle shape (slot in the low half
//! of the raw name, generation in the high half); `pz-lua-api` implements the resolver over the real one.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use pz_lua::{
	ClassDef, HandleBits, HandleResolver, HandleStatus, Lua, LuaOptions, MethodDef, Overload,
	ParamType, Return, Value,
};

const ZOMBIE_KIND: u8 = 1;
const VEHICLE_KIND: u8 = 3;

/// slot -> (generation, kind, health)
#[derive(Default)]
struct Store {
	slots: RefCell<HashMap<u32, (u32, u8, f64)>>,
}

impl Store {
	fn spawn(&self, slot: u32, generation: u32, kind: u8, health: f64) -> HandleBits {
		self.slots
			.borrow_mut()
			.insert(slot, (generation, kind, health));
		HandleBits {
			raw: (u64::from(generation) << 32) | u64::from(slot),
			kind,
		}
	}

	fn despawn(&self, slot: u32) {
		self.slots.borrow_mut().remove(&slot);
	}

	fn health_of(&self, bits: HandleBits) -> Option<f64> {
		let slot = bits.raw as u32;
		self.slots.borrow().get(&slot).map(|entry| entry.2)
	}
}

impl HandleResolver for Store {
	fn status(&self, handle: HandleBits) -> HandleStatus {
		let slot = handle.raw as u32;
		let generation = (handle.raw >> 32) as u32;
		match self.slots.borrow().get(&slot) {
			Some((live_generation, kind, _)) if *live_generation == generation => {
				if *kind == handle.kind {
					HandleStatus::Live
				} else {
					HandleStatus::WrongKind
				}
			}
			_ => HandleStatus::Stale,
		}
	}
}

fn setup() -> (Lua, Rc<Store>) {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let store = Rc::new(Store::default());
	lua.set_handle_resolver(store.clone());
	let reader = store.clone();
	let mut zombie = ClassDef::new("Zombie", "zombie.characters.IsoZombie");
	zombie.methods.push(MethodDef::single(
		"getHealth",
		Overload::new(&[], "float", move |call| {
			let bits = call.this.expect("an instance call");
			Ok(Return::Double(
				reader.health_of(bits).expect("resolver said live"),
			))
		}),
	));
	zombie.methods.push(MethodDef::single(
		"hurt",
		Overload::new(&[ParamType::Double], "void", |_| Ok(Return::Void)),
	));
	lua.register_class(zombie).unwrap();
	let mut vehicle = ClassDef::new("Vehicle", "zombie.vehicles.BaseVehicle");
	vehicle.methods.push(MethodDef::single(
		"getHealth",
		Overload::new(&[], "float", |_| Ok(Return::Double(-1.0))),
	));
	lua.register_class(vehicle).unwrap();
	(lua, store)
}

fn expose(lua: &Lua, name: &str, value: &Value) {
	lua.globals().set_str(name, value).unwrap();
}

#[test]
fn a_live_handle_calls_its_method() {
	let (lua, store) = setup();
	let z = lua
		.make_object(store.spawn(5, 1, ZOMBIE_KIND, 80.0), "Zombie")
		.unwrap();
	expose(&lua, "z", &z);
	let out = lua.eval("return z:getHealth()", "=t").unwrap();
	assert_eq!(out[0].as_number(), Some(80.0));
}

#[test]
fn a_stale_handle_is_a_lua_error() {
	let (lua, store) = setup();
	let z = lua
		.make_object(store.spawn(5, 1, ZOMBIE_KIND, 80.0), "Zombie")
		.unwrap();
	expose(&lua, "z", &z);
	store.despawn(5);
	let error = lua.exec("z:getHealth()", "=t").unwrap_err();
	assert!(error.message().contains("stale Zombie handle"), "{error}");
	let out = lua.eval("return pcall(z.getHealth, z)", "=t").unwrap();
	assert_eq!(out[0].as_bool(), Some(false));
}

#[test]
fn a_stale_handle_never_reads_the_entity_that_reuses_its_slot() {
	let (lua, store) = setup();
	let old = store.spawn(5, 1, ZOMBIE_KIND, 80.0);
	let z = lua.make_object(old, "Zombie").unwrap();
	expose(&lua, "z", &z);
	store.despawn(5);
	// The slot now holds a different zombie with another generation.
	let newcomer = store.spawn(5, 2, ZOMBIE_KIND, 33.0);
	let error = lua.exec("return z:getHealth()", "=t").unwrap_err();
	assert!(error.message().contains("stale"), "{error}");
	// The new handle reads the new entity.
	expose(&lua, "z2", &lua.make_object(newcomer, "Zombie").unwrap());
	assert_eq!(
		lua.eval("return z2:getHealth()", "=t").unwrap()[0].as_number(),
		Some(33.0)
	);
}

#[test]
fn a_handle_of_the_wrong_kind_is_a_lua_error() {
	let (lua, store) = setup();
	store.spawn(7, 1, VEHICLE_KIND, 1.0);
	// A handle that claims to be a zombie but names a vehicle's slot.
	let claim = HandleBits {
		raw: (1u64 << 32) | 7,
		kind: ZOMBIE_KIND,
	};
	expose(&lua, "z", &lua.make_object(claim, "Zombie").unwrap());
	let error = lua.exec("z:getHealth()", "=t").unwrap_err();
	assert!(
		error.message().contains("does not name a Zombie"),
		"{error}"
	);
}

#[test]
fn the_same_object_is_one_lua_value() {
	let (lua, store) = setup();
	let bits = store.spawn(5, 1, ZOMBIE_KIND, 80.0);
	expose(&lua, "a", &lua.make_object(bits, "Zombie").unwrap());
	expose(&lua, "b", &lua.make_object(bits, "Zombie").unwrap());
	let other = store.spawn(6, 1, ZOMBIE_KIND, 10.0);
	expose(&lua, "c", &lua.make_object(other, "Zombie").unwrap());
	let out = lua
		.eval(
			"local t = { [a] = 'found' } return a == b, a == c, t[b], t[c], type(a)",
			"=t",
		)
		.unwrap();
	assert_eq!(out[0].as_bool(), Some(true));
	assert_eq!(out[1].as_bool(), Some(false));
	assert_eq!(out[2].as_text().as_deref(), Some("found"));
	assert!(out[3].is_nil());
	assert_eq!(out[4].as_text().as_deref(), Some("userdata"));
}

#[test]
fn a_method_called_on_the_wrong_class_is_rejected_before_it_runs() {
	let (lua, store) = setup();
	expose(
		&lua,
		"z",
		&lua.make_object(store.spawn(5, 1, ZOMBIE_KIND, 80.0), "Zombie")
			.unwrap(),
	);
	let error = lua
		.exec("local f = z.getHealth return f(5)", "=t")
		.unwrap_err();
	assert!(
		error
			.message()
			.contains("Expected a method call but got a function call"),
		"{error}"
	);
}

#[test]
fn a_handle_cannot_be_forged_from_lua() {
	let (lua, _store) = setup();
	// Numbers, tables and strings are not objects: a method refuses them as self.
	let error = lua
		.exec(
			"local f = __classmetatables[Zombie.class].__index.getHealth return f({ 1 })",
			"=t",
		)
		.unwrap_err();
	assert!(
		error.message().contains("Expected a method call"),
		"{error}"
	);
}

#[test]
fn objects_are_collected_when_lua_drops_them() {
	let (lua, store) = setup();
	let round = |generation: u32| {
		for slot in 0..2000u32 {
			let bits = store.spawn(slot, generation, ZOMBIE_KIND, 1.0);
			drop(lua.make_object(bits, "Zombie").unwrap());
		}
		lua.collect_garbage();
		lua.memory_kilobytes()
	};
	let early = round(1);
	let mut late = early;
	for generation in 2..=12 {
		late = round(generation);
	}
	// Twelve rounds of 2000 objects never held at once: the weak cache lets them go, so memory does not follow.
	assert!(late < early * 2, "early {early} KB, late {late} KB");
}
