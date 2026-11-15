//! The global functions the new-game screens and the world's set-up call: the spawn region, the information about a map folder and the cell limits of the
//! maps (spec/sim/live-start.md LS1 f, LS5, LS31; spec/ui/core-and-misc-api.md N11, N12).

use std::rc::Rc;

use pz_lua::{MethodDef, Return};

use crate::classes::zombie::iso::iso_meta_grid::limits_of_game;
use crate::support::builder::ClassBuilder;
use crate::support::client::map_cell_limits::CellLimits;
use crate::support::client::map_info_table::map_info_value;
use crate::support::host::Host;
use crate::support::params::TEXT;

/// The global functions, as the methods of one throwaway class.
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let class = ClassBuilder::new(host, "WorldSetupGlobals", "WorldSetupGlobals")
		.static_fn("setSpawnRegion", &[TEXT], "void", |c| {
			c.host.client().setup.borrow_mut().spawn_region = Some(c.text(0)?.to_owned());
			Ok(Return::Void)
		})
		.static_fn("getMapInfo", &[TEXT], "KahluaTable", |c| {
			let table = map_info_value(c.host.client(), c.lua(), c.text(0)?)?;
			Ok(Return::Value(table))
		});
	with_cell_limits(class).build().statics
}

/// `getCellMinX()` and the three like it: the limits of the meta grid.
fn with_cell_limits(class: ClassBuilder) -> ClassBuilder {
	class
		.static_fn("getCellMinX", &[], "int", |c| limit(c.host, |l| l.min_x))
		.static_fn("getCellMaxX", &[], "int", |c| limit(c.host, |l| l.max_x))
		.static_fn("getCellMinY", &[], "int", |c| limit(c.host, |l| l.min_y))
		.static_fn("getCellMaxY", &[], "int", |c| limit(c.host, |l| l.max_y))
}

fn limit(
	host: &Host,
	pick: fn(&CellLimits) -> i32,
) -> Result<Return, pz_lua::Exception> {
	Ok(Return::Int(i64::from(pick(&limits_of_game(host)))))
}
