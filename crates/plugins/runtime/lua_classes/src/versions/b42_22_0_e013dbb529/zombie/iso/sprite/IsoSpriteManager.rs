//! The Lua class `zombie.iso.sprite.IsoSpriteManager`: the lookup of sprites by name (spec/sim/live-start.md LS31). A sprite has the properties the tile
//! definitions give it once the build has loaded them; a name not asked for before makes its sprite, so the Lua can set properties on it (spec/data/
//! tile-definitions.md L4); a sprite asked for again is the same one.

use std::rc::Rc;

use pz_lua::{ClassDef, HOST_OBJECT_KIND, HandleBits, Lua, LuaError, Return, Value};

use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.iso.sprite.IsoSpriteManager";
const CLASS_NAME: &str = "IsoSpriteManager";
/// The Lua-visible class of the sprites it hands out.
pub const SPRITE_CLASS: &str = "IsoSprite";

/// The raw name of the one sprite manager object.
const MANAGER_RAW: u64 = 0;

/// The sprite manager as a Lua value: the argument of `OnLoadedTileDefinitions`.
pub fn manager_value(lua: &Lua) -> Result<Value, LuaError> {
	let bits = HandleBits {
		raw: MANAGER_RAW,
		kind: HOST_OBJECT_KIND,
	};
	lua.make_object(bits, CLASS_NAME)
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getSprite", &[TEXT], SPRITE_CLASS, |c| {
			let number = c.state.sprites.borrow_mut().number_of(c.text(0).unwrap_or_default());
			Ok(object(SPRITE_CLASS, number as u64))
		})
		.method("getSprite", &[INT], SPRITE_CLASS, |c| {
			let made = usize::try_from(c.int(0))
				.ok()
				.filter(|&number| c.state.sprites.borrow().get(number).is_some());
			Ok(made.map_or(Return::Null, |number| object(SPRITE_CLASS, number as u64)))
		})
		.build()
}
