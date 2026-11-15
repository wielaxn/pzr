//! The Lua class `zombie.iso.BrokenFences`: the fence tiles that break and the debris tiles they leave, registered by the map's Lua (spec/sim/live-start.md
//! LS31).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return, Value};

use crate::support::client::map_data_registry::RegistrationKind;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.BrokenFences";

const CLASS_NAME: &str = "BrokenFences";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], CLASS_NAME, |_| Ok(object(CLASS_NAME, 0)))
		.method("addBrokenTiles", &[ParamType::LuaTable], "void", |c| {
			store(c, RegistrationKind::BrokenFenceTiles)
		})
		.method("addDebrisTiles", &[ParamType::LuaTable], "void", |c| {
			store(c, RegistrationKind::DebrisTiles)
		})
		.build()
}

fn store(
	c: &crate::support::client::state_class::Cx<'_, '_, ClientState>,
	kind: RegistrationKind,
) -> Result<Return, pz_lua::Exception> {
	if let Some(table) = c.table(0) {
		c.state.map_data.borrow_mut().add(kind, "", Value::Table(table));
	}
	Ok(Return::Void)
}
