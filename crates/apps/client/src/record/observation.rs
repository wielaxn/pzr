//! What the recorder and the replay read from the Lua each frame about the loot page: the player's place, current square and facing; the page's last square and last facing; whether
//! the page is `none` (not made), `closed` (made, hidden or collapsed) or `open`; the containers the page lists (map objects only: type, square, sprite, title); the containers of the
//! rule, whether or not a page exists (the objects of the nine squares round the current square that it can reach); and the container the page shows now.
//!
//! All of it is read from Rust through the Lua's own tables and objects ([`Access`]); no Lua source is run.

use pz_lua::Value;
use pz_lua_api::LuaHost;

use super::lua_access::Access;

/// What a frame without a played character (the menu, the loading screen) observes.
pub const NO_PLAYER: &str = "-|";

/// The observation of this frame, as the text `place|square|facing|last square|last facing|state|page|rule|open`, or [`NO_PLAYER`]. `place` is where the game says the player stands.
pub fn observe(host: &LuaHost, place: Option<(f64, f64, i32)>) -> String {
	read(&Access::new(host.lua()), place).unwrap_or_else(|| NO_PLAYER.to_owned())
}

fn read(lua: &Access<'_>, place: Option<(f64, f64, i32)>) -> Option<String> {
	let player = lua.call("getSpecificPlayer", &[Value::Number(0.0)])?;
	let here = lua.method(&player, "getCurrentSquare", &[])?;
	let (here_x, here_y) = lua.square_xy(&here)?;
	let level = lua.number(lua.method(&here, "getZ", &[]))? as i64;
	let (x, y, z) = place.unwrap_or((here_x as f64 + 0.5, here_y as f64 + 0.5, level as i32));
	let facing = lua.method(&player, "getDir", &[]).map(|dir| lua.text(&dir)).unwrap_or_default();
	let page = lua.call("getPlayerLoot", &[Value::Number(0.0)]);
	let (state, last_square, last_facing, listed, open) = match &page {
		Some(page) => (page_state(lua, page), page_last_square(lua, page), page_last_facing(lua, page), listed_by(lua, page), open_container(lua, page)),
		None => ("none", "nil".to_owned(), "nil".to_owned(), String::new(), "nil@-".to_owned()),
	};
	let rule = reachable_containers(lua, &here, (here_x, here_y, level));
	Some(format!("{x:.5} {y:.5} {z}|{here_x},{here_y},{level}|{facing}|{last_square}|{last_facing}|{state}|{listed}|{rule}|{open}"))
}

fn page_state(lua: &Access<'_>, page: &Value) -> &'static str {
	let visible = lua.method(page, "isVisible", &[]).and_then(|answer| answer.as_bool()).unwrap_or(false);
	let collapsed = lua.field(page, "isCollapsed").and_then(|answer| answer.as_bool()).unwrap_or(false);
	if visible && !collapsed { "open" } else { "closed" }
}

fn page_last_square(lua: &Access<'_>, page: &Value) -> String {
	lua.field(page, "lastSquare").and_then(|square| lua.square_xy(&square)).map_or_else(|| "nil".to_owned(), |(x, y)| format!("{x},{y}"))
}

fn page_last_facing(lua: &Access<'_>, page: &Value) -> String {
	lua.field(page, "lastDir").map_or_else(|| "nil".to_owned(), |dir| lua.text(&dir))
}

/// A container of a map object as `type@x,y:sprite:title`.
fn describe(lua: &Access<'_>, object: &Value, container: &Value, square: (i64, i64)) -> String {
	let kind = lua.method(container, "getType", &[]).map(|kind| lua.text(&kind)).unwrap_or_default();
	let sprite = lua.method(object, "getSpriteName", &[]).map(|name| lua.text(&name)).unwrap_or_else(|| "?".to_owned());
	let title = lua.call("getText", &[Value::text(&format!("IGUI_ContainerTitle_{kind}"))]).map(|title| lua.text(&title)).unwrap_or_default();
	format!("{kind}@{},{}:{sprite}:{title}", square.0, square.1)
}

/// Whether the object is a thing of the map: not a floor item, a body or a vehicle, which the page lists too.
fn is_map_object(lua: &Access<'_>, object: &Value) -> bool {
	lua.is_instance(object, "IsoObject") && ["IsoWorldInventoryObject", "IsoDeadBody", "BaseVehicle"].iter().all(|class| !lua.is_instance(object, class))
}

fn listed_by(lua: &Access<'_>, page: &Value) -> String {
	let Some(buttons) = lua.field(page, "backpacks") else { return String::new() };
	let mut listed = Vec::new();
	let mut index = 1;
	while let Some(button) = lua.element(&buttons, index) {
		index += 1;
		let Some(container) = lua.field(&button, "inventory") else { continue };
		let Some(parent) = lua.method(&container, "getParent", &[]) else { continue };
		let Some(square) = lua.method(&parent, "getSquare", &[]).and_then(|square| lua.square_xy(&square)) else { continue };
		if is_map_object(lua, &parent) {
			listed.push(describe(lua, &parent, &container, square));
		}
	}
	listed.join(";")
}

/// The containers of the objects of the nine squares round the player's square that it can reach (its own square always).
fn reachable_containers(lua: &Access<'_>, here: &Value, (x, y, z): (i64, i64, i64)) -> String {
	let Some(cell) = lua.call("getCell", &[]) else { return String::new() };
	let mut rule = Vec::new();
	for dy in -1..=1 {
		for dx in -1..=1 {
			let square_args = [Value::Number((x + dx) as f64), Value::Number((y + dy) as f64), Value::Number(z as f64)];
			let Some(square) = lua.method(&cell, "getGridSquare", &square_args) else { continue };
			let own = dx == 0 && dy == 0;
			let reachable = lua.method(here, "canReachTo", std::slice::from_ref(&square)).and_then(|answer| answer.as_bool()).unwrap_or(false);
			if own || reachable {
				containers_of_objects(lua, &square, (x + dx, y + dy), &mut rule);
			}
		}
	}
	rule.join(";")
}

fn containers_of_objects(lua: &Access<'_>, square: &Value, at: (i64, i64), rule: &mut Vec<String>) {
	let Some(objects) = lua.method(square, "getObjects", &[]) else { return };
	let count = lua.number(lua.method(&objects, "size", &[])).unwrap_or(0.0) as i64;
	for index in 0..count {
		let Some(object) = lua.method(&objects, "get", &[Value::Number(index as f64)]) else { continue };
		let boxes = lua.number(lua.method(&object, "getContainerCount", &[])).unwrap_or(0.0) as i64;
		for number in 0..boxes {
			if let Some(container) = lua.method(&object, "getContainerByIndex", &[Value::Number(number as f64)]) {
				rule.push(describe(lua, &object, &container, at));
			}
		}
	}
}

/// The container the page shows: `type@x,y` for one of a map object, `type@-` for any other (the floor, the player's own).
fn open_container(lua: &Access<'_>, page: &Value) -> String {
	let Some(container) = lua.field(page, "inventory") else { return "nil@-".to_owned() };
	let kind = lua.method(&container, "getType", &[]).map(|kind| lua.text(&kind)).unwrap_or_default();
	let square = lua
		.method(&container, "getParent", &[])
		.filter(|parent| is_map_object(lua, parent))
		.and_then(|parent| lua.method(&parent, "getSquare", &[]))
		.and_then(|square| lua.square_xy(&square));
	match square {
		Some((x, y)) => format!("{kind}@{x},{y}"),
		None => format!("{kind}@-"),
	}
}

/// The parts of an observation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed<'a> {
	pub place: &'a str,
	pub square: &'a str,
	pub facing: &'a str,
	pub last_square: &'a str,
	pub last_facing: &'a str,
	/// `none`, `closed` or `open`.
	pub state: &'a str,
	pub page: &'a str,
	pub rule: &'a str,
	pub open: &'a str,
}

impl<'a> Observed<'a> {
	/// Splits an observation; none for a frame without a played character or a text that is not one.
	pub fn parse(text: &'a str) -> Option<Observed<'a>> {
		let mut parts = text.split('|');
		let observed = Observed {
			place: parts.next()?,
			square: parts.next()?,
			facing: parts.next()?,
			last_square: parts.next()?,
			last_facing: parts.next()?,
			state: parts.next()?,
			page: parts.next()?,
			rule: parts.next()?,
			open: parts.next()?,
		};
		Some(observed)
	}
}
