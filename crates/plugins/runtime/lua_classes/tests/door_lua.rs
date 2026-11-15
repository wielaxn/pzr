//! The door toggle through the Lua class `IsoDoor` over a hand-built map (spec `sim/world-interaction.md` WI5 to WI8, the table WI7; the stock's
//! `interact_client.lua` door rows): the key number, the lock flags, the room rule, the keys, the obstruction, the other leaf of a double door.

mod sim_lua;

use std::collections::BTreeMap;
use std::rc::Rc;

use pz_lua::Value;
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_world::fake::{flat_catalog_with_values, FlatObject, FlatWorld};
use pz_world::{ObjectKind, SharedTerrain};
use sim_lua::{engine, Engine, Inputs};

/// The sprites' properties: the Lua's sprite book answers these for the objects it lists.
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

/// The map: a house room at (10,10); the room's door on the north edge of (10,11) (outdoors is y 11); a crate in front of a second door on the north
/// edge of (14,11); a double door on the north edge of (16,11) and (17,11).
fn map() -> SharedTerrain {
	let catalog = flat_catalog_with_values(&[
		("floor_0", &["solidfloor"], &[]),
		("door_0", &["doorN", "collideN"], &[]),
		("door_2", &["doorN", "open"], &[]),
		("crate_0", &["solid"], &[]),
		("double_4", &["doorN", "collideN"], &[("DoubleDoor", "1")]),
		("double_5", &["doorN", "collideN"], &[("DoubleDoor", "2")]),
		("double_8", &["doorN", "open"], &[("DoubleDoor", "5")]),
		("double_9", &["doorN", "open"], &[("DoubleDoor", "6")]),
	]);
	let floor = || FlatObject::plain("floor_0");
	let door = |name| FlatObject::of_kind(name, ObjectKind::Door);
	let mut world = FlatWorld::new(catalog).with_rooms(&[("kitchen", 0, vec![[10, 10, 1, 1]])]);
	for y in 9..=12 {
		for x in 9..=18 {
			let mut objects = vec![floor()];
			match (x, y) {
				(10, 11) => objects.push(door("door_0")),
				(14, 11) => {
					objects.push(door("door_0"));
					objects.push(FlatObject::plain("crate_0"));
				}
				(16, 11) => objects.push(door("double_4")),
				(17, 11) => objects.push(door("double_5")),
				_ => {}
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	SharedTerrain::new(world)
}

fn started() -> Engine {
	let inputs = Inputs {
		sprites: Some(Rc::new(NoProperties)),
		..Inputs::without_items()
	};
	let engine = engine(&inputs).expect("the engine starts");
	engine.host.set_terrain(map());
	engine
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
	engine.lua.eval(body, "=doors").unwrap_or_else(|e| panic!("{e}")).iter().map(text_of).collect()
}

/// The Lua helpers every test starts from: the door of a square, a player at a place, the flags as text.
const HELPERS: &str = "
local function doorAt(x, y)
	local objs = getCell():getGridSquare(x, y, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), 'IsoDoor') then return objs:get(i) end
	end
end
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 10, 0)
local function stand(x, y) p:setX(x) p:setY(y) end
local function flags(d) return tostring(d:IsOpen()) .. '/' .. tostring(d:isLocked()) .. '/' .. tostring(d:isLockedByKey()) end
";

fn doors(body: &str) -> Vec<String> {
	run(&started(), &format!("{HELPERS}\n{body}"))
}

#[test]
fn a_door_of_the_map_is_an_iso_door_that_keeps_its_object_when_it_opens() {
	let r = doors(
		"local d = doorAt(10, 11)
		stand(10.5, 10.5)
		d:ToggleDoor(p)
		return instanceof(d, 'IsoObject'), d:getNorth(), d:IsOpen(), doorAt(10, 11) == d, d:getSquare() == getCell():getGridSquare(10, 11, 0)",
	);
	assert_eq!(r, ["true", "true", "true", "true", "true"]);
}

#[test]
fn a_door_object_shows_its_open_picture_after_the_toggle_and_its_shut_one_after_the_next() {
	let r = doors(
		"local d = doorAt(10, 11)
		stand(10.5, 10.5)
		local shut = d:getSpriteName()
		d:ToggleDoor(p)
		local open = d:getSpriteName()
		d:ToggleDoor(p)
		return shut, open, d:getSpriteName()",
	);
	assert_eq!(r, ["door_0", "door_2", "door_0"]);
}

#[test]
fn an_unlocked_door_opens_and_the_next_toggle_closes_it_from_either_side() {
	let r = doors(
		"local d = doorAt(10, 11)
		local out = {}
		for _, at in ipairs({ { 10.5, 10.5 }, { 10.5, 11.5 } }) do
			stand(at[1], at[2])
			d:ToggleDoor(p) out[#out + 1] = flags(d)
			d:ToggleDoor(p) out[#out + 1] = flags(d)
		end
		return unpack(out)",
	);
	assert_eq!(
		r,
		["true/false/false", "false/false/false", "true/false/false", "false/false/false"]
	);
}

#[test]
fn the_open_door_stops_blocking_its_edge_and_the_shut_one_blocks_it() {
	let r = doors(
		"local d = doorAt(10, 11)
		local inside, outside = getCell():getGridSquare(10, 10, 0), getCell():getGridSquare(10, 11, 0)
		local shut = inside:isBlockedTo(outside)
		stand(10.5, 10.5)
		d:ToggleDoor(p)
		local open = inside:isBlockedTo(outside)
		d:ToggleDoor(p)
		return shut, open, inside:isBlockedTo(outside)",
	);
	assert_eq!(r, ["true", "false", "true"]);
}

/// The rows of the table WI7 that need no key, set up as the stock's capture does (`reset`: the lock by key first, then the plain lock).
#[test]
fn the_table_of_locked_doors_without_a_key_equals_the_stocks() {
	let rows = [
		// state (locked, by key), place, expected (open, locked, by key)
		("plain lock, room side", "false, true", (10.5, 10.5), "true/false/false"),
		("plain lock, outdoor side", "false, true", (10.5, 11.5), "false/true/true"),
		("lock by key, room side", "true, true", (10.5, 10.5), "true/false/false"),
		("lock by key, outdoor side", "true, true", (10.5, 11.5), "false/true/true"),
	];
	for (name, lock, at, expected) in rows {
		let by_key = lock.split(", ").next().unwrap();
		let r = doors(&format!(
			"local d = doorAt(10, 11)
			d:setKeyId({KEY})
			d:setLockedByKey({by_key})
			d:setLocked(true)
			stand({}, {})
			d:ToggleDoor(p)
			return flags(d)",
			at.0, at.1
		));
		assert_eq!(r, [expected], "{name}");
	}
}

#[test]
fn a_door_locked_by_key_refuses_a_second_hold_and_stays_locked_outdoors() {
	let r = doors(
		"local d = doorAt(10, 11)
		d:setKeyId(4242) d:setLockedByKey(true)
		stand(10.5, 11.5)
		d:ToggleDoor(p) d:ToggleDoor(p)
		return flags(d), d:couldBeOpen(p)",
	);
	assert_eq!(r, ["false/true/true", "false"]);
}

#[test]
fn a_door_with_no_key_number_and_a_plain_lock_refuses_outdoors_and_stays_a_plain_lock() {
	let r = doors(
		"local d = doorAt(10, 11)
		d:setLocked(true)
		stand(10.5, 11.5)
		d:ToggleDoor(p)
		return flags(d), d:getKeyId()",
	);
	assert_eq!(r, ["false/true/false", "-1"]);
}

#[test]
fn a_crate_in_the_doorway_blocks_the_door_and_a_clear_door_is_not_obstructed() {
	let r = doors(
		"local blocked, clear = doorAt(14, 11), doorAt(10, 11)
		stand(14.5, 10.5)
		blocked:ToggleDoor(p)
		return blocked:isObstructed(), clear:isObstructed(), blocked:IsOpen()",
	);
	assert_eq!(r, ["true", "false", "false"]);
}

#[test]
fn toggling_one_leaf_of_a_double_door_opens_both_and_the_silent_flip_moves_one() {
	let r = doors(
		"local left, right = doorAt(16, 11), doorAt(17, 11)
		stand(16.5, 11.5)
		left:ToggleDoor(p)
		local together = left:IsOpen() and right:IsOpen()
		left:ToggleDoorSilent()
		return together, left:IsOpen(), right:IsOpen()",
	);
	assert_eq!(r, ["true", "false", "true"]);
}

/// The rows of WI7 that need a key, over the install's item scripts: loose, on a ring, of another number.
#[test]
fn the_key_of_the_doors_number_opens_it_loose_or_on_a_ring_and_another_number_does_not() {
	let inputs = match Inputs::with_items() {
		Ok(inputs) => Inputs {
			sprites: Some(Rc::new(NoProperties)),
			..inputs
		},
		Err(reason) => {
			eprintln!("skipped: the install's scripts are not available ({reason})");
			return;
		}
	};
	let engine = engine(&inputs).expect("the engine starts");
	engine.host.set_terrain(map());
	let setup = format!(
		"{HELPERS}
		local d = doorAt(10, 11)
		d:setKeyId({KEY})
		local inv = p:getInventory()
		local function key(number) local k = inv:AddItem('Base.Key1') k:setKeyId(number) return k end
		local function try(lock) d:setLockedByKey(lock == 'key') d:setLocked(true) if d:IsOpen() then d:ToggleDoorSilent() end
			stand(10.5, 11.5) d:ToggleDoor(p) return flags(d) end
		local out = {{}}
		out[#out + 1] = try('key')
		local wrong = key({other})
		out[#out + 1] = try('key')
		inv:Remove(wrong)
		local right = key({KEY})
		out[#out + 1] = try('key')
		out[#out + 1] = try('plain')
		inv:Remove(right)
		local ring = inv:AddItem('Base.KeyRing')
		local onRing = ring:getInventory():AddItem('Base.Key1') onRing:setKeyId({KEY})
		out[#out + 1] = try('key')
		return unpack(out)",
		other = KEY + 1
	);
	let r = run(&engine, &setup);
	assert_eq!(
		r,
		[
			"false/true/true",  // no key
			"false/true/true",  // a key of another number
			"true/false/false", // the key of the number
			"true/false/false", // the key opens a plain lock too
			"true/false/false", // the key on a ring
		]
	);
}
