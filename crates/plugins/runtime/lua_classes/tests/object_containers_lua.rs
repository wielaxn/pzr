//! The containers of an object through Lua (spec `sim/containers-moveables.md` C1 to C4, `sim/world-containers.md` WC1 to WC3): the parent link to the
//! object and its square, the two containers of a fridge, the container a click picks, and the inner container of a bag lying on the floor.

mod sim_lua;

use std::collections::BTreeMap;
use std::rc::Rc;

use pz_lua::Value;
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_lua_classes::support::object_book::PictureBox;
use sim_lua::{Engine, Inputs, engine};

/// Four invented sprites: a fridge with a freezer part, a stove, a plain counter and a fruit bush.
#[derive(Debug)]
struct InventedSprites;

impl SpriteDefinitions for InventedSprites {
	fn properties_of(
		&self,
		name: &str,
	) -> Option<BTreeMap<String, String>> {
		let pairs: &[(&str, &str)] = match name {
			"fridge_0" => &[
				("container", "fridge"),
				("ContainerCapacity", "40"),
				("Freezer", ""),
				("FreezerCapacity", "20"),
				("FreezerPosition", "High"),
				("ContainerPutSound", "PutItemInFridge"),
			],
			"stove_0" => {
				&[("container", "stove"), ("ContainerCapacity", "15"), ("ContainerPosition", "Low")]
			}
			"counter_0" => &[("container", "counter")],
			"bush_0" => &[("container", "fruitbusha")],
			_ => return None,
		};
		Some(pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect())
	}
}

fn started(with_items: bool) -> Option<Engine> {
	let inputs = if with_items {
		match Inputs::with_items() {
			Ok(inputs) => inputs,
			Err(reason) => {
				eprintln!("skipped: the install's scripts are not available ({reason})");
				return None;
			}
		}
	} else {
		Inputs::without_items()
	};
	let inputs = Inputs {
		sprites: Some(Rc::new(InventedSprites)),
		..inputs
	};
	Some(engine(&inputs).expect("the engine starts"))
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
	let source = "local sq = getCell():getGridSquare(10, 10, 0)\n".to_owned() + body;
	engine
		.lua
		.eval(&source, "=containers")
		.unwrap_or_else(|e| panic!("{e}"))
		.iter()
		.map(text_of)
		.collect()
}

#[test]
fn a_fridge_has_a_fridge_and_a_freezer_that_know_their_object_and_square() {
	let engine = started(false).unwrap();
	let r = run(
		&engine,
		"local o = IsoObject.getNew(sq, 'fridge_0', nil, false) o:createContainersFromSpriteProperties()
		local f, z = o:getContainerByIndex(0), o:getContainerByIndex(1)
		return o:getContainerCount(), f:getType(), f:getCapacity(), f:isFridge(), f:isFreezer(), z:getType(), z:getCapacity(), z:isFreezer(),
			z:isFridge(), z:getFreezerPosition(), f:getParent() == o, z:getParent() == o, f:getSourceGrid() == sq, o:getContainer() == f,
			f:getPutSound(), z:getPutSound(), f:isExplored(), o:getContainerByIndex(2)",
	);
	assert_eq!(
		r,
		[
			"2",
			"fridge",
			"40",
			"true",
			"false",
			"freezer",
			"20",
			"true",
			"false",
			"High",
			"true",
			"true",
			"true",
			"true",
			"PutItemInFridge",
			"nil",
			"false",
			"nil"
		]
	);
}

#[test]
fn a_stove_is_a_stove_and_sits_where_its_sprite_says() {
	let engine = started(false).unwrap();
	let r = run(
		&engine,
		"local o = IsoObject.getNew(sq, 'stove_0', nil, false) o:createContainersFromSpriteProperties() local c = o:getContainer()
		return c:isStove(), c:isMicrowave(), c:getContainerPosition(), c:getFreezerPosition(), c:getCapacity()",
	);
	assert_eq!(r, ["true", "false", "Low", "nil", "15"]);
}

#[test]
fn a_fruit_bush_and_a_sprite_without_a_container_make_none() {
	let engine = started(false).unwrap();
	let r = run(
		&engine,
		"local b = IsoObject.getNew(sq, 'bush_0', nil, false) b:createContainersFromSpriteProperties()
		local n = IsoObject.getNew(sq, 'no_such_sprite_0', nil, false) n:createContainersFromSpriteProperties()
		return b:getContainerCount(), b:getContainer(), n:getContainerCount(), n:getContainer()",
	);
	assert_eq!(r, ["0", "nil", "0", "nil"]);
}

#[test]
fn an_object_that_was_not_asked_has_no_containers_yet_and_its_sprite_name_reads_back() {
	let engine = started(false).unwrap();
	let r = run(
		&engine,
		"local o = IsoObject.getNew(sq, 'counter_0', nil, false)
		local before = o:getContainerCount()
		o:createContainersFromSpriteProperties()
		return before, o:getContainerCount(), o:getSpriteName(), o:getSquare() == sq, o:getContainer():getCapacity()",
	);
	assert_eq!(r, ["0", "1", "counter_0", "true", "50"]);
}

#[test]
fn a_click_in_the_upper_half_of_the_picture_picks_the_freezer() {
	let engine = started(false).unwrap();
	let made = run(
		&engine,
		"local o = IsoObject.getNew(sq, 'fridge_0', nil, false) o:createContainersFromSpriteProperties() _G.fridge = o
		return o:getContainerClickedOn(500, 100):getType()",
	);
	assert_eq!(made, ["fridge"], "an object the picker has not placed answers its first container");
	engine.host.object_book().set_picture_box(
		0,
		Some(PictureBox {
			top: 100.0,
			height: 80.0,
		}),
	);
	let r = run(
		&engine,
		"local o = _G.fridge
		return o:getContainerClickedOn(500, 110):getType(), o:getContainerClickedOn(500, 139):getType(), o:getContainerClickedOn(500, 140):getType(),
			o:getContainerClickedOn(500, 179):getType(), o:getContainerClickedOn(500, 60):getType()",
	);
	assert_eq!(r, ["freezer", "freezer", "fridge", "fridge", "fridge"]);
}

#[test]
fn the_floor_container_of_a_player_is_free_and_kept_explored() {
	let engine = started(false).unwrap();
	let r = run(
		&engine,
		"local f = ItemContainer.new('floor', nil, nil) f:setExplored(true)
		return f:getType(), f:getParent(), f:getSourceGrid(), f:isExplored(), f:getCapacity()",
	);
	assert_eq!(r, ["floor", "nil", "nil", "true", "50"]);
}

#[test]
fn a_bag_lying_on_the_floor_offers_its_own_container() {
	let Some(engine) = started(true) else {
		return;
	};
	let r = run(
		&engine,
		"local bag = instanceItem('Base.Bag_Schoolbag') sq:AddWorldInventoryItem(bag, 0.5, 0.5, 0)
		local lying = bag:getWorldItem()
		local plain = instanceItem('Base.Nails') sq:AddWorldInventoryItem(plain, 0.4, 0.5, 0)
		return lying:getContainerCount(), lying:getContainer() == bag:getInventory(), lying:getContainer():getType(), plain:getWorldItem():getContainerCount(),
			plain:getWorldItem():getContainer()",
	);
	assert_eq!(r, ["1", "true", "Bag_Schoolbag", "0", "nil"]);
}

#[test]
fn a_character_is_an_object_for_the_calls_that_take_one() {
	let Some(engine) = started(true) else {
		return;
	};
	let r = run(
		&engine,
		"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10.5, 10.5, 0)
		local c = ItemContainer.new('inv', sq, p)
		return c:getParent() == p, p:getContainerCount()",
	);
	assert_eq!(r, ["true", "0"]);
}
