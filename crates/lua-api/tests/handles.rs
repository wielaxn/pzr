//! The stale-handle rule over the real entity store: a despawned entity's handle is a logged Lua error, a reused slot
//! is never read through an old handle, and a handle of the wrong kind is refused.
//! Rule: lua.bridge.stale-handle.001 (owner decision 2026-11-04); handle shape: docs/design/architecture.md.

use std::cell::RefCell;
use std::rc::Rc;

use pz_entities::{Entities, EntityKind, Handle, VehicleKind, ZombieKind};
use pz_lua::{
	ClassDef, HandleBits, HandleStatus, LogEntry, LogKind, Lua, LuaOptions, MethodDef, Overload,
	Return, Value,
};
use pz_lua_api::{EntityHandleResolver, SharedEntities, handle_status};

#[derive(Clone, Copy)]
struct Marker(f64);

struct Setup {
	lua: Lua,
	entities: SharedEntities,
	log: Rc<RefCell<Vec<LogEntry>>>,
}

fn bits(handle: Handle) -> HandleBits {
	let (raw, kind) = handle.to_raw();
	HandleBits { raw, kind }
}

/// A VM whose `Thing` objects read their number from the entity store.
fn setup() -> Setup {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let entities: SharedEntities = Rc::new(RefCell::new(Entities::new()));
	lua.set_handle_resolver(Rc::new(EntityHandleResolver::new(entities.clone())));
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push(entry.clone()));
	let store = entities.clone();
	let mut thing = ClassDef::new("Thing", "demo.Thing");
	thing.methods.push(MethodDef::single(
		"number",
		Overload::new(&[], "double", move |call| {
			let this = call.this.expect("an instance call");
			let entities = store.borrow();
			let handle = Handle::from_raw(this.raw, this.kind).expect("the resolver said live");
			let value = entities
				.get_by_handle::<Marker>(handle)
				.expect("the resolver said live");
			Ok(Return::Double(value.0))
		}),
	));
	lua.register_class(thing).unwrap();
	Setup { lua, entities, log }
}

fn expose(lua: &Lua, name: &str, handle: Handle) {
	let object = lua.make_object(bits(handle), "Thing").unwrap();
	lua.globals().set_str(name, &object).unwrap();
}

#[test]
fn a_live_zombie_handle_is_live_and_its_method_runs() {
	let s = setup();
	let zombie = s
		.entities
		.borrow_mut()
		.spawn::<ZombieKind, _>((Marker(7.0),));
	expose(&s.lua, "z", zombie);
	let out = s.lua.eval("return z:number()", "=t").unwrap();
	assert_eq!(out[0].as_number(), Some(7.0));
	assert!(s.log.borrow().is_empty());
}

#[test]
fn a_despawned_entity_gives_a_lua_error_and_a_log_entry() {
	let s = setup();
	let zombie = s
		.entities
		.borrow_mut()
		.spawn::<ZombieKind, _>((Marker(7.0),));
	expose(&s.lua, "z", zombie);
	s.entities.borrow_mut().despawn_handle(zombie).unwrap();

	let error = s.lua.exec("z:number()", "=t").unwrap_err();
	assert!(error.message().contains("stale Thing handle"), "{error}");
	let pcalled = s.lua.eval("return pcall(z.number, z)", "=t").unwrap();
	assert_eq!(pcalled[0].as_bool(), Some(false));

	let log = s.log.borrow();
	assert!(!log.is_empty(), "the stale call is logged");
	assert_eq!(log[0].kind, LogKind::BridgeError);
	assert!(log[0].message.contains("stale Thing handle"));
}

#[test]
fn an_old_handle_never_reads_the_entity_that_takes_its_slot() {
	let s = setup();
	let old = s
		.entities
		.borrow_mut()
		.spawn::<ZombieKind, _>((Marker(1.0),));
	expose(&s.lua, "old", old);
	s.entities.borrow_mut().despawn_handle(old).unwrap();
	let newcomer = s
		.entities
		.borrow_mut()
		.spawn::<ZombieKind, _>((Marker(99.0),));
	expose(&s.lua, "new", newcomer);

	let error = s.lua.exec("return old:number()", "=t").unwrap_err();
	assert!(error.message().contains("stale"), "{error}");
	let out = s.lua.eval("return new:number()", "=t").unwrap();
	assert_eq!(out[0].as_number(), Some(99.0));
}

#[test]
fn a_handle_claiming_the_wrong_kind_is_refused() {
	let s = setup();
	let vehicle = s
		.entities
		.borrow_mut()
		.spawn::<VehicleKind, _>((Marker(3.0),));
	let (raw, _) = vehicle.to_raw();
	let claim = HandleBits {
		raw,
		kind: EntityKind::Zombie.code(),
	};
	let object = s.lua.make_object(claim, "Thing").unwrap();
	s.lua.globals().set_str("z", &object).unwrap();
	let error = s.lua.exec("z:number()", "=t").unwrap_err();
	assert!(error.message().contains("does not name a Thing"), "{error}");
}

#[test]
fn bits_that_cannot_name_an_entity_are_stale() {
	let entities = Entities::new();
	let nothing = HandleBits { raw: 0, kind: 0 };
	let unused_kind = HandleBits {
		raw: 1 << 32 | 1,
		kind: 200,
	};
	assert_eq!(handle_status(&entities, nothing), HandleStatus::Stale);
	assert_eq!(handle_status(&entities, unused_kind), HandleStatus::Stale);
}

#[test]
fn a_store_that_is_being_changed_vouches_for_nothing() {
	let s = setup();
	let zombie = s
		.entities
		.borrow_mut()
		.spawn::<ZombieKind, _>((Marker(7.0),));
	expose(&s.lua, "z", zombie);
	let busy = s.entities.borrow_mut();
	let error = s.lua.exec("z:number()", "=t").unwrap_err();
	drop(busy);
	assert!(error.message().contains("stale"), "{error}");
	assert!(matches!(
		s.lua.eval("return z:number()", "=t").unwrap()[0],
		Value::Number(n) if n == 7.0
	));
}
