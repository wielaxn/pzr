//! Installs the world menu's builder: the facts functions and the engine's own Lua chunks that use them.

use std::rc::Rc;

use pz_lua::{Lua, LuaError, Return, Value, engine_script};

use super::{door_facts, object_facts, player_facts, window_facts};
use crate::support::client::WorldPicker;
use crate::support::host::Host;
use crate::support::object_picker::pointer::pick_at;
use crate::support::target::Target;

/// One chunk of the builder: its name for messages and its text. Each is given the shared `menu` table and the `facts` table, in this order, so a block
/// registers itself on `menu` and the last chunk puts the builder on the class table.
struct Chunk {
	name: &'static str,
	text: &'static str,
}

const CHUNKS: [Chunk; 7] = [
	Chunk {
		name: "=world-menu-helpers",
		text: engine_script(include_str!("../../../lua/world_menu/helpers.lua")),
	},
	Chunk {
		name: "=world-menu-fetch",
		text: engine_script(include_str!("../../../lua/world_menu/fetch.lua")),
	},
	Chunk {
		name: "=world-menu-grab",
		text: engine_script(include_str!("../../../lua/world_menu/grab_block.lua")),
	},
	Chunk {
		name: "=world-menu-window",
		text: engine_script(include_str!("../../../lua/world_menu/window_block.lua")),
	},
	Chunk {
		name: "=world-menu-door",
		text: engine_script(include_str!("../../../lua/world_menu/door_block.lua")),
	},
	Chunk {
		name: "=world-menu-tail",
		text: engine_script(include_str!("../../../lua/world_menu/tail_block.lua")),
	},
	Chunk {
		name: "=world-menu-entries",
		text: engine_script(include_str!("../../../lua/world_menu/entries.lua")),
	},
];

/// Puts the builder on the class table `ISWorldObjectContextMenuLogic`, which the host's classes have made.
pub fn install(
	lua: &Lua,
	host: &Rc<Host>,
) -> Result<(), LuaError> {
	let facts = lua.create_table();
	let door = host.clone();
	facts.set_str(
		"door",
		&Value::Function(lua.create_function(move |lua, args| door_facts::door(lua, &door, &args))),
	)?;
	let window = host.clone();
	facts.set_str(
		"window",
		&Value::Function(lua.create_function(move |lua, args| window_facts::window(lua, &window, &args))),
	)?;
	let player = host.clone();
	facts.set_str(
		"sameRoom",
		&Value::Function(
			lua.create_function(move |lua, args| player_facts::same_room(lua, &player, &args)),
		),
	)?;
	let object = host.clone();
	facts.set_str(
		"flag",
		&Value::Function(lua.create_function(move |lua, args| object_facts::flag(lua, &object, &args))),
	)?;
	install_world_pick(host);
	let menu = lua.create_table();
	for chunk in &CHUNKS {
		lua.load(chunk.text, chunk.name)?.call(&[Value::Table(menu.clone()), Value::Table(facts.clone())])?;
	}
	Ok(())
}

/// Tells the frame how to find the object under the pointer: the first of the candidates, as a Lua object.
fn install_world_pick(host: &Rc<Host>) {
	let weak = Rc::downgrade(host);
	let pick: WorldPicker = Rc::new(move |lua, point| {
		let host = weak.upgrade()?;
		let best = pick_at(&host, point).into_iter().next()?;
		let sprite = host.client().sprites.borrow_mut().number_of(&best.sprite);
		let (object, _) = host.object_book().map_object(best.square, best.index, sprite, best.kind);
		let world = host.world().ok()?;
		match host.object(&world, Target::Object(object)) {
			Return::Object {
				bits,
				class,
			} => lua.make_object(bits, &class).ok(),
			_ => None,
		}
	});
	*host.client().world_pick.borrow_mut() = Some(pick);
}
