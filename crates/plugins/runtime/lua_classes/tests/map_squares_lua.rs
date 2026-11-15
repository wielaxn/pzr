//! The Lua's squares over the game's map (spec `sim/world-containers.md` WC1, WC4, WC5, WC24, `sim/movement-combat.md` W1, W5): a square exists where the
//! map has one, lists the map's objects with the containers their sprites make, answers whether it can be reached across an edge, and holds dead bodies.

mod sim_lua;

use std::collections::BTreeMap;
use std::rc::Rc;

use pz_lua::Value;
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{ObjectKind, SharedTerrain};
use sim_lua::{Engine, Inputs, engine};

/// The sprites of the map below: a fridge with a freezer part, a counter, a bag-less crate that fills its square.
#[derive(Debug)]
struct InventedSprites;

impl SpriteDefinitions for InventedSprites {
	fn properties_of(
		&self,
		name: &str,
	) -> Option<BTreeMap<String, String>> {
		let pairs: &[(&str, &str)] = match name {
			"fridge_0" => &[("container", "fridge"), ("Freezer", "")],
			"counter_0" => &[("container", "counter")],
			_ => return None,
		};
		Some(pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect())
	}
}

/// A 3 by 3 map at x 10 to 12 and y 10 to 12 on level 0, and one square upstairs. The fridge and the counter stand on (10,10); a crate on (11,10); a
/// wall piece on the north edge of (12,11); a window on the north edge of (12,12); the square (10,12) is missing.
fn map() -> SharedTerrain {
	let catalog = flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("fridge_0", &["solidtrans"], &[]),
		("counter_0", &[], &[]),
		("crate_0", &["solid"], &[]),
		("wall_n_0", &["collideN", "cutN"], &["WallN"]),
		("window_n_0", &["transparentN"], &["WindowN"]),
	]);
	let floor = || FlatObject::plain("floor_0");
	let mut world = FlatWorld::new(catalog);
	for y in 10..=12 {
		for x in 10..=12 {
			if (x, y) == (10, 12) {
				continue;
			}
			let mut objects = vec![floor()];
			match (x, y) {
				(10, 10) => {
					objects.push(FlatObject::plain("fridge_0"));
					objects.push(FlatObject::plain("counter_0"));
				}
				(11, 10) => objects.push(FlatObject::plain("crate_0")),
				(12, 11) => objects.push(FlatObject::plain("wall_n_0")),
				(12, 12) => objects.push(FlatObject::of_kind("window_n_0", ObjectKind::Window)),
				_ => {}
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	SharedTerrain::new(world)
}

fn started() -> Engine {
	started_over(Inputs::without_items())
}

/// The engine with the install's item scripts, when the oracle copy is there.
fn started_with_items() -> Option<Engine> {
	match Inputs::with_items() {
		Ok(inputs) => Some(started_over(inputs)),
		Err(reason) => {
			eprintln!("skipped: the install's scripts are not available ({reason})");
			None
		}
	}
}

fn started_over(inputs: Inputs) -> Engine {
	let inputs = Inputs {
		sprites: Some(Rc::new(InventedSprites)),
		..inputs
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
	engine
		.lua
		.eval(body, "=map-squares")
		.unwrap_or_else(|e| panic!("{e}"))
		.iter()
		.map(text_of)
		.collect()
}

#[test]
fn a_square_exists_where_the_map_has_one() {
	let engine = started();
	let r = run(
		&engine,
		"local cell = getCell()
		return cell:getGridSquare(11, 11, 0) ~= nil, cell:getGridSquare(10, 12, 0), cell:getGridSquare(40, 40, 0), cell:getGridSquare(11, 11, 1)",
	);
	assert_eq!(r, ["true", "nil", "nil", "nil"]);
}

#[test]
fn the_objects_of_a_square_are_the_maps_in_its_order_and_a_sprite_makes_their_containers() {
	let engine = started();
	let r = run(
		&engine,
		"local sq = getCell():getGridSquare(10, 10, 0)
		local objects = sq:getObjects()
		local fridge = objects:get(1)
		local again = sq:getObjects():get(1)
		return objects:size(), objects:get(0):getContainerCount(), fridge:getContainerCount(), fridge:getContainer():getType(),
			fridge:getContainerByIndex(1):getType(), objects:get(2):getContainer():getType(), fridge == again,
			fridge:getContainer():getParent() == fridge, fridge:getContainer():getSourceGrid() == sq, fridge:getSquare() == sq,
			fridge:getContainer():isExplored()",
	);
	assert_eq!(
		r,
		["3", "0", "2", "fridge", "freezer", "counter", "true", "true", "true", "true", "false"]
	);
}

#[test]
fn a_world_item_object_comes_after_the_maps_objects_in_the_squares_list() {
	let Some(engine) = started_with_items() else {
		return;
	};
	let r = run(
		&engine,
		"local sq = getCell():getGridSquare(11, 11, 0)
		local before = sq:getObjects():size()
		local item = sq:AddWorldInventoryItem('Base.Nails', 0.5, 0.5, 0)
		local objects = sq:getObjects()
		return before, objects:size(), sq:getWorldObjects():size(), objects:get(objects:size() - 1) == item:getWorldItem(), objects:get(0) ~= item:getWorldItem()",
	);
	assert_eq!(r, ["1", "2", "1", "true", "true"]);
}

#[test]
fn a_wall_a_window_and_a_closed_edge_decide_whether_a_square_is_blocked_or_reachable() {
	let engine = started();
	let r = run(
		&engine,
		"local cell = getCell()
		local south, north = cell:getGridSquare(12, 11, 0), cell:getGridSquare(12, 10, 0)
		local below, above = cell:getGridSquare(12, 12, 0), cell:getGridSquare(12, 11, 0)
		local open, beside = cell:getGridSquare(10, 11, 0), cell:getGridSquare(11, 11, 0)
		return south:isBlockedTo(north), north:isBlockedTo(south), south:canReachTo(north), open:isBlockedTo(beside), open:canReachTo(beside),
			below:isWindowTo(above), above:isWindowTo(below), below:isBlockedTo(above), south:isWindowTo(north)",
	);
	assert_eq!(r, ["true", "true", "false", "false", "true", "true", "true", "true", "false"]);
}

#[test]
fn a_floor_a_solid_object_and_furniture_you_can_see_over_are_what_the_map_says() {
	let engine = started();
	let r = run(
		&engine,
		"local cell = getCell()
		local plain, fridge, crate = cell:getGridSquare(11, 11, 0), cell:getGridSquare(10, 10, 0), cell:getGridSquare(11, 10, 0)
		return plain:TreatAsSolidFloor(), plain:isSolid(), plain:isSolidTrans(), fridge:isSolid(), fridge:isSolidTrans(), crate:isSolid()",
	);
	assert_eq!(r, ["true", "false", "false", "false", "true", "true"]);
}

#[test]
fn a_dead_body_lies_on_its_square_with_the_container_of_its_clothes() {
	let engine = started();
	let r = run(
		&engine,
		"local sq = getCell():getGridSquare(11, 11, 0)
		local body = createRandomDeadBody(sq, 0)
		local listed = sq:getStaticMovingObjects()
		local box = body:getContainer()
		local kind = box:getType()
		local before, same, onSquare = listed:size(), listed:get(0) == body, body:getSquare() == sq
		local sexMatches, animal, parent = (kind == 'inventoryfemale') == body:isFemale(), body:isAnimal(), box:getParent() == body
		body:removeFromSquare()
		return before, same, onSquare, sexMatches, animal, parent, box:isExplored(), body:getSquare(), sq:getStaticMovingObjects():size()",
	);
	assert_eq!(r, ["1", "true", "true", "true", "false", "true", "true", "nil", "0"]);
}

#[test]
fn a_container_the_loot_window_lists_answers_the_names_it_asks_without_a_vehicle_or_a_lock() {
	let engine = started();
	let r = run(
		&engine,
		"local sq = getCell():getGridSquare(10, 10, 0)
		local box = sq:getObjects():get(1):getContainer()
		local before = box:getCustomName()
		box:setCustomName('Pantry')
		return before, box:getCustomName(), box:getVehiclePart(), box:isOccupiedVehicleSeat(), box:isLockedToCharacter(getSpecificPlayer(0)),
			box:isEmptyOrUnwanted(getSpecificPlayer(0)), sq:getVehicleContainer()",
	);
	assert_eq!(r, ["nil", "Pantry", "nil", "false", "false", "true", "nil"]);
	run(
		&engine,
		"getCell():getGridSquare(10, 10, 0):getObjects():get(1):getContainer():requestServerItemsForContainer()",
	);
}
