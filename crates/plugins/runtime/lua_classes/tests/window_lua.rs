//! The window through the Lua class `IsoWindow` over a hand-built map (spec `sim/world-interaction.md` WI11, WI12): the class of a window of the map,
//! the toggle with its picture, the locks, what a fixed window does, and the calls that start the open-window and close-window states.

mod sim_lua;

use std::collections::BTreeMap;
use std::rc::Rc;

use pz_actors::placement::Facing;
use pz_actors::{WindowTask, WindowTaskKind};
use pz_lua::Value;
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
use pz_world::{ObjectKind, SharedTerrain};
use sim_lua::{Engine, Inputs, engine};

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

/// The map: a west window on (10,10) with an open picture, a north window on (12,10) with none, a floor round them.
fn map() -> SharedTerrain {
	let catalog = flat_catalog_with_values(&[
		("floor_0", &["solidfloor"], &[]),
		("win_w_0", &["WindowW"], &[("OpenTileOffset", "2")]),
		("win_w_2", &["WindowW"], &[("OpenTileOffset", "2")]),
		("win_n_5", &["WindowN"], &[]),
	]);
	let window = |name| FlatObject::of_kind(name, ObjectKind::Window);
	let mut world = FlatWorld::new(catalog).with_rooms(&[("bedroom", 0, vec![[8, 9, 2, 3]])]);
	for y in 8..=12 {
		for x in 7..=14 {
			let mut objects = vec![FlatObject::plain("floor_0")];
			match (x, y) {
				(10, 10) => objects.push(window("win_w_0")),
				(12, 10) => objects.push(window("win_n_5")),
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

const HELPERS: &str = "
local function windowAt(x, y)
	local objs = getCell():getGridSquare(x, y, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), 'IsoWindow') then return objs:get(i) end
	end
end
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 10, 0)
local function flags(w) return tostring(w:IsOpen()) .. '/' .. tostring(w:isLocked()) .. '/' .. tostring(w:isPermaLocked()) .. '/' .. tostring(w:isSmashed()) end
";

fn windows(body: &str) -> Vec<String> {
	let engine = started();
	engine
		.lua
		.eval(&format!("{HELPERS}\n{body}"), "=windows")
		.unwrap_or_else(|e| panic!("{e}"))
		.iter()
		.map(text_of)
		.collect()
}

#[test]
fn a_window_of_the_map_is_an_iso_window_that_keeps_its_object_when_it_opens() {
	let r = windows(
		"local w = windowAt(10, 10)
		w:ToggleWindow(p)
		return instanceof(w, 'IsoObject'), w:getNorth(), w:IsOpen(), windowAt(10, 10) == w, windowAt(12, 10):getNorth()",
	);
	assert_eq!(r, ["true", "false", "true", "true", "true"]);
}

#[test]
fn a_window_shows_its_open_picture_after_the_toggle_and_its_shut_one_after_the_next() {
	let r = windows(
		"local w = windowAt(10, 10)
		local shut = w:getSpriteName()
		w:ToggleWindow(p)
		local open = w:getSpriteName()
		w:ToggleWindow(p)
		return shut, open, w:getSpriteName()",
	);
	assert_eq!(r, ["win_w_0", "win_w_2", "win_w_0"]);
}

#[test]
fn a_toggle_clears_the_lock_and_a_fixed_window_does_nothing() {
	let r = windows(
		"local w = windowAt(10, 10)
		w:setIsLocked(true)
		local locked = flags(w)
		w:ToggleWindow(p)
		local opened = flags(w)
		w:ToggleWindow(p)
		w:setPermaLocked(true)
		w:ToggleWindow(p)
		local perma = flags(w)
		w:setPermaLocked(false)
		return locked, opened, perma",
	);
	assert_eq!(r, ["false/true/false/false", "true/false/false/false", "false/false/true/false"]);
}

#[test]
fn a_window_without_an_open_picture_opens_in_its_state_alone() {
	let r = windows(
		"local w = windowAt(12, 10)
		local before = w:getSpriteName()
		w:ToggleWindow(p)
		return w:IsOpen(), before == w:getSpriteName(), w:canClimbThrough(p)",
	);
	assert_eq!(r, ["true", "true", "true"]);
}

#[test]
fn a_window_can_be_climbed_through_when_open_and_not_when_shut() {
	let r = windows(
		"local w = windowAt(10, 10)
		local shut = w:canClimbThrough(p)
		w:ToggleWindow(p)
		return shut, w:canClimbThrough(p), w:isBarricaded(), w:isInvincible(), w:isDestroyed()",
	);
	assert_eq!(r, ["false", "true", "false", "false", "false"]);
}

/// Runs the chunk, then the task and the facing of the one character that has a task.
fn task_and_facing(body: &str) -> (WindowTask, f64) {
	let engine = started();
	engine.lua.eval(&format!("{HELPERS}\n{body}"), "=windows").unwrap_or_else(|e| panic!("{e}"));
	let world = engine.world.borrow();
	let mut query = world.runner.world.query::<(&WindowTask, Option<&Facing>)>();
	let (task, facing) = query.iter().next().expect("a character with a task");
	(*task, facing.expect("a facing").0)
}

#[test]
fn open_window_and_close_window_give_the_character_its_task_and_turn_it_across_the_window() {
	// east of the west window: the player faces west and is to open
	let (task, facing) =
		task_and_facing("p:setX(10.5) p:setY(10.5) p:openWindow(windowAt(10, 10))");
	assert_eq!(task.kind, WindowTaskKind::Open);
	assert_eq!((task.square, task.index, task.north, task.started), ([10, 10, 0], 1, false, false));
	assert_eq!(facing, std::f64::consts::PI);
	// west of it: the task is the other way, the player faces east
	let (task, facing) =
		task_and_facing("p:setX(9.5) p:setY(10.5) p:closeWindow(windowAt(10, 10))");
	assert_eq!(task.kind, WindowTaskKind::Close);
	assert_eq!(facing, 0.0);
}
