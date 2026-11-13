//! The Lua class `zombie.iso.ContainerOverlays`: the overlays of containers by name, registered by the world filler's Lua (spec/sim/live-start.md LS31).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return, Value};

use crate::support::client::map_data_registry::RegistrationKind;
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.ContainerOverlays";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "ContainerOverlays", LONG_NAME)
		.method("addOverlays", &[ParamType::LuaTable], "void", |c| {
			if let Some(table) = c.table(0) {
				c.state.map_data.borrow_mut().add(
					RegistrationKind::ContainerOverlays,
					"",
					Value::Table(table),
				);
			}
			Ok(Return::Void)
		})
		.build()
}
