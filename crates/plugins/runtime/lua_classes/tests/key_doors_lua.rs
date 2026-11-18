//! The doors a key opens, highlighted while the key's tooltip shows (spec `ui/object-highlight-callers.md` OC7): `Key.setHighlightDoors` over a hand-built map with
//! a scripted key and doors. Needs the install's item scripts (the oracle copy named in `.local/config.toml`); without them the tests are skipped.

mod sim_lua;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pz_lua::Value;
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
use pz_world::{ObjectKind, SharedTerrain, SquarePos};
use sim_lua::{Engine, Inputs, engine};

#[derive(Debug)]
struct NoProperties;

impl SpriteDefinitions for NoProperties {
	fn properties_of(
		&self,
		_name: &str,
	) -> Option<BTreeMap<String, String>> {
		None
	}
}

const KEY: i32 = 4242;
const OTHER_KEY: i32 = 7;

/// The map: doors on the north edge of (10,11) (key 4242), (14,11) (key 7) and (34,11) (key 4242, too far from a player at (10,10)); the squares round them are floor.
fn map() -> SharedTerrain {
	let catalog = flat_catalog_with_values(&[
		("floor_0", &["solidfloor"], &[]),
		("door_0", &["doorN", "collideN"], &[]),
	]);
	let door = || FlatObject::of_kind("door_0", ObjectKind::Door);
	let mut world = FlatWorld::new(catalog);
	for y in 9..=12 {
		for x in 9..=18 {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if (x, y) == (10, 11) || (x, y) == (14, 11) {
				objects.push(door());
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world = world.with_square((34, 11, 0), &[FlatObject::plain("floor_0"), door()]);
	SharedTerrain::new(world)
}

fn started() -> Option<Engine> {
	let inputs = match Inputs::with_items() {
		Ok(inputs) => Inputs {
			sprites: Some(Rc::new(NoProperties)),
			..inputs
		},
		Err(reason) => {
			eprintln!("skipped: the install's scripts are not available ({reason})");
			return None;
		}
	};
	let engine = engine(&inputs).expect("the engine starts");
	engine.host.set_terrain(map());
	Some(engine)
}

fn text_of(value: &Value) -> String {
	match value {
		Value::Number(n) => n.to_string(),
		Value::Bool(flag) => flag.to_string(),
		Value::Nil => "nil".to_owned(),
		other => other.as_text().unwrap_or_default(),
	}
}

fn run(
	engine: &Engine,
	body: &str,
) -> Vec<String> {
	engine.lua.eval(body, "=keys").unwrap_or_else(|e| panic!("{e}")).iter().map(text_of).collect()
}

/// The Lua helpers: the doors of the map with their keys, a player standing at (10.5, 10.5), a key of a number.
const HELPERS: &str = "
local function doorAt(x, y)
	local objs = getCell():getGridSquare(x, y, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), 'IsoDoor') then return objs:get(i) end
	end
end
local near, other, far = doorAt(10, 11), doorAt(14, 11), doorAt(34, 11)
near:setKeyId(4242) other:setKeyId(7) far:setKeyId(4242)
local function key(number, type) local k = instanceItem(type or 'Base.Key1') k:setKeyId(number) return k end
local function lit() return tostring(near:isHighlighted(0)) .. '/' .. tostring(other:isHighlighted(0)) .. '/' .. tostring(far:isHighlighted(0)) end
";

/// A player standing at (10.5, 10.5) who is the client's local player.
fn with_a_player(engine: &Engine) {
	run(engine, "IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10.5, 10.5, 0)");
	let player = engine
		.world
		.borrow()
		.runner
		.world
		.iter()
		.next()
		.map(|found| found.entity())
		.expect("the player was made");
	engine.host.client().local_player.set(Some(player));
}

fn keys(body: &str) -> Vec<String> {
	let Some(engine) = started() else {
		return Vec::new();
	};
	with_a_player(&engine);
	run(&engine, &format!("{HELPERS}\n{body}"))
}

#[test]
fn a_key_highlights_the_doors_it_opens_within_twenty_squares_and_no_other() {
	let r = keys(&format!(
		"Key.setHighlightDoors(0, key({KEY}))
		return lit(), tostring(near:getHighlightColor(0)), tostring(other:getHighlightColor(0)), tostring(far:getHighlightColor(0)), tostring(near:isHighlighted(1))"
	));
	if r.is_empty() {
		return;
	}
	assert_eq!(
		r,
		[
			"true/false/false",
			"Color (0.98,0.56,0.11,1.0)",
			"Color (0.98,0.56,0.11,1.0)",
			"Color (0.9,1.0,0.0,1.0)",
			"false"
		],
		"the key's door is lit, every door in the area has the object colour, the far one is left alone, another player's flag stays off"
	);
}

#[test]
fn the_next_call_clears_the_doors_of_the_last_and_nil_clears_for_good() {
	let r = keys(&format!(
		"Key.setHighlightDoors(0, key({KEY}))
		local first = lit()
		Key.setHighlightDoors(0, key({OTHER_KEY}))
		local second = lit()
		Key.setHighlightDoors(0, nil)
		return first, second, lit()"
	));
	if r.is_empty() {
		return;
	}
	assert_eq!(r, ["true/false/false", "false/true/false", "false/false/false"]);
}

#[test]
fn a_padlock_highlights_nothing_and_clears_what_was_lit() {
	let r = keys(&format!(
		"Key.setHighlightDoors(0, key({KEY}))
		local first = lit()
		Key.setHighlightDoors(0, key({KEY}, 'Base.Padlock'))
		return first, lit()"
	));
	if r.is_empty() {
		return;
	}
	assert_eq!(r, ["true/false/false", "false/false/false"]);
}

#[test]
fn a_key_that_opens_nothing_highlights_nothing() {
	let r = keys("Key.setHighlightDoors(0, key(99)) return lit()");
	if r.is_empty() {
		return;
	}
	assert_eq!(r, ["false/false/false"]);
}

#[test]
fn a_door_on_squares_the_player_has_not_seen_is_not_highlighted() {
	let Some(engine) = started() else {
		return;
	};
	with_a_player(&engine);
	let seen: Rc<RefCell<BTreeSet<(i32, i32)>>> = Rc::default();
	let known = seen.clone();
	engine.host.key_doors().set_seen_test(Rc::new(move |square: SquarePos| {
		known.borrow().contains(&(square.x, square.y))
	}));
	let before = run(&engine, &format!("{HELPERS}\nKey.setHighlightDoors(0, key({KEY})) return lit()"));
	seen.borrow_mut().insert((10, 10));
	let from_the_other_side = run(&engine, &format!("{HELPERS}\nKey.setHighlightDoors(0, key({KEY})) return lit()"));
	assert_eq!(before, ["false/false/false"]);
	assert_eq!(from_the_other_side, ["true/false/false"], "the door's square (10,11) was not seen but the square across it (10,10) was");
}
