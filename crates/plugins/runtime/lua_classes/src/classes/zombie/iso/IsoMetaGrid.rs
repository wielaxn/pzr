//! The Lua class `zombie.iso.IsoMetaGrid`: the grid of the map's cells, which the world answers `getMetaGrid()` with (spec/sim/live-start.md LS31): the
//! cell limits of the maps and the zone registrations.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::map_cell_limits::{CellLimits, cell_limits};
use crate::support::client::world_zone_members::{
	register_geometry, register_rectangle, with_rectangle_registrations,
};
use crate::support::client::zone_book::ZoneKind;
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.iso.IsoMetaGrid";

/// The limits when no map of the install gives one: the extent of the world generator (spec/data/map-files.md C4).
const GENERATED_WORLD_LIMITS: CellLimits = CellLimits {
	min_x: -250,
	max_x: 250,
	min_y: -250,
	max_y: 250,
};

/// The cell limits of the maps the game is made of.
pub fn limits_of_game(host: &Host) -> CellLimits {
	let client = host.client();
	let install = client.install.borrow().clone();
	let setting = client.setup.borrow().map_setting().to_owned();
	install.and_then(|install| cell_limits(&install, &setting)).unwrap_or(GENERATED_WORLD_LIMITS)
}

fn limit(
	c: &Ctx<'_, '_>,
	pick: fn(&CellLimits) -> i32,
) -> Result<Return, pz_lua::Exception> {
	Ok(Return::Int(i64::from(pick(&limits_of_game(c.host)))))
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	let class = ClassBuilder::new(host, "IsoMetaGrid", LONG_NAME)
		.method("getMinX", &[], "int", |c| limit(c, |l| l.min_x))
		.method("getMaxX", &[], "int", |c| limit(c, |l| l.max_x))
		.method("getMinY", &[], "int", |c| limit(c, |l| l.min_y))
		.method("getMaxY", &[], "int", |c| limit(c, |l| l.max_y))
		.method("getWidth", &[], "int", |c| {
			Ok(Return::Int(i64::from(limits_of_game(c.host).width())))
		})
		.method("getHeight", &[], "int", |c| {
			Ok(Return::Int(i64::from(limits_of_game(c.host).height())))
		})
		.method(
			"registerGeometryZone",
			&[TEXT, TEXT, INT, TEXT, ParamType::LuaTable, ParamType::LuaTable],
			"Zone",
			register_geometry,
		)
		.method(
			"registerWorldGenZone",
			&[TEXT, TEXT, INT, INT, INT, INT, INT, ParamType::LuaTable],
			"Zone",
			|c| register_rectangle(c, ZoneKind::WorldGen, true),
		);
	with_rectangle_registrations(class).build()
}
