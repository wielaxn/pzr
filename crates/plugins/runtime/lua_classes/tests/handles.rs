//! The stale-handle rule over the real entity store: a despawned entity's handle is a logged Lua error, a reused slot
//! is never read through an old handle, and a handle of the wrong kind is refused.
//! Rule: lua.bridge.stale-handle.001 (owner decision 2026-11-04).

use std::cell::RefCell;
use std::rc::Rc;

use pz_entities::hecs::{Entity, World};
use pz_lua::{
	ClassDef, HandleBits, HandleResolver, HandleStatus, LogEntry, LogKind, Lua, LuaOptions,
	MethodDef, Overload, Return, Value,
};
use pz_lua_classes::{CHARACTER_KIND, character_bits, character_of, handle_status};

#[derive(Clone, Copy)]
struct Marker(f64);

type SharedWorld = Rc<RefCell<World>>;

/// Checks Lua handles against a shared hecs world, as the sim API's resolver does for characters.
struct WorldResolver(SharedWorld);

impl HandleResolver for WorldResolver {
	fn status(
		&self,
		handle: HandleBits,
	) -> HandleStatus {
		// A world that is being changed right now cannot vouch for anything; refusing is the safe answer.
		match self.0.try_borrow() {
			Ok(world) => handle_status(&world, handle),
			Err(_) => HandleStatus::Stale,
		}
	}
}

struct Setup {
	lua: Lua,
	world: SharedWorld,
	log: Rc<RefCell<Vec<LogEntry>>>,
}

/// A VM whose `Thing` objects read their number from the world.
fn setup() -> Setup {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let world: SharedWorld = Rc::new(RefCell::new(World::new()));
	lua.set_handle_resolver(Rc::new(WorldResolver(world.clone())));
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push(entry.clone()));
	let store = world.clone();
	let mut thing = ClassDef::new("Thing", "demo.Thing");
	thing.methods.push(MethodDef::single(
		"number",
		Overload::new(&[], "double", move |call| {
			let this = call.this.expect("an instance call");
			let world = store.borrow();
			let entity = character_of(this).expect("the resolver said live");
			let value = world.get::<&Marker>(entity).expect("the resolver said live");
			Ok(Return::Double(value.0))
		}),
	));
	lua.register_class(thing).unwrap();
	Setup {
		lua,
		world,
		log,
	}
}

fn spawn(
	s: &Setup,
	number: f64,
) -> Entity {
	s.world.borrow_mut().spawn((Marker(number),))
}

fn expose(
	lua: &Lua,
	name: &str,
	entity: Entity,
) {
	let object = lua.make_object(character_bits(entity), "Thing").unwrap();
	lua.globals().set_str(name, &object).unwrap();
}

#[test]
fn a_live_handle_is_live_and_its_method_runs() {
	let s = setup();
	let character = spawn(&s, 7.0);
	expose(&s.lua, "z", character);
	let out = s.lua.eval("return z:number()", "=t").unwrap();
	assert_eq!(out[0].as_number(), Some(7.0));
	assert!(s.log.borrow().is_empty());
}

#[test]
fn a_despawned_entity_gives_a_lua_error_and_a_log_entry() {
	let s = setup();
	let character = spawn(&s, 7.0);
	expose(&s.lua, "z", character);
	s.world.borrow_mut().despawn(character).unwrap();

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
	let old = spawn(&s, 1.0);
	expose(&s.lua, "old", old);
	s.world.borrow_mut().despawn(old).unwrap();
	let newcomer = spawn(&s, 99.0);
	expose(&s.lua, "new", newcomer);

	let error = s.lua.exec("return old:number()", "=t").unwrap_err();
	assert!(error.message().contains("stale"), "{error}");
	let out = s.lua.eval("return new:number()", "=t").unwrap();
	assert_eq!(out[0].as_number(), Some(99.0));
}

#[test]
fn a_handle_claiming_the_wrong_kind_is_refused() {
	let s = setup();
	let character = spawn(&s, 3.0);
	let claim = HandleBits {
		raw: character_bits(character).raw,
		kind: CHARACTER_KIND + 1,
	};
	let object = s.lua.make_object(claim, "Thing").unwrap();
	s.lua.globals().set_str("z", &object).unwrap();
	let error = s.lua.exec("z:number()", "=t").unwrap_err();
	assert!(error.message().contains("does not name a Thing"), "{error}");
}

#[test]
fn bits_that_cannot_name_an_entity_are_stale() {
	let world = World::new();
	let nothing = HandleBits {
		raw: 0,
		kind: 0,
	};
	let unused = HandleBits {
		raw: 1 << 32 | 1,
		kind: 200,
	};
	assert_eq!(handle_status(&world, nothing), HandleStatus::Stale);
	assert_eq!(handle_status(&world, unused), HandleStatus::Stale);
}

#[test]
fn a_store_that_is_being_changed_vouches_for_nothing() {
	let s = setup();
	let character = spawn(&s, 7.0);
	expose(&s.lua, "z", character);
	let busy = s.world.borrow_mut();
	let error = s.lua.exec("z:number()", "=t").unwrap_err();
	drop(busy);
	assert!(error.message().contains("stale"), "{error}");
	assert!(matches!(
		s.lua.eval("return z:number()", "=t").unwrap()[0],
		Value::Number(n) if n == 7.0
	));
}
