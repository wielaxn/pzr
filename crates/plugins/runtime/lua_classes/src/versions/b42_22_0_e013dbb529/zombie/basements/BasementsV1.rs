//! The Lua class `zombie.basements.BasementsV1`: where the map's basement Lua registers its access definitions, basement definitions and spawn locations
//! by file name (spec/sim/live-start.md LS31). Each call keeps the table it was given.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return, Value};

use crate::support::client::map_data_registry::RegistrationKind;
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.basements.BasementsV1";
pub const CLASS_NAME: &str = "BasementsV1";
const TABLE: ParamType = ParamType::LuaTable;
/// The arguments of `registerBasementSpawnLocation`: three names, five whole numbers and the properties table.
const SPAWN_LOCATION: [ParamType; 9] = [TEXT, TEXT, TEXT, INT, INT, INT, INT, INT, TABLE];
const SPAWN_LOCATION_TEXTS: usize = 3;
const SPAWN_LOCATION_NUMBERS: usize = 5;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn store_table(
	c: &Cx<'_, '_, ClientState>,
	kind: RegistrationKind,
) -> Result<Return, pz_lua::Exception> {
	if let Some(table) = c.table(1) {
		let file = c.text(0).unwrap_or_default().to_owned();
		c.state.map_data.borrow_mut().add(kind, &file, Value::Table(table));
	}
	Ok(Return::Void)
}

/// Keeps a spawn location as a list of its arguments in order: the three names, the five numbers and the properties.
fn store_spawn_location(c: &Cx<'_, '_, ClientState>) -> Result<Return, pz_lua::Exception> {
	let location = c.lua().create_table();
	let fail = |why: pz_lua::LuaError| pz_lua::Exception(why.to_string());
	let mut at = 1.0;
	for index in 0..SPAWN_LOCATION_TEXTS {
		let text = Value::text(c.text(index).unwrap_or_default());
		location.set(&Value::Number(at), &text).map_err(fail)?;
		at += 1.0;
	}
	for index in SPAWN_LOCATION_TEXTS..SPAWN_LOCATION_TEXTS + SPAWN_LOCATION_NUMBERS {
		location.set(&Value::Number(at), &Value::Number(c.int(index) as f64)).map_err(fail)?;
		at += 1.0;
	}
	if let Some(properties) = c.table(SPAWN_LOCATION_TEXTS + SPAWN_LOCATION_NUMBERS) {
		location.set(&Value::Number(at), &Value::Table(properties)).map_err(fail)?;
	}
	let name = c.text(0).unwrap_or_default().to_owned();
	let kind = RegistrationKind::BasementSpawnLocation;
	c.state.map_data.borrow_mut().add(kind, &name, Value::Table(location));
	Ok(Return::Void)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("addAccessDefinitions", &[TEXT, TABLE], "void", |c| {
			store_table(c, RegistrationKind::BasementAccess)
		})
		.method("addBasementDefinitions", &[TEXT, TABLE], "void", |c| {
			store_table(c, RegistrationKind::BasementDefinitions)
		})
		.method("addSpawnLocations", &[TEXT, TABLE], "void", |c| {
			store_table(c, RegistrationKind::BasementSpawnLocations)
		})
		.method("registerBasementSpawnLocation", &SPAWN_LOCATION, "BasementSpawnLocation", |c| {
			store_spawn_location(c)
		})
		.build()
}
