//! The Lua class `zombie.iso.BentFences`: the fence tiles that bend and the tiles they become, registered by version (spec/sim/live-start.md LS31).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return, Value};

use crate::support::client::map_data_registry::RegistrationKind;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.iso.BentFences";

const CLASS_NAME: &str = "BentFences";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], CLASS_NAME, |_| Ok(object(CLASS_NAME, 0)))
		.method("addFenceTiles", &[INT, ParamType::LuaTable], "void", |c| {
			if let Some(table) = c.table(1) {
				let version = c.int(0).to_string();
				c.state.map_data.borrow_mut().add(
					RegistrationKind::BentFences,
					&version,
					Value::Table(table),
				);
			}
			Ok(Return::Void)
		})
		.build()
}
