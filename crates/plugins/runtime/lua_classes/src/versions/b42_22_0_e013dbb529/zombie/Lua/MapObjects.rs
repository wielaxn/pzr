//! The Lua class `zombie.Lua.MapObjects`: where the map-object Lua registers the handler that runs for a sprite when its object is loaded from a save
//! (`OnLoadWithSprite`) or made new (`OnNewWithSprite`), with the priority that orders the handlers of one sprite (spec/sim/live-start.md LS31). A call
//! names one sprite or a list of them; each sprite gets its own registration of the handler.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return, Value};

use crate::support::client::map_data_registry::RegistrationKind;
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.Lua.MapObjects";
const HANDLER: ParamType = ParamType::LuaFunction;
const SPRITE_LIST: ParamType = ParamType::LuaTable;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The sprite names of a call: the text, or the texts of the list in order.
fn sprites_of(c: &Cx<'_, '_, ClientState>) -> Vec<String> {
	if let Some(name) = c.text(0) {
		return vec![name.to_owned()];
	}
	let Some(list) = c.table(0) else {
		return Vec::new();
	};
	(1..)
		.map_while(|at| match list.get(&Value::Number(f64::from(at))) {
			Ok(entry) => entry.as_text(),
			Err(_) => None,
		})
		.collect()
}

fn register(
	c: &Cx<'_, '_, ClientState>,
	kind: RegistrationKind,
) -> Result<Return, pz_lua::Exception> {
	let Some(handler) = c.value(1) else {
		return Ok(Return::Void);
	};
	let priority = c.int(2);
	let mut registry = c.state.map_data.borrow_mut();
	for sprite in sprites_of(c) {
		registry.add_with_priority(kind, &sprite, handler.clone(), priority);
	}
	Ok(Return::Void)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "MapObjects", LONG_NAME)
		.static_fn("OnLoadWithSprite", &[TEXT, HANDLER, INT], "void", |c| {
			register(c, RegistrationKind::SpriteLoadHandler)
		})
		.static_fn("OnLoadWithSprite", &[SPRITE_LIST, HANDLER, INT], "void", |c| {
			register(c, RegistrationKind::SpriteLoadHandler)
		})
		.static_fn("OnNewWithSprite", &[TEXT, HANDLER, INT], "void", |c| {
			register(c, RegistrationKind::SpriteNewHandler)
		})
		.static_fn("OnNewWithSprite", &[SPRITE_LIST, HANDLER, INT], "void", |c| {
			register(c, RegistrationKind::SpriteNewHandler)
		})
		.build()
}
